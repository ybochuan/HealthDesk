//! Compiled solely into the opt-in lib test. No Tauri, caller-supplied connection or profile path.
use super::*;
use rusqlite::{params, OptionalExtension, TransactionBehavior};
use sha2::{Digest, Sha256};
use std::time::{Duration, Instant};

mod account;
mod backup;
use std::ops::{Deref, DerefMut};
mod canonical;
#[path = "../../src/sport/parsers/fit.rs"]
mod fit;
mod fixtures;
mod ledger;
mod session;
mod sources;
use session::{Format, Session as SportSession};
mod tests;
mod xml;
use canonical::canonical_fit;

const DDL: &str = include_str!("../../../../docs/sport/candidate.sql");
// Synthetic test database sentinel. Not an assigned profile version or the +3200 proposal.
const ISOLATED: i64 = 0x53443241;
const VERSION: i64 = 1;
const BAD: &str = ec::INPUT_INVALID;
const CONFLICT: &str = ec::RECORD_REVISION_CONFLICT;
const LOCKED: &str = ec::SESSION_LOCKED;

fn hash(b: &[u8]) -> [u8; 32] {
    Sha256::digest(b).into()
}
fn digest(v: &impl Serialize) -> Result<[u8; 32]> {
    Ok(hash(&serde_json::to_vec(v).storage()?))
}

#[derive(Debug, PartialEq)]
enum PreviewState {
    New,
    Overlap,
    Duplicate,
}
struct Preview {
    state: PreviewState,
    ticket: String,
    revision: usize,
    hash: [u8; 32],
    elapsed: u64,
    timer: Option<u64>,
    distance: Option<u32>,
}
struct Held {
    points: usize,
    guard: OperationGuard,
    profile: String,
    deadline: Instant,
    parser: i64,
    raw: zeroize::Zeroizing<Vec<u8>>,
    digest: [u8; 32],
    content: [u8; 32],
    offset: i32,
    revision: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Receipt {
    #[serde(default, skip_serializing_if = "Format::is_fit")]
    format: Format,
    action: Action,
    head_before: usize,
    projection: Activity,
    operation: String,
    batch: String,
    activity: String,
    source: String,
    seq: i64,
    expected: usize,
    ticket_hash: [u8; 32],
    file: [u8; 32],
    facts: [u8; 32],
    event_hash: [u8; 32],
    offset: i32,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Action {
    Import,
    Attach,
    Select,
    Undo,
}
impl Action {
    fn name(self) -> &'static str {
        match self {
            Self::Import => "sportImport",
            Self::Attach => "sportAttach",
            Self::Select => "sportSelect",
            Self::Undo => "sportUndo",
        }
    }
}
struct Detail {
    receipt: Receipt,
    row: Activity,
    facts: String,
}
#[derive(PartialEq, Clone, Copy, Default)]
enum Fault {
    #[default]
    None,
    AfterSource,
    AfterEvent,
    AfterReceipt,
    LostResponse,
    Revoke,
    RevokeAfterCommit,
    ExitBeforeCommit,
    ExitAfterCommit,
}

fn project(s: &SportSession, offset: i32) -> Result<Activity> {
    let zone = chrono::FixedOffset::east_opt(offset.checked_mul(60).ok_or(BAD)?).ok_or(BAD)?;
    let moment = |minute: i64| -> Result<Moment> {
        let dt = chrono::DateTime::from_timestamp(minute * 60, 0)
            .ok_or(BAD)?
            .with_timezone(&zone);
        Ok(Moment {
            date: dt.format("%Y-%m-%d").to_string(),
            time: dt.format("%H:%M").to_string(),
            zone: dt.format("%:z").to_string(),
            offset,
        })
    };
    let a = s.start as i64 / 60000;
    let b = a + ((s.end - s.start + 30000) / 60000).max(1) as i64;
    let days = (b + offset as i64).div_euclid(1440) - (a + offset as i64).div_euclid(1440);
    let row = Activity {
        start: moment(a)?,
        end: moment(b)?,
        midnights: vec![offset; days as usize],
        distance: s
            .distance_cm
            .map(|cm| {
                let m = (u64::from(cm) + 50) / 100;
                format!("{}.{:03}", m / 1000, m % 1000)
            })
            .unwrap_or_default(),
        kind: s.kind.into(),
        intensity: "unknown".into(),
        steps: String::new(),
        note: String::new(),
    };
    row.range()?;
    Ok(row)
}

fn installed(db: &Connection) -> Result<bool> {
    let version = db
        .pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
        .storage()?;
    if matches!(version, 11 | ISOLATED) && backup::weather_present(db)? {
        backup::known_layout(db, version, false)?;
        if version == 11 && crate::p4_weather::journal::verify_all(db)? == 0 {
            // Empty W12 layouts stay on their original path.
            return Err(ec::RESTORE_SCHEMA_UNSUPPORTED);
        }
        return Ok(version == ISOLATED);
    }
    match version {
        11 => {
            let known = profile_schema(Connection::open_in_memory().storage()?, true, false)?;
            same_layout(db, &known)?;
            Ok(false)
        }
        ISOLATED => {
            // The synthetic owner starts at plain v11. Refuse any layout drift.
            let known = profile_schema(Connection::open_in_memory().storage()?, true, false)?;
            known.execute_batch(DDL).storage()?;
            known
                .pragma_update(None, "user_version", ISOLATED)
                .storage()?;
            same_layout(db, &known)?;
            Ok(true)
        }
        _ => Err(ec::RESTORE_SCHEMA_UNSUPPORTED),
    }
}

fn duplicate(db: &Connection, partition: [u8; 32], file: [u8; 32], format: Format) -> Result<bool> {
    db.query_row(
        "SELECT EXISTS(SELECT 1 FROM sport_source
        WHERE partition_hash=? AND file_sha256=? AND stable_record_locator=?)",
        params![partition, file, format.locator()],
        |r| r.get(0),
    )
    .storage()
}

fn event(
    db: &Connection,
    activity: String,
    operation: String,
    row: Activity,
) -> Result<ActivityEvent> {
    let at = db
        .query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ','now')", [], |r| {
            r.get(0)
        })
        .storage()?;
    // The isolated link records sportImport. Reuse the unchanged create validator for projection.
    Ok(ActivityEvent {
        at,
        tcx: None,
        edit: ActivityChange {
            id: activity,
            operation,
            expected: 0,
            action: "create".into(),
            row: Some(row),
            reason: String::new(),
        },
    })
}

// Only fresh, randomly named synthetic roots. No constructor accepts a caller's Vault.
struct OwnedVault(Vault);
impl Deref for OwnedVault {
    type Target = Vault;
    fn deref(&self) -> &Vault {
        &self.0
    }
}
impl DerefMut for OwnedVault {
    fn deref_mut(&mut self) -> &mut Vault {
        &mut self.0
    }
}
struct Desk<V = OwnedVault> {
    vault: V,
    profile: String,
    pass: String,
    pending: HashMap<String, Held>,
    fault: Fault,
}
impl Drop for OwnedVault {
    fn drop(&mut self) {
        self.0.lock();
        let _ = fs::remove_dir_all(&self.0.root);
    }
}
impl Desk {
    fn new() -> Result<(Self, String)> {
        let root = std::env::temp_dir().join(format!("sd02-synthetic-{}", id()?));
        fs::create_dir(&root).storage()?;
        let mut vault = Vault::new(root)?;
        let pass = id()?;
        let s = vault.unlock(None, &pass)?;
        Ok((
            Self {
                vault: OwnedVault(vault),
                profile: s.profile,
                pass,
                pending: HashMap::new(),
                fault: Fault::None,
            },
            s.token,
        ))
    }
    fn login(&mut self) -> Result<String> {
        self.pending.clear();
        Ok(self
            .vault
            .unlock(Some(self.profile.clone()), &self.pass)?
            .token)
    }
}
impl<V: DerefMut<Target = Vault>> Desk<V> {
    fn auth(&mut self, token: &str) -> Result<OperationGuard> {
        self.pending
            .retain(|_, p| p.guard.check().is_ok() && Instant::now() < p.deadline);
        let guard = self.vault.operation_guard(token)?;
        if self.vault.checked(token)?.profile != self.profile {
            return Err(LOCKED);
        }
        Ok(guard)
    }
    fn preview(
        &mut self,
        token: &str,
        raw: &[u8],
        confirmed_offset: Option<i32>,
    ) -> Result<Preview> {
        let guard = self.auth(token)?;
        let offset = confirmed_offset
            .filter(|v| (-840..=840).contains(v))
            .ok_or(BAD)?;
        if raw.len() > 4194304
            || self.pending.len() >= 20
            || self.pending.values().map(|v| v.raw.len()).sum::<usize>() + raw.len()
                > 16 * 1024 * 1024
        {
            return Err(BAD);
        }
        let (s, facts, points) = SportSession::decode(raw, offset)?;
        if self.pending.values().map(|p| p.points).sum::<usize>() + points > 16384 {
            return Err(BAD);
        }
        let row = project(&s, offset)?;
        let db = self.vault.db(token)?;
        let mut events = list(db, None)?;
        let revision = events.len();
        let digest = hash(raw);
        let state = if installed(db)?
            && duplicate(db, ledger::partition(&self.profile)?, digest, s.format)?
        {
            PreviewState::Duplicate
        } else {
            events.push(event(db, id()?, id()?, row)?);
            match validate(&events) {
                Ok(()) => PreviewState::New,
                Err(ec::ACTIVITY_OVERLAP) => PreviewState::Overlap,
                Err(err) => return Err(err),
            }
        };
        let ticket = id()?;
        let p = Held {
            points,
            guard,
            profile: self.profile.clone(),
            deadline: Instant::now() + Duration::from_secs(300),
            parser: VERSION,
            raw: zeroize::Zeroizing::new(raw.to_vec()),
            digest,
            content: hash(facts.as_bytes()),
            offset,
            revision,
        };
        p.guard.check()?;
        self.pending.insert(ticket.clone(), p);
        Ok(Preview {
            state,
            ticket,
            revision,
            hash: digest,
            elapsed: s.end - s.start,
            timer: s.timer,
            distance: s.distance_cm,
        })
    }
    fn cancel(&mut self, token: &str, ticket: &str) -> Result<()> {
        let guard = self.auth(token)?;
        self.pending.remove(ticket).ok_or(BAD)?;
        guard.check()
    }
    fn reconcile(&mut self, token: &str, op: &str) -> Result<Option<Receipt>> {
        let guard = self.auth(token)?;
        if !is_id(op) {
            return Err(BAD);
        }
        let receipt = ledger::receipt(self.vault.db(token)?, &self.profile, op)?;
        guard.check()?;
        Ok(receipt)
    }
    fn commit(&mut self, token: &str, ticket: &str, op: &str, expected: usize) -> Result<Receipt> {
        self.import(token, ticket, op, expected, None)
    }
    fn attach(
        &mut self,
        token: &str,
        ticket: &str,
        op: &str,
        expected: usize,
        activity: &str,
        head: usize,
    ) -> Result<Receipt> {
        self.import(token, ticket, op, expected, Some((activity, head)))
    }
    fn import(
        &mut self,
        token: &str,
        ticket: &str,
        op: &str,
        expected: usize,
        target: Option<(&str, usize)>,
    ) -> Result<Receipt> {
        let action = if target.is_some() {
            Action::Attach
        } else {
            Action::Import
        };
        let guard = self.auth(token)?;
        if !is_id(op) || !is_id(ticket) {
            return Err(BAD);
        }
        let proof = hash(ticket.as_bytes());
        let fault = std::mem::take(&mut self.fault);
        let barrier = self.vault.barrier.clone();
        let tx = self
            .vault
            .db(token)?
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .storage()?;
        if let Some(previous) = ledger::receipt(&tx, &self.profile, op)? {
            if previous.ticket_hash != proof
                || previous.expected != expected
                || previous.action != action
                || target.is_some_and(|(id, head)| {
                    previous.activity != id || previous.head_before != head
                })
            {
                return Err(ec::OPERATION_CONFLICT);
            }
            guard.check()?;
            return Ok(previous);
        }
        let p = self.pending.remove(ticket).ok_or(BAD)?;
        p.guard.check()?;
        if p.profile != self.profile || p.deadline <= Instant::now() {
            return Err(LOCKED);
        }
        if p.parser != VERSION || hash(&p.raw) != p.digest {
            return Err(BAD);
        }
        let (s, facts, points) = SportSession::decode(&p.raw, p.offset)?;
        if points != p.points {
            return Err(BAD);
        }
        if hash(facts.as_bytes()) != p.content {
            return Err(BAD);
        }
        let mut events = list(&tx, None)?;
        if p.revision != expected || events.len() != expected {
            return Err(CONFLICT);
        }
        if events.iter().any(|e| e.edit.operation == op) {
            return Err(ec::OPERATION_CONFLICT);
        }
        if !installed(&tx)? {
            backup::check_supported_domains(&tx)?;
            tx.execute_batch(DDL).storage()?;
            tx.pragma_update(None, "user_version", ISOLATED).storage()?;
        }
        let partition = ledger::partition(&p.profile)?;
        if duplicate(&tx, partition, p.digest, s.format)? {
            return Err(ec::RECORD_STATE_CONFLICT);
        }
        let now: i64 = tx
            .query_row("SELECT unixepoch()", [], |row| row.get(0))
            .storage()?;
        let projection = project(&s, p.offset)?;
        let (activity, head_before, seq) = if let Some((activity, head)) = target {
            let active = sources::head(&tx, activity, head)?;
            let primary = sources::origin(&tx, &active.0)?;
            sources::overlap(&primary.projection, &projection)?;
            (activity.to_owned(), head, active.1)
        } else {
            let activity = id()?;
            events.push(event(&tx, activity.clone(), op.into(), projection.clone())?);
            validate(&events)?;
            insert(&tx, events.last().ok_or(BAD)?)?;
            (activity, 0, tx.last_insert_rowid())
        };
        let event_hash = digest(
            events
                .iter()
                .rev()
                .find(|e| e.edit.id == activity)
                .ok_or(BAD)?,
        )?;
        let r = Receipt {
            format: s.format,
            action,
            head_before,
            projection,
            operation: op.into(),
            batch: id()?,
            activity,
            source: id()?,
            seq,
            expected,
            ticket_hash: proof,
            file: p.digest,
            facts: p.content,
            event_hash,
            offset: p.offset,
        };
        if fault == Fault::AfterEvent {
            return Err(ec::STORAGE_FAILED);
        }
        ledger::write(&tx, &r, partition, now, &s, &facts, fault)?;
        if fault == Fault::AfterReceipt {
            return Err(ec::STORAGE_FAILED);
        }
        // Verify the same read model used after re-opening, before the transaction can publish.
        let replay = ledger::read(&tx, &self.profile, op)?;
        if replay.receipt != r || replay.facts != facts {
            return Err(BAD);
        }
        if fault == Fault::Revoke {
            barrier.invalidate()
        }
        p.guard.check()?;
        guard.check()?;
        if Instant::now() >= p.deadline {
            return Err(LOCKED);
        }
        if fault == Fault::ExitBeforeCommit {
            std::process::exit(81)
        }
        tx.commit().storage()?;
        if fault == Fault::ExitAfterCommit {
            std::process::exit(82)
        }
        if fault == Fault::RevokeAfterCommit {
            barrier.invalidate();
        }
        if fault == Fault::LostResponse {
            return Err(ec::STORAGE_FAILED);
        }
        guard.check()?;
        Ok(r)
    }
}
impl Desk {
    // Close the writer before opening a separate SQLCipher read-only connection.
    // Preserve the same authorized lease and never pass the sentinel through the live opener.
    fn reopen(&mut self, token: &str, op: &str) -> Result<Detail> {
        let guard = self.auth(token)?;
        let path = self.vault.path(&self.profile, false)?;
        self.pending.clear();
        *self.vault.db(token)? = Connection::open_in_memory().storage()?;
        let result = (|| {
            let db = encrypted_db(&path, &self.pass, false, true)?;
            let detail = ledger::read(&db, &self.profile, op)?;
            guard.check()?;
            *self.vault.db(token)? = db;
            guard.check()?;
            Ok(detail)
        })();
        if result.is_err() {
            self.vault.lock();
        }
        result
    }
    fn assert_empty(&mut self, t: &str) -> Result<()> {
        assert!(self.vault.refresh(t)?.activities.is_empty());
        let db = self.vault.db(t)?;
        assert!(!installed(db)?);
        assert!(schema_objects(db)?
            .iter()
            .all(|(_, name, _, _)| !name.starts_with("sport_")));
        Ok(())
    }
}
