//! Household inventory belongs only to the authenticated local account. This module
//! never opens a member database or resolves medication/private references.
use super::*;
use crate::cabinet::{Lot, Movement};
use crate::error_codes as ec;
use base64::{engine::general_purpose::STANDARD, Engine};
use rusqlite::OptionalExtension;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use zeroize::Zeroizing;

const SQL:&str="CREATE TABLE household_cabinet_events(seq INTEGER PRIMARY KEY,operation TEXT NOT NULL UNIQUE,payload TEXT NOT NULL,original BLOB)";
const MAX_IMAGE: usize = 1024 * 1024;
const MAX_IMAGES: usize = 128;
const MAX_IMAGE_BYTES: usize = 16 * MAX_IMAGE;
// Caps also apply when replaying an imported cabinet, before allocating the book.
const MAX_EVENTS: usize = 20_000;
const MAX_EVENT_BYTES: usize = 16_384;
const MAX_LOG_BYTES: usize = 32 * 1024 * 1024;

pub(crate) fn init_schema(db: &Connection) -> Result<()> {
    db.execute_batch(SQL).storage()
}
pub(crate) fn validate_schema(db: &Connection) -> Result<()> {
    // Reject a view, trigger or user-created index on this table. No expression
    // from a backup database is reused to create a destination schema.
    let valid:bool=db.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='household_cabinet_events' AND type='table' AND sql=?)
         AND NOT EXISTS(SELECT 1 FROM sqlite_schema WHERE tbl_name='household_cabinet_events' AND (type='trigger' OR (type='index' AND sql IS NOT NULL)))",
        [SQL],|r|r.get(0)).storage()?;
    if !valid {
        return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED);
    }
    Ok(())
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SharedCabinetActor {
    pub principal_id: String,
    pub member_context_id: Option<String>,
    pub member_context_name: Option<String>,
}
impl SharedCabinetActor {
    fn valid(&self) -> bool {
        is_id(&self.principal_id)
            && match (&self.member_context_id, &self.member_context_name) {
                (None, None) => true,
                (Some(id), Some(n)) => {
                    is_id(id)
                        && !n.trim().is_empty()
                        && n.chars().count() <= 160
                        && !n.chars().any(char::is_control)
                }
                _ => false,
            }
    }
    // A retry after renaming the same member preserves the first snapshot; it
    // cannot attribute the action to a new principal or another member context.
    fn same_identity(&self, other: &Self) -> bool {
        self.principal_id == other.principal_id && self.member_context_id == other.member_context_id
    }
}
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Action {
    Create,
    Edit,
    Stock,
    Void,
    Restore,
    Attach,
    Detach,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharedCabinetChange {
    operation: String,
    id: String,
    expected: usize,
    action: Action,
    reason: String,
    lot: Option<Lot>,
    movement: Option<Movement>,
    target: Option<String>,
    name: Option<String>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stored {
    edit: SharedCabinetChange,
    at: String,
    actor: SharedCabinetActor,
    digest: Option<String>,
}
#[derive(Serialize)]
struct History {
    #[serde(flatten)]
    event: Stored,
    before: String,
    after: String,
    delta: String,
}
#[derive(Serialize)]
struct FileInfo {
    id: String,
    name: String,
    digest: String,
}
#[derive(Serialize)]
struct Item {
    id: String,
    lot: Lot,
    voided: bool,
    files: Vec<FileInfo>,
    history: Vec<History>,
}
#[derive(Default, Serialize)]
pub struct SharedCabinetBook {
    items: Vec<Item>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharedCabinetSelection {
    id: String,
    version: usize,
    history: bool,
    files: Vec<String>,
}

#[derive(Default)]
struct Ledger {
    book: SharedCabinetBook,
    positions: HashMap<String, usize>,
    operations: HashMap<String, (usize, usize)>,
    active: HashSet<(crate::cabinet::Category, String, String, String)>,
    count_files: usize,
    total_files: usize,
    total_payload: usize,
}
fn checksum(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn delta(a: &str, b: &str) -> Result<String> {
    let old = crate::cabinet::quantity(a).ok_or(ec::INPUT_INVALID)?;
    let new = crate::cabinet::quantity(b).ok_or(ec::INPUT_INVALID)?;
    let n = old.abs_diff(new);
    let s = format!(
        "{}{}.{:06}",
        if new < old { "-" } else { "" },
        n / 1_000_000,
        n % 1_000_000
    );
    Ok(s.trim_end_matches('0').trim_end_matches('.').to_owned())
}
fn image_name(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    !s.contains(['/', ':', '\\'])
        && !s.chars().any(char::is_control)
        && s.len() <= 255
        && [".png", ".jpg", ".jpeg"]
            .iter()
            .any(|ext| lower.len() > ext.len() && lower.ends_with(ext))
}
impl Ledger {
    fn push(&mut self, event: Stored, byte_len: Option<usize>, payload_len: usize) -> Result<()> {
        use Action::*;
        let c = &event.edit;
        if !event.actor.valid()
            || chrono::DateTime::parse_from_rfc3339(&event.at).is_err()
            || !is_id(&c.id)
            || !is_id(&c.operation)
            || c.reason.chars().count() > 200
            || c.reason.chars().any(char::is_control)
            || (if c.action == Create {
                !c.reason.is_empty()
            } else {
                c.reason.trim().is_empty()
            })
            || c.lot.is_some() != matches!(c.action, Create | Edit)
            || c.movement.is_some() != (c.action == Stock)
            || c.target.is_some() != (c.action == Detach)
            || c.name.is_some() != (c.action == Attach)
            || c.name.as_deref().is_some_and(|s| !image_name(s))
            || c.target.as_deref().is_some_and(|s| !is_id(s))
            || event.digest.is_some() != (c.action == Attach)
            || byte_len.is_some() != event.digest.is_some()
            || event.digest.as_ref().is_some_and(|s| {
                s.len() != 64
                    || !s
                        .bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            })
            || self.operations.contains_key(&c.operation)
            || self.operations.len() >= MAX_EVENTS
            || payload_len > MAX_EVENT_BYTES
            || self.total_payload.saturating_add(payload_len) > MAX_LOG_BYTES
        {
            return Err(ec::INPUT_INVALID);
        }
        if let Some(n) = byte_len {
            if n == 0
                || n > MAX_IMAGE
                || self.count_files >= MAX_IMAGES
                || self.total_files + n > MAX_IMAGE_BYTES
            {
                return Err(ec::INPUT_INVALID);
            }
            self.count_files += 1;
            self.total_files += n;
        }
        self.total_payload += payload_len;
        let pos = self.positions.get(&c.id).copied();
        if (c.action == Create) == pos.is_some() {
            return Err(ec::RECORD_STATE_CONFLICT);
        }
        let i = if let Some(p) = pos {
            p
        } else {
            if c.expected != 0 {
                return Err(ec::RECORD_REVISION_CONFLICT);
            }
            let p = self.book.items.len();
            self.positions.insert(c.id.clone(), p);
            self.book.items.push(Item {
                id: c.id.clone(),
                lot: c.lot.clone().ok_or(ec::INPUT_INVALID)?,
                voided: false,
                files: vec![],
                history: vec![],
            });
            p
        };
        let item = &mut self.book.items[i];
        if c.expected != item.history.len() {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        if item.voided != (c.action == Restore) {
            return Err(ec::RECORD_STATE_CONFLICT);
        }
        let before = if c.action == Create {
            "0".to_string()
        } else {
            item.lot.balance.clone()
        };
        match c.action {
            Create | Edit => {
                let lot = c.lot.as_ref().ok_or(ec::INPUT_INVALID)?;
                if !lot.valid() || (!lot.purchased.is_empty() && lot.expires < lot.purchased) {
                    return Err(ec::INPUT_INVALID);
                }
                if c.action == Edit {
                    if !item.lot.metadata_edit(lot)
                        || item
                            .history
                            .iter()
                            .filter_map(|h| h.event.edit.movement.as_ref())
                            .any(|m| !lot.covers(m))
                    {
                        return Err(ec::RECORD_STATE_CONFLICT);
                    }
                    self.active.remove(&item.lot.identity());
                }
                if !self.active.insert(lot.identity()) {
                    return Err(ec::RECORD_STATE_CONFLICT);
                }
                item.lot = lot.clone();
            }
            Stock => {
                item.lot = item
                    .lot
                    .apply(c.movement.as_ref().ok_or(ec::INPUT_INVALID)?)?
            }
            Void => {
                self.active.remove(&item.lot.identity());
                item.voided = true
            }
            Restore => {
                if !self.active.insert(item.lot.identity()) {
                    return Err(ec::RECORD_STATE_CONFLICT);
                }
                item.voided = false
            }
            Attach => {
                let digest = event.digest.as_ref().ok_or(ec::INPUT_INVALID)?;
                if item.files.iter().any(|f| &f.digest == digest) {
                    return Err(ec::RECORD_STATE_CONFLICT);
                }
                item.files.push(FileInfo {
                    id: c.operation.clone(),
                    name: c.name.clone().ok_or(ec::INPUT_INVALID)?,
                    digest: digest.clone(),
                });
            }
            Detach => {
                let key = c.target.as_ref().ok_or(ec::INPUT_INVALID)?;
                let p = item
                    .files
                    .iter()
                    .position(|f| &f.id == key)
                    .ok_or(ec::RECORD_STATE_CONFLICT)?;
                item.files.remove(p);
            }
        }
        self.operations
            .insert(c.operation.clone(), (i, item.history.len()));
        let after = item.lot.balance.clone();
        let difference = delta(&before, &after)?;
        item.history.push(History {
            event,
            before,
            after,
            delta: difference,
        });
        Ok(())
    }
}
fn append(db: &Connection, operation: &str, payload: &str, data: Option<&[u8]>) -> Result<()> {
    db.execute(
        "INSERT INTO household_cabinet_events(operation,payload,original) VALUES(?,?,?)",
        params![operation, payload, data],
    )
    .storage()?;
    Ok(())
}
// Read-only projections select byte lengths, never load every attachment to show a list.
// Backup/restore verifies even detached originals, ordered event replay and per-item revisions.
fn replay(
    db: &Connection,
    guard: &OperationGuard,
    deep: bool,
    out: Option<&Connection>,
) -> Result<(Ledger, [u8; 32])> {
    guard.check()?;
    validate_schema(db)?;
    let mut q=db.prepare("SELECT seq,operation,payload,length(original) FROM household_cabinet_events ORDER BY seq").storage()?;
    let mut rows = q.query([]).storage()?;
    let mut ledger = Ledger::default();
    let mut hash = Sha256::new();
    while let Some(row) = rows.next().storage()? {
        guard.check()?;
        let op = row
            .get_ref(1)
            .storage()?
            .as_str()
            .map_err(|_| ec::INPUT_INVALID)?;
        let raw = row
            .get_ref(2)
            .storage()?
            .as_str()
            .map_err(|_| ec::INPUT_INVALID)?;
        let len: Option<usize> = row.get(3).storage()?;
        if row.get::<_, usize>(0).storage()? != ledger.operations.len() + 1
            || raw.len() > MAX_EVENT_BYTES
        {
            return Err(ec::INPUT_INVALID);
        }
        let event: Stored = serde_json::from_str(raw).map_err(|_| ec::INPUT_INVALID)?;
        if event.edit.operation != op {
            return Err(ec::INPUT_INVALID);
        }
        let digest = event.digest.clone();
        let name = event.edit.name.clone();
        ledger.push(event, len, raw.len())?;
        if deep {
            let bytes = match digest {
                Some(d) => {
                    let b = verified_original(db, op, &d)?;
                    let encoded = Zeroizing::new(STANDARD.encode(b.as_slice()));
                    private_space::files::decode_image(
                        name.as_deref().ok_or(ec::INPUT_INVALID)?,
                        &encoded,
                        true,
                    )?;
                    Some(b)
                }
                None => None,
            };
            hash.update((raw.len() as u64).to_le_bytes());
            hash.update(raw.as_bytes());
            if let Some(dest) = out {
                guard.check()?;
                append(dest, op, raw, bytes.as_ref().map(|v| v.as_slice()))?;
            }
        }
    }
    guard.check()?;
    Ok((ledger, hash.finalize().into()))
}
pub(crate) fn active_link_choices(db:&Connection,guard:&OperationGuard)->Result<std::collections::BTreeMap<String,String>>{
    let book=read(db,guard)?;
    let out=book.items.iter().filter(|i|!i.voided).map(|i|(i.id.clone(),i.lot.cabinet_link_label())).collect();
    guard.check()?;Ok(out)
}
pub(crate) fn read(db: &Connection, guard: &OperationGuard) -> Result<SharedCabinetBook> {
    Ok(replay(db, guard, false, None)?.0.book)
}
pub(crate) fn save(
    db: &mut Connection,
    guard: &OperationGuard,
    actor: SharedCabinetActor,
    change: SharedCabinetChange,
    data: Option<String>,
) -> Result<SharedCabinetBook> {
    guard.check()?;
    if !actor.valid() {
        return Err(ec::INPUT_INVALID);
    }
    let data = data.map(Zeroizing::new);
    let bytes = match (change.action, change.name.as_deref(), data.as_deref()) {
        (Action::Attach, Some(name), Some(text)) if image_name(name) => {
            Some(private_space::files::decode_image(name, text, true)?)
        }
        (_, None, None) if change.action != Action::Attach => None,
        _ => return Err(ec::INPUT_INVALID),
    };
    let digest = bytes.as_ref().map(|b| checksum(b));
    let tx = db
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .storage()?;
    let mut ledger = replay(&tx, guard, false, None)?.0;
    if let Some(&(i, j)) = ledger.operations.get(&change.operation) {
        let old = &ledger.book.items[i].history[j].event;
        if !old.actor.same_identity(&actor)
            || old.digest != digest
            || serde_json::to_vec(&old.edit).storage()? != serde_json::to_vec(&change).storage()?
        {
            return Err(ec::OPERATION_CONFLICT);
        }
        guard.check()?;
        return Ok(ledger.book);
    }
    let today = chrono::Local::now().date_naive().to_string();
    if change.lot.as_ref().is_some_and(|l| !l.recorded_by(&today))
        || change.movement.as_ref().is_some_and(|m| m.date > today)
    {
        return Err(ec::INPUT_INVALID);
    }
    let op = change.operation.clone();
    let event = Stored {
        edit: change,
        at: chrono::Utc::now().to_rfc3339(),
        actor,
        digest,
    };
    let payload = Zeroizing::new(serde_json::to_string(&event).storage()?);
    ledger.push(event, bytes.as_ref().map(|b| b.len()), payload.len())?;
    append(&tx, &op, &payload, bytes.as_ref().map(|b| b.as_slice()))?;
    guard.check()?;
    tx.commit().storage()?;
    guard.check()?;
    Ok(ledger.book)
}
fn verified_original(db: &Connection, file: &str, digest: &str) -> Result<Zeroizing<Vec<u8>>> {
    // Constrain a corrupt oversized blob on the SQL side, before allocating.
    let bytes:Vec<u8>=db.query_row("SELECT original FROM household_cabinet_events WHERE operation=? AND typeof(original)='blob' AND length(original) BETWEEN 1 AND ?",params![file,MAX_IMAGE],|r|r.get(0))
        .optional().storage()?.ok_or(ec::INPUT_INVALID)?;
    let bytes = Zeroizing::new(bytes);
    if checksum(&bytes) != digest {
        return Err(ec::INPUT_INVALID);
    }
    Ok(bytes)
}
pub(crate) fn original(
    db: &Connection,
    guard: &OperationGuard,
    owner: &str,
    file: &str,
) -> Result<Vec<u8>> {
    let book = read(db, guard)?;
    let item = book
        .items
        .iter()
        .find(|i| !i.voided && i.id == owner)
        .ok_or(ec::RECORD_STATE_CONFLICT)?;
    let info = item
        .files
        .iter()
        .find(|f| f.id == file)
        .ok_or(ec::RECORD_STATE_CONFLICT)?;
    let mut b = verified_original(db, file, &info.digest)?;
    guard.check()?;
    Ok(std::mem::take(&mut *b))
}
pub(crate) fn export(
    db: &Connection,
    guard: &OperationGuard,
    scope: SharedCabinetSelection,
) -> Result<Zeroizing<Vec<u8>>> {
    let book = read(db, guard)?;
    let item = book
        .items
        .iter()
        .find(|i| !i.voided && i.id == scope.id)
        .ok_or(ec::RECORD_STATE_CONFLICT)?;
    if scope.version != item.history.len() {
        return Err(ec::RECORD_REVISION_CONFLICT);
    }
    if scope.files.len() > MAX_IMAGES {
        return Err(ec::INPUT_INVALID);
    }
    let mut files = Vec::new();
    let mut seen = HashSet::new();
    for id in &scope.files {
        guard.check()?;
        if !seen.insert(id) {
            return Err(ec::INPUT_INVALID);
        }
        let info = item
            .files
            .iter()
            .find(|f| &f.id == id)
            .ok_or(ec::INPUT_INVALID)?;
        files.push((
            info,
            STANDARD.encode(&verified_original(db, id, &info.digest)?[..]),
        ));
    }
    // History contains selected item's business edits only, not even the name
    // of an original that the user chose not to export.
    let history: Vec<_> = item
        .history
        .iter()
        .filter(|h| {
            scope.history && !matches!(h.event.edit.action, Action::Attach | Action::Detach)
        })
        .collect();
    #[derive(Serialize)]
    struct Export<'a> {
        lot: &'a Lot,
        history: Vec<&'a History>,
        entries: Vec<(&'a FileInfo, String)>,
    }
    let output = Zeroizing::new(
        serde_json::to_vec_pretty(&Export {
            lot: &item.lot,
            history,
            entries: files,
        })
        .storage()?,
    );
    guard.check()?;
    Ok(output)
}
pub(crate) fn copy(
    db: &Connection,
    dest: Option<&Connection>,
    guard: &OperationGuard,
) -> Result<[u8; 32]> {
    guard.check()?;
    if let Some(out) = dest {
        validate_schema(out)?;
        if out.is_autocommit()
            || out
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM household_cabinet_events)",
                    [],
                    |r| r.get::<_, bool>(0),
                )
                .storage()?
        {
            return Err(ec::RESTORE_CONFLICT);
        }
    }
    Ok(replay(db, guard, true, dest)?.1)
}
/// Only for a *new household* staged in a caller-owned transaction. Independent .hdcab
/// restoration does not use this path. Historical actors and attachment operation IDs
/// remain exactly as recorded; every durable lot ID is replaced with a fresh ID.
pub(crate) fn restore_family_copy(src:&Connection,dest:&Connection,g:&OperationGuard)->Result<()> {
    let source_digest=copy(src,Some(dest),g)?;
    // No partially remapped book is ever published by this function. Derive the expected
    // target hash from source bytes, not from rereading the rows we just updated.
    let mut original_hash=Sha256::new();let mut expected=Sha256::new();
    let mut mapping=HashMap::<String,String>::new();
    let mut ids=HashSet::<String>::new();
    let mut records=src.prepare("SELECT operation,payload FROM household_cabinet_events ORDER BY seq").storage()?;
    let mut rs=records.query([]).storage()?;
    // Exclude all source IDs from the fresh namespace, including not-yet-visited lots.
    let source_ids:HashSet<String>=read(src,g)?.items.into_iter().map(|i|i.id).collect();
    while let Some(row)=rs.next().storage()?{
        g.check()?;
        let op=row.get_ref(0).storage()?.as_str().map_err(|_|ec::INPUT_INVALID)?;
        let raw=row.get_ref(1).storage()?.as_str().map_err(|_|ec::INPUT_INVALID)?;
        original_hash.update((raw.len() as u64).to_le_bytes());original_hash.update(raw.as_bytes());
        let mut e:Stored=serde_json::from_str(raw).map_err(|_|ec::INPUT_INVALID)?;
        let next=if let Some(id)=mapping.get(&e.edit.id){id.clone()}else{
            let fresh=loop{let fresh=id()?;if !source_ids.contains(&fresh)&&ids.insert(fresh.clone()){break fresh}};
            mapping.insert(e.edit.id.clone(),fresh.clone());fresh
        };
        e.edit.id=next;
        let new=serde_json::to_string(&e).storage()?;
        expected.update((new.len() as u64).to_le_bytes());expected.update(new.as_bytes());
        if dest.execute("UPDATE household_cabinet_events SET payload=? WHERE operation=?",params![new,op]).storage()?!=1{return Err(ec::INPUT_INVALID)}
    }
    if original_hash.finalize()[..]!=source_digest[..] || expected.finalize()[..]!=copy(dest,None,g)?[..]{return Err(ec::INPUT_INVALID)}
    g.check()
}
#[cfg(test)]
mod tests;
