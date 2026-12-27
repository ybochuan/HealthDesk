//! An ordinary *member's* references to shared stock, not a household index.
//! Keep original account/member IDs on encrypted backup copies: new identities never adopt
//! these edges, even if a dose ID, lot ID or display name happens to match.
use super::*;
use crate::error_codes as ec;
use rusqlite::OptionalExtension;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
const TABLE:&str="CREATE TABLE member_cabinet_link_events(seq INTEGER PRIMARY KEY,operation TEXT NOT NULL UNIQUE,payload TEXT NOT NULL)";
const NAME: &str = "member_cabinet_link_events";
const LIMIT: usize = 20_000;
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CabinetLinkChange {
    operation: String,
    dose_id: String,
    lot_id: String,
    expected: usize,
    linked: bool,
    reason: String,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Event {
    change: CabinetLinkChange,
    account: String,
    member: String,
    principal: String,
    at: String,
}
#[derive(Serialize)]
struct Choice {
    id: String,
    label: String,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Edge {
    dose_id: String,
    lot_id: String,
    linked: bool,
    revision: usize,
}
#[derive(Serialize)]
pub struct CabinetLinks {
    choices: Vec<Choice>,
    doses: Vec<Choice>,
    links: Vec<Edge>,
}
type Pair = (String, String, String, String);
#[derive(Default)]
struct Ledger {
    pairs: BTreeMap<Pair, (usize, bool)>,
    events: Vec<Event>,
    index: BTreeMap<String, usize>,
}
impl Ledger {
    fn push(&mut self, e: Event) -> Result<()> {
        let c = &e.change;
        if self.events.len() >= LIMIT
            || ![
                &e.account,
                &e.member,
                &e.principal,
                &c.operation,
                &c.dose_id,
                &c.lot_id,
            ]
            .iter()
            .all(|s| is_id(s))
            || c.reason.trim().is_empty()
            || c.reason.chars().count() > 200
            || c.reason.chars().any(char::is_control)
            || chrono::DateTime::parse_from_rfc3339(&e.at).is_err()
        {
            return Err(ec::INPUT_INVALID);
        }
        if self.index.contains_key(&c.operation) {
            return Err(ec::OPERATION_CONFLICT);
        }
        let state = self
            .pairs
            .entry((
                e.account.clone(),
                e.member.clone(),
                c.dose_id.clone(),
                c.lot_id.clone(),
            ))
            .or_insert((0, false));
        if c.expected != state.0 {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        if c.linked == state.1 {
            return Err(ec::RECORD_STATE_CONFLICT);
        }
        *state = (state.0 + 1, c.linked);
        self.index.insert(c.operation.clone(), self.events.len());
        self.events.push(e);
        Ok(())
    }
}
pub(crate) fn marked(raw: i64) -> bool {
    matches!(raw,211..=215|311..=315|611..=615|711..=715|1411..=1415|1511..=1515|3011..=3015|3111..=3115)
}
pub(crate) fn check_schema(db: &Connection, raw: i64) -> Result<()> {
    let object: Option<(String, Option<String>)> = db
        .query_row(
            "SELECT type,sql FROM sqlite_schema WHERE name=? COLLATE NOCASE",
            [NAME],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .storage()?;
    let exact = if let Some((kind, ddl)) = object {
        if kind != "table" || ddl.as_deref() != Some(TABLE) {
            return Err(ec::INPUT_INVALID);
        }
        if db.prepare("SELECT 1 FROM sqlite_schema WHERE tbl_name=? COLLATE NOCASE AND (type='trigger' OR (type='index' AND sql IS NOT NULL))").storage()?.exists([NAME]).storage()?{return Err(ec::INPUT_INVALID)}
        true
    } else {
        false
    };
    if exact != marked(raw) {
        return Err(ec::INPUT_INVALID);
    }
    Ok(())
}
fn raw(db: &Connection) -> Result<i64> {
    db.query_row("PRAGMA user_version", [], |r| r.get(0))
        .storage()
}
fn ensure(db: &Connection) -> Result<()> {
    if db.is_autocommit() {
        return Err(ec::INPUT_INVALID);
    }
    let v = raw(db)?;
    check_schema(db, v)?;
    if !marked(v) {
        if !matches!(v,11..=15|111..=115|411..=415|511..=515|1211..=1215|1311..=1315|2811..=2815|2911..=2915) {
            return Err(ec::INPUT_INVALID);
        }
        db.execute_batch(TABLE).storage()?;
        db.pragma_update(None, "user_version", v + 200).storage()?;
    }
    Ok(())
}
fn replay(db: &Connection, dest: Option<&Connection>) -> Result<(Ledger, [u8; 32])> {
    let mut ledger = Ledger::default();
    let v = raw(db)?;
    check_schema(db, v)?;
    if !marked(v) {
        return Ok((ledger, [0; 32]));
    }
    if let Some(dst) = dest {
        ensure(dst)?;
        if dst
            .prepare("SELECT 1 FROM member_cabinet_link_events")
            .storage()?
            .exists([])
            .storage()?
        {
            return Err(ec::RESTORE_CONFLICT);
        }
    }
    let mut hash = Sha256::new();
    let mut st = db
        .prepare("SELECT seq,operation,payload FROM member_cabinet_link_events ORDER BY seq")
        .storage()?;
    let mut rows = st.query([]).storage()?;
    while let Some(r) = rows.next().storage()? {
        let op = r
            .get_ref(1)
            .storage()?
            .as_str()
            .map_err(|_| ec::INPUT_INVALID)?;
        let bytes = r
            .get_ref(2)
            .storage()?
            .as_str()
            .map_err(|_| ec::INPUT_INVALID)?;
        if r.get::<_, usize>(0).storage()? != ledger.events.len() + 1 || bytes.len() > 4096 {
            return Err(ec::INPUT_INVALID);
        }
        let e: Event = serde_json::from_str(bytes).map_err(|_| ec::INPUT_INVALID)?;
        if op != e.change.operation {
            return Err(ec::INPUT_INVALID);
        }
        ledger.push(e)?;
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(bytes.as_bytes());
        if let Some(dst) = dest {
            dst.execute(
                "INSERT INTO member_cabinet_link_events(operation,payload) VALUES(?,?)",
                params![op, bytes],
            )
            .storage()?;
        }
    }
    Ok((ledger, hash.finalize().into()))
}
pub(crate) fn copy(db: &Connection, dest: Option<&Connection>) -> Result<[u8; 32]> {
    Ok(replay(db, dest)?.1)
}
fn project(
    ledger: &Ledger,
    account: &str,
    member: &str,
    cab: BTreeMap<String, String>,
    dose: BTreeMap<String, String>,
) -> CabinetLinks {
    let links = ledger
        .pairs
        .iter()
        .filter_map(|((a, m, d, l), (rev, linked))| {
            (a == account && m == member && cab.contains_key(l) && dose.contains_key(d)).then(
                || Edge {
                    dose_id: d.clone(),
                    lot_id: l.clone(),
                    linked: *linked,
                    revision: *rev,
                },
            )
        })
        .collect();
    CabinetLinks {
        choices: cab
            .into_iter()
            .map(|(id, label)| Choice { id, label })
            .collect(),
        doses: dose
            .into_iter()
            .map(|(id, label)| Choice { id, label })
            .collect(),
        links,
    }
}
pub(crate) fn read(
    member_db: &Connection,
    account_db: &Connection,
    account: &str,
    member: &str,
    guard: &OperationGuard,
) -> Result<CabinetLinks> {
    guard.check()?;
    let s = account_db.unchecked_transaction().storage()?;
    let m = member_db.unchecked_transaction().storage()?;
    let cab = shared_cabinet::active_link_choices(&s, guard)?;
    let dose = medication::linked_dose_labels(&m)?;
    let ledger = replay(&m, None)?.0;
    let out = project(&ledger, account, member, cab, dose);
    guard.check()?;
    m.commit().storage()?;
    s.commit().storage()?;
    guard.check()?;
    Ok(out)
}
pub(crate) fn save(
    member_db: &mut Connection,
    account_db: &Connection,
    account: &str,
    member: &str,
    principal: &str,
    guard: &OperationGuard,
    change: CabinetLinkChange,
) -> Result<CabinetLinks> {
    guard.check()?;
    // Reserve (not mutate) the authoritative cabinet for the validation window. No
    // inventory write/stock decrement exists in this operation; only the member tx writes.
    let household =
        rusqlite::Transaction::new_unchecked(account_db, rusqlite::TransactionBehavior::Immediate)
            .storage()?;
    let tx = member_db
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .storage()?;
    let cab = shared_cabinet::active_link_choices(&household, guard)?;
    let dose = medication::linked_dose_labels(&tx)?;
    if !cab.contains_key(&change.lot_id) || !dose.contains_key(&change.dose_id) {
        return Err(ec::RECORD_STATE_CONFLICT);
    }
    let mut ledger = replay(&tx, None)?.0;
    if let Some(idx) = ledger.index.get(&change.operation) {
        let old = &ledger.events[*idx];
        if old.account != account
            || old.member != member
            || old.principal != principal
            || old.change != change
        {
            return Err(ec::OPERATION_CONFLICT);
        }
    } else {
        let event = Event {
            change,
            account: account.into(),
            member: member.into(),
            principal: principal.into(),
            at: chrono::Utc::now().to_rfc3339(),
        };
        let payload = serde_json::to_string(&event).storage()?;
        let op = event.change.operation.clone();
        ledger.push(event)?;
        ensure(&tx)?;
        tx.execute(
            "INSERT INTO member_cabinet_link_events(operation,payload) VALUES(?,?)",
            params![op, payload],
        )
        .storage()?;
    }
    let out = project(&ledger, account, member, cab, dose);
    guard.check()?;
    tx.commit().storage()?;
    household.commit().storage()?;
    guard.check()?;
    Ok(out)
}
#[cfg(test)]
mod tests;
