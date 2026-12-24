//! Local-only E3b evidence disclosure review. This is deliberately *not* an HTTP,
//! provider, credential-resolution, analysis-history or result-publication API.
//! Accounts is acquired before this slot. Reference callbacks must be native,
//! local, non-networked reads that do not acquire Accounts or this slot.
use crate::{
    accounts::AccountNetworkAuthority,
    error_codes as ec,
    network_policy::{
        endpoint::{NetworkClass, ProbeProtocol},
        grants::Authority,
    },
    p4_ai_registry::{AuthKind, Route},
    p4_evidence::{EvidenceOmission, EvidenceOrigin, EvidenceSelection},
    p4_service_settings::ProbeProfile,
    Accounts, MemberAuthority, Result,
};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    sync::{Mutex, MutexGuard},
    time::{Duration, Instant},
};
const BUDGET: Duration = Duration::from_secs(120);
const MAX_BYTES: usize = 32 * 1024;
const CHANGED: &str = ec::AI_AUTHORIZATION_CHANGED;

fn hex_digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn lock<T>(value: &Mutex<T>) -> Result<MutexGuard<'_, T>> {
    value.lock().map_err(|_| ec::INTERNAL_UNAVAILABLE)
}
/// Native-only reference identity. Generation retires old previews even
/// after an update/rollback returns to the same active version.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct AnalysisReferenceStamp {
    pub version: u32,
    pub generation: u64,
}
fn reference(read: &dyn Fn() -> Result<AnalysisReferenceStamp>) -> Result<AnalysisReferenceStamp> {
    let n = read()?;
    if n.version == 0 {
        Err(ec::REFERENCE_UPDATE_STALE)
    } else {
        Ok(n)
    }
}
/// Only the selected profile's native first hop is known; local/gateway profiles
/// do not imply local inference or disclose the final upstream recipient.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct P4AnalysisPreview {
    preview_id: Option<String>,
    can_confirm: bool,
    digest: String,
    recipient: String,
    model_id: String,
    route_disclosure: &'static str,
    reference_version: u32,
    expires_in_seconds: u64,
    /// Exact minimized, provider-neutral fact payload used for the digest. The
    /// two fields below this one are local metadata; never append them to it.
    payload_json: String,
    origins: Vec<EvidenceOrigin>,
    omitted: Vec<EvidenceOmission>,
}
/// Not an egress capability and carries neither facts nor source identifiers.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct P4AnalysisConsentReceipt {
    state: &'static str,
    network_used: bool,
}
#[derive(PartialEq, Eq)]
struct ServiceStamp {
    service: u128,
    installation: u128,
    profile_revision: u64,
    endpoint_revision: u64,
    key_revision: u64,
    has_key: bool,
    device_revision: u64,
    preset: &'static str,
    catalog: u32,
    model: String,
    origin: String,
    prefix: String,
    protocol: ProbeProtocol,
    class: NetworkClass,
    auth: AuthKind,
    route: Route,
}
impl ServiceStamp {
    fn read(p: ProbeProfile) -> Result<Self> {
        if p.paused || (p.target.auth_kind() != AuthKind::NoKey && !p.key.has_key) {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        if p.key.cleanup_pending || p.needs_revoke {
            return Err(CHANGED);
        }
        Ok(Self {
            service: p.service,
            installation: p.installation.ok_or(CHANGED)?,
            profile_revision: p.revision,
            endpoint_revision: p.endpoint_revision,
            key_revision: p.key.revision,
            has_key: p.key.has_key,
            device_revision: p.device_revision,
            preset: p.target.preset().id,
            catalog: p.target.catalog_version(),
            model: p.model,
            origin: p.target.origin().into(),
            prefix: p.target.path_prefix().into(),
            protocol: p.target.protocol(),
            class: p.target.network_class(),
            auth: p.target.auth_kind(),
            route: p.target.preset().route,
        })
    }
    fn disclosure(&self) -> &'static str {
        match self.route {
            Route::NamedService => "namedService",
            Route::AggregatorNeedsUpstream => "aggregatorNeedsUpstream",
            Route::LoopbackMayForward => "loopbackMayForward",
            Route::UnknownUpstream => "unknownUpstream",
        }
    }
}
struct Pending {
    id: String,
    digest: String,
    selection: EvidenceSelection,
    evidence: [u8; 32],
    reference: AnalysisReferenceStamp,
    service_id: String,
    stamp: ServiceStamp,
    actor: Authority,
    member: MemberAuthority,
    expires: Instant,
    generation: u64,
}
/// At most one selected preview. Inactive state never retains raw health facts,
/// filenames, coordinates, plaintext keys, HTTP requests or provider responses.
#[derive(Default)]
pub struct P4AnalysisPreviews(Mutex<PreviewSlot>);
#[derive(Default)]
struct PreviewSlot {
    generation: u64,
    pending: Option<Pending>,
}
impl P4AnalysisPreviews {
    /// Native lifecycle invalidation has no account/credential/reference dependencies.
    /// Retire a concurrently claimed confirmation as well as the pending slot.
    pub fn invalidate(&self) -> Result<()> {
        let mut slot = lock(&self.0)?;
        slot.pending = None;
        // Saturating retirement cannot wrap a stale authorization into validity.
        slot.generation = slot.generation.saturating_add(1);
        if slot.generation == u64::MAX {
            return Err(ec::INTERNAL_UNAVAILABLE);
        }
        Ok(())
    }
    /// Fast timer path without an account lock; never clears a newly issued live ticket.
    pub fn prune_expired(&self) -> Result<()> {
        let mut slot = lock(&self.0)?;
        if slot
            .pending
            .as_ref()
            .is_some_and(|p| Instant::now() >= p.expires)
        {
            slot.pending = None;
        }
        Ok(())
    }
    /// Only an explicitly requested preview may initialize this installation's
    /// random identity. It must not repair an existing mismatched credential slot.
    fn profile_for_prepare(
        a: &mut Accounts,
        auth: &AccountNetworkAuthority,
        id: &str,
        rev: u64,
    ) -> Result<ServiceStamp> {
        let mut p = a.saved_probe_profile(auth, id, rev)?;
        if p.installation.is_none() {
            if p.paused
                || p.key.cleanup_pending
                || p.needs_revoke
                || (p.target.auth_kind() != AuthKind::NoKey && !p.key.has_key)
            {
                return Err(ec::AI_PERMISSION_DENIED);
            }
            a.with_credential_scope(auth, p.service, true, |_, scope, _| {
                scope.map(|_| ()).ok_or(CHANGED)
            })?;
            p = a.saved_probe_profile(auth, id, rev)?;
        }
        ServiceStamp::read(p)
    }
    /// Resolves selected current confirmed rows inside their member's vault.
    pub fn prepare(
        &self,
        accounts: &Mutex<Accounts>,
        token: &str,
        service_id: &str,
        expected_revision: u64,
        selection: EvidenceSelection,
        native_reference: &dyn Fn() -> Result<AnalysisReferenceStamp>,
    ) -> Result<P4AnalysisPreview> {
        let mut a = lock(accounts)?;
        let member = a.capture_member(token)?;
        let auth = a.capture_account(token)?;
        let generation = {
            let mut slot = lock(&self.0)?;
            // An authenticated change of selection retires the old preview even if
            // the replacement is subsequently rejected or no comparable rows remain.
            slot.pending = None;
            if slot.generation == u64::MAX {
                return Err(ec::INTERNAL_UNAVAILABLE);
            }
            slot.generation
        };
        let version = reference(native_reference)?;
        let stamp = Self::profile_for_prepare(&mut a, &auth, service_id, expected_revision)?;
        let (actor, deadline) = a.network_member_binding(&member, 0)?;
        let evidence = a.collect_p4_evidence(token, &selection)?;
        let fingerprint = evidence.native_fingerprint()?;
        let frozen = evidence.freeze()?;
        let payload_json =
            serde_json::to_string(&frozen.bundle).map_err(|_| ec::INTERNAL_UNAVAILABLE)?;
        if payload_json.len() > MAX_BYTES {
            return Err(ec::INPUT_INVALID);
        }
        let digest = hex_digest(payload_json.as_bytes());
        let id = frozen.can_confirm.then(crate::id).transpose()?;
        let expires = deadline.min(Instant::now() + BUDGET);
        if reference(native_reference)? != version {
            return Err(ec::REFERENCE_UPDATE_STALE);
        }
        let fresh =
            ServiceStamp::read(a.saved_probe_profile(&auth, service_id, expected_revision)?)?;
        if fresh != stamp {
            return Err(CHANGED);
        }
        a.revalidate_member(&member)?;
        let now = Instant::now();
        if now >= expires {
            return Err(ec::AI_TIMEOUT);
        }
        let left = expires - now;
        let output = P4AnalysisPreview {
            preview_id: id.clone(),
            can_confirm: frozen.can_confirm,
            digest: digest.clone(),
            recipient: format!("{}{}", stamp.origin, stamp.prefix),
            model_id: stamp.model.clone(),
            route_disclosure: stamp.disclosure(),
            reference_version: version.version,
            expires_in_seconds: if id.is_some() {
                left.as_secs() + u64::from(left.subsec_nanos() != 0)
            } else {
                0
            },
            payload_json,
            origins: frozen.origins,
            omitted: frozen.omitted,
        };
        let mut slot = lock(&self.0)?;
        if slot.generation != generation || Instant::now() >= expires {
            return Err(CHANGED);
        }
        slot.pending = id.map(|id| Pending {
            id,
            digest,
            selection,
            evidence: fingerprint,
            reference: version,
            service_id: service_id.into(),
            stamp,
            actor,
            member,
            expires,
            generation,
        });
        Ok(output)
    }
    /// Consume before checking details. A mismatched *owner or ID* never burns
    /// another preview, but a failed confirmation of one's own ticket does.
    fn claim(&self, a: &mut Accounts, token: &str, preview_id: &str) -> Result<Pending> {
        if !crate::is_id(preview_id) {
            return Err(ec::INPUT_INVALID);
        }
        let m = a.capture_member(token)?;
        let (caller, _) = a.network_member_binding(&m, 0)?;
        let mut slot = lock(&self.0)?;
        let p = slot.pending.as_ref().ok_or(CHANGED)?;
        if p.id != preview_id || caller != p.actor {
            return Err(CHANGED);
        }
        a.revalidate_member(&p.member)?;
        let p = slot.pending.take().ok_or(CHANGED)?;
        if Instant::now() >= p.expires {
            return Err(ec::AI_TIMEOUT);
        }
        Ok(p)
    }
    /// One-shot local verification only. Genuine future transport must authorize
    /// its own final, provider-specific bytes and recipient at dispatch time.
    #[allow(clippy::too_many_arguments)]
    pub fn confirm(
        &self,
        accounts: &Mutex<Accounts>,
        token: &str,
        preview_id: &str,
        digest: &str,
        service_id: &str,
        expected_revision: u64,
        selection: &EvidenceSelection,
        native_reference: &dyn Fn() -> Result<AnalysisReferenceStamp>,
    ) -> Result<P4AnalysisConsentReceipt> {
        let mut a = lock(accounts)?;
        let p = self.claim(&mut a, token, preview_id)?;
        if p.digest != digest
            || p.service_id != service_id
            || p.stamp.profile_revision != expected_revision
            || &p.selection != selection
        {
            return Err(CHANGED);
        }
        if reference(native_reference)? != p.reference {
            return Err(ec::REFERENCE_UPDATE_STALE);
        }
        let auth = a.capture_account(token)?;
        let current = ServiceStamp::read(
            a.saved_probe_profile(&auth, &p.service_id, p.stamp.profile_revision)
                .map_err(|_| CHANGED)?,
        )?;
        if current != p.stamp {
            return Err(CHANGED);
        }
        let facts = a.collect_p4_evidence(token, &p.selection)?;
        if facts.native_fingerprint()? != p.evidence {
            return Err(CHANGED);
        }
        if reference(native_reference)? != p.reference {
            return Err(ec::REFERENCE_UPDATE_STALE);
        }
        let fresh = ServiceStamp::read(
            a.saved_probe_profile(&auth, service_id, expected_revision)
                .map_err(|_| CHANGED)?,
        )?;
        if fresh != p.stamp {
            return Err(CHANGED);
        }
        a.revalidate_member(&p.member)?;
        if Instant::now() >= p.expires {
            return Err(ec::AI_TIMEOUT);
        }
        let slot = lock(&self.0)?;
        if slot.generation != p.generation {
            return Err(CHANGED);
        }
        Ok(P4AnalysisConsentReceipt {
            state: "verifiedLocally",
            network_used: false,
        })
    }
    pub fn cancel(&self, accounts: &Mutex<Accounts>, token: &str, preview_id: &str) -> Result<()> {
        let mut a = lock(accounts)?;
        self.claim(&mut a, token, preview_id).map(|_| ())
    }
}
#[cfg(test)]
mod tests;
