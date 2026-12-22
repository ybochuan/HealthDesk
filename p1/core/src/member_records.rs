//! Append-only, ordinary member records. No private grant, password or module key.
use super::*;
use crate::cabinet::{Lot, Movement};
use crate::error_codes::{INPUT_INVALID as INVALID, RECORD_STATE_CONFLICT as CONFLICT};
use base64::{engine::general_purpose::STANDARD, Engine};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashSet};

const SQL: &str = "CREATE TABLE member_records(seq INTEGER PRIMARY KEY, operation TEXT NOT NULL UNIQUE, payload TEXT NOT NULL, original BLOB)";
const LIMIT: usize = 16 * 1024 * 1024;

// The high flag prevents older binaries from silently dropping ordinary records on backup.
// Low digits preserve the independent legacy private format (11 through 15).
pub(crate) fn base_version(db: &Connection) -> Result<i64> {
    let v: i64 = db
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .storage()?;
    Ok(if (111..=115).contains(&v) { v - 100 } else { v })
}
pub(crate) fn check_schema(db: &Connection, v: i64) -> Result<()> {
    let present:bool = db.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='member_records' AND type='table')",[],|r|r.get(0)).storage()?;
    if present != (v >= 111) {
        return Err(INVALID);
    }
    Ok(())
}
pub(crate) fn set_base(db: &Connection, v: i64) -> Result<()> {
    let present:bool = db.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='member_records' AND type='table')",[],|r|r.get(0)).storage()?;
    db.pragma_update(None, "user_version", if present { v + 100 } else { v })
        .storage()
}
fn ensure(db: &Connection) -> Result<()> {
    let version: i64 = db
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .storage()?;
    if version < 111 {
        db.execute_batch(SQL).storage()?;
        set_base(db, version)?;
    }
    Ok(())
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Collection {
    Cabinet,
    Cycle,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
enum Gap {
    Complete,
    Missing,
    Uncertain,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
struct Period {
    start: String,
    end: Option<String>,
    confirmed: bool,
    gap: Gap,
    notes: String,
    summary: String,
}
impl Period {
    fn valid(&self) -> bool {
        let date = |s: &str| {
            s.len() == 10
                && !s.starts_with("0000")
                && NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok_and(|v| v.to_string() == s)
        };
        date(&self.start)
            && self
                .end
                .as_ref()
                .is_none_or(|end| date(end) && end >= &self.start)
            && [&self.notes, &self.summary]
                .iter()
                .all(|s| s.chars().count() <= 1000 && !s.contains('\0'))
    }
    fn overlaps(&self, other: &Self) -> bool {
        self.end.as_ref().is_none_or(|end| end >= &other.start)
            && other.end.as_ref().is_none_or(|end| end >= &self.start)
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "camelCase")]
enum Action {
    Create,
    Edit,
    Stock,
    Void,
    Restore,
    Link,
    Unlink,
    Attach,
    Detach,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct RecordChange {
    collection: Collection,
    operation: String,
    id: String,
    expected: usize,
    action: Action,
    reason: String,
    lot: Option<Lot>,
    period: Option<Period>,
    movement: Option<Movement>,
    target: Option<String>,
    name: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Event {
    edit: RecordChange,
    at: String,
    digest: Option<String>,
}

#[derive(Clone, Serialize)]
struct FileInfo {
    id: String,
    name: String,
    digest: String,
}

#[derive(Clone, Serialize, Default)]
struct Item {
    id: String,
    lot: Option<Lot>,
    period: Option<Period>,
    voided: bool,
    links: Vec<String>,
    files: Vec<FileInfo>,
    history: Vec<Event>,
}

#[derive(Serialize, Default)]
pub struct RecordBook {
    items: Vec<Item>,
    targets: BTreeMap<String, String>,
}

fn targets(db: &Connection, kind: Collection) -> Result<BTreeMap<String, String>> {
    let mut values = BTreeMap::new();
    for (id, label) in medication::cabinet_doses(db)? {
        values.insert(format!("dose:{id}"), label);
    }
    if kind == Collection::Cycle {
        for (id, label) in episode::symptom_labels(db)? {
            values.insert(format!("symptom:{id}"), label);
        }
        for (id, label) in encounter::encounter_labels(db)? {
            values.insert(format!("encounter:{id}"), label);
        }
    }
    Ok(values)
}

impl RecordBook {
    fn push(&mut self, event: Event) -> Result<()> {
        use Action::*;
        let c = &event.edit;
        let creating = c.action == Create;
        let metadata = matches!(c.action, Create | Edit);
        if !is_id(&c.id)
            || !is_id(&c.operation)
            || c.reason.chars().count() > 200
            || c.reason.chars().any(char::is_control)
            || if creating {
                !c.reason.is_empty()
            } else {
                c.reason.trim().is_empty()
            }
            || c.period.is_some() != (metadata && c.collection == Collection::Cycle)
            || c.lot.is_some() != (metadata && c.collection == Collection::Cabinet)
            || c.movement.is_some() != (c.action == Stock)
            || c.name.is_some() != (c.action == Attach)
            || event.digest.is_some() != (c.action == Attach)
            || c.action != Attach
                && c.target.is_some() != matches!(c.action, Link | Unlink | Detach)
            || chrono::DateTime::parse_from_rfc3339(&event.at).is_err()
        {
            return Err(INVALID);
        }
        let pos = self.items.iter().position(|r| r.id == c.id);
        if creating == pos.is_some() {
            return Err(CONFLICT);
        }
        let mut item = match pos {
            Some(i) => std::mem::take(&mut self.items[i]),
            None => Item {
                id: c.id.clone(),
                ..Default::default()
            },
        };
        if item.history.len() != c.expected {
            return Err(error_codes::RECORD_REVISION_CONFLICT);
        }
        if item.voided != (c.action == Restore) {
            return Err(CONFLICT);
        }
        match c.action {
            Create | Edit => {
                if let Some(lot) = &c.lot {
                    if !lot.valid()
                        || item.lot.as_ref().is_some_and(|old| !old.metadata_edit(lot))
                        || item
                            .history
                            .iter()
                            .filter_map(|e| e.edit.movement.as_ref())
                            .any(|m| !lot.covers(m))
                    {
                        return Err(CONFLICT);
                    }
                }
                if let Some(period) = &c.period {
                    if !period.valid() || item.period.as_ref() == Some(period) {
                        return Err(INVALID);
                    }
                }
                item.period = c.period.clone();
                item.lot = c.lot.clone();
            }
            Stock => {
                item.lot = Some(
                    item.lot
                        .as_ref()
                        .ok_or(INVALID)?
                        .apply(c.movement.as_ref().ok_or(INVALID)?)?,
                )
            }
            Void => item.voided = true,
            Restore => item.voided = false,
            Link | Unlink => {
                let key = c.target.as_ref().ok_or(INVALID)?;
                let (prefix, id) = key.split_once(':').ok_or(INVALID)?;
                if !is_id(id)
                    || !(prefix == "dose"
                        || c.collection == Collection::Cycle
                            && matches!(prefix, "symptom" | "encounter"))
                {
                    return Err(INVALID);
                }
                if item.links.contains(key) != (c.action == Unlink) {
                    return Err(CONFLICT);
                }
                if c.action == Link {
                    item.links.push(key.clone());
                } else {
                    item.links.retain(|v| v != key);
                }
            }
            Attach => {
                let digest = event.digest.as_ref().ok_or(INVALID)?;
                if c.collection != Collection::Cabinet
                    || item.files.iter().any(|f| &f.digest == digest)
                {
                    return Err(CONFLICT);
                }
                if let Some(replace) = &c.target {
                    if !item.files.iter().any(|f| &f.id == replace) {
                        return Err(CONFLICT);
                    }
                    item.files.retain(|f| &f.id != replace);
                }
                item.files.push(FileInfo {
                    id: c.operation.clone(),
                    name: c.name.clone().ok_or(INVALID)?,
                    digest: digest.clone(),
                });
            }
            Detach => {
                let id = c.target.as_ref().ok_or(INVALID)?;
                if !item.files.iter().any(|f| &f.id == id) {
                    return Err(CONFLICT);
                }
                item.files.retain(|f| &f.id != id);
            }
        }
        if matches!(c.action, Create | Edit | Restore)
            && self.items.iter().filter(|v| !v.voided).any(|v| {
                v.lot
                    .as_ref()
                    .zip(item.lot.as_ref())
                    .is_some_and(|(a, b)| a.identity() == b.identity())
                    || v.period
                        .as_ref()
                        .zip(item.period.as_ref())
                        .is_some_and(|(a, b)| a.overlaps(b))
            })
        {
            return Err(CONFLICT);
        }
        item.history.push(event);
        if let Some(i) = pos {
            self.items[i] = item;
        } else {
            self.items.push(item);
        }
        Ok(())
    }
}

fn checksum(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
fn insert(db: &Connection, event: &Event, data: Option<&[u8]>) -> Result<()> {
    db.execute(
        "INSERT INTO member_records(operation,payload,original) VALUES(?,?,?)",
        params![
            event.edit.operation,
            serde_json::to_string(event).storage()?,
            data
        ],
    )
    .storage()?;
    Ok(())
}

struct Ledger {
    cabinet: RecordBook,
    cycle: RecordBook,
    size: usize,
    files: usize,
    fingerprint: [u8; 32],
}
impl Ledger {
    fn book(&mut self, kind: Collection) -> &mut RecordBook {
        if kind == Collection::Cabinet {
            &mut self.cabinet
        } else {
            &mut self.cycle
        }
    }
    fn output(mut self, db: &Connection, kind: Collection) -> Result<RecordBook> {
        let mut book = std::mem::take(self.book(kind));
        book.targets = targets(db, kind)?;
        Ok(book)
    }
}
fn read_ledger(db: &Connection, dest: Option<&Connection>) -> Result<Ledger> {
    let mut ledger = Ledger {
        cabinet: RecordBook::default(),
        cycle: RecordBook::default(),
        size: 0,
        files: 0,
        fingerprint: [0; 32],
    };
    let version: i64 = db
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .storage()?;
    if version < 111 {
        return Ok(ledger);
    }
    if let Some(out) = dest {
        ensure(out)?;
    }
    let mut seen = HashSet::new();
    let mut hash = Sha256::new();
    let mut q = db
        .prepare("SELECT operation,payload,original FROM member_records ORDER BY seq")
        .storage()?;
    let mut rows = q.query([]).storage()?;
    while let Some(row) = rows.next().storage()? {
        let raw: String = row.get(1).storage()?;
        let event: Event = serde_json::from_str(&raw).map_err(|_| INVALID)?;
        if row.get::<_, String>(0).storage()? != event.edit.operation
            || !seen.insert(event.edit.operation.clone())
        {
            return Err(INVALID);
        }
        let data: Option<Vec<u8>> = row.get(2).storage()?;
        if let Some(bytes) = &data {
            ledger.size += bytes.len();
            ledger.files += 1;
            if ledger.files > 128 || ledger.size > LIMIT || event.digest != Some(checksum(bytes)) {
                return Err(INVALID);
            }
            if dest.is_some() {
                private_space::files::decode_image(
                    event.edit.name.as_deref().ok_or(INVALID)?,
                    &STANDARD.encode(bytes),
                    true,
                )?;
            }
        } else if event.digest.is_some() {
            return Err(INVALID);
        }
        hash.update(serde_json::to_vec(&event).storage()?);
        if let Some(out) = dest {
            insert(out, &event, data.as_deref())?;
        }
        ledger.book(event.edit.collection).push(event)?;
    }
    ledger.fingerprint = hash.finalize().into();
    Ok(ledger)
}
pub(crate) fn copy(db: &Connection, dest: Option<&Connection>) -> Result<[u8; 32]> {
    Ok(read_ledger(db, dest)?.fingerprint)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordSelection {
    id: String,
    version: usize,
    history: bool,
    files: Vec<String>,
}

fn original(db: &Connection, id: &str) -> Result<Vec<u8>> {
    db.query_row(
        "SELECT original FROM member_records WHERE operation=?",
        [id],
        |row| row.get(0),
    )
    .storage()
}

impl Vault {
    pub fn member_book(&mut self, token: &str, kind: Collection) -> Result<RecordBook> {
        let guard = self.operation_guard(token)?;
        let db = self.db(token)?;
        let output = read_ledger(db, None)?.output(db, kind)?;
        guard.check()?;
        Ok(output)
    }
    pub fn save_member_record(
        &mut self,
        token: &str,
        change: RecordChange,
        data: Option<String>,
    ) -> Result<RecordBook> {
        let guard = self.operation_guard(token)?;
        let db = self.db(token)?;
        let tx = db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .storage()?;
        let kind = change.collection;
        let bytes = match (&change.name, data) {
            (Some(name), Some(data)) => {
                Some(private_space::files::decode_image(name, &data, true)?)
            }
            (None, None) => None,
            _ => return Err(INVALID),
        };
        let digest = bytes.as_ref().map(|v| checksum(v.as_slice()));
        let mut ledger = read_ledger(&tx, None)?;
        if let Some(old) = ledger
            .cabinet
            .items
            .iter()
            .chain(&ledger.cycle.items)
            .flat_map(|i| &i.history)
            .find(|e| e.edit.operation == change.operation)
        {
            if old.digest != digest
                || serde_json::to_vec(&old.edit).storage()?
                    != serde_json::to_vec(&change).storage()?
            {
                return Err(error_codes::OPERATION_CONFLICT);
            }
            let output = ledger.output(&tx, kind)?;
            guard.check()?;
            return Ok(output);
        }
        let today = chrono::Local::now().date_naive().to_string();
        if change.lot.as_ref().is_some_and(|l| !l.recorded_by(&today))
            || change.movement.as_ref().is_some_and(|m| m.date > today)
            || change
                .period
                .as_ref()
                .is_some_and(|p| p.start > today || p.end.as_ref().is_some_and(|d| d > &today))
            || change.action == Action::Link
                && !targets(&tx, kind)?.contains_key(change.target.as_ref().ok_or(INVALID)?)
        {
            return Err(INVALID);
        }
        if bytes
            .as_ref()
            .is_some_and(|v| ledger.files >= 128 || ledger.size + v.len() > LIMIT)
        {
            return Err(error_codes::INPUT_INVALID);
        }
        let event = Event {
            edit: change,
            at: chrono::Utc::now().to_rfc3339(),
            digest,
        };
        ledger.book(kind).push(event.clone())?;
        ensure(&tx)?;
        insert(&tx, &event, bytes.as_ref().map(|v| v.as_slice()))?;
        let output = ledger.output(&tx, kind)?;
        guard.check()?;
        tx.commit().storage()?;
        guard.check()?;
        Ok(output)
    }
    pub fn cabinet_original(&mut self, token: &str, owner: &str, file: &str) -> Result<Vec<u8>> {
        let guard = self.operation_guard(token)?;
        let db = self.db(token)?;
        let ledger = read_ledger(db, None)?;
        if !ledger.cabinet.items.iter().any(|i| {
            !i.voided
                && i.id == owner
                && i.history
                    .iter()
                    .any(|e| e.edit.operation == file && e.digest.is_some())
        }) {
            return Err(INVALID);
        }
        let bytes = original(db, file)?;
        guard.check()?;
        Ok(bytes)
    }
    pub fn export_cabinet(&mut self, token: &str, scope: RecordSelection) -> Result<String> {
        self.export_cabinet_guarded(token, scope, || false)
    }

    pub fn export_cabinet_guarded(
        &mut self, token: &str, scope: RecordSelection, interrupted: impl Fn() -> bool,
    ) -> Result<String> {
        let guard = self.operation_guard(token)?;
        let db = self.db(token)?;
        let ledger = read_ledger(db, None)?;
        let item = ledger
            .cabinet
            .items
            .iter()
            .find(|i| i.id == scope.id && !i.voided)
            .ok_or(CONFLICT)?;
        if item.history.len() != scope.version {
            return Err(error_codes::RECORD_REVISION_CONFLICT);
        }
        let mut entries = Vec::new();
        let mut seen = HashSet::new();
        for key in &scope.files {
            if !seen.insert(key) {
                return Err(INVALID);
            }
            let info = item.files.iter().find(|f| &f.id == key).ok_or(INVALID)?;
            entries.push((info, STANDARD.encode(original(db, key)?)));
        }
        #[derive(Serialize)]
        struct Output<'a> {
            lot: &'a Option<Lot>,
            history: Vec<&'a Event>,
            entries: Vec<(&'a FileInfo, String)>,
        }
        let history = item
            .history
            .iter()
            .filter(|e| {
                scope.history
                    && matches!(
                        e.edit.action,
                        Action::Create
                            | Action::Edit
                            | Action::Stock
                            | Action::Void
                            | Action::Restore
                    )
            })
            .collect();
        let bytes = serde_json::to_vec_pretty(&Output {
            lot: &item.lot,
            history,
            entries,
        })
        .storage()?;
        let bytes = zeroize::Zeroizing::new(bytes);
        self.write_guarded_export(token, &guard, "json", &bytes, interrupted)
    }
}
