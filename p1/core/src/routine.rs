use super::*;
use crate::error_codes as ec;
use std::collections::HashSet;

pub const SQL: &str = "BEGIN IMMEDIATE; CREATE TABLE routine_events(seq INTEGER PRIMARY KEY,payload TEXT NOT NULL); PRAGMA user_version=7; COMMIT;";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    bed: String,
    wake: String,
    window: u16,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
enum Rule {
    Plan {
        weekday: Option<Target>,
        weekend: Option<Target>,
    },
    Select {
        record: String,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoutineChange {
    operation: String,
    expected: usize,
    date: String,
    rule: Rule,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoutineEvent {
    edit: RoutineChange,
    at: String,
}

// As in routine.ts, the effective date and weekday belong to the wake date.
pub(super) fn reminder_times(events: &[RoutineEvent], today: NaiveDate, days: u64)
    -> Vec<(NaiveDate, &'static str, String, NaiveDate)>
{
    use chrono::{Datelike, Days, Weekday};
    let mut plans = std::collections::BTreeMap::new();
    for event in events {
        if let Rule::Plan { weekday, weekend } = &event.edit.rule {
            plans.insert(event.edit.date.as_str(), (weekday, weekend));
        }
    }
    let mut times = Vec::new();
    // The final evening may belong to the next day's plan.
    for offset in 0..=days {
        let Some(date) = today.checked_add_days(Days::new(offset)) else { break };
        let day = date.to_string();
        let Some((_, (weekday, weekend))) = plans.range(..=day.as_str()).next_back() else { continue };
        let target = match date.weekday() {
            Weekday::Sat | Weekday::Sun => weekend,
            _ => weekday,
        };
        let Some(target) = target else { continue };
        if offset < days {
            times.push((date, "wake", target.wake.clone(), date));
        }
        if target.bed > target.wake {
            if offset > 0 {
                times.push((date.pred_opt().unwrap(), "bed", target.bed.clone(), date));
            }
        } else if offset < days {
            times.push((date, "bed", target.bed.clone(), date));
        }
    }
    times
}

fn validate(events: &[RoutineEvent]) -> Result<()> {
    let mut ids = HashSet::new();
    for (version, e) in events.iter().enumerate() {
        let c = &e.edit;
        if c.expected != version {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        if !is_id(&c.operation)
            || !ids.insert(&c.operation)
            || chrono::DateTime::parse_from_rfc3339(&e.at).is_err()
            || chrono::NaiveDate::parse_from_str(&c.date, "%Y-%m-%d")
                .map_err(|_| ec::INPUT_INVALID)?
                .to_string()
                != c.date
        {
            return Err(ec::INPUT_INVALID);
        }
        match &c.rule {
            Rule::Select { record } => {
                if !is_id(record) {
                    return Err(ec::INPUT_INVALID);
                }
            }
            Rule::Plan { weekday, weekend } => {
                for target in [weekday, weekend].into_iter().flatten() {
                    if target.window > 720 || target.bed == target.wake {
                        return Err(ec::INPUT_INVALID);
                    }
                    for s in [&target.bed, &target.wake] {
                        if chrono::NaiveTime::parse_from_str(s, "%H:%M")
                            .map_err(|_| ec::INPUT_INVALID)?
                            .format("%H:%M")
                            .to_string()
                            != *s
                        {
                            return Err(ec::INPUT_INVALID);
                        }
                    }
                }
            }
        }
    }
    Ok(())
}
fn insert(db: &Connection, event: &RoutineEvent) -> Result<()> {
    db.execute(
        "INSERT INTO routine_events(payload) VALUES(?)",
        [serde_json::to_string(event).storage()?],
    )
    .storage()?;
    Ok(())
}
pub fn list(db: &Connection, copy: Option<&Connection>) -> Result<Vec<RoutineEvent>> {
    let version = db
        .query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
        .storage()?;
    if version < 7 {
        return Ok(Vec::new());
    }
    let mut stmt = db
        .prepare("SELECT payload FROM routine_events ORDER BY seq")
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
    pub fn save_routine(
        &mut self,
        token: &str,
        change: RoutineChange,
    ) -> Result<Vec<RoutineEvent>> {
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
        if let Rule::Select { record } = &change.rule {
            if !sleep::has_night(&tx, record, &change.date)? {
                return Err(ec::RECORD_STATE_CONFLICT);
            }
        }
        let at = tx
            .query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ','now')", [], |r| {
                r.get(0)
            })
            .storage()?;
        events.push(RoutineEvent { edit: change, at });
        validate(&events)?;
        insert(&tx, events.last().ok_or(ec::INPUT_INVALID)?)?;
        guard.check()?;
        tx.commit().storage()?;
        guard.check()?;
        Ok(events)
    }
}


/// Daily routine candidates derived from the validated plan and currently
/// selected active night; the exporter binds all three source revisions.
pub(super) struct RoutineExportView<'a>{
    pub(super) day:&'a str,
    pub(super) plan_operation:&'a str,
    pub(super) plan_revision:usize,
    pub(super) selection:Option<(&'a str,usize)>,
    pub(super) source_index:usize,
    pub(super) bed:&'a str,
    pub(super) wake:&'a str,
    pub(super) window:u16,
    pub(super) within:bool,
}
pub(super) fn ordinary_export_records<'a>(events:&'a [RoutineEvent],sleeps:&[sleep::SleepExportView<'a>])->Result<Vec<RoutineExportView<'a>>>{
    use chrono::{Datelike,Timelike,Weekday};
    use std::collections::BTreeMap;
    validate(events)?;
    let mut plans=BTreeMap::new();
    let mut picks=BTreeMap::new();
    for e in events {
        match &e.edit.rule{
            Rule::Plan{..}=>{plans.insert(e.edit.date.as_str(),e);}
            Rule::Select{..}=>{picks.insert(e.edit.date.as_str(),e);}
        }
    }
    let mut nights:BTreeMap<&str,Vec<usize>>=BTreeMap::new();
    for (i,s) in sleeps.iter().enumerate(){
        if s.kind=="night"{nights.entry(s.end.date.as_str()).or_default().push(i);}
    }
    let day=|d:&str|NaiveDate::parse_from_str(d,"%Y-%m-%d").map_err(|_|ec::INPUT_INVALID);
    let clock=|t:&str|chrono::NaiveTime::parse_from_str(t,"%H:%M").map(|t|i64::from(t.hour())*60+i64::from(t.minute())).map_err(|_|ec::INPUT_INVALID);
    let mut out=vec![];
    for (date,options) in nights.into_iter().rev(){
        let Some((_,p))=plans.range(..=date).next_back()else{continue};
        let Rule::Plan{weekday,weekend}=&p.edit.rule else{return Err(ec::INPUT_INVALID)};
        let d=day(date)?;
        let t=match d.weekday(){Weekday::Sat|Weekday::Sun=>weekend, _=>weekday};
        let Some(t)=t.as_ref()else{continue};
        let pick=picks.get(date).copied();
        let (source_index,selection)=if let Some(pick)=pick{
            let Rule::Select{record}=&pick.edit.rule else{return Err(ec::INPUT_INVALID)};
            let Some(i)=options.iter().copied().find(|i|sleeps[*i].id==record)else{continue};
            (i,Some((pick.edit.operation.as_str(),pick.edit.expected+1)))
        }else if options.len()==1{(options[0],None)}else{continue};
        let s=&sleeps[source_index];
        let bed=clock(&t.bed)?;let wake=clock(&t.wake)?;
        // Target deviation uses recorded wall days and scheduled wall times,
        // not current timezone or today's clock. Duration is a separate fact.
        let bed_delta=day(&s.start.date)?.signed_duration_since(d).num_days()*1440+clock(&s.start.time)?-bed+if bed>wake{1440}else{0};
        let wake_delta=clock(&s.end.time)?-wake;
        out.push(RoutineExportView{day:&s.end.date,plan_operation:&p.edit.operation,plan_revision:p.edit.expected+1,
            selection,source_index,bed:&t.bed,wake:&t.wake,window:t.window,
            within:bed_delta.abs().max(wake_delta.abs())<=i64::from(t.window)});
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn routine_versions_lock_backup() -> Result<()> {
        let directory = std::env::temp_dir().join(format!("healthdesk-routine-{}", id()?));
        let result = (|| {
            let mut v = Vault::new(directory.clone())?;
            let s = v.unlock(None, "synthetic-password")?;
            let make = |bed: &str, expected| RoutineChange {
                operation: id().unwrap(),
                expected,
                date: "2026-12-19".into(),
                rule: Rule::Plan {
                    weekday: Some(Target {
                        bed: bed.into(),
                        wake: "07:00".into(),
                        window: 30,
                    }),
                    weekend: None,
                },
            };
            assert!(v.save_routine(&s.token, make("25:00", 0)).is_err());
            let first = make("23:30", 0);
            let events = v.save_routine(&s.token, first.clone())?;
            assert_eq!(events, v.save_routine(&s.token, first)?);
            assert!(v.save_routine(&s.token, make("22:30", 0)).is_err());
            let mut missing = make("23:00", 1);
            missing.rule = Rule::Select { record: id()? };
            assert!(v.save_routine(&s.token, missing).is_err());
            let file = v.backup(&s.token, "synthetic-backup-pass")?;
            v.lock();
            assert!(v.save_routine(&s.token, make("22:30", 1)).is_err());
            let profile = v.restore(&file, "synthetic-backup-pass", "synthetic-password")?;
            assert_eq!(
                v.unlock(Some(profile), "synthetic-password")?.routines,
                events
            );
            Ok(())
        })();
        fs::remove_dir_all(directory).storage()?;
        result
    }
}
