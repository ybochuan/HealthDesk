use super::*;
use crate::error_codes as ec;
use chrono::DateTime;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Lap {
    start: String,
    seconds: String,
    metres: String,
    steps: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    hash: String,
    file: String,
    index: usize,
    device: String,
    id: String,
    sport: String,
    laps: Vec<Lap>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    target: String,
    attach: bool,
    source: Source,
}
#[derive(Deserialize)]
#[serde(tag = "action", deny_unknown_fields)]
pub enum TcxRequest {
    Import { choices: Vec<Choice> },
    Select { target: String, operation: String },
    Undo { batch: String },
}

// Parse the original decimal strings without converting through floating point.
fn nanos(s: &str) -> Result<i64> {
    let (a, b) = s.split_once('.').unwrap_or((s, "0"));
    if a.is_empty()
        || b.is_empty()
        || a.len() > 10
        || b.len() > 9
        || !a.bytes().chain(b.bytes()).all(|x| x.is_ascii_digit())
    {
        return Err(ec::IMPORT_TCX_INVALID);
    }
    format!("{a}{b:0<9}").parse().map_err(|_| ec::IMPORT_TCX_INVALID)
}
impl Source {
    fn normalized(&self) -> Result<Activity> {
        if self.hash.len() != 64
            || !self
                .hash
                .bytes()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
            || !(1..=100).contains(&self.index)
            || !(1..=500).contains(&self.laps.len())
            || self.file.contains(['/', '\\', ':'])
            || !self.file.to_ascii_lowercase().ends_with(".tcx")
            || [&self.file, &self.device, &self.id]
                .iter()
                .any(|s| s.chars().count() > 255 || s.chars().any(char::is_control))
        {
            return Err(ec::IMPORT_TCX_INVALID);
        }
        let kind = match self.sport.as_str() {
            "Running" => "run",
            "Biking" => "cycle",
            "Other" => "other",
            _ => return Err(ec::IMPORT_TCX_INVALID),
        };
        let first =
            DateTime::parse_from_rfc3339(&self.laps[0].start).map_err(|_| ec::IMPORT_TCX_TIME_INVALID)?;
        let offset = first.offset().local_minus_utc() / 60;
        let start = first.timestamp_millis();
        let mut end = start;
        let mut distance = Some(0i128);
        let mut steps = Some(0u64);
        for lap in &self.laps {
            let t = DateTime::parse_from_rfc3339(&lap.start)
                .map_err(|_| ec::IMPORT_TCX_TIME_INVALID)?;
            let ms = nanos(&lap.seconds)?
                .checked_add(500_000)
                .ok_or(ec::IMPORT_TCX_TIME_INVALID)?
                / 1_000_000;
            if lap.start.len() > 35
                || lap.start.ends_with("-00:00")
                || t.offset() != first.offset()
                || t.timestamp_millis() < end
                || ms == 0
            {
                return Err(ec::IMPORT_TCX_TIME_INVALID);
            }
            end = t.timestamp_millis() + ms;
            if end - start > 604800000 {
                return Err(ec::IMPORT_TCX_TIME_INVALID);
            }
            if lap.metres.is_empty() {
                distance = None
            } else {
                let value = nanos(&lap.metres)?;
                distance = distance.map(|d| d + i128::from(value));
            }
            if lap.steps.is_empty() {
                steps = None
            } else {
                if lap.steps.len() > 9 || !lap.steps.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(ec::IMPORT_TCX_INVALID);
                }
                let value = lap.steps.parse::<u64>().map_err(|_| ec::IMPORT_TCX_INVALID)?;
                steps = steps.map(|s| s + value);
            }
        }
        let moment = |minute: i64| -> Result<Moment> {
            let dt = DateTime::from_timestamp(minute * 60, 0)
                .ok_or(ec::IMPORT_TCX_TIME_INVALID)?
                .with_timezone(first.offset());
            Ok(Moment {
                date: dt.format("%Y-%m-%d").to_string(),
                time: dt.format("%H:%M").to_string(),
                offset,
                zone: dt.format("%:z").to_string(),
            })
        };
        let a = start.div_euclid(60000);
        let b = a + ((end - start + 30000) / 60000).max(1);
        let days =
            (b + i64::from(offset)).div_euclid(1440) - (a + i64::from(offset)).div_euclid(1440);
        let row = Activity {
            kind: kind.into(),
            intensity: "unknown".into(),
            note: String::new(),
            start: moment(a)?,
            end: moment(b)?,
            midnights: vec![offset; days as usize],
            distance: distance
                .map(|n| {
                    let m = (n + 500_000_000) / 1_000_000_000;
                    format!("{}.{:03}", m / 1000, m % 1000)
                })
                .unwrap_or_default(),
            steps: steps.map(|n| n.to_string()).unwrap_or_default(),
        };
        row.range()?;
        Ok(row)
    }
}

fn undone(history: &[&ActivityEvent], batch: &str) -> bool {
    history
        .iter()
        .any(|e| e.edit.action == "tcxUndo" && e.edit.reason == batch)
}
fn selectable(history: &[&ActivityEvent], operation: &str) -> Result<Activity> {
    let e = history
        .iter()
        .find(|e| e.edit.operation == operation)
        .ok_or(ec::RECORD_STATE_CONFLICT)?;
    match e.edit.action.as_str() {
        "tcxImport" | "tcxAttach" if !undone(history, &e.edit.reason) => {}
        "create" | "correct"
            if history
                .iter()
                .rev()
                .find(|x| matches!(x.edit.action.as_str(), "create" | "correct"))
                .map(|x| x.edit.operation.as_str())
                == Some(operation) => {}
        _ => return Err(ec::RECORD_STATE_CONFLICT),
    }
    e.edit.row.clone().ok_or(ec::INPUT_INVALID)
}

// Replay the state just before this batch. Later manual edits must never be overwritten.
fn rollback(history: &[&ActivityEvent], batch: &str) -> Result<Option<Activity>> {
    let first = history
        .iter()
        .position(|e| e.tcx.is_some() && e.edit.reason == batch)
        .ok_or(ec::RECORD_STATE_CONFLICT)?;
    if undone(history, batch)
        || history[first..]
            .iter()
            .any(|e| match e.edit.action.as_str() {
                "tcxSelect" | "tcxUndo" => false,
                "tcxImport" | "tcxAttach" => {
                    e.edit.reason != batch && !undone(history, &e.edit.reason)
                }
                _ => true,
            })
    {
        return Err(ec::IMPORT_TCX_UNDO_CONFLICT);
    }
    Ok(history[..first]
        .iter()
        .rev()
        .find(|e| e.edit.action != "tcxAttach" && e.edit.row.is_some())
        .and_then(|e| e.edit.row.clone()))
}

pub(super) fn check(
    history: &[&ActivityEvent],
    event: &ActivityEvent,
    current: Option<&Activity>,
) -> Result<()> {
    let edit = &event.edit;
    let expected = match (edit.action.as_str(), &event.tcx) {
        ("tcxImport" | "tcxAttach", Some(source)) => {
            let new = source.normalized()?;
            if edit.action == "tcxAttach" {
                let (a, b) = current.ok_or(ec::RECORD_STATE_CONFLICT)?.range()?;
                let (x, y) = new.range()?;
                if a >= y || x >= b {
                    return Err(ec::IMPORT_TCX_RANGE_MISMATCH);
                }
            }
            Some(new)
        }
        ("tcxSelect", None) => Some(selectable(history, &edit.reason)?),
        ("tcxUndo", None) => rollback(history, &edit.reason)?,
        _ => return Err(ec::INPUT_INVALID),
    };
    if !is_id(&edit.reason) || expected != edit.row {
        return Err(ec::INPUT_INVALID);
    }
    Ok(())
}

pub(super) fn unique(events: &[ActivityEvent]) -> Result<()> {
    let removed: HashSet<_> = events
        .iter()
        .filter(|e| e.edit.action == "tcxUndo")
        .map(|e| (&e.edit.id, &e.edit.reason))
        .collect();
    let mut keys = HashSet::new();
    let mut sources = HashSet::new();
    for e in events {
        if let Some(s) = &e.tcx {
            if removed.contains(&(&e.edit.id, &e.edit.reason)) {
                continue;
            }
            if !keys.insert((&s.hash, s.index))
                || !sources.insert((&s.device, &s.id, &s.sport, &s.laps))
            {
                return Err(ec::IMPORT_TCX_DUPLICATE);
            }
        }
    }
    Ok(())
}

impl Vault {
    pub fn change_tcx(
        &mut self,
        token: &str,
        expected: usize,
        request: TcxRequest,
    ) -> Result<Vec<ActivityEvent>> {
        let guard = self.operation_guard(token)?;
        let tx = self
            .db(token)?
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .storage()?;
        let mut events = list(&tx, None)?;
        if events.len() != expected {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        let at = chrono::Utc::now().to_rfc3339();
        let add = |events: &mut Vec<ActivityEvent>,
                   target: String,
                   action: &str,
                   reason: String,
                   source: Option<Source>|
         -> Result<()> {
            let history: Vec<_> = events.iter().filter(|e| e.edit.id == target).collect();
            let row = match &source {
                Some(s) => Some(s.normalized()?),
                None if action == "tcxSelect" => Some(selectable(&history, &reason)?),
                None => rollback(&history, &reason)?,
            };
            let edit = ActivityChange {
                id: target,
                operation: id()?,
                expected: history.len(),
                action: action.into(),
                row,
                reason,
            };
            events.push(ActivityEvent {
                edit,
                at: at.clone(),
                tcx: source,
            });
            Ok(())
        };
        match request {
            TcxRequest::Import { mut choices } => {
                if !(1..=100).contains(&choices.len()) {
                    return Err(ec::INPUT_INVALID);
                }
                let batch = id()?;
                choices.sort_by_key(|c| c.attach);
                for c in choices {
                    add(
                        &mut events,
                        c.target,
                        if c.attach { "tcxAttach" } else { "tcxImport" },
                        batch.clone(),
                        Some(c.source),
                    )?;
                }
            }
            TcxRequest::Select { target, operation } => {
                add(&mut events, target, "tcxSelect", operation, None)?
            }
            TcxRequest::Undo { batch } => {
                let ids: HashSet<_> = events
                    .iter()
                    .filter(|e| e.tcx.is_some() && e.edit.reason == batch)
                    .map(|e| e.edit.id.clone())
                    .collect();
                if ids.is_empty() {
                    return Err(ec::RECORD_STATE_CONFLICT);
                }
                for target in ids {
                    add(&mut events, target, "tcxUndo", batch.clone(), None)?
                }
            }
        }
        validate(&events)?;
        for event in &events[expected..] {
            insert(&tx, event)?
        }
        guard.check()?;
        tx.commit().storage()?;
        guard.check()?;
        Ok(events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn source(device: &str, hash: &str, start: &str) -> Source {
        Source {
            hash: hash.repeat(64),
            file: "week.tcx".into(),
            index: 1,
            device: device.into(),
            id: start.into(),
            sport: "Running".into(),
            laps: vec![Lap {
                start: start.into(),
                seconds: "900.100".into(),
                metres: "2200.030".into(),
                steps: String::new(),
            }],
        }
    }
    #[test]
    fn source_precision_and_bounds() -> Result<()> {
        let mut s = source("A", "a", "2026-12-20T23:50:00+08:00");
        let row = s.normalized()?;
        assert_eq!(row.distance, "2.200");
        assert_eq!(row.end.time, "00:05");
        assert_eq!(row.midnights, vec![480]);
        assert_eq!(row.steps, "");
        s.laps[0].seconds = "-1".into();
        assert!(s.normalized().is_err());
        s.laps[0].seconds = "9".into();
        s.file = "../week.tcx".into();
        assert!(s.normalized().is_err());
        Ok(())
    }
    #[test]
    fn import_switch_restore_undo_and_conflicts() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("healthdesk-tcx-{}", id()?));
        let result = (|| {
            let mut v = Vault::new(dir.clone())?;
            let pass = "synthetic-password";
            let token = v.unlock(None, pass)?.token;
            let key = id()?;
            let a = source("A", "a", "2026-12-20T23:50:00+08:00");
            let b = source("B", "b", "2026-12-20T15:51:00Z");
            let import = |source: Source, attach| Choice {
                target: key.clone(),
                attach,
                source,
            };
            let batch = || TcxRequest::Import {
                choices: vec![import(a.clone(), false), import(b.clone(), true)],
            };
            let events = v.change_tcx(&token, 0, batch())?;
            let undo = || TcxRequest::Undo {
                batch: events[0].edit.reason.clone(),
            };
            assert_eq!(
                v.change_tcx(&token, 0, batch()).unwrap_err(),
                ec::RECORD_REVISION_CONFLICT
            );
            let other = source("C", "c", "2026-12-21T12:00:00Z");
            let duplicate = TcxRequest::Import {
                choices: vec![
                    Choice {
                        target: id()?,
                        attach: false,
                        source: other,
                    },
                    import(a.clone(), true),
                ],
            };
            assert_eq!(
                v.change_tcx(&token, 2, duplicate).unwrap_err(),
                ec::IMPORT_TCX_DUPLICATE
            );
            let select = TcxRequest::Select {
                target: key.clone(),
                operation: events[1].edit.operation.clone(),
            };
            let selected = v.change_tcx(&token, 2, select)?;
            assert_eq!(selected[2].edit.row, Some(b.normalized()?));
            let backup = v.backup(&token, pass)?;
            v.lock();
            assert!(v.change_tcx(&token, 3, undo()).is_err());
            let restored = v.restore(&backup, pass, pass)?;
            let session = v.unlock(Some(restored), pass)?;
            assert_eq!(session.activities, selected);
            let token = session.token;
            let removed = v.change_tcx(&token, 3, undo())?;
            assert_eq!(removed[3].edit.row, None);
            let second = id()?;
            let new = v.change_tcx(
                &token,
                4,
                TcxRequest::Import {
                    choices: vec![Choice {
                        target: second.clone(),
                        attach: false,
                        source: a.clone(),
                    }],
                },
            )?;
            let mut row = a.normalized()?;
            row.note = "manual".into();
            let edit = ActivityChange {
                id: second,
                operation: id()?,
                expected: 1,
                action: "correct".into(),
                reason: "review".into(),
                row: Some(row),
            };
            v.save_activity(&token, edit)?;
            assert_eq!(
                v.change_tcx(
                    &token,
                    6,
                    TcxRequest::Undo {
                        batch: new[4].edit.reason.clone()
                    }
                )
                .unwrap_err(),
                ec::IMPORT_TCX_UNDO_CONFLICT
            );
            assert_eq!(list(v.db(&token)?, None)?.len(), 6);
            // A later batch may be removed without overwriting the prior manual revision.
            let target = new[4].edit.id.clone();
            let linked = v.change_tcx(
                &token,
                6,
                TcxRequest::Import {
                    choices: vec![Choice {
                        target: target.clone(),
                        attach: true,
                        source: b.clone(),
                    }],
                },
            )?;
            v.change_tcx(
                &token,
                7,
                TcxRequest::Select {
                    target,
                    operation: linked[6].edit.operation.clone(),
                },
            )?;
            let after = v.change_tcx(
                &token,
                8,
                TcxRequest::Undo {
                    batch: linked[6].edit.reason.clone(),
                },
            )?;
            assert_eq!(after[8].edit.row, after[5].edit.row);
            let mut corrupt = after.clone();
            corrupt[6].tcx.as_mut().unwrap().laps[0].seconds = "1800".into();
            assert!(validate(&corrupt).is_err());
            Ok(())
        })();
        fs::remove_dir_all(dir).storage()?;
        result
    }
}
