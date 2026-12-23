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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    group: Option<DailyGroup>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DailyGroup {
    pub operation: String,
    pub reason: String,
    pub action: GroupAction,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum GroupAction {
    Undo {
        batch: String,
    },
    Merge {
        primary: String,
        version: usize,
        secondary: String,
        expected: usize,
    },
    Split {
        primary: String,
        version: usize,
        secondary: String,
        expected: usize,
    },
}

// Check only new civil timestamps against the bundled rules. Historic data
// keeps its captured offset even if a later time-zone database changes it.
pub(super) fn check_times(rows: &[Entry]) -> Result<()> {
    let mut cache = std::collections::HashMap::new();
    for row in rows {
        if !valid(row) {
            return Err(ec::INPUT_INVALID);
        }
        let zone = match cache.entry(row.zone.as_str()) {
            std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::hash_map::Entry::Vacant(e) => {
                let (_, bytes) = jiff_tzdb::get(&row.zone).ok_or(ec::INPUT_INVALID)?;
                e.insert(tz::TimeZone::from_tz_data(bytes).map_err(|_| ec::INPUT_INVALID)?)
            }
        };
        let local = chrono::NaiveDateTime::parse_from_str(
            &format!("{} {}", row.date, row.time),
            "%Y-%m-%d %H:%M",
        )
        .map_err(|_| ec::INPUT_INVALID)?;
        let instant = local.and_utc().timestamp() - i64::from(row.offset) * 60;
        let actual = zone
            .find_local_time_type(instant)
            .map_err(|_| ec::INPUT_INVALID)?
            .ut_offset();
        if actual != row.offset * 60 {
            return Err(ec::INPUT_INVALID);
        }
    }
    Ok(())
}
fn matching(a: &Entry, b: &Entry) -> bool {
    a.kind == b.kind
        && a.context == b.context
        && a.date == b.date
        && a.time == b.time
        && a.offset == b.offset
        && a.zone == b.zone
        && a.values
            .iter()
            .zip(&b.values)
            .all(|(x, y)| x.parse::<f64>().ok() == y.parse::<f64>().ok())
}
fn validate(events: &[Event], entries: &[Entry]) -> Result<()> {
    let mut state: std::collections::HashMap<_, _> = entries
        .iter()
        .map(|e| (e.id.as_str(), (e, 1usize, false)))
        .collect();
    let mut seen = std::collections::HashSet::new();
    let mut pairs = std::collections::HashMap::<&str, &str>::new();
    let mut ops = std::collections::HashSet::new();
    let mut batches = std::collections::HashMap::new();
    for row in entries {
        if let Some(b) = &row.batch {
            *batches.entry(b).or_insert(0usize) += 1;
        }
    }
    let mut pending: Option<(&DailyGroup, usize)> = None;
    for event in events {
        let e = &event.edit;
        let key = e.row.id.as_str();
        if pending.is_some_and(|(g, _)| event.group.as_ref() != Some(g)) {
            return Err(ec::INPUT_INVALID);
        }
        if let Some(g) = &event.group {
            if g.reason != e.reason
                || !is_id(&g.operation)
                || (pending.is_none() && !ops.insert(&g.operation))
            {
                return Err(ec::INPUT_INVALID);
            }
            match &g.action {
                GroupAction::Undo { batch } => {
                    if e.row.batch.as_ref() != Some(batch)
                        || e.action != "voidResult"
                        || e.expected != 1
                        || pairs.contains_key(key)
                    {
                        return Err(ec::RECORD_REVISION_CONFLICT);
                    }
                    let n = pending
                        .map(|(_, n)| n)
                        .or_else(|| batches.get(batch).copied())
                        .ok_or(ec::INPUT_INVALID)?;
                    pending = if n > 1 { Some((g, n - 1)) } else { None };
                }
                GroupAction::Merge {
                    primary,
                    version,
                    secondary,
                    expected,
                }
                | GroupAction::Split {
                    primary,
                    version,
                    secondary,
                    expected,
                } => {
                    let (p, v, removed) = state
                        .get(primary.as_str())
                        .ok_or(ec::RECORD_STATE_CONFLICT)?;
                    if v != version
                        || e.expected != *expected
                        || *removed
                        || key != secondary
                        || key == primary
                        || !matching(p, &e.row)
                    {
                        return Err(ec::RECORD_REVISION_CONFLICT);
                    }
                    let pid = primary.as_str();
                    if matches!(g.action, GroupAction::Merge { .. }) {
                        if e.action != "voidResult"
                            || pairs.contains_key(pid)
                            || pairs.contains_key(key)
                        {
                            return Err(ec::RECORD_STATE_CONFLICT);
                        }
                        pairs.insert(pid, key);
                        pairs.insert(key, pid);
                    } else if e.action != "reinstate"
                        || pairs.remove(key) != Some(pid)
                        || pairs.remove(pid) != Some(key)
                    {
                        return Err(ec::RECORD_STATE_CONFLICT);
                    }
                }
            }
        } else if pairs.contains_key(key) {
            return Err(ec::RECORD_STATE_CONFLICT);
        }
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
            || old.batch != e.row.batch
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
    if pending.is_some() {
        return Err(ec::INPUT_INVALID);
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
    pub fn group_daily(&mut self, token: &str, group: DailyGroup) -> Result<Vec<Event>> {
        let guard = self.operation_guard(token)?;
        let tx = self
            .db(token)?
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .storage()?;
        let entries = read(&tx)?;
        let mut events = list(&tx, &entries, None)?;
        if let Some(prev) = events
            .iter()
            .filter_map(|e| e.group.as_ref())
            .find(|v| v.operation == group.operation)
        {
            if prev != &group {
                return Err(ec::OPERATION_CONFLICT);
            }
            guard.check()?;
            return Ok(events);
        }
        let at = chrono::Utc::now().to_rfc3339();
        let start = events.len();
        let (action, expected, rows) = match &group.action {
            GroupAction::Undo { batch } => (
                "voidResult",
                1,
                entries
                    .iter()
                    .filter(|e| e.batch.as_ref() == Some(batch))
                    .cloned()
                    .collect::<Vec<_>>(),
            ),
            GroupAction::Merge {
                secondary,
                expected,
                ..
            }
            | GroupAction::Split {
                secondary,
                expected,
                ..
            } => {
                let row = events
                    .iter()
                    .rev()
                    .map(|e| &e.edit.row)
                    .chain(entries.iter())
                    .find(|e| &e.id == secondary)
                    .ok_or(ec::RECORD_REVISION_CONFLICT)?;
                (
                    if matches!(group.action, GroupAction::Merge { .. }) {
                        "voidResult"
                    } else {
                        "reinstate"
                    },
                    *expected,
                    vec![row.clone()],
                )
            }
        };
        if rows.is_empty() || rows.len() > 2000 {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        for row in rows {
            let edit = Edit {
                operation: id()?,
                expected,
                action: action.into(),
                reason: group.reason.clone(),
                row,
            };
            events.push(Event {
                edit,
                at: at.clone(),
                group: Some(group.clone()),
            });
        }
        validate(&events, &entries)?;
        for event in &events[start..] {
            insert(&tx, event)?;
        }
        guard.check()?;
        tx.commit().storage()?;
        guard.check()?;
        Ok(events)
    }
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
        if edit.action == "correct" {
            let old = events
                .iter()
                .rev()
                .map(|e| &e.edit.row)
                .chain(entries.iter())
                .find(|r| r.id == edit.row.id)
                .ok_or(ec::INPUT_INVALID)?;
            let new = &edit.row;
            if old.date != new.date
                || old.time != new.time
                || old.zone != new.zone
                || old.offset != new.offset
            {
                check_times(std::slice::from_ref(new))?;
            }
        }
        let at = tx
            .query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ','now')", [], |r| {
                r.get(0)
            })
            .storage()?;
        events.push(Event {
            edit,
            at,
            group: None,
        });
        validate(&events, &entries)?;
        insert(&tx, events.last().unwrap())?;
        guard.check()?;
        tx.commit().storage()?;
        guard.check()?;
        Ok(events)
    }
}
