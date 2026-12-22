use super::*;
use crate::error_codes as ec;
use std::collections::{HashMap, HashSet};
pub const SQL:&str="BEGIN IMMEDIATE; CREATE TABLE follow_events(seq INTEGER PRIMARY KEY,payload TEXT NOT NULL); PRAGMA user_version=4; COMMIT;";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Follow {
    pub plan: String,
    pub operation: String,
    pub expected: usize,
    pub action: String,
    pub due: String,
    pub reason: String,
    pub link: String,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FollowEvent {
    pub edit: Follow,
    pub at: String,
}

// A link identifies a measurement or a confirmed report row, pinned to its revision.
fn parse(link: &str) -> Result<(&str, Option<usize>, usize)> {
    let (key, version) = link.split_once('@').ok_or(ec::INPUT_INVALID)?;
    let (id, index) = match key.split_once(':') {
        Some((id, i)) => (id, Some(i.parse::<usize>().map_err(|_| ec::INPUT_INVALID)?)),
        None => (key, None),
    };
    let v = version.parse::<usize>().map_err(|_| ec::INPUT_INVALID)?;
    if !is_id(id)
        || v == 0
        || version != v.to_string()
        || index.is_some_and(|i| key != format!("{id}:{i}"))
    {
        return Err(ec::INPUT_INVALID);
    }
    Ok((id, index, v))
}
fn current(db: &Connection, link: &str, original: bool) -> Result<String> {
    let (id, index, v) = parse(link)?;
    if let Some(i) = index {
        let reports = reports::list(db, None)?;
        let Some((version, voided, row)) = reports
            .iter()
            .find(|r| r.id == id)
            .and_then(|r| r.result(i))
        else {
            return Err(ec::RECORD_STATE_CONFLICT);
        };
        if voided {
            return Err(ec::RECORD_STATE_CONFLICT);
        }
        if original || version == v {
            return Ok(row.date.clone());
        }
        return Err(ec::RECORD_REVISION_CONFLICT);
    } else {
        let entries = read(db)?;
        let changes = daily::list(db, &entries, None)?;
        let Some(row) = entries.iter().find(|e| e.id == id) else {
            return Err(ec::RECORD_STATE_CONFLICT);
        };
        let last = changes.iter().rev().find(|e| e.edit.row.id == id);
        match last {
            None if v == 1 => return Ok(row.date.clone()),
            None => return Err(ec::RECORD_REVISION_CONFLICT),
            Some(e) if e.edit.action == "voidResult" => {
                return Err(ec::RECORD_STATE_CONFLICT)
            }
            Some(e) if original || e.edit.expected + 1 == v => {
                return Ok(e.edit.row.date.clone())
            }
            Some(_) => return Err(ec::RECORD_REVISION_CONFLICT),
        }
    }
}
fn validate(events: &[FollowEvent]) -> Result<()> {
    let mut seen = HashSet::new();
    let mut states = HashMap::new();
    for event in events {
        let e = &event.edit;
        if !is_id(&e.plan)
            || !is_id(&e.operation)
            || !seen.insert(&e.operation)
            || chrono::DateTime::parse_from_rfc3339(&event.at).is_err()
        {
            return Err(ec::INPUT_INVALID);
        }
        let (version, state, due, source) = states.entry(&e.plan).or_insert((0usize, "", "", ""));
        if *version != e.expected {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        let date = matches!(e.action.as_str(), "create" | "postpone");
        if date {
            if e.due.len() != 10
                || !NaiveDate::parse_from_str(&e.due, "%Y-%m-%d")
                    .is_ok_and(|d| d.to_string() == e.due)
                || e.reason.trim().is_empty()
                || e.reason.chars().count() > 200
                || e.reason.chars().any(char::is_control)
            {
                return Err(ec::INPUT_INVALID);
            }
        } else if !e.due.is_empty() || !e.reason.is_empty() {
            return Err(ec::INPUT_INVALID);
        }
        if !e.link.is_empty() {
            parse(&e.link)?;
            if !matches!(e.action.as_str(), "create" | "finish") {
                return Err(ec::INPUT_INVALID);
            }
        }
        match (*state, e.action.as_str()) {
            ("", "create") => {
                *source = e.link.split('@').next().unwrap();
                *state = "open"
            }
            ("open", "postpone") if e.due.as_str() > *due => {}
            ("open", "dismiss") => *state = "dismiss",
            ("open", "finish")
                if !e.link.is_empty() && e.link.split('@').next() != Some(*source) =>
            {
                *state = "finish"
            }
            ("dismiss" | "finish", "restore") => *state = "open",
            _ => return Err(ec::RECORD_STATE_CONFLICT),
        }
        if date {
            *due = &e.due
        }
        *version += 1;
    }
    Ok(())
}
fn insert(db: &Connection, event: &FollowEvent) -> Result<()> {
    db.execute(
        "INSERT INTO follow_events(payload) VALUES(?)",
        [serde_json::to_string(event).storage()?],
    )
    .storage()?;
    Ok(())
}
pub fn list(db: &Connection, copy: Option<&Connection>) -> Result<Vec<FollowEvent>> {
    let mut events = vec![];
    if db
        .query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
        .storage()?
        < 4
    {
        return Ok(events);
    }
    let mut stmt = db
        .prepare("SELECT payload FROM follow_events ORDER BY seq")
        .storage()?;
    let mut rows = stmt.query([]).storage()?;
    while let Some(row) = rows.next().storage()? {
        let raw: String = row.get(0).storage()?;
        let event = serde_json::from_str(&raw).map_err(|_| ec::INPUT_INVALID)?;
        if let Some(dest) = copy {
            insert(dest, &event)?
        }
        events.push(event);
    }
    validate(&events)?;
    Ok(events)
}
impl Vault {
    pub fn follow_up(&mut self, token: &str, edit: Follow) -> Result<Vec<FollowEvent>> {
        let guard = self.operation_guard(token)?;
        let tx = self
            .db(token)?
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .storage()?;
        let mut events = list(&tx, None)?;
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
        events.push(FollowEvent { edit, at });
        validate(&events)?;
        let event = events.last().unwrap();
        let e = &event.edit;
        if !e.link.is_empty() {
            let date = current(&tx, &e.link, false)?;
            if e.action == "finish" {
                let start = events.iter().find(|item| item.edit.plan == e.plan).unwrap();
                if !start.edit.link.is_empty() && date < current(&tx, &start.edit.link, true)? {
                    return Err(ec::INPUT_INVALID);
                }
            }
        }
        insert(&tx, event)?;
        guard.check()?;
        tx.commit().storage()?;
        guard.check()?;
        Ok(events)
    }
}
