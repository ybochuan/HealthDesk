use super::*;
use crate::error_codes as ec;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    file: String,
    index: usize,
    device: String,
    algorithm: String,
    id: String,
    kind: String,
    start: String,
    end: String,
    start_zone: String,
    end_zone: String,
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
pub enum SleepRequest {
    Import { choices: Vec<Choice> },
    Select { target: String, operation: String },
    Undo { batch: String },
}

fn endpoint(raw: &str, zone: &str) -> Result<Moment> {
    let dt =
        chrono::DateTime::parse_from_rfc3339(raw).map_err(|_| ec::IMPORT_SLEEP_CSV_TIME_INVALID)?;
    let suffix = if raw.ends_with('Z') {
        "Z".to_owned()
    } else {
        dt.format("%:z").to_string()
    };
    if raw != format!("{}{suffix}", dt.format("%Y-%m-%dT%H:%M:00"))
        || dt.timestamp().rem_euclid(60) != 0
        || raw.ends_with("-00:00")
        || zone.len() > 80
        || !zone
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"/_+-".contains(&c))
    {
        return Err(ec::IMPORT_SLEEP_CSV_TIME_INVALID);
    }
    Ok(Moment {
        date: dt.format("%Y-%m-%d").to_string(),
        time: dt.format("%H:%M").to_string(),
        offset: dt.offset().local_minus_utc() / 60,
        zone: if zone.is_empty() {
            suffix
        } else {
            format!("{zone} {suffix}")
        },
    })
}
impl Source {
    fn row(&self) -> Result<Sleep> {
        if self.file.contains(['/', '\\', ':'])
            || !self.file.to_ascii_lowercase().ends_with(".csv")
            || !(2..=2001).contains(&self.index)
            || [&self.file, &self.device, &self.algorithm, &self.id]
                .iter()
                .any(|s| {
                    s.trim().is_empty()
                        || s.trim() != s.as_str()
                        || s.chars().count() > 255
                        || s.chars().any(char::is_control)
                })
        {
            return Err(ec::IMPORT_SLEEP_CSV_INVALID);
        }
        let row = Sleep {
            kind: self.kind.clone(),
            start: endpoint(&self.start, &self.start_zone)?,
            end: endpoint(&self.end, &self.end_zone)?,
            note: String::new(),
        };
        row.range()?;
        Ok(row)
    }
}

fn removed(history: &[&SleepEvent], batch: &str) -> bool {
    history
        .iter()
        .any(|e| e.edit.action == "sleepUndo" && e.edit.reason == batch)
}
fn selected(history: &[&SleepEvent], operation: &str) -> Result<Sleep> {
    let chosen = history
        .iter()
        .find(|e| e.edit.operation == operation)
        .ok_or(ec::RECORD_STATE_CONFLICT)?;
    if chosen.source.is_some() {
        if removed(history, &chosen.edit.reason) {
            return Err(ec::RECORD_STATE_CONFLICT);
        }
    } else if history
        .iter()
        .rev()
        .find(|e| matches!(e.edit.action.as_str(), "create" | "correct"))
        .map(|e| e.edit.operation.as_str())
        != Some(operation)
    {
        return Err(ec::RECORD_STATE_CONFLICT);
    }
    chosen.edit.row.clone().ok_or(ec::INPUT_INVALID)
}
fn rollback(history: &[&SleepEvent], batch: &str) -> Result<Option<Sleep>> {
    let first = history
        .iter()
        .position(|e| e.source.is_some() && e.edit.reason == batch)
        .ok_or(ec::RECORD_STATE_CONFLICT)?;
    if removed(history, batch)
        || history[first..]
            .iter()
            .any(|e| match e.edit.action.as_str() {
                "sleepSelect" | "sleepUndo" => false,
                "sleepImport" | "sleepLink" => {
                    e.edit.reason != batch && !removed(history, &e.edit.reason)
                }
                _ => true,
            })
    {
        return Err(ec::IMPORT_SLEEP_CSV_UNDO_CONFLICT);
    }
    Ok(history[..first]
        .iter()
        .rev()
        .find(|e| e.edit.action != "sleepLink" && e.edit.row.is_some())
        .and_then(|e| e.edit.row.clone()))
}
pub(super) fn check(
    history: &[&SleepEvent],
    event: &SleepEvent,
    current: Option<&Sleep>,
) -> Result<()> {
    let edit = &event.edit;
    let expected = match (edit.action.as_str(), &event.source) {
        ("sleepImport" | "sleepLink", Some(source)) => {
            let row = source.row()?;
            if edit.action == "sleepLink" {
                let (a, b) = current.ok_or(ec::RECORD_STATE_CONFLICT)?.range()?;
                let (x, y) = row.range()?;
                if a >= y || x >= b {
                    return Err(ec::IMPORT_SLEEP_CSV_RANGE_MISMATCH);
                }
            }
            Some(row)
        }
        ("sleepSelect", None) => Some(selected(history, &edit.reason)?),
        ("sleepUndo", None) => rollback(history, &edit.reason)?,
        _ => return Err(ec::INPUT_INVALID),
    };
    if !is_id(&edit.reason) || edit.row != expected {
        return Err(ec::INPUT_INVALID);
    }
    Ok(())
}
pub(super) fn unique(events: &[SleepEvent]) -> Result<()> {
    let removed: HashSet<_> = events
        .iter()
        .filter(|e| e.edit.action == "sleepUndo")
        .map(|e| (&e.edit.id, &e.edit.reason))
        .collect();
    let mut keys = HashSet::new();
    for e in events {
        if let Some(s) = &e.source {
            if !removed.contains(&(&e.edit.id, &e.edit.reason))
                && !keys.insert((&s.device, &s.algorithm, &s.id))
            {
                return Err(ec::IMPORT_SLEEP_CSV_DUPLICATE);
            }
        }
    }
    Ok(())
}

impl Vault {
    pub fn change_sleep_sources(
        &mut self,
        token: &str,
        expected: usize,
        request: SleepRequest,
    ) -> Result<Vec<SleepEvent>> {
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
        let add = |events: &mut Vec<SleepEvent>,
                   target: String,
                   action: &str,
                   reason: String,
                   source: Option<Source>|
         -> Result<()> {
            let history: Vec<_> = events.iter().filter(|e| e.edit.id == target).collect();
            let row = match &source {
                Some(s) => Some(s.row()?),
                None if action == "sleepSelect" => Some(selected(&history, &reason)?),
                None => rollback(&history, &reason)?,
            };
            let edit = SleepChange {
                id: target,
                operation: id()?,
                expected: history.len(),
                action: action.into(),
                reason,
                row,
            };
            events.push(SleepEvent {
                edit,
                at: at.clone(),
                source,
            });
            Ok(())
        };
        match request {
            SleepRequest::Import { mut choices } => {
                if !(1..=100).contains(&choices.len()) {
                    return Err(ec::IMPORT_SLEEP_CSV_INVALID);
                }
                let batch = id()?;
                choices.sort_by_key(|c| c.attach);
                for c in choices {
                    add(
                        &mut events,
                        c.target,
                        if c.attach { "sleepLink" } else { "sleepImport" },
                        batch.clone(),
                        Some(c.source),
                    )?;
                }
            }
            SleepRequest::Select { target, operation } => {
                add(&mut events, target, "sleepSelect", operation, None)?
            }
            SleepRequest::Undo { batch } => {
                let ids: HashSet<_> = events
                    .iter()
                    .filter(|e| e.source.is_some() && e.edit.reason == batch)
                    .map(|e| e.edit.id.clone())
                    .collect();
                if ids.is_empty() {
                    return Err(ec::RECORD_STATE_CONFLICT);
                }
                for target in ids {
                    add(&mut events, target, "sleepUndo", batch.clone(), None)?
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
    fn sample(algorithm: &str, end: &str) -> Source {
        Source {
            file: "night.csv".into(),
            index: 2,
            device: "Watch A".into(),
            algorithm: algorithm.into(),
            id: "night-1".into(),
            kind: "night".into(),
            start: "2026-03-07T23:00:00-05:00".into(),
            end: end.into(),
            start_zone: "America/New_York".into(),
            end_zone: "America/New_York".into(),
        }
    }
    #[test]
    fn device_time_and_provenance_validation() -> Result<()> {
        let mut s = sample("v1", "2026-03-08T07:00:00-04:00");
        let (a, b) = s.row()?.range()?;
        assert_eq!(b - a, 420);
        for bad in [
            "2026-03-08T07:00:00",
            "2026-03-08T07:00:01Z",
            "2026-03-08T07:00:00-00:00",
            "2026-03-08T07:00:00+15:00",
        ] {
            s.end = bad.into();
            assert!(s.row().is_err());
        }
        s.end = "2026-03-08T07:00:00-04:00".into();
        s.file = "../profile.csv".into();
        assert!(s.row().is_err());
        Ok(())
    }
    #[test]
    fn linked_sleep_switch_void_restore_backup_and_undo() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("healthdesk-sources-{}", id()?));
        let result = (|| {
            let mut v = Vault::new(dir.clone())?;
            let pass = "synthetic-password";
            let token = v.unlock(None, pass)?.token;
            let target = id()?;
            let first = sample("v1", "2026-03-08T07:00:00-04:00");
            let mut second = sample("v2", "2026-03-08T06:30:00-04:00");
            second.kind = "nap".into();
            let choice = |source: Source, attach| Choice {
                target: target.clone(),
                attach,
                source,
            };
            let import = |items| SleepRequest::Import { choices: items };
            let events = v.change_sleep_sources(
                &token,
                0,
                import(vec![
                    choice(first.clone(), false),
                    choice(second.clone(), true),
                ]),
            )?;
            let night = |v: &mut Vault, token: &str| has_night(v.db(token)?, &target, "2026-03-08");
            assert!(night(&mut v, &token)?);
            let undo = || SleepRequest::Undo {
                batch: events[0].edit.reason.clone(),
            };
            let select = || SleepRequest::Select {
                target: target.clone(),
                operation: events[1].edit.operation.clone(),
            };
            assert_eq!(
                v.change_sleep_sources(&token, 1, select()).unwrap_err(),
                ec::RECORD_REVISION_CONFLICT
            );
            assert_eq!(
                v.change_sleep_sources(&token, 2, import(vec![choice(first.clone(), true)]))
                    .unwrap_err(),
                ec::IMPORT_SLEEP_CSV_DUPLICATE
            );
            let duplicate = Choice {
                target: id()?,
                attach: false,
                source: sample("v3", "2026-03-08T07:00:00-04:00"),
            };
            assert_eq!(
                v.change_sleep_sources(&token, 2, import(vec![duplicate]))
                    .unwrap_err(),
                ec::SLEEP_OVERLAP
            );
            let selected = v.change_sleep_sources(&token, 2, select())?;
            assert!(!night(&mut v, &token)?);
            assert_eq!(selected[2].edit.row, Some(second.row()?));
            let file = v.backup(&token, pass)?;
            v.lock();
            assert!(v.change_sleep_sources(&token, 3, undo()).is_err());
            let profile = v.restore(&file, pass, pass)?;
            let restored = v.unlock(Some(profile), pass)?;
            assert_eq!(selected, restored.sleeps);
            let removed = v.change_sleep_sources(&restored.token, 3, undo())?;
            assert_eq!(removed[3].edit.row, None);
            assert!(!night(&mut v, &restored.token)?);
            let target2 = id()?;
            let new = v.change_sleep_sources(
                &restored.token,
                4,
                import(vec![Choice {
                    target: target2.clone(),
                    attach: false,
                    source: first.clone(),
                }]),
            )?;
            for (expected, action) in [(1, "voidResult"), (2, "reinstate")] {
                v.save_sleep(
                    &restored.token,
                    SleepChange {
                        id: target2.clone(),
                        operation: id()?,
                        expected,
                        action: action.into(),
                        row: None,
                        reason: "review".into(),
                    },
                )?;
                assert_eq!(
                    has_night(v.db(&restored.token)?, &target2, "2026-03-08")?,
                    expected == 2
                );
            }
            assert_eq!(
                v.change_sleep_sources(
                    &restored.token,
                    7,
                    SleepRequest::Undo {
                        batch: new[4].edit.reason.clone()
                    }
                )
                .unwrap_err(),
                ec::IMPORT_SLEEP_CSV_UNDO_CONFLICT
            );
            Ok(())
        })();
        fs::remove_dir_all(dir).storage()?;
        result
    }
}
