//! Explicitly open, member-scoped, write-only device inbox. Pending data lives
//! solely in native memory. No network stack, keys, identities, or paths from IPC.
use crate::{
    accounts::accounts_device::DeviceGrant,
    error_codes as ec,
    ingest_contract::{self, Group},
    ingest_ledger::{self, DeviceOrigin},
    OperationGuard, Result, Storage,
};
use chrono::DateTime;
use rusqlite::{Connection, TransactionBehavior};
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};

const DENIED: &str = ec::DEVICE_SCOPE_DENIED;
const MAX_WINDOW: Duration = Duration::from_secs(900);
const MAX_SLOTS: usize = 20;
const MAX_PENDING_BYTES: usize = 8 * 1024 * 1024;

#[derive(Clone)]
pub struct R3Window {
    active: Arc<AtomicBool>,
    deadline: Instant,
    native: Option<Arc<OperationGuard>>,
}
impl R3Window {
    pub fn new(ttl: Duration) -> Result<Self> {
        if ttl.is_zero() || ttl > MAX_WINDOW {
            return Err(ec::INPUT_INVALID);
        }
        Ok(Self {
            active: Arc::new(AtomicBool::new(true)),
            deadline: Instant::now() + ttl,
            native: None,
        })
    }
    pub(crate) fn guarded(ttl: Duration, native: OperationGuard) -> Result<Self> {
        native.check()?;
        let mut w = Self::new(ttl)?;
        w.native = Some(Arc::new(native));
        Ok(w)
    }
    pub fn check(&self) -> Result<()> {
        if let Some(native) = &self.native {
            native.check()?;
        }
        if self.active.load(Ordering::SeqCst) && Instant::now() < self.deadline {
            Ok(())
        } else {
            Err(ec::SESSION_LOCKED)
        }
    }
    pub fn close(&self) {
        self.active.store(false, Ordering::SeqCst)
    }
}
#[derive(Clone, Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct R3Reply {
    pub status: &'static str,
    pub batch_id: String,
    pub digest: String,
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct R3PendingRow {
    pub pending_id: String,
    pub batch_id: String,
    pub digest: String,
    pub binding_id: String,
    pub event_count: usize,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct R3PendingReview {
    #[serde(flatten)]
    pub row: R3PendingRow,
    pub ticket: String,
    pub source_namespace: String,
    pub source_instance: String,
    pub mode: String,
    pub events: Vec<Value>,
    pub projections: Vec<Value>,
}
struct Pending {
    scope: DeviceOrigin,
    binding: String,
    id: String,
    bid: String,
    digest: String,
    // A rejected entry intentionally retains no incoming health content.
    group: Option<Group>,
    bytes: usize,
    ticket: Option<String>,
}
impl Pending {
    fn row(&self) -> Option<R3PendingRow> {
        let g = self.group.as_ref()?;
        Some(R3PendingRow {
            pending_id: self.id.clone(),
            batch_id: self.bid.clone(),
            digest: self.digest.clone(),
            binding_id: self.binding.clone(),
            event_count: g.projections.len(),
        })
    }
    fn response(&self) -> R3Reply {
        reply(
            if self.group.is_some() {
                "pending"
            } else {
                "rejected"
            },
            &self.bid,
            &self.digest,
        )
    }
}
#[derive(Default)]
pub(crate) struct R3Inbox {
    window: Option<R3Window>,
    pending: Vec<Pending>,
}
fn reply(status: &'static str, bid: &str, digest: &str) -> R3Reply {
    R3Reply {
        status,
        batch_id: bid.into(),
        digest: digest.into(),
    }
}
fn hex(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn scope(g: &DeviceGrant) -> Result<DeviceOrigin> {
    if chrono::Utc::now().timestamp() >= g.valid_until
        || ![
            &g.account_id,
            &g.member_id,
            &g.binding_id,
            &g.device_id,
            &g.slot_id,
        ]
        .iter()
        .all(|s| crate::is_id(s))
        || g.generation == 0
    {
        return Err(DENIED);
    }
    let bytes = serde_json::to_vec(&(
        "HealthDesk historical device source v1",
        &g.account_id,
        &g.member_id,
        &g.binding_id,
    ))
    .storage()?;
    Ok(DeviceOrigin {
        partition: hex(&bytes),
        generation: g.generation,
    })
}
fn same(a: &DeviceOrigin, b: &DeviceOrigin) -> bool {
    a.partition == b.partition && a.generation == b.generation
}
fn utc(s: &str) -> Result<i64> {
    DateTime::parse_from_rfc3339(s)
        .map(|t| t.timestamp_millis())
        .map_err(|_| DENIED)
}
fn check_batch(g: &DeviceGrant, b: &Value) -> Result<()> {
    let s = &b["source"];
    if s["channel"] != "device_bridge"
        || s["namespace"] != g.source_namespace
        || s["instance"] != g.source_instance
        || !matches!(g.mode.as_str(), "self" | "delegate")
        || !matches!(g.capture.as_str(), "system" | "manual" | "file")
        || (g.mode == "delegate" && g.capture == "system")
    {
        return Err(DENIED);
    }
    let (min, max) = (utc(&g.from_utc)?, utc(&g.to_utc)?);
    // Wire/storage are millisecond-precise and include toUtc. R0 intervals are [start,end).
    let end_exclusive = max.checked_add(1).ok_or(DENIED)?;
    let within = |v: &Value, interval_end: bool| -> Result<()> {
        let stamp = utc(v["utc"].as_str().ok_or(DENIED)?)?;
        if stamp >= min && (stamp < end_exclusive || (interval_end && stamp == end_exclusive)) {
            Ok(())
        } else {
            Err(DENIED)
        }
    };
    for event in b["events"].as_array().ok_or(DENIED)? {
        let p = &event["payload"];
        let metric = match p["kind"].as_str() {
            Some("weight") => {
                within(&p["at"], false)?;
                "weight"
            }
            Some("sleep_session") => {
                within(&p["start"], false)?;
                within(&p["end"], true)?;
                "sleep"
            }
            Some("daily_steps") => {
                within(&p["start"], false)?;
                within(&p["end"], true)?;
                "steps"
            }
            _ => return Err(DENIED),
        };
        if !g.metrics.iter().any(|x| x == metric) {
            return Err(DENIED);
        }
    }
    Ok(())
}
fn request_shape(bid: &str, digest: &str) -> bool {
    (1..=96).contains(&bid.len())
        && bid.as_bytes()[0].is_ascii_alphanumeric()
        && bid
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b":._-".contains(&b))
        && digest.len() == 64
        && digest
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
impl R3Inbox {
    pub(crate) fn bind(&mut self, w: R3Window) {
        self.stop();
        self.window = Some(w)
    }
    // Clear a member's pending contents on member exit; the explicit receive
    // window itself may be reused only under another valid, matching grant.
    pub(crate) fn clear(&mut self) {
        self.pending.clear()
    }
    pub(crate) fn stop(&mut self) {
        if let Some(w) = self.window.take() {
            w.close();
        }
        self.clear();
    }
    pub(crate) fn live(&self) -> Result<R3Window> {
        let w = self.window.as_ref().ok_or(ec::SESSION_LOCKED)?;
        w.check()?;
        Ok(w.clone())
    }
    pub(crate) fn sweep(&mut self) {
        if self.window.as_ref().is_some_and(|w| w.check().is_err()) {
            self.stop()
        }
    }
    pub(crate) fn bindings(&self) -> Vec<(String, u32)> {
        self.pending
            .iter()
            .filter(|p| p.group.is_some())
            .map(|p| (p.binding.clone(), p.scope.generation))
            .collect()
    }
    pub(crate) fn discard(&mut self, binding: &str, gen: u32) {
        self.pending
            .retain(|p| p.binding != binding || p.scope.generation != gen)
    }
    pub(crate) fn grant_for(&self, id: &str) -> Result<(&str, u32)> {
        let p = self
            .pending
            .iter()
            .find(|p| p.id == id && p.group.is_some())
            .ok_or(DENIED)?;
        Ok((&p.binding, p.scope.generation))
    }
    pub(crate) fn rows(&self, g: &DeviceGrant) -> Result<Vec<R3PendingRow>> {
        self.live()?;
        let o = scope(g)?;
        Ok(self
            .pending
            .iter()
            .filter(|p| same(&p.scope, &o))
            .filter_map(Pending::row)
            .collect())
    }
    fn row_mut(&mut self, id: &str, g: &DeviceGrant) -> Result<&mut Pending> {
        self.live()?;
        let o = scope(g)?;
        self.pending
            .iter_mut()
            .find(|p| p.id == id && same(&o, &p.scope) && p.group.is_some())
            .ok_or(DENIED)
    }
    pub(crate) fn review(&mut self, id: &str, g: &DeviceGrant) -> Result<R3PendingReview> {
        let p = self.row_mut(id, g)?;
        let row = p.row().ok_or(DENIED)?;
        let group = p.group.as_ref().ok_or(DENIED)?;
        check_batch(g, &group.batch)?;
        let ticket = crate::id()?;
        p.ticket = Some(ticket.clone());
        Ok(R3PendingReview {
            row,
            ticket,
            source_namespace: g.source_namespace.clone(),
            source_instance: g.source_instance.clone(),
            mode: g.mode.clone(),
            events: group.batch["events"].as_array().ok_or(DENIED)?.clone(),
            projections: group.projections.clone(),
        })
    }
    pub(crate) fn cancel(&mut self, id: &str, ticket: &str, g: &DeviceGrant) -> Result<()> {
        let p = self.row_mut(id, g)?;
        if p.ticket.as_deref() == Some(ticket) {
            p.ticket = None
        };
        Ok(())
    }
    pub(crate) fn reject(&mut self, id: &str, g: &DeviceGrant) -> Result<()> {
        let p = self.row_mut(id, g)?;
        p.ticket = None;
        p.group = None;
        p.bytes = 0;
        Ok(())
    }
    pub(crate) fn receipt(
        &self,
        db: &Connection,
        g: &DeviceGrant,
        bid: &str,
        digest: &str,
    ) -> Result<R3Reply> {
        let w = self.live()?;
        let o = scope(g)?;
        if !request_shape(bid, digest) {
            return Err(ec::INPUT_INVALID);
        }
        let result = if ingest_ledger::device_receipt(
            db,
            &o,
            &g.source_namespace,
            &g.source_instance,
            bid,
            digest,
        )? {
            reply("committed", bid, digest)
        } else {
            let p = self
                .pending
                .iter()
                .find(|p| same(&p.scope, &o) && p.bid == bid && p.digest == digest)
                .ok_or(DENIED)?;
            p.response()
        };
        w.check()?;
        scope(g)?;
        Ok(result)
    }
    #[cfg(test)]
    pub(crate) fn upload(
        &mut self,
        db: &Connection,
        guard: &OperationGuard,
        g: &DeviceGrant,
        bytes: &[u8],
        gate: impl Fn() -> Result<()>,
    ) -> Result<R3Reply> {
        self.upload_checked(db, guard, g, bytes, gate, || Ok(()))
    }
    pub(crate) fn upload_checked(
        &mut self,
        db: &Connection,
        guard: &OperationGuard,
        g: &DeviceGrant,
        bytes: &[u8],
        gate: impl Fn() -> Result<()>,
        admit: impl FnOnce() -> Result<()>,
    ) -> Result<R3Reply> {
        let w = self.live()?;
        guard.check()?;
        gate()?;
        let o = scope(g)?;
        if bytes.len() > 2 * 1024 * 1024 {
            return Err(ec::INPUT_INVALID);
        }
        let (batch, projections, digest) = ingest_contract::validate_batch(bytes)?;
        check_batch(g, &batch)?;
        gate()?;
        scope(g)?;
        guard.check()?;
        w.check()?;
        admit()?;

        let bid = batch["batch_id"]
            .as_str()
            .ok_or(ec::INPUT_INVALID)?
            .to_owned();
        let result = if ingest_ledger::device_receipt(
            db,
            &o,
            &g.source_namespace,
            &g.source_instance,
            &bid,
            &digest,
        )? {
            reply("committed", &bid, &digest)
        } else if let Some(p) = self
            .pending
            .iter()
            .find(|p| same(&p.scope, &o) && p.bid == bid)
        {
            if p.digest != digest {
                return Err(ec::OPERATION_CONFLICT);
            }
            if p.group.is_some() && g.once && ingest_ledger::device_consumed(db, &o)? {
                return Err(DENIED);
            }
            p.response()
        } else {
            if g.once && ingest_ledger::device_consumed(db, &o)? {
                return Err(DENIED);
            }
            if self.pending.len() >= MAX_SLOTS
                || self
                    .pending
                    .iter()
                    .map(|p| p.bytes)
                    .sum::<usize>()
                    .saturating_add(bytes.len())
                    > MAX_PENDING_BYTES
            {
                return Err(ec::DEVICE_PAIR_RATE_LIMITED);
            }
            let id = crate::id()?;
            let group = Group {
                package_id: id.clone(),
                slot_id: g.slot_id.clone(),
                slot_label: String::new(),
                claimed_mode: g.mode.clone(),
                batch,
                projections,
                digest: digest.clone(),
                wire_digest: hex(bytes),
            };
            gate()?;
            scope(g)?;
            guard.check()?;
            w.check()?;
            self.pending.push(Pending {
                scope: o,
                binding: g.binding_id.clone(),
                id,
                bid: bid.clone(),
                digest: digest.clone(),
                group: Some(group),
                bytes: bytes.len(),
                ticket: None,
            });
            reply("pending", &bid, &digest)
        };
        gate()?;
        scope(g)?;
        guard.check()?;
        w.check()?;
        Ok(result)
    }
    pub(crate) fn confirm(
        &mut self,
        db: &mut Connection,
        guard: &OperationGuard,
        g: &DeviceGrant,
        actor: &str,
        id: &str,
        ticket: &str,
        gate: impl Fn() -> Result<()>,
    ) -> Result<R3Reply> {
        let w = self.live()?;
        let is_live = || -> Result<()> {
            gate()?;
            scope(g)?;
            guard.check()?;
            w.check()?;
            Ok(())
        };
        is_live()?;
        let p = self.row_mut(id, g)?;
        if p.ticket.as_deref() != Some(ticket) {
            return Err(DENIED);
        }
        p.ticket = None; // every use consumes the exact approved content ticket, even on conflict
        let grp = p.group.as_ref().ok_or(DENIED)?;
        check_batch(g, &grp.batch)?;
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .storage()?;
        let o = scope(g)?;
        let prior = ingest_ledger::device_receipt(
            &tx,
            &o,
            &g.source_namespace,
            &g.source_instance,
            &p.bid,
            &p.digest,
        )?;
        if !prior && g.once && ingest_ledger::device_consumed(&tx, &o)? {
            return Err(DENIED);
        }
        if !prior {
            ingest_ledger::commit_tx(&tx, guard, grp, actor, &g.member_id, Some(o))?;
        }
        is_live()?;
        tx.commit().storage()?;
        let result = reply("committed", &p.bid, &p.digest);
        self.pending.retain(|p| p.id != id);
        if g.once {
            // The SQL commit consumed the one-shot for this partition. Keep just a
            // terminal status for other accepted batches, never their payload or ticket.
            for sibling in self
                .pending
                .iter_mut()
                .filter(|p| p.binding == g.binding_id && p.scope.generation == g.generation)
            {
                sibling.group = None;
                sibling.bytes = 0;
                sibling.ticket = None;
            }
        }
        is_live()?;
        Ok(result)
    }
}
#[cfg(test)]
mod tests;
