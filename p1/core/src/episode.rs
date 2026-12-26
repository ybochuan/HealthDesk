use super::*;
use crate::error_codes as ec;
use std::collections::{HashMap, HashSet};
pub const SQL:&str="BEGIN IMMEDIATE; CREATE TABLE episode_events(seq INTEGER PRIMARY KEY,payload TEXT NOT NULL); PRAGMA user_version=8; COMMIT;";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub(super) enum Episode {
    Course {
        name: String,
        source: String,
        start: String,
        end: Option<String>,
        note: String,
    },
    Symptom {
        parent: String,
        name: String,
        date: String,
        time: String,
        zone: String,
        offset: i32,
        utc: String,
        level: String,
        note: String,
    },
}
impl Episode {
    fn parent(&self) -> Option<&String> {
        match self {
            Self::Course { .. } => None,
            Self::Symptom { parent, .. } => Some(parent),
        }
    }
    fn check(&self) -> Result<()> {
        let valid = |s: &str| {
            chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok_and(|d| d.to_string() == s)
        };
        let (name, note) = match self {
            Self::Course {
                name,
                source,
                start,
                end,
                note,
            } => {
                if !valid(start)
                    || end.as_ref().is_some_and(|d| !valid(d) || d < start)
                    || !matches!(source.as_str(), "self" | "visit")
                {
                    return Err(ec::EPISODE_RANGE_INVALID);
                }
                (name, note)
            }
            Self::Symptom {
                parent,
                name,
                date,
                time,
                zone,
                offset,
                utc,
                level,
                note,
            } => {
                let local = sleep::Moment {
                    date: date.clone(),
                    time: time.clone(),
                    offset: *offset,
                    zone: zone.clone(),
                };
                let instant = chrono::DateTime::parse_from_rfc3339(utc).map_err(|_| ec::INPUT_INVALID)?;
                if instant.timestamp() != local.minute()? * 60
                    || instant.timestamp_subsec_nanos() != 0
                    || !utc.ends_with('Z')
                {
                    return Err(ec::INPUT_INVALID);
                }
                if !is_id(parent)
                    || !valid(date)
                    || !matches!(
                        level.as_str(),
                        "unknown" | "mild" | "moderate" | "severe" | "gone"
                    )
                    || chrono::NaiveTime::parse_from_str(time, "%H:%M")
                        .map_err(|_| ec::INPUT_INVALID)?
                        .format("%H:%M")
                        .to_string()
                        != *time
                {
                    return Err(ec::INPUT_INVALID);
                }
                (name, note)
            }
        };
        if name.trim().is_empty()
            || name.chars().count() > 80
            || name.chars().any(char::is_control)
            || note.chars().count() > 500
            || note.contains('\0')
        {
            return Err(ec::INPUT_INVALID);
        }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EpisodeChange {
    id: String,
    operation: String,
    expected: usize,
    action: String,
    row: Option<Episode>,
    reason: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EpisodeEvent {
    edit: EpisodeChange,
    at: String,
}

fn validate(events: &[EpisodeEvent]) -> Result<()> {
    let mut rows: HashMap<&String, (usize, bool, Option<&Episode>)> = HashMap::new();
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
        let prior = rows.get(&edit.id).and_then(|x| x.2);
        let next = edit.row.as_ref().or(prior).ok_or(ec::INPUT_INVALID)?;
        if let Some(old) = prior {
            if old.parent() != next.parent() {
                return Err(ec::INPUT_INVALID);
            }
        }
        if let Episode::Symptom { parent, date, .. } = next {
            match rows.get(parent) {
                Some((_, true, Some(Episode::Course { start, end, .. }))) => {
                    if edit.action != "voidResult"
                        && (date < start || end.as_ref().is_some_and(|e| date > e))
                    {
                        return Err(ec::EPISODE_RANGE_INVALID);
                    }
                }
                _ => return Err(ec::RECORD_STATE_CONFLICT),
            }
        }
        let (version, active, row) = rows.entry(&edit.id).or_insert((0usize, false, None));
        if edit.expected != *version {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        match (edit.action.as_str(), *version, *active, &edit.row) {
            ("create", 0, false, Some(new)) | ("correct", 1.., true, Some(new)) => {
                new.check()?;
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
    for (_, active, row) in rows.values() {
        if let (true, Some(Episode::Symptom { parent, date, .. })) = (*active, *row) {
            if let Some((_, _, Some(Episode::Course { start, end, .. }))) = rows.get(parent) {
                if date < start || end.as_ref().is_some_and(|e| date > e) {
                    return Err(ec::EPISODE_RANGE_INVALID);
                }
            }
        }
    }
    Ok(())
}

/// Current ordinary rows only; child visibility follows the active parent.
pub(super) struct OrdinaryEpisodeView<'a> {
    pub(super) id: &'a str,
    pub(super) revision: usize,
    pub(super) row: &'a Episode,
}
pub(super) struct OrdinaryCaseView<'a> {
    pub(super) course: OrdinaryEpisodeView<'a>,
    pub(super) points: Vec<OrdinaryEpisodeView<'a>>,
}
pub(super) fn ordinary_export_records(events: &[EpisodeEvent]) -> Result<Vec<OrdinaryCaseView<'_>>> {
    validate(events)?;
    let mut states = Vec::<(OrdinaryEpisodeView<'_>, bool)>::new();
    let mut positions = HashMap::new();
    for event in events {
        let c = &event.edit;
        let i = *positions.entry(c.id.as_str()).or_insert(states.len());
        if i == states.len() {
            states.push((OrdinaryEpisodeView { id: &c.id, revision: c.expected + 1,
                row: c.row.as_ref().ok_or(ec::INPUT_INVALID)? }, true));
        } else {
            let (value, active) = &mut states[i];
            value.revision = c.expected + 1;
            if let Some(row) = &c.row { value.row = row; }
            *active = c.action != "voidResult";
        }
    }
    let mut courses = Vec::new();
    let mut active_courses = HashMap::new();
    let mut children = Vec::new();
    for (row, active) in states {
        if !active { continue; }
        match row.row {
            Episode::Course { .. } => {
                active_courses.insert(row.id, courses.len());
                courses.push(OrdinaryCaseView { course: row, points: Vec::new() });
            }
            Episode::Symptom { .. } => children.push(row),
        }
    }
    for point in children {
        if let Episode::Symptom { parent, .. } = point.row {
            if let Some(i) = active_courses.get(parent.as_str()) {
                courses[*i].points.push(point);
            }
        }
    }
    for case in &mut courses {
        case.points.sort_by(|a,b| match (a.row,b.row) {
            (Episode::Symptom {date: da,utc: ua,..},Episode::Symptom {date: db,utc: ub,..}) =>
                da.cmp(db).then_with(|| ua.cmp(ub)).then_with(|| a.id.cmp(b.id)),
            _ => std::cmp::Ordering::Equal,
        });
    }
    courses.sort_by(|a,b| match (a.course.row,b.course.row) {
        (Episode::Course {start:a,..}, Episode::Course {start:b,..}) => b.cmp(a),
        _ => std::cmp::Ordering::Equal,
    });
    Ok(courses)
}

fn insert(db: &Connection, event: &EpisodeEvent) -> Result<()> {
    db.execute(
        "INSERT INTO episode_events(payload) VALUES(?)",
        [serde_json::to_string(event).storage()?],
    )
    .storage()?;
    Ok(())
}
pub fn list(db: &Connection, copy: Option<&Connection>) -> Result<Vec<EpisodeEvent>> {
    let version = db
        .query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
        .storage()?;
    if version < 8 {
        return Ok(Vec::new());
    }
    let mut stmt = db
        .prepare("SELECT payload FROM episode_events ORDER BY seq")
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
    pub fn save_episode(
        &mut self,
        token: &str,
        change: EpisodeChange,
    ) -> Result<Vec<EpisodeEvent>> {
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
        events.push(EpisodeEvent { edit: change, at });
        validate(&events)?;
        insert(&tx, events.last().ok_or(ec::INPUT_INVALID)?)?;
        guard.check()?;
        tx.commit().storage()?;
        guard.check()?;
        Ok(events)
    }
}

pub(crate) fn symptom_labels(db: &Connection) -> Result<std::collections::BTreeMap<String,String>> {
    let keys = encounter_keys(db)?;
    let mut labels = std::collections::BTreeMap::new();
    for event in list(db,None)? {
        let edit = event.edit;
        if let Some(Episode::Symptom { name,date,time,.. }) = edit.row {
            if keys.get(&format!("symptom:{}",edit.id)) == Some(&true) {
                labels.insert(edit.id, format!("{date} {time} · {name}"));
            }
        }
    }
    Ok(labels)
}

pub(super) fn encounter_keys(db: &Connection) -> Result<HashMap<String, bool>> {
    let mut latest = HashMap::new();
    for event in list(db, None)? {
        let e = event.edit;
        let state = latest.entry(e.id).or_insert((None, false));
        if let Some(row) = e.row {
            state.0 = row.parent().cloned();
        }
        state.1 = e.action != "voidResult";
    }
    let mut keys = HashMap::new();
    for (id, (parent, active)) in &latest {
        if let Some(p) = parent {
            keys.insert(
                format!("symptom:{id}"),
                *active && latest.get(p).is_some_and(|r| r.1),
            );
        } else {
            keys.insert(format!("episode:{id}"), *active);
        }
    }
    Ok(keys)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn episode_recurrence_dates_revisions_backup() -> Result<()> {
        let directory = std::env::temp_dir().join(format!("healthdesk-episode-{}", id()?));
        let result = (|| {
            let mut v = Vault::new(directory.clone())?;
            let s = v.unlock(None, "synthetic-password")?;
            let course = |end: Option<&str>| Episode::Course {
                name: "synthetic".into(),
                source: "self".into(),
                start: "2026-12-01".into(),
                end: end.map(str::to_string),
                note: String::new(),
            };
            let make = |key: &String, expected, action: &str, row| EpisodeChange {
                id: key.clone(),
                operation: id().unwrap(),
                expected,
                action: action.into(),
                row,
                reason: if expected == 0 {
                    String::new()
                } else {
                    "test".into()
                },
            };
            let a = id()?;
            let b = id()?;
            let first = make(&a, 0, "create", Some(course(None)));
            assert_eq!(
                v.save_episode(&s.token, first.clone())?,
                v.save_episode(&s.token, first)?
            );
            v.save_episode(&s.token, make(&id()?, 0, "create", Some(course(None))))?;
            v.save_episode(
                &s.token,
                make(
                    &b,
                    0,
                    "create",
                    Some(Episode::Symptom {
                        parent: a.clone(),
                        date: "2026-12-02".into(),
                        time: "09:00".into(),
                        zone: "Asia/Shanghai".into(),
                        offset: 480,
                        utc: "2026-12-02T01:00:00.000Z".into(),
                        name: "synthetic".into(),
                        level: "mild".into(),
                        note: String::new(),
                    }),
                ),
            )?;
            assert_eq!(
                v.save_episode(
                    &s.token,
                    make(&a, 1, "correct", Some(course(Some("2026-12-01"))))
                )
                .unwrap_err(),
                ec::EPISODE_RANGE_INVALID
            );
            v.save_episode(
                &s.token,
                make(&a, 1, "correct", Some(course(Some("2026-12-02")))),
            )?;
            v.save_episode(&s.token, make(&a, 2, "voidResult", None))?;
            assert!(v
                .save_episode(&s.token, make(&b, 1, "voidResult", None))
                .is_err());
            let events = v.save_episode(&s.token, make(&a, 3, "reinstate", None))?;
            let file = v.backup(&s.token, "synthetic-backup-pass")?;
            v.lock();
            assert!(v
                .save_episode(&s.token, make(&a, 4, "voidResult", None))
                .is_err());
            let profile = v.restore(&file, "synthetic-backup-pass", "synthetic-password")?;
            assert_eq!(
                v.unlock(Some(profile), "synthetic-password")?.episodes,
                events
            );
            Ok(())
        })();
        fs::remove_dir_all(directory).storage()?;
        result
    }
}
