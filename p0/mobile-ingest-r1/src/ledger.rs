//! Native test-only entry: no production database handle, transport, or Tauri registration.
use super::contract::{project_batch, read_batch, Projection, MAX_WIRE_BYTES, TOO_LARGE};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde_json::{json, Value};
use std::{
    collections::BTreeSet,
    io::Read,
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};
type R<T> = Result<T, &'static str>;
trait Storage<T> {
    fn stored(self) -> R<T>;
}
impl<T> Storage<T> for rusqlite::Result<T> {
    fn stored(self) -> R<T> {
        self.map_err(|_| "storage")
    }
}
fn from_db(s: &str) -> R<Value> {
    serde_json::from_str(s).map_err(|_| "invalid_store")
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(super) enum Member {
    A,
    B,
}
impl Member {
    fn id(self) -> i64 {
        match self {
            Self::A => 1,
            Self::B => 2,
        }
    }
}
#[derive(Clone, Debug)]
pub(super) struct Lease {
    member: Member,
    epoch: Arc<()>,
}
#[derive(Debug)]
pub(super) struct Ticket(Arc<()>);
struct Prepared {
    id: Arc<()>,
    batch: Value,
    views: Vec<Value>,
    to_write: Option<Vec<Projection>>,
}
pub(super) struct Gate {
    current: Option<Lease>,
    pub(super) last: Instant,
    fixture_idle_clock: bool,
    pending: Option<Prepared>,
    request: Option<Arc<()>>,
    sources: BTreeSet<(Member, String, String)>,
}
impl Gate {
    fn fixture() -> Self {
        let mut sources = BTreeSet::new();
        for m in [Member::A, Member::B] {
            for (ns, i) in [
                ("fixture.scale", "demo-01"),
                ("fixture.scale", "demo-02"),
                ("fixture.sleep", "demo-01"),
                ("fixture.pedometer", "demo-01"),
            ] {
                sources.insert((m, ns.into(), i.into()));
            }
        }
        Self {
            current: None,
            last: Instant::now(),
            fixture_idle_clock: true,
            pending: None,
            request: None,
            sources,
        }
    }
    pub(super) fn revoke(&mut self) {
        self.current = None;
        self.pending = None;
        self.request = None;
    }
    fn enter(&mut self, m: Member) -> Lease {
        self.revoke();
        self.last = Instant::now();
        let s = Lease {
            member: m,
            epoch: Arc::new(()),
        };
        self.current = Some(s.clone());
        s
    }
    fn check(&mut self, s: &Lease) -> R<()> {
        if self.fixture_idle_clock && self.last.elapsed() > Duration::from_secs(900) {
            self.revoke();
        }
        match &self.current {
            Some(n) if n.member == s.member && Arc::ptr_eq(&n.epoch, &s.epoch) => Ok(()),
            _ => Err("locked"),
        }
    }
    pub(super) fn remove_source(&mut self, m: Member, ns: &str, i: &str) {
        self.sources.remove(&(m, ns.into(), i.into()));
        if self.current.as_ref().is_some_and(|s| s.member == m) {
            self.pending = None;
        }
    }
    fn authorized(&mut self, s: &Lease, src: &Value) -> R<()> {
        self.check(s)?;
        let ns = src["namespace"].as_str().ok_or("unregistered_source")?;
        let i = src["instance"].as_str().ok_or("unregistered_source")?;
        if self.sources.contains(&(s.member, ns.into(), i.into())) {
            Ok(())
        } else {
            Err("unregistered_source")
        }
    }
    fn preview_match(&mut self, s: &Lease, id: &Ticket) -> R<&Prepared> {
        self.check(s)?;
        self.pending
            .as_ref()
            .filter(|p| Arc::ptr_eq(&p.id, &id.0))
            .ok_or("invalid_preview")
    }
}
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub(super) enum Boundary {
    BeforeCommit,
    AfterCommit,
}
#[derive(Debug)]
pub(super) struct Outcome {
    pub(super) replayed: bool,
    pub(super) receipt: Value,
}
#[derive(Debug)]
pub(super) struct Review<'a> {
    pub(super) batch: &'a Value,
    pub(super) projections: &'a [Value],
}
pub(super) struct PreviewJob {
    lease: Lease,
    nonce: Arc<()>,
}
pub(super) struct Parsed {
    job: PreviewJob,
    batch: Value,
    projections: R<Vec<Projection>>,
}
impl PreviewJob {
    // No runtime/account/DB lock held while reading or parsing.
    pub(super) fn read(self, mut r: impl Read, mut cancelled: impl FnMut() -> bool) -> R<Parsed> {
        let mut raw = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            if cancelled() {
                return Err("cancelled");
            }
            let n = r.read(&mut buf).map_err(|_| "read_failed")?;
            if n == 0 {
                break;
            }
            if n > MAX_WIRE_BYTES - raw.len() {
                return Err(TOO_LARGE);
            }
            raw.extend_from_slice(&buf[..n]);
        }
        let batch = read_batch(&raw)?;
        // Compute current-law projections without the runtime gate or DB handle.
        // An exact saved receipt can use its frozen views even if this fails after
        // a time-zone database change.
        let projections = project_batch(&batch);
        if cancelled() {
            return Err("cancelled");
        }
        Ok(Parsed {
            job: self,
            batch,
            projections,
        })
    }
}

pub(super) struct Runtime {
    db: Connection,
    pub(super) gate: Gate,
}
impl Runtime {
    pub(super) fn open_fixture(dir: &Path) -> R<Self> {
        let tmp = std::env::temp_dir();
        if dir.parent() != Some(tmp.as_path())
            || !dir
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("hd-r1-fixture-"))
            || !std::fs::symlink_metadata(dir)
                .map_err(|_| "fixture_dir")?
                .is_dir()
        {
            return Err("fixture_dir");
        }
        let path = dir.join("offline-r1.fixture.db");
        match std::fs::symlink_metadata(&path) {
            Ok(m) if m.is_file() => (),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            _ => return Err("fixture_dir"),
        }
        let db = Connection::open(path).stored()?;
        db.pragma_update(None, "key", "synthetic R1 fixture only")
            .stored()?;
        let cipher: String = db
            .query_row("PRAGMA cipher_version", [], |r| r.get(0))
            .stored()?;
        if cipher.is_empty() {
            return Err("missing_sqlcipher");
        }
        db.execute_batch("PRAGMA temp_store=MEMORY; PRAGMA trusted_schema=OFF; PRAGMA foreign_keys=ON;
          PRAGMA journal_mode=DELETE; PRAGMA synchronous=FULL;
          BEGIN IMMEDIATE;
          CREATE TABLE IF NOT EXISTS receipts(
            member INTEGER NOT NULL, ns TEXT NOT NULL, instance TEXT NOT NULL,
            batch_id TEXT NOT NULL, body TEXT NOT NULL, result TEXT NOT NULL,
            PRIMARY KEY(member,ns,instance,batch_id)
          ) WITHOUT ROWID;
          CREATE TABLE IF NOT EXISTS facts(
            member INTEGER NOT NULL, ns TEXT NOT NULL, instance TEXT NOT NULL, ident TEXT NOT NULL,
            version INTEGER NOT NULL CHECK(version>0), event TEXT NOT NULL, projection TEXT NOT NULL,
            first_batch TEXT NOT NULL,
            PRIMARY KEY(member,ns,instance,ident,version),
            FOREIGN KEY(member,ns,instance,first_batch) REFERENCES receipts(member,ns,instance,batch_id)
                DEFERRABLE INITIALLY DEFERRED
          ) WITHOUT ROWID;
          COMMIT;").stored()?;
        Ok(Self {
            db,
            gate: Gate::fixture(),
        })
    }
    // Only the native test adapter calls this with stable IDs from its trusted
    // Accounts fixture. The slots are persisted before any native UI action.
    #[allow(dead_code)] // Entry point of the separately compiled native harness.
    pub(super) fn open_native_fixture(dir: &Path, profiles: [String; 2]) -> R<(Self, [String; 2])> {
        let [a, b] = &profiles;
        if a.is_empty() || b.is_empty() || a == b {
            return Err("invalid_fixture");
        }
        let mut runtime = Self::open_fixture(dir)?;
        let tx = runtime
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .stored()?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS native_fixture_members(
               slot INTEGER PRIMARY KEY CHECK(slot IN (1,2)),
               profile TEXT NOT NULL UNIQUE CHECK(length(profile)>0)
             ) WITHOUT ROWID;",
        )
        .stored()?;
        let by_slot = |member: Member| -> R<Option<String>> {
            tx.query_row(
                "SELECT profile FROM native_fixture_members WHERE slot=?",
                [member.id()],
                |row| row.get(0),
            )
            .optional()
            .stored()
        };
        let slots = match (by_slot(Member::A)?, by_slot(Member::B)?) {
            (Some(first), Some(second))
                if (&first == a && &second == b) || (&first == b && &second == a) =>
            {
                [first, second]
            }
            (None, None) => {
                let already_populated: bool = tx
                    .query_row(
                        "SELECT EXISTS(SELECT 1 FROM facts) OR EXISTS(SELECT 1 FROM receipts)",
                        [],
                        |row| row.get(0),
                    )
                    .stored()?;
                if already_populated {
                    return Err("invalid_fixture");
                }
                tx.execute(
                    "INSERT INTO native_fixture_members(slot,profile) VALUES(?1,?2),(?3,?4)",
                    params![Member::A.id(), a, Member::B.id(), b],
                )
                .stored()?;
                profiles
            }
            _ => return Err("invalid_fixture"),
        };
        tx.commit().stored()?;
        // The adapter checks its actual Accounts and Vault clocks at the
        // delivery/commit boundaries. Keep the extra clock for standalone tests.
        runtime.gate.fixture_idle_clock = false;
        Ok((runtime, slots))
    }
    pub(super) fn cipher_version(&self) -> String {
        self.db
            .query_row("PRAGMA cipher_version", [], |r| r.get(0))
            .unwrap()
    }
    pub(super) fn enter(&mut self, m: Member) -> Lease {
        self.gate.enter(m)
    }
    pub(super) fn revoke(&mut self) {
        self.gate.revoke()
    }
    pub(super) fn discard(&mut self, s: &Lease) -> R<()> {
        self.gate.check(s)?;
        self.gate.pending = None;
        self.gate.request = None;
        Ok(())
    }
    pub(super) fn begin(&mut self, s: &Lease) -> R<PreviewJob> {
        self.discard(s)?;
        let nonce = Arc::new(());
        self.gate.request = Some(nonce.clone());
        Ok(PreviewJob {
            lease: s.clone(),
            nonce,
        })
    }
    pub(super) fn finish(&mut self, ready: Parsed) -> R<Ticket> {
        let Parsed {
            job,
            batch,
            projections,
        } = ready;
        self.gate.authorized(&job.lease, &batch["source"])?;
        if !self
            .gate
            .request
            .as_ref()
            .is_some_and(|r| Arc::ptr_eq(r, &job.nonce))
        {
            return Err("superseded");
        }
        self.gate.request = None;
        let id = job.nonce;
        let (views, to_write) = match scoped_receipt(&self.db, job.lease.member.id(), &batch)? {
            Some(_) => (frozen_views(&self.db, job.lease.member.id(), &batch)?, None),
            None => {
                let current = projections?;
                (
                    current.iter().map(|p| p.view.clone()).collect(),
                    Some(current),
                )
            }
        };
        self.gate.authorized(&job.lease, &batch["source"])?;
        self.gate.pending = Some(Prepared {
            id: id.clone(),
            batch,
            views,
            to_write,
        });
        Ok(Ticket(id))
    }
    pub(super) fn preview(
        &mut self,
        s: &Lease,
        r: impl Read,
        cancelled: impl FnMut() -> bool,
    ) -> R<Ticket> {
        let result = self.begin(s)?.read(r, cancelled)?;
        self.finish(result)
    }
    pub(super) fn review(&mut self, s: &Lease, t: &Ticket) -> R<Review<'_>> {
        let p = self.gate.preview_match(s, t)?;
        Ok(Review {
            batch: &p.batch,
            projections: &p.views,
        })
    }
    pub(super) fn cancel(&mut self, s: &Lease, t: Ticket) -> R<()> {
        self.gate.preview_match(s, &t)?;
        self.gate.pending = None;
        Ok(())
    }
    pub(super) fn confirm(&mut self, s: &Lease, t: Ticket) -> R<Outcome> {
        self.confirm_boundary(s, t, |_, _| Ok(()))
    }
    pub(super) fn confirm_boundary(
        &mut self,
        s: &Lease,
        t: Ticket,
        mut checkpoint: impl FnMut(Boundary, &mut Gate) -> R<()>,
    ) -> R<Outcome> {
        self.gate.preview_match(s, &t)?;
        let p = self.gate.pending.take().ok_or("invalid_preview")?;
        let src = &p.batch["source"];
        self.gate.authorized(s, src)?;
        let ns = src["namespace"].as_str().ok_or("SCHEMA")?;
        let instance = src["instance"].as_str().ok_or("SCHEMA")?;
        let id = p.batch["batch_id"].as_str().ok_or("SCHEMA")?;
        let m = s.member.id();
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .stored()?;
        let outcome = if let Some(receipt) = scoped_receipt(&tx, m, &p.batch)? {
            Outcome {
                replayed: true,
                receipt,
            }
        } else {
            // A preview loaded from an archived receipt cannot be written as a new batch.
            let to_write = p.to_write.as_ref().ok_or("invalid_store")?;
            let mut items = Vec::new();
            for (e, view) in p.batch["events"]
                .as_array()
                .ok_or("SCHEMA")?
                .iter()
                .zip(to_write)
            {
                let ident = e["identity"].to_string();
                let old:Option<(i64,String)>=tx.query_row(
                  "SELECT version,event FROM facts WHERE member=? AND ns=? AND instance=? AND ident=? ORDER BY version DESC LIMIT 1",
                  params![m,ns,instance,ident],|r|Ok((r.get(0)?,r.get(1)?))).optional().stored()?;
                let (version, label) = if let Some((n, old)) = old {
                    let old = from_db(&old)?;
                    // A source may report several metric types, but one source
                    // observation keeps its type across ordinary revisions.
                    if old["payload"]["kind"] != e["payload"]["kind"] {
                        return Err("needs_review");
                    }
                    if old == *e {
                        (n, "unchanged")
                    } else {
                        let a = old["revision"].as_u64().ok_or("needs_review")?;
                        let b = e["revision"].as_u64().ok_or("needs_review")?;
                        match b.cmp(&a) {
                            std::cmp::Ordering::Less => return Err("stale"),
                            std::cmp::Ordering::Equal => return Err("revision_conflict"),
                            std::cmp::Ordering::Greater => {
                                (n.checked_add(1).ok_or("storage")?, "revised")
                            }
                        }
                    }
                } else {
                    (1, "inserted")
                };
                if label != "unchanged" {
                    tx.execute("INSERT INTO facts(member,ns,instance,ident,version,event,projection,first_batch) VALUES(?,?,?,?,?,?,?,?)",
                        params![m,ns,instance,ident,version,e.to_string(),view.stored().to_string(),id]).stored()?;
                }
                items.push(label);
            }
            let receipt = json!({"batch_id":id,"items":items});
            tx.execute(
                "INSERT INTO receipts(member,ns,instance,batch_id,body,result) VALUES(?,?,?,?,?,?)",
                params![
                    m,
                    ns,
                    instance,
                    id,
                    p.batch.to_string(),
                    receipt.to_string()
                ],
            )
            .stored()?;
            Outcome {
                replayed: false,
                receipt,
            }
        };
        checkpoint(Boundary::BeforeCommit, &mut self.gate)?;
        self.gate.authorized(s, src)?;
        tx.commit().stored()?;
        checkpoint(Boundary::AfterCommit, &mut self.gate)?;
        self.gate.authorized(s, src)?;
        Ok(outcome)
    }
    // Physical aggregate used only by tests.
    pub(super) fn counts(&mut self, s: &Lease) -> R<(i64, i64, i64)> {
        self.gate.check(s)?;
        let counts = self
            .db
            .query_row(
                "SELECT
           (SELECT count(*) FROM facts WHERE member=?1 AND version=1),
           (SELECT count(*) FROM facts WHERE member=?1),
           (SELECT count(*) FROM receipts WHERE member=?1)",
                [s.member.id()],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .stored()?;
        self.gate.check(s)?;
        Ok(counts)
    }
    pub(super) fn provenance(
        &mut self,
        s: &Lease,
        src: &Value,
        ident: &Value,
    ) -> R<Vec<(String, String)>> {
        self.gate.authorized(s, src)?;
        let mut q=self.db.prepare("SELECT f.first_batch,json_extract(r.body,'$.source.channel') FROM facts AS f
            JOIN receipts AS r ON (r.member,r.ns,r.instance,r.batch_id)=(f.member,f.ns,f.instance,f.first_batch)
            WHERE f.member=? AND f.ns=? AND f.instance=? AND f.ident=? ORDER BY f.version").stored()?;
        let rows = q
            .query_map(
                params![
                    s.member.id(),
                    src["namespace"].as_str(),
                    src["instance"].as_str(),
                    ident.to_string()
                ],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .stored()?;
        let result = rows.collect::<rusqlite::Result<Vec<_>>>().stored()?;
        self.gate.authorized(s, src)?;
        Ok(result)
    }
    pub(super) fn history(
        &mut self,
        s: &Lease,
        src: &Value,
        ident: &Value,
    ) -> R<Vec<(Value, Value)>> {
        self.gate.authorized(s, src)?;
        let mut q=self.db.prepare("SELECT event,projection FROM facts WHERE member=? AND ns=? AND instance=? AND ident=? ORDER BY version").stored()?;
        let rows = q
            .query_map(
                params![
                    s.member.id(),
                    src["namespace"].as_str(),
                    src["instance"].as_str(),
                    ident.to_string()
                ],
                |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
            )
            .stored()?;
        let mut history = Vec::new();
        for row in rows {
            let (event, view) = row.stored()?;
            history.push((from_db(&event)?, projection_view(&view)?));
        }
        self.gate.authorized(s, src)?;
        Ok(history)
    }
}

// New facts store the IANA rule version and exact milliseconds alongside their
// visible projection. Older fixture files contain just the historical view.
fn projection_view(stored: &str) -> R<Value> {
    let value = from_db(stored)?;
    let view = value.get("view").unwrap_or(&value);
    if !view.is_object() || !view.as_object().is_some_and(|m| m.contains_key("date")) {
        return Err("invalid_store");
    }
    Ok(view.clone())
}

fn scoped_receipt(db: &Connection, member: i64, batch: &Value) -> R<Option<Value>> {
    let src = &batch["source"];
    let prior: Option<(String, String)> = db.query_row(
        "SELECT body,result FROM receipts WHERE member=? AND ns=? AND instance=? AND batch_id=?",
        params![member,src["namespace"].as_str(),src["instance"].as_str(),batch["batch_id"].as_str()],
        |r| Ok((r.get(0)?, r.get(1)?)),
    ).optional().stored()?;
    match prior {
        Some((body, result)) if from_db(&body)? == *batch => Ok(Some(from_db(&result)?)),
        Some(_) => Err("batch_conflict"),
        None => Ok(None),
    }
}

fn frozen_views(db: &Connection, member: i64, batch: &Value) -> R<Vec<Value>> {
    let src = &batch["source"];
    let mut read = db
        .prepare_cached(
            "SELECT projection FROM facts
         WHERE member=? AND ns=? AND instance=? AND ident=? AND event=?
         ORDER BY version ASC LIMIT 1",
        )
        .stored()?;
    batch["events"]
        .as_array()
        .ok_or("SCHEMA")?
        .iter()
        .map(|event| {
            // Compare the full persisted fact, not only its identity or latest revision.
            let projection: String = read
                .query_row(
                    params![
                        member,
                        src["namespace"].as_str(),
                        src["instance"].as_str(),
                        event["identity"].to_string(),
                        event.to_string()
                    ],
                    |r| r.get(0),
                )
                .optional()
                .stored()?
                .ok_or("invalid_store")?;
            projection_view(&projection)
        })
        .collect()
}
