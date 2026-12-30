use super::*;
use crate::error_codes as ec;
mod tcx;
#[cfg(all(test, feature = "sport-workbench-candidate"))]
mod transaction_tests;
pub use tcx::TcxRequest;

use std::collections::{HashMap, HashSet};
pub const SQL: &str = "BEGIN IMMEDIATE; CREATE TABLE activity_events(seq INTEGER PRIMARY KEY,payload TEXT NOT NULL); PRAGMA user_version=6; COMMIT;";

use super::sleep::Moment;
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Activity {
    kind: String,
    intensity: String,
    distance: String,
    steps: String,
    midnights: Vec<i32>,
    start: Moment,
    end: Moment,
    note: String,
}

impl Activity {
    fn range(&self) -> Result<(i64, i64)> {
        let start = self.start.minute()?;
        let end = self.end.minute()?;
        if end <= start
            || !matches!(
                self.kind.as_str(),
                "walk" | "run" | "cycle" | "swim" | "strength" | "other"
            )
            || !matches!(
                self.intensity.as_str(),
                "unknown" | "light" | "moderate" | "vigorous"
            )
            || self.steps.len() > 8
            || !self.steps.bytes().all(|v| v.is_ascii_digit())
            || self.note.chars().count() > 500
            || self.note.contains('\0')
        {
            return Err(ec::INPUT_INVALID);
        }
        let digits =
            |s: &str, max| !s.is_empty() && s.len() <= max && s.bytes().all(|v| v.is_ascii_digit());
        if !self.distance.is_empty() {
            let (whole, frac) = self
                .distance
                .split_once('.')
                .unwrap_or((&self.distance, "0"));
            if !digits(whole, 6) || !digits(frac, 3) {
                return Err(ec::INPUT_INVALID);
            }
        }
        let first = start + i64::from(self.start.offset);
        let last = end + i64::from(self.end.offset);
        let days = last.div_euclid(1440) - first.div_euclid(1440);
        if days != self.midnights.len() as i64 {
            return Err(ec::INPUT_INVALID);
        }
        let mut prior = start;
        for (index, offset) in self.midnights.iter().enumerate() {
            let cut = (first.div_euclid(1440) + index as i64 + 1) * 1440 - i64::from(*offset);
            if !(-840..=840).contains(offset) || cut <= prior || cut > end {
                return Err(ec::INPUT_INVALID);
            }
            prior = cut;
        }
        Ok((start, end))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivityChange {
    id: String,
    operation: String,
    expected: usize,
    action: String,
    row: Option<Activity>,
    reason: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivityEvent {
    edit: ActivityChange,
    at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tcx: Option<tcx::Source>,
}

impl ActivityEvent {
    pub(crate) fn context_revision(&self)->(&str,usize,&str,Option<&str>){
        let e=&self.edit;
        (&e.id,e.expected+1,&e.action,e.row.as_ref().map(|r|r.start.date.as_str()))
    }
}
fn validate(events: &[ActivityEvent]) -> Result<()> {
    let mut rows = HashMap::new();
    let mut histories: HashMap<&str, Vec<&ActivityEvent>> = HashMap::new();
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
        if edit.action.starts_with("tcx") {
            tcx::check(history, event, *row)?;
        } else if event.tcx.is_some() {
            return Err(ec::INPUT_INVALID);
        }
        if history
            .iter()
            .any(|e| e.edit.action == "tcxUndo" && e.edit.row.is_none())
        {
            return Err(ec::RECORD_STATE_CONFLICT);
        }
        history.push(event);
        match (edit.action.as_str(), *version, *active, &edit.row) {
            ("tcxAttach", 1.., true, Some(_)) => {}
            ("tcxUndo", 1.., true, None) => *active = false,
            ("tcxSelect" | "tcxUndo", 1.., true, Some(new)) => *row = Some(new),
            ("create" | "tcxImport", 0, false, Some(new)) | ("correct", 1.., true, Some(new)) => {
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
    tcx::unique(events)?;
    let mut intervals = rows
        .values()
        .filter(|(_, active, _)| *active)
        .map(|(_, _, row)| row.ok_or(ec::INPUT_INVALID)?.range())
        .collect::<Result<Vec<_>>>()?;
    intervals.sort_unstable();
    if intervals.windows(2).any(|w| w[0].1 > w[1].0) {
        return Err(ec::ACTIVITY_OVERLAP);
    }
    Ok(())
}

fn insert(db: &Connection, event: &ActivityEvent) -> Result<()> {
    db.execute(
        "INSERT INTO activity_events(payload) VALUES(?)",
        [serde_json::to_string(event).storage()?],
    )
    .storage()?;
    Ok(())
}
pub fn list(db: &Connection, copy: Option<&Connection>) -> Result<Vec<ActivityEvent>> {
    let version = db
        .query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
        .storage()?;
    if version < 6 {
        return Ok(Vec::new());
    }
    let mut stmt = db
        .prepare("SELECT payload FROM activity_events ORDER BY seq")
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

// Internal legacy journal kernel. The caller owns the IMMEDIATE transaction,
// its guard checks, and final commit. On any helper error, abort the enclosing
// write; a later insert in a TCX batch can fail after an earlier insert.
// No sport payloads or schema.
enum ManualWrite {
    Replay(Vec<ActivityEvent>),
    Appended(Vec<ActivityEvent>),
}

// Both callers read and validate the prefix from this transaction before planning.
// Validate the *whole batch* before any insert, not each TCX choice in isolation.
fn append_checked(tx: &rusqlite::Transaction<'_>, events: &[ActivityEvent], first_new: usize) -> Result<()> {
    validate(events)?;
    for event in events.get(first_new..).ok_or(ec::INPUT_INVALID)? {
        insert(tx, event)?;
    }
    Ok(())
}

fn manual_in_tx(tx: &rusqlite::Transaction<'_>, change: ActivityChange) -> Result<ManualWrite> {
    if change.action.starts_with("tcx") {
        return Err(ec::INPUT_INVALID);
    }
    let mut events = list(tx, None)?;
    if let Some(prior) = events.iter().find(|e| e.edit.operation == change.operation) {
        return if prior.edit == change {
            Ok(ManualWrite::Replay(events))
        } else {
            Err(ec::OPERATION_CONFLICT)
        };
    }
    let at = tx
        .query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ','now')", [], |r| r.get(0))
        .storage()?;
    let first_new = events.len();
    events.push(ActivityEvent { edit: change, at, tcx: None });
    append_checked(tx, &events, first_new)?;
    Ok(ManualWrite::Appended(events))
}

impl Vault {
    pub fn save_activity(
        &mut self,
        token: &str,
        change: ActivityChange,
    ) -> Result<Vec<ActivityEvent>> {
        if change.action.starts_with("tcx") {
            return Err(ec::INPUT_INVALID);
        }
        let guard = self.operation_guard(token)?;
        let tx = self
            .db(token)?
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .storage()?;
        let events = match manual_in_tx(&tx, change)? {
            ManualWrite::Replay(events) => {
                // Legacy exact replay returns after one guard check and no commit.
                guard.check()?;
                return Ok(events);
            }
            ManualWrite::Appended(events) => events,
        };
        guard.check()?;
        tx.commit().storage()?;
        guard.check()?;
        Ok(events)
    }
}


/// Native-only read projection for the ordinary exporter. The actual domain
/// validator authenticates state transitions and source-derived row payloads;
/// this read fold keeps only current effective values and provenance kind.
pub(super) struct ActivityExportView<'a>{
    pub(super) id:&'a str,
    pub(super) revision:usize,
    pub(super) kind:&'a str,
    pub(super) intensity:&'a str,
    pub(super) distance:&'a str,
    pub(super) steps:&'a str,
    pub(super) start:&'a Moment,
    pub(super) end:&'a Moment,
    pub(super) note:&'a str,
    pub(super) source_imported:bool,
    pub(super) minutes:i64,
    end_minute:i64,
}
pub(super) fn ordinary_export_records(events:&[ActivityEvent])->Result<Vec<ActivityExportView<'_>>>{
    validate(events)?;
    struct State<'a>{id:&'a str,version:usize,active:bool,row:Option<&'a Activity>,primary:Option<&'a ActivityEvent>}
    let mut order:Vec<State<'_>>=vec![];
    let mut positions:HashMap<&str,usize>=HashMap::new();
    let mut operations:HashMap<&str,&ActivityEvent>=HashMap::new();
    let mut before:HashMap<(&str,&str),Option<&ActivityEvent>>=HashMap::new();
    for event in events{
        let e=&event.edit;
        let index=*positions.entry(e.id.as_str()).or_insert_with(||{
            order.push(State{id:&e.id,version:0,active:false,row:None,primary:None});
            order.len()-1
        });
        let state=&mut order[index];
        if event.tcx.is_some(){before.entry((e.id.as_str(),e.reason.as_str())).or_insert(state.primary);}
        match e.action.as_str(){
            "tcxAttach"=>{},
            "tcxSelect"=>{
                let chosen=operations.get(e.reason.as_str()).copied().ok_or(ec::RECORD_STATE_CONFLICT)?;
                state.primary=Some(chosen);state.row=e.row.as_ref();
            },
            "tcxUndo"=>{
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
        result.push(ActivityExportView{id:state.id,revision:state.version,kind:&row.kind,
            intensity:&row.intensity,distance:&row.distance,steps:&row.steps,
            start:&row.start,end:&row.end,note:&row.note,
            source_imported:primary.tcx.is_some(),minutes:end-start,end_minute:end});
    }
    result.sort_by(|a,b|b.end.date.cmp(&a.end.date).then_with(||b.end_minute.cmp(&a.end_minute)).then_with(||a.id.cmp(b.id)));
    Ok(result)
}

// Test-only B3 readproof of actual validated legacy events, not a grant or a
// persisted SportRef. Undo removes a current selectable source, never history.
#[cfg(all(test,feature="sport-workbench-candidate"))]
pub(super) fn sport_legacy_history(events:&[ActivityEvent],target:&str,expected:usize)
    ->Result<(usize,bool,bool,usize,usize)> {
    validate(events)?;
    let history:Vec<_>=events.iter().filter(|e|e.edit.id==target).collect();
    if history.is_empty(){return Err(ec::RECORD_STATE_CONFLICT);}
    if history.len()!=expected{return Err(ec::RECORD_REVISION_CONFLICT);}
    let retired_batches:HashSet<_>=history.iter().filter(|e|e.edit.action=="tcxUndo")
        .map(|e|e.edit.reason.as_str()).collect();
    let mut live=0;
    let mut retired=0;
    for event in history.iter().filter(|e|e.tcx.is_some()){
        if retired_batches.contains(event.edit.reason.as_str()){retired+=1;}
        else{live+=1;}
    }
    let rows=ordinary_export_records(events)?;
    let active=rows.iter().find(|e|e.id==target);
    Ok((history.len(),active.is_some(),active.is_some_and(|e|e.source_imported),live,retired))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn activity_cross_midnight_overlap_lock_and_backup() -> Result<()> {
        let directory = std::env::temp_dir().join(format!("healthdesk-activity-{}", id()?));
        let result = (|| {
            let mut vault = Vault::new(directory.clone())?;
            let session = vault.unlock(None, "synthetic-password")?;
            let moment = |date: &str, time: &str, offset| Moment {
                date: date.into(),
                time: time.into(),
                offset,
                zone: "America/New_York".into(),
            };
            let activity = Activity {
                kind: "walk".into(),
                intensity: "light".into(),
                distance: "3.040".into(),
                steps: "6012".into(),
                midnights: vec![-300],
                start: moment("2026-03-07", "23:00", -300),
                end: moment("2026-03-08", "07:00", -240),
                note: "synthetic".into(),
            };
            assert_eq!(activity.range()?.1 - activity.range()?.0, 420);
            let mut invalid = activity.clone();
            invalid.steps = "-1".into();
            assert!(invalid.range().is_err());
            invalid = activity.clone();
            invalid.midnights.clear();
            assert!(invalid.range().is_err());
            let plan = id()?;
            let change = |key: &str, expected, action: &str, row| ActivityChange {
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
            let first = change(&plan, 0, "create", Some(activity.clone()));
            assert_eq!(
                vault.save_activity(&session.token, first.clone())?,
                vault.save_activity(&session.token, first)?
            );
            let duplicate = change(&id()?, 0, "create", Some(activity));
            assert_eq!(
                vault.save_activity(&session.token, duplicate).unwrap_err(),
                ec::ACTIVITY_OVERLAP
            );
            vault.save_activity(&session.token, change(&plan, 1, "voidResult", None))?;
            assert!(vault
                .save_activity(&session.token, change(&plan, 1, "reinstate", None))
                .is_err());
            let events =
                vault.save_activity(&session.token, change(&plan, 2, "reinstate", None))?;
            let file = vault.backup(&session.token, "synthetic-backup-pass")?;
            vault.lock();
            assert!(vault
                .save_activity(&session.token, change(&plan, 3, "voidResult", None))
                .is_err());
            let profile = vault.restore(&file, "synthetic-backup-pass", "synthetic-password")?;
            assert_eq!(
                vault
                    .unlock(Some(profile), "synthetic-password")?
                    .activities,
                events
            );
            Ok(())
        })();
        fs::remove_dir_all(directory).storage()?;
        result
    }
}
