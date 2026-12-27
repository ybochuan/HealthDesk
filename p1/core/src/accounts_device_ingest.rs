//! Mobile ingress targets only the *already open* native member session.
//! Lock order: Accounts mutex -> account IMMEDIATE -> member IMMEDIATE.
//! Never choose or unlock a profile with a member ID from the wire.
use super::accounts_device::{self, DeviceGrant};
use super::*;
use crate::{
    device_transport::VerifiedPeer,
    r3_delivery::{R3PendingReview, R3PendingRow, R3Reply},
};

const DENIED: &str = ec::DEVICE_SCOPE_DENIED;

fn member_check(db: &Connection, m: &ActiveMember) -> Result<()> {
    let ok: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM members WHERE id=? AND access_epoch=? AND state='active')",
            params![m.id, m.epoch],
            |r| r.get(0),
        )
        .storage()?;
    if ok {
        Ok(())
    } else {
        Err(ec::SESSION_LOCKED)
    }
}
fn member_guard(s: &SignedIn, local_token: Option<&str>) -> Result<OperationGuard> {
    let m = s.member.as_ref().ok_or(ec::SESSION_LOCKED)?;
    let a = s.vault.active.as_ref().ok_or(ec::SESSION_LOCKED)?;
    if !s.vault.profile_available(&m.id)?
        || a.profile != m.id
        || local_token.is_some_and(|t| t != a.token)
    {
        return Err(ec::SESSION_LOCKED);
    }
    let op = a.lease.guard(
        s.vault.barrier.clone(),
        a.generation,
        s.last.min(a.last) + IDLE_LIMIT,
    );
    op.check()?;
    Ok(op)
}
fn local_grant(s: &SignedIn, tx: &Connection, id: &str, gen: u32) -> Result<DeviceGrant> {
    let g = accounts_device::live_grant(tx, &s.identity.account_id, id, gen)?;
    member_check(tx, s.member.as_ref().ok_or(ec::SESSION_LOCKED)?)?;
    if !s.device.has_credential(id, gen) || s.member.as_ref().is_none_or(|m| m.id != g.member_id) {
        return Err(DENIED);
    }
    s.r3_inbox.live()?.check()?;
    Ok(g)
}
#[cfg(any(test, feature = "mobile-r3-candidate"))]
#[derive(serde::Deserialize, Clone)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReceiptCheck {
    pub binding_id: String,
    pub generation: u32,
    pub source_instance: String,
    pub batch_id: String,
    pub digest: String,
}

impl Accounts {
    /// Local holder only. The locator cannot choose a profile or renew a device.
    #[cfg(any(test, feature = "mobile-r3-candidate"))]
    pub fn r3_local_receipt(
        &mut self,
        token: &str,
        query: ReceiptCheck,
    ) -> Result<Option<crate::IngestReceipt>> {
        let authority = self.capture_member(token)?;
        let signed = self.signed()?;
        let guard = member_guard(signed, Some(token))?;
        let member = signed.member.as_ref().ok_or(ec::SESSION_LOCKED)?;
        member_check(&signed.db, member)?;
        let check = || -> Result<Option<crate::IngestReceipt>> {
            if !crate::r3_delivery::request_shape(&query.batch_id, &query.digest)
                || !accounts_device::valid_source(&query.source_instance)
            {
                return Ok(None);
            }
            let origin = crate::r3_delivery::historical_scope(
                &authority.account,
                &authority.member,
                &query.binding_id,
                query.generation,
            )?;
            let db = &signed.vault.active.as_ref().ok_or(ec::SESSION_LOCKED)?.db;
            let read = db.unchecked_transaction().storage()?;
            let counts = crate::ingest_ledger::device_counts(
                &read,
                &origin,
                crate::ingest_contract::MANUAL_WEIGHT,
                &query.source_instance,
                &query.batch_id,
                &query.digest,
            )?;
            if counts.is_some() {
                crate::ingest_ledger::copy_guarded(&read, None, || guard.check())?;
            }
            Ok(counts)
        };
        // An absent, inconsistent or unreadable receipt never establishes non-delivery.
        let result = check().unwrap_or(None);
        guard.check()?;
        member_check(&signed.db, member)?;
        self.revalidate_member(&authority)?;
        Ok(result)
    }

    #[cfg(test)]
    pub(crate) fn r3_upload(
        &mut self,
        peer: &VerifiedPeer,
        credential: &str,
        id: &str,
        gen: u32,
        bytes: &[u8],
    ) -> Result<R3Reply> {
        self.r3_upload_checked(peer, credential, id, gen, bytes, || Ok(()))
    }
    pub(crate) fn r3_upload_checked(
        &mut self,
        peer: &VerifiedPeer,
        credential: &str,
        id: &str,
        gen: u32,
        bytes: &[u8],
        admit: impl FnOnce() -> Result<()>,
    ) -> Result<R3Reply> {
        let s = self.signed()?;
        let tx = immediate(&s.db)?;
        let get = || {
            accounts_device::authorized(
                &tx,
                &s.device,
                &s.identity.account_id,
                peer,
                credential,
                id,
                gen,
            )
        };
        let g = get()?;
        let auth = member_guard(s, None)?;
        let member = s.member.as_ref().ok_or(ec::SESSION_LOCKED)?;
        if member.id != g.member_id {
            return Err(DENIED);
        }
        let gate = || {
            auth.check()?;
            get()?;
            member_check(&tx, member)
        };
        gate()?;
        let active = s.vault.active.as_ref().ok_or(ec::SESSION_LOCKED)?;
        let reply = s
            .r3_inbox
            .upload_checked(&active.db, &auth, &g, bytes, &gate, admit)?;
        gate()?;
        Ok(reply)
    }
    pub(crate) fn r3_receipt(
        &mut self,
        peer: &VerifiedPeer,
        credential: &str,
        id: &str,
        gen: u32,
        bid: &str,
        digest: &str,
    ) -> Result<R3Reply> {
        let s = self.signed()?;
        let tx = immediate(&s.db)?;
        let get = || {
            accounts_device::authorized(
                &tx,
                &s.device,
                &s.identity.account_id,
                peer,
                credential,
                id,
                gen,
            )
        };
        let g = get()?;
        let auth = member_guard(s, None)?;
        let m = s.member.as_ref().ok_or(ec::SESSION_LOCKED)?;
        if m.id != g.member_id {
            return Err(DENIED);
        }
        member_check(&tx, m)?;
        let reply = s.r3_inbox.receipt(
            &s.vault.active.as_ref().ok_or(ec::SESSION_LOCKED)?.db,
            &g,
            bid,
            digest,
        )?;
        get()?;
        auth.check()?;
        member_check(&tx, m)?;
        s.r3_inbox.live()?.check()?;
        Ok(reply)
    }
    pub fn r3_inbox_list(&mut self, token: &str) -> Result<Vec<R3PendingRow>> {
        let s = self.signed()?;
        let gate = member_guard(s, Some(token))?;
        s.r3_inbox.sweep();
        if s.r3_inbox.live().is_err() {
            return Ok(vec![]);
        }
        let tx = immediate(&s.db)?;
        let mut rows = Vec::new();
        let pairs: std::collections::BTreeSet<_> = s.r3_inbox.bindings().into_iter().collect();
        for (binding, gen) in pairs {
            match local_grant(s, &tx, &binding, gen) {
                Ok(g) => rows.extend(s.r3_inbox.rows(&g)?),
                Err(e) if matches!(e, ec::DEVICE_BINDING_DENIED | DENIED) => {
                    s.r3_inbox.discard(&binding, gen)
                }
                Err(e) => return Err(e),
            }
        }
        gate.check()?;
        s.r3_inbox.live()?.check()?;
        Ok(rows)
    }
    pub fn r3_inbox_review(&mut self, token: &str, pending_id: &str) -> Result<R3PendingReview> {
        let s = self.signed()?;
        let gate = member_guard(s, Some(token))?;
        let tx = immediate(&s.db)?;
        let (id, gen) = s.r3_inbox.grant_for(pending_id)?;
        let g = local_grant(s, &tx, id, gen)?;
        let r = s.r3_inbox.review(pending_id, &g)?;
        local_grant(s, &tx, &g.binding_id, gen)?;
        gate.check()?;
        Ok(r)
    }
    pub fn r3_inbox_reject(&mut self, token: &str, pending_id: &str) -> Result<()> {
        let s = self.signed()?;
        let gate = member_guard(s, Some(token))?;
        let tx = immediate(&s.db)?;
        let (id, gen) = s.r3_inbox.grant_for(pending_id)?;
        let g = local_grant(s, &tx, id, gen)?;
        gate.check()?;
        s.r3_inbox.reject(pending_id, &g)
    }
    pub fn r3_inbox_cancel(&mut self, token: &str, pending_id: &str, ticket: &str) -> Result<()> {
        let s = self.signed()?;
        let gate = member_guard(s, Some(token))?;
        let tx = immediate(&s.db)?;
        let (id, gen) = s.r3_inbox.grant_for(pending_id)?;
        let g = local_grant(s, &tx, id, gen)?;
        gate.check()?;
        s.r3_inbox.cancel(pending_id, ticket, &g)
    }
    pub fn r3_inbox_confirm(
        &mut self,
        token: &str,
        pending_id: &str,
        ticket: &str,
    ) -> Result<R3Reply> {
        let s = self.signed()?;
        let guard = member_guard(s, Some(token))?;
        let tx = immediate(&s.db)?; // retain authority lock through final commit/delivery check
        let (id, gen) = s.r3_inbox.grant_for(pending_id)?;
        let g = local_grant(s, &tx, id, gen)?;
        let member = s.member.as_ref().ok_or(ec::SESSION_LOCKED)?;
        let gate = || {
            guard.check()?;
            member_check(&tx, member)?;
            accounts_device::live_grant(&tx, &s.identity.account_id, &g.binding_id, gen)?;
            if !s.device.has_credential(&g.binding_id, gen) {
                return Err(DENIED);
            }
            Ok(())
        };
        gate()?;
        let db = s.vault.db(token)?;
        let result = s.r3_inbox.confirm(
            db,
            &guard,
            &g,
            &s.identity.owner_principal_id,
            pending_id,
            ticket,
            &gate,
        )?;
        gate()?;
        Ok(result)
    }
}
