//! Closed match over the five approved phone operations. Desktop IPC and HTTP types
//! are deliberately separate; this cannot call a Tauri command by name.
use super::*;
use crate::{error_codes as ec, Accounts};
fn fault(code: &str) -> Outcome {
    let http = match code {
        ec::DEVICE_BINDING_DENIED | ec::AUTH_INVALID_CREDENTIALS => 401,
        ec::DEVICE_PAIR_EXPIRED | ec::DEVICE_SCOPE_DENIED => 403,
        ec::DEVICE_PAIR_RATE_LIMITED => 429,
        ec::RECORD_REVISION_CONFLICT | ec::RECORD_STATE_CONFLICT | ec::OPERATION_CONFLICT => 409,
        ec::INPUT_INVALID => 400,
        _ => 503,
    };
    Outcome::Error(http)
}
fn call(a: &mut Accounts, peer: &VerifiedPeer, req: Request, rates: &mut Rate) -> Outcome {
    match req {
        Request::Start(x) => a
            .device_pair_start(peer, &x.challenge, &x.slot_id)
            .map(|s| Outcome::json(202, &s)),
        Request::Complete(x) => a
            .device_pair_complete(peer, &x.pairing_id)
            .map(|s| match s {
                Some(credential) => Outcome::json(200, &credential),
                None => Outcome::json(
                    202,
                    &serde_json::json!({"status":"pending","pairingId":x.pairing_id}),
                ),
            }),
        Request::Renew(x) => a
            .device_renew(peer, &x.binding_id, x.generation)
            .map(|s| match s {
                crate::accounts::accounts_device::PhoneRenewal::Issued(credential) => {
                    Outcome::json(200, &credential)
                }
                crate::accounts::accounts_device::PhoneRenewal::CurrentGeneration(n) => {
                    Outcome::GenerationConflict(n)
                }
            }),
        Request::Upload(b, raw) => a
            .r3_upload_checked(peer, &b.bearer, &b.id, b.generation, &raw, || {
                if rates.batch(&format!("{}:{}", peer.fingerprint(), b.id), Instant::now()) {
                    Ok(())
                } else {
                    Err(ec::DEVICE_PAIR_RATE_LIMITED)
                }
            })
            .map(|s| Outcome::json(if s.status == "pending" { 202 } else { 200 }, &s)),
        Request::Lookup(b, x) => a
            .r3_receipt(peer, &b.bearer, &b.id, b.generation, &x.batch_id, &x.digest)
            .map(|s| Outcome::json(if s.status == "pending" { 202 } else { 200 }, &s)),
    }
    .unwrap_or_else(fault)
}
pub(super) fn account_dispatch(
    accounts: Arc<Mutex<Accounts>>,
    gate: Arc<crate::r3_delivery::R3Window>,
) -> Dispatch {
    Arc::new(move |peer, req, rates, publish| {
        // Reads/handshake have already finished. Serialize generation/target changes
        // against committing the small reply to TLS; OS barrier is lock-free and
        // checked again by BoundedSocket on each actual write/flush.
        let Ok(mut a) = accounts.try_lock() else {
            return publish(Outcome::Error(503));
        };
        if gate.check().is_err() {
            return Err(invalid());
        }
        let outcome = call(&mut a, peer, req, rates);
        if gate.check().is_err() {
            return Err(invalid());
        }
        let sent = publish(outcome);
        drop(a);
        sent
    })
}
impl LoopbackWindow {
    /// Requires a newly opened, native account receive window. Old listeners capture
    /// their original gate and cannot resume when the user opens a new window.
    pub(crate) fn for_accounts(
        identity: ServerIdentity,
        accounts: Arc<Mutex<Accounts>>,
    ) -> io::Result<Self> {
        let guard = accounts
            .try_lock()
            .map_err(|_| invalid())?
            .r3_window_guard()
            .map_err(|_| invalid())?;
        let gate = Arc::new(guard);
        let check = gate.clone();
        let live: Live = Arc::new(move || check.check().is_ok());
        let run = account_dispatch(accounts, gate);
        Self::start(identity, Duration::from_secs(900), live, run)
    }
}
