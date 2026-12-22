//! Local file confirmation only. Neither slot/alias/source declarations nor a
//! routing reservation grant access to a member, private module, or device.
use super::*;
use crate::{
    ingest_contract::{self, Group},
    ingest_ledger::{self, IngestHistoryRow, IngestReceipt, IngestReceiptRow},
};
use serde_json::Value;
use zeroize::Zeroizing;

const TTL: Duration = Duration::from_secs(300);
const EXPIRED: &str = ec::IMPORT_REVIEW_EXPIRED;
const WRONG_TARGET: &str = ec::IMPORT_TARGET_CONFLICT;
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupMeta {
    pub group_id: String,
    pub slot_id: String,
    pub slot_label: String,
    pub claimed_mode: String,
    pub event_count: usize,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IngestPackagePreview {
    pub ticket: String,
    pub expires_in_seconds: u32,
    pub groups: Vec<GroupMeta>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IngestGroupReview {
    pub review_ticket: String,
    pub group_id: String,
    pub slot_id: String,
    pub slot_label: String,
    pub claimed_mode: String,
    pub member_id: String,
    pub member_name: String,
    pub member_label: String,
    pub member_revision: u32,
    pub batch_id: String,
    pub source_namespace: String,
    pub source_instance: String,
    pub source_channel: String,
    pub submitter_verified: bool,
    pub group_digest: String,
    pub wire_digest: String,
    pub events: Vec<Value>,
    pub projections: Vec<Value>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IngestGroupOutcome {
    pub group_id: String,
    pub slot_id: String,
    pub member_id: String,
    pub receipt: IngestReceipt,
}
struct Reviewed {
    id: String,
    group: usize,
    member: String,
    revision: u32,
    epoch: u32,
}
pub(super) struct IngestPending {
    ticket: String,
    pub(super) expires: Instant,
    rows: Vec<(String, Group)>,
    review: Option<Reviewed>,
}
impl IngestPending {
    pub(super) fn expired(&self, now: Instant) -> bool {
        now >= self.expires
    }
}
fn gate(s: &SignedIn, token: &str) -> Result<OperationGuard> {
    let p = s
        .ingest
        .as_ref()
        .filter(|p| p.ticket == token && !p.expired(Instant::now()))
        .ok_or(EXPIRED)?;
    let guard = s.lease.guard(
        s.vault.barrier.clone(),
        s.generation,
        (s.last + IDLE_LIMIT).min(p.expires),
    );
    guard.check()?;
    Ok(guard)
}
fn field<'a>(v: &'a Value, name: &str) -> Result<&'a str> {
    v[name].as_str().ok_or(ec::INPUT_INVALID)
}
fn target(db: &Connection, id: &str, revision: u32) -> Result<(Member, Zeroizing<String>, u32)> {
    // No raw caller-supplied target ever becomes an object path before this query.
    if !is_id(id) {
        return Err(ec::INPUT_INVALID);
    }
    let (metadata, secret, epoch) = active_member(db, id).map_err(|e| {
        if e == ec::SESSION_LOCKED {
            ec::RECORD_STATE_CONFLICT
        } else {
            e
        }
    })?;
    if metadata.revision != revision {
        return Err(ec::RECORD_REVISION_CONFLICT);
    }
    Ok((metadata, Zeroizing::new(secret), epoch))
}
fn route_keys(group: &Group) -> Result<[[u8; 32]; 2]> {
    let source = &group.batch["source"];
    let key = |kind: &str, a: &str, b: &str| -> Result<[u8; 32]> {
        let bytes = serde_json::to_vec(&(
            "HealthDesk/local-ingest/confirmed-target/v1",
            &group.package_id,
            kind,
            a,
            b,
        ))
        .storage()?;
        Ok(Sha256::digest(bytes).into())
    };
    // R0 source has no subject partition apart from independently declared source instances.
    // Same device may provide several *distinct* per-person sources. Never split one
    // undifferentiated source instance merely by giving it two different alias hints.
    Ok([
        key("slot", &group.slot_id, "")?,
        key(
            "source",
            field(source, "namespace")?,
            field(source, "instance")?,
        )?,
    ])
}
fn check_route(db: &Connection, keys: &[[u8; 32]; 2], member: &str) -> Result<()> {
    for key in keys {
        if db.query_row("SELECT EXISTS(SELECT 1 FROM events WHERE action='ingest.target' AND source_manifest=? AND member_id IS NOT ?)",
              params![key.as_slice(),member],|r|r.get::<_,bool>(0)).storage()?{return Err(WRONG_TARGET);}
    }
    Ok(())
}
fn reserve(db: &Connection, keys: &[[u8; 32]; 2], member: &str, actor: &str) -> Result<()> {
    check_route(db, keys, member)?;
    for key in keys {
        db.execute("INSERT INTO events(action,principal_id,member_id,source_manifest) SELECT 'ingest.target',?,?,?
            WHERE NOT EXISTS(SELECT 1 FROM events WHERE action='ingest.target' AND source_manifest=?)",
            params![actor,member,key.as_slice(),key.as_slice()]).storage()?;
    }
    Ok(())
}
impl Accounts {
    pub fn ingest_package_preview(
        &mut self,
        token: &str,
        bytes: Vec<u8>,
    ) -> Result<IngestPackagePreview> {
        let s = self.menu(token)?;
        s.ingest = None;
        let g = s.account_guard();
        g.check()?;
        let bytes = Zeroizing::new(bytes);
        let groups = ingest_contract::parse_manifest(&bytes)?;
        let mut metas = vec![];
        let mut rows = vec![];
        for group in groups {
            let id = id()?;
            metas.push(GroupMeta {
                group_id: id.clone(),
                slot_id: group.slot_id.clone(),
                slot_label: group.slot_label.clone(),
                claimed_mode: group.claimed_mode.clone(),
                event_count: group.batch["events"]
                    .as_array()
                    .ok_or(ec::INPUT_INVALID)?
                    .len(),
            });
            rows.push((id, group));
        }
        let ticket = id()?;
        g.check()?;
        s.ingest = Some(IngestPending {
            ticket: ticket.clone(),
            expires: Instant::now() + TTL,
            rows,
            review: None,
        });
        Ok(IngestPackagePreview {
            ticket,
            expires_in_seconds: TTL.as_secs() as u32,
            groups: metas,
        })
    }
    pub fn cancel_ingest_package(&mut self, token: &str, ticket: &str) -> Result<()> {
        let s = self.menu(token)?;
        if s.ingest.as_ref().is_some_and(|p| p.ticket == ticket) {
            s.ingest = None;
        }
        Ok(())
    }
    pub fn cancel_ingest_review(
        &mut self,
        token: &str,
        ticket: &str,
        review_ticket: &str,
    ) -> Result<()> {
        let s = self.menu(token)?;
        if let Some(p) = s.ingest.as_mut().filter(|p| p.ticket == ticket) {
            if p.review.as_ref().is_some_and(|r| r.id == review_ticket) {
                p.review = None;
            }
        }
        Ok(())
    }
    fn review_error<T>(&self, ticket: &str, result: Result<T>) -> Result<T> {
        if matches!(&result,Err(e) if *e==ec::SESSION_LOCKED) {
            if self.signed.as_ref().is_some_and(|s| {
                s.account_guard().check().is_ok()
                    && s.ingest
                        .as_ref()
                        .is_some_and(|p| p.ticket == ticket && p.expired(Instant::now()))
            }) {
                return Err(EXPIRED);
            }
        }
        result
    }
    pub fn ingest_group_prepare(
        &mut self,
        token: &str,
        ticket: &str,
        group_id: &str,
        member_id: &str,
        expected_revision: u32,
    ) -> Result<IngestGroupReview> {
        let result = self.prepare_inner(token, ticket, group_id, member_id, expected_revision);
        self.review_error(ticket, result)
    }
    fn prepare_inner(
        &mut self,
        token: &str,
        ticket: &str,
        group_id: &str,
        member_id: &str,
        expected_revision: u32,
    ) -> Result<IngestGroupReview> {
        let s = self.menu(token)?;
        let g = gate(s, ticket)?;
        let p = s.ingest.as_mut().ok_or(EXPIRED)?;
        p.review = None;
        let ix = p
            .rows
            .iter()
            .position(|(id, _)| id == group_id)
            .ok_or(EXPIRED)?;
        let group = &p.rows[ix].1;
        let ctx = immediate(&s.db)?;
        let (m, key, epoch) = target(&ctx, member_id, expected_revision)?;
        if !s.vault.profile_available(&m.id)? {return Err(ec::STORAGE_FAILED);}
        let _lease = member_lease(&s.vault, &m.id, true)?;
        check_route(&ctx, &route_keys(group)?, &m.id)?;
        // Only the explicitly selected active target is opened (in read-only mode).
        let profile = open(&s.vault.path(&m.id, false)?, &key, false, true)?;
        let projections = ingest_ledger::frozen(&profile, &group.batch)?
            .unwrap_or_else(|| group.projections.clone());
        let source = &group.batch["source"];
        let review_ticket = id()?;
        let review = IngestGroupReview {
            review_ticket: review_ticket.clone(),
            group_id: group_id.into(),
            slot_id: group.slot_id.clone(),
            slot_label: group.slot_label.clone(),
            claimed_mode: group.claimed_mode.clone(),
            group_digest: group.digest.clone(),
            wire_digest: group.wire_digest.clone(),
            member_id: m.id.clone(),
            member_name: m.name,
            member_label: m.label,
            member_revision: m.revision,
            batch_id: field(&group.batch, "batch_id")?.into(),
            source_namespace: field(source, "namespace")?.into(),
            source_instance: field(source, "instance")?.into(),
            source_channel: field(source, "channel")?.into(),
            submitter_verified: false,
            events: group.batch["events"]
                .as_array()
                .ok_or(ec::INPUT_INVALID)?
                .clone(),
            projections,
        };
        ctx.commit().storage()?;
        g.check()?;
        p.review = Some(Reviewed {
            id: review_ticket,
            group: ix,
            member: m.id,
            revision: m.revision,
            epoch,
        });
        Ok(review)
    }
    pub fn ingest_group_commit(
        &mut self,
        token: &str,
        ticket: &str,
        review_ticket: &str,
    ) -> Result<IngestGroupOutcome> {
        let result = self.commit_inner(token, ticket, review_ticket);
        self.review_error(ticket, result)
    }
    fn commit_inner(
        &mut self,
        token: &str,
        ticket: &str,
        review_ticket: &str,
    ) -> Result<IngestGroupOutcome> {
        let s = self.menu(token)?;
        let g = gate(s, ticket)?;
        let p = s.ingest.as_mut().ok_or(EXPIRED)?;
        if p.review.as_ref().is_none_or(|r| r.id != review_ticket) {
            return Err(EXPIRED);
        }
        let r = p.review.take().ok_or(EXPIRED)?;
        let (group_id, group) = p.rows.get(r.group).ok_or(EXPIRED)?;
        let account = immediate(&s.db)?;
        let (m, key, epoch) = target(&account, &r.member, r.revision)?;
        if epoch != r.epoch {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        if !s.vault.profile_available(&m.id)? {return Err(ec::STORAGE_FAILED);}
        let _lease = member_lease(&s.vault, &m.id, true)?;
        let keys = route_keys(group)?;
        let actor = &s.identity.owner_principal_id;
        // Durable confirmation, not a receipt/grant. If an app exits between these
        // two DB commits the original target can be retried, but never silently redirected.
        reserve(&account, &keys, &m.id, actor)?;
        g.check()?;
        account.commit().storage()?;
        g.check()?;
        let mut profile = open(&s.vault.path(&m.id, false)?, &key, false, false)?;
        let receipt = ingest_ledger::commit(&mut profile, &g, group, actor, &m.id)?;
        g.check()?;
        Ok(IngestGroupOutcome {
            group_id: group_id.clone(),
            slot_id: group.slot_id.clone(),
            member_id: m.id,
            receipt,
        })
    }
    pub fn ingest_receipts(
        &mut self,
        token: &str,
        before: Option<i64>,
        limit: u32,
    ) -> Result<Vec<IngestReceiptRow>> {
        let a = self.capture_member(token)?;
        let rows = ingest_ledger::receipts(self.current()?.db(token)?, &a.guard, before, limit)?;
        self.revalidate_member(&a)?;
        Ok(rows)
    }
    pub fn ingest_history(
        &mut self,
        token: &str,
        before: Option<i64>,
        limit: u32,
    ) -> Result<Vec<IngestHistoryRow>> {
        let a = self.capture_member(token)?;
        let data = ingest_ledger::history(self.current()?.db(token)?, &a.guard, before, limit)?;
        self.revalidate_member(&a)?;
        Ok(data)
    }
}
