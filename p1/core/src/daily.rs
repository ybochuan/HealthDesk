use super::*;
use crate::error_codes as ec;
pub const SQL:&str="BEGIN IMMEDIATE; CREATE TABLE daily_changes(seq INTEGER PRIMARY KEY,entry TEXT NOT NULL REFERENCES measurements(id),payload TEXT NOT NULL);PRAGMA user_version=3;COMMIT;";
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Edit {
    pub operation: String,
    pub expected: usize,
    pub action: String,
    pub reason: String,
    pub row: Entry,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub edit: Edit,
    at: String,
}
fn validate(events: &[Event], entries: &[Entry]) -> Result<()> {
    let mut state: std::collections::HashMap<_, _> = entries
        .iter()
        .map(|e| (e.id.as_str(), (e, 1usize, false)))
        .collect();
    let mut seen = std::collections::HashSet::new();
    for event in events {
        let e = &event.edit;
        let (old, version, voided) = state.get_mut(e.row.id.as_str()).ok_or(ec::INPUT_INVALID)?;
        if e.expected != *version {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        if !is_id(&e.operation) || !seen.insert(&e.operation) {
            return Err(ec::INPUT_INVALID);
        }
        if !valid(&e.row)
            || old.kind != e.row.kind
            || old.source != e.row.source
            || e.reason.trim().is_empty()
            || e.reason.chars().count() > 200
            || e.reason.chars().any(char::is_control)
            || chrono::DateTime::parse_from_rfc3339(&event.at).is_err()
        {
            return Err(ec::INPUT_INVALID);
        }
        match (e.action.as_str(), *voided, &e.row == *old) {
            ("correct", false, false) => *old = &e.row,
            ("voidResult", false, true) => *voided = true,
            ("reinstate", true, true) => *voided = false,
            _ => return Err(ec::RECORD_STATE_CONFLICT),
        }
        *version += 1;
    }
    Ok(())
}
fn insert(db: &Connection, e: &Event) -> Result<()> {
    db.execute(
        "INSERT INTO daily_changes(entry,payload) VALUES(?,?)",
        params![e.edit.row.id, serde_json::to_string(e).storage()?],
    )
    .storage()?;
    Ok(())
}
pub fn list(db: &Connection, entries: &[Entry], copy: Option<&Connection>) -> Result<Vec<Event>> {
    let mut events = vec![];
    if db
        .query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
        .storage()?
        < 3
    {
        return Ok(events);
    }
    let mut stmt = db
        .prepare("SELECT entry,payload FROM daily_changes ORDER BY seq")
        .storage()?;
    let mut rows = stmt.query([]).storage()?;
    while let Some(row) = rows.next().storage()? {
        let raw: String = row.get(1).storage()?;
        let event: Event = serde_json::from_str(&raw).map_err(|_| ec::INPUT_INVALID)?;
        if row.get::<_, String>(0).storage()? != event.edit.row.id {
            return Err(ec::INPUT_INVALID);
        }
        if let Some(dest) = copy {
            insert(dest, &event)?
        }
        events.push(event)
    }
    validate(&events, entries)?;
    Ok(events)
}
impl Vault {
    pub fn edit_daily(&mut self, token: &str, edit: Edit) -> Result<Vec<Event>> {
        let guard = self.operation_guard(token)?;
        let tx = self
            .db(token)?
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .storage()?;
        let entries = read(&tx)?;
        let mut events = list(&tx, &entries, None)?;
        if let Some(prev) = events.iter().find(|v| v.edit.operation == edit.operation) {
            if prev.edit != edit {
                return Err(ec::OPERATION_CONFLICT);
            }
            guard.check()?;
            return Ok(events);
        }
        let at = tx
            .query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ','now')", [], |r| {
                r.get(0)
            })
            .storage()?;
        events.push(Event { edit, at });
        validate(&events, &entries)?;
        insert(&tx, events.last().unwrap())?;
        guard.check()?;
        tx.commit().storage()?;
        guard.check()?;
        Ok(events)
    }
}
