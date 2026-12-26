use super::*;
use crate::error_codes as ec;
mod sources;
use chrono::NaiveDateTime;
pub use sources::SleepRequest;
use std::collections::{HashMap, HashSet};
pub const SQL: &str = "BEGIN IMMEDIATE; CREATE TABLE sleep_events(seq INTEGER PRIMARY KEY,payload TEXT NOT NULL); PRAGMA user_version=5; COMMIT;";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Moment {
    pub(super) date: String,
    pub(super) time: String,
    pub(super) offset: i32,
    pub(super) zone: String,
}

impl Moment {
    pub(super) fn minute(&self) -> Result<i64> {
        if self.zone.is_empty()
            || self.zone.len() > 96
            || self.zone.chars().any(char::is_control)
            || !(-840..=840).contains(&self.offset)
        {
            return Err(ec::INPUT_INVALID);
        }
        let local = format!("{} {}", self.date, self.time);
        let value = NaiveDateTime::parse_from_str(&local, "%Y-%m-%d %H:%M")
            .map_err(|_| ec::INPUT_INVALID)?;
        if value.format("%Y-%m-%d %H:%M").to_string() != local {
            return Err(ec::INPUT_INVALID);
        }
        Ok(value.and_utc().timestamp() / 60 - i64::from(self.offset))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sleep {
    kind: String,
    start: Moment,
    end: Moment,
    note: String,
}

impl Sleep {
    fn range(&self) -> Result<(i64, i64)> {
        let start = self.start.minute()?;
        let end = self.end.minute()?;
        if end <= start
            || !matches!(self.kind.as_str(), "night" | "nap")
            || self.note.chars().count() > 500
            || self.note.contains('\0')
        {
            return Err(ec::INPUT_INVALID);
        }
        Ok((start, end))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SleepChange {
    id: String,
    operation: String,
    expected: usize,
    action: String,
    row: Option<Sleep>,
    reason: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SleepEvent {
    edit: SleepChange,
    at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    source: Option<sources::Source>,
}

impl SleepEvent {
    pub(crate) fn context_revision(&self)->(&str,usize,&str,Option<&str>){
        let e=&self.edit;
        (&e.id,e.expected+1,&e.action,e.row.as_ref().map(|r|r.end.date.as_str()))
    }
}
fn validate(events: &[SleepEvent]) -> Result<()> {
    let mut rows = HashMap::new();
    let mut histories: HashMap<&str, Vec<&SleepEvent>> = HashMap::new();
    let mut operations = HashSet::new();
    for event in events {
        let edit = &event.edit;
        if !is_id(&edit.id)
            || !is_id(&edit.operation)
            || !operations.insert(&edit.operation)
            || chrono::DateTime::parse_from_rfc3339(&event.at).is_err()
        {
            return Err(ec::INPUT_INVALID);
        }
        if edit.reason.chars().count() > 200
            || edit.reason.chars().any(char::is_control)
            || (edit.action != "create" && edit.reason.trim().is_empty())
            || (edit.action == "create" && !edit.reason.is_empty())
        {
            return Err(ec::INPUT_INVALID);
        }
        let (version, active, row) = rows.entry(&edit.id).or_insert((0usize, false, None));
        if edit.expected != *version {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        let history = histories.entry(&edit.id).or_default();
        if edit.action.starts_with("sleep") {
            sources::check(history, event, *row)?;
        } else if event.source.is_some() {
            return Err(ec::INPUT_INVALID);
        }
        if history
            .last()
            .is_some_and(|e| e.edit.action == "sleepUndo" && e.edit.row.is_none())
        {
            return Err(ec::RECORD_STATE_CONFLICT);
        }
        history.push(event);
        match (edit.action.as_str(), *version, *active, &edit.row) {
            ("sleepLink", 1.., true, Some(_)) => {}
            ("sleepUndo", 1.., true, None) => *active = false,
            ("sleepSelect" | "sleepUndo", 1.., true, Some(new)) => *row = Some(new),
            ("create" | "sleepImport", 0, false, Some(new)) | ("correct", 1.., true, Some(new)) => {
                new.range()?;
                if *row == Some(new) {
                    return Err(ec::INPUT_INVALID);
                }
                *row = Some(new);
                *active = true;
            }
            ("voidResult", 1.., true, None) => *active = false,
            ("reinstate", 1.., false, None) => *active = true,
            _ => return Err(ec::RECORD_STATE_CONFLICT),
        }
        *version += 1;
    }
    sources::unique(events)?;
    let mut intervals = rows
        .values()
        .filter(|(_, active, _)| *active)
        .map(|(_, _, row)| row.ok_or(ec::INPUT_INVALID)?.range())
        .collect::<Result<Vec<_>>>()?;
    intervals.sort_unstable();
    if intervals.windows(2).any(|w| w[0].1 > w[1].0) {
        return Err(ec::SLEEP_OVERLAP);
    }
    Ok(())
}

fn insert(db: &Connection, event: &SleepEvent) -> Result<()> {
    db.execute(
        "INSERT INTO sleep_events(payload) VALUES(?)",
        [serde_json::to_string(event).storage()?],
    )
    .storage()?;
    Ok(())
}
pub fn list(db: &Connection, copy: Option<&Connection>) -> Result<Vec<SleepEvent>> {
    let version = db
        .query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
        .storage()?;
    if version < 5 {
        return Ok(Vec::new());
    }
    let mut stmt = db
        .prepare("SELECT payload FROM sleep_events ORDER BY seq")
        .storage()?;
    let mut rows = stmt.query([]).storage()?;
    let mut events = Vec::new();
    while let Some(row) = rows.next().storage()? {
        let raw: String = row.get(0).storage()?;
        events.push(serde_json::from_str(&raw).map_err(|_| ec::INPUT_INVALID)?);
    }
    validate(&events)?;
    if let Some(target) = copy {
        for event in &events {
            insert(target, event)?;
        }
    }
    Ok(events)
}

impl Vault {
    pub fn save_sleep(&mut self, token: &str, change: SleepChange) -> Result<Vec<SleepEvent>> {
        if change.action.starts_with("sleep") {
            return Err(ec::INPUT_INVALID);
        }
        let guard = self.operation_guard(token)?;
        let tx = self
            .db(token)?
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .storage()?;
        let mut events = list(&tx, None)?;
        if let Some(prior) = events.iter().find(|e| e.edit.operation == change.operation) {
            return if prior.edit == change {
                guard.check()?;
                Ok(events)
            } else {
                Err(ec::OPERATION_CONFLICT)
            };
        }
        let at = tx
            .query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ','now')", [], |r| {
                r.get(0)
            })
            .storage()?;
        events.push(SleepEvent {
            edit: change,
            at,
            source: None,
        });
        validate(&events)?;
        insert(&tx, events.last().ok_or(ec::INPUT_INVALID)?)?;
        guard.check()?;
        tx.commit().storage()?;
        guard.check()?;
        Ok(events)
    }
}

pub(super) fn has_night(db: &Connection, id: &str, date: &str) -> Result<bool> {
    let mut row = None;
    let mut active = false;
    for event in list(db, None)? {
        if event.edit.id == id && event.edit.action != "sleepLink" {
            active = event.edit.action != "voidResult"
                && !(event.edit.action == "sleepUndo" && event.edit.row.is_none());
            if event.edit.row.is_some() {
                row = event.edit.row;
            }
        }
    }
    Ok(active && row.is_some_and(|r| r.kind == "night" && r.end.date == date))
}


/// Native-only read projection for the ordinary exporter. The actual domain
/// validator authenticates state transitions and source-derived row payloads;
/// this read fold keeps only current effective values and provenance kind.
pub(super) struct SleepExportView<'a>{
    pub(super) id:&'a str,
    pub(super) revision:usize,
    pub(super) kind:&'a str,
    pub(super) start:&'a Moment,
    pub(super) end:&'a Moment,
    pub(super) note:&'a str,
    pub(super) source_imported:bool,
    pub(super) minutes:i64,
    end_minute:i64,
}
pub(super) fn ordinary_export_records(events:&[SleepEvent])->Result<Vec<SleepExportView<'_>>>{
    validate(events)?;
    struct State<'a>{id:&'a str,version:usize,active:bool,row:Option<&'a Sleep>,primary:Option<&'a SleepEvent>}
    let mut order:Vec<State<'_>>=vec![];
    let mut positions:HashMap<&str,usize>=HashMap::new();
    let mut operations:HashMap<&str,&SleepEvent>=HashMap::new();
    let mut before:HashMap<(&str,&str),Option<&SleepEvent>>=HashMap::new();
    for event in events{
        let e=&event.edit;
        let index=*positions.entry(e.id.as_str()).or_insert_with(||{
            order.push(State{id:&e.id,version:0,active:false,row:None,primary:None});
            order.len()-1
        });
        let state=&mut order[index];
        if event.source.is_some(){before.entry((e.id.as_str(),e.reason.as_str())).or_insert(state.primary);}
        match e.action.as_str(){
            "sleepLink"=>{},
            "sleepSelect"=>{
                let chosen=operations.get(e.reason.as_str()).copied().ok_or(ec::RECORD_STATE_CONFLICT)?;
                state.primary=Some(chosen);state.row=e.row.as_ref();
            },
            "sleepUndo"=>{
                state.row=e.row.as_ref();
                state.primary=before.get(&(e.id.as_str(),e.reason.as_str())).copied().flatten();
                if state.row.is_none(){state.active=false;}
            },
            "voidResult"=>state.active=false,
            "reinstate"=>state.active=true,
            _=>{state.row=e.row.as_ref();state.primary=Some(event);state.active=true;}
        }
        state.version=e.expected+1;
        operations.insert(&e.operation,event);
    }
    let mut result=Vec::new();
    for state in order.into_iter().filter(|s|s.active){
        let row=state.row.ok_or(ec::RECORD_STATE_CONFLICT)?;
        let primary=state.primary.ok_or(ec::RECORD_STATE_CONFLICT)?;
        // Source select/undo records are generated and validated natively; the
        // lineage event must represent the same effective row, not a file label guess.
        if primary.edit.row.as_ref()!=Some(row){return Err(ec::RECORD_STATE_CONFLICT)}
        let (start,end)=row.range()?;
        result.push(SleepExportView{id:state.id,revision:state.version,kind:&row.kind,
            start:&row.start,end:&row.end,note:&row.note,
            source_imported:primary.source.is_some(),minutes:end-start,end_minute:end});
    }
    result.sort_by(|a,b|b.end.date.cmp(&a.end.date).then_with(||b.end_minute.cmp(&a.end_minute)).then_with(||a.id.cmp(b.id)));
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sleep_cross_midnight_overlap_lock_and_backup() -> Result<()> {
        let directory = std::env::temp_dir().join(format!("healthdesk-sleep-{}", id()?));
        let result = (|| {
            let mut vault = Vault::new(directory.clone())?;
            let session = vault.unlock(None, "synthetic-password")?;
            let moment = |date: &str, time: &str, offset| Moment {
                date: date.into(),
                time: time.into(),
                offset,
                zone: "America/New_York".into(),
            };
            let sleep = Sleep {
                kind: "night".into(),
                start: moment("2026-03-07", "23:00", -300),
                end: moment("2026-03-08", "07:00", -240),
                note: "synthetic".into(),
            };
            assert_eq!(sleep.range()?.1 - sleep.range()?.0, 420);
            let plan = id()?;
            let change = |key: &str, expected, action: &str, row| SleepChange {
                id: key.into(),
                operation: id().unwrap(),
                expected,
                action: action.into(),
                row,
                reason: if expected == 0 {
                    String::new()
                } else {
                    "synthetic".into()
                },
            };
            let first = change(&plan, 0, "create", Some(sleep.clone()));
            assert_eq!(
                vault.save_sleep(&session.token, first.clone())?,
                vault.save_sleep(&session.token, first)?
            );
            let duplicate = change(&id()?, 0, "create", Some(sleep));
            assert_eq!(
                vault.save_sleep(&session.token, duplicate).unwrap_err(),
                ec::SLEEP_OVERLAP
            );
            vault.save_sleep(&session.token, change(&plan, 1, "voidResult", None))?;
            assert!(vault
                .save_sleep(&session.token, change(&plan, 1, "reinstate", None))
                .is_err());
            let events = vault.save_sleep(&session.token, change(&plan, 2, "reinstate", None))?;
            let file = vault.backup(&session.token, "synthetic-backup-pass")?;
            vault.lock();
            assert!(vault
                .save_sleep(&session.token, change(&plan, 3, "voidResult", None))
                .is_err());
            let profile = vault.restore(&file, "synthetic-backup-pass", "synthetic-password")?;
            assert_eq!(
                vault.unlock(Some(profile), "synthetic-password")?.sleeps,
                events
            );
            Ok(())
        })();
        fs::remove_dir_all(directory).storage()?;
        result
    }
}
