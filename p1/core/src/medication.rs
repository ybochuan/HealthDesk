use super::*;
use crate::error_codes as ec;
use std::collections::{HashMap, HashSet};
pub const SQL:&str="BEGIN IMMEDIATE; CREATE TABLE medication_events(seq INTEGER PRIMARY KEY,payload TEXT NOT NULL); PRAGMA user_version=10; COMMIT;";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Medication {
    pub(super) kind: String,
    pub(super) name: String,
    pub(super) date: String,
    pub(super) time: String,
    pub(super) zone: String,
    pub(super) offset: i32,
    pub(super) utc: String,
    pub(super) dose: String,
    pub(super) frequency: String,
    pub(super) start: String,
    pub(super) end: String,
    pub(super) adherence: String,
    pub(super) stop: String,
    pub(super) note: String,
    pub(super) links: Vec<String>,
}
impl Medication {
    fn check(&self) -> Result<()> {
        let local = sleep::Moment {
            date: self.date.clone(),
            time: self.time.clone(),
            zone: self.zone.clone(),
            offset: self.offset,
        };
        let instant = chrono::DateTime::parse_from_rfc3339(&self.utc).map_err(|_| ec::INPUT_INVALID)?;
        if !self.utc.ends_with('Z')
            || instant.timestamp_subsec_nanos() != 0
            || instant.timestamp() != local.minute()? * 60
        {
            return Err(ec::INPUT_INVALID);
        }
        if self.name.trim().is_empty()
            || [&self.name, &self.dose, &self.frequency]
                .iter()
                .any(|s| s.chars().count() > 160 || s.chars().any(char::is_control))
            || [&self.stop, &self.note]
                .iter()
                .any(|s| s.chars().count() > 1000 || s.contains('\0'))
            || self.links.len() > 500
            || self.links.iter().collect::<HashSet<_>>().len() != self.links.len()
        {
            return Err(ec::INPUT_INVALID);
        }
        for k in &self.links {
            let (kind, id) = k.split_once(':').ok_or(ec::INPUT_INVALID)?;
            let valid = match kind {
                "episode" | "symptom" => is_id(id),
                "medication" => self.kind == "reaction" && is_id(id),
                "encounter" => id
                    .split_once('@')
                    .is_some_and(|(i, v)| is_id(i) && is_id(v)),
                _ => false,
            };
            if !valid {
                return Err(ec::INPUT_INVALID);
            }
        }
        match self.kind.as_str() {
            "medication" => {
                let valid = |s: &str| {
                    chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d")
                        .is_ok_and(|d| d.to_string() == s)
                };
                if !matches!(self.adherence.as_str(), "unknown" | "yes" | "no")
                    || (!self.start.is_empty() && (!valid(&self.start) || self.start > self.date))
                    || (!self.end.is_empty() && (!valid(&self.end) || self.end < self.date))
                    || (self.end.is_empty() && !self.stop.is_empty())
                {
                    return Err(ec::MEDICATION_RANGE_INVALID);
                }
            }
            "reaction" => {
                if [
                    &self.dose,
                    &self.frequency,
                    &self.start,
                    &self.end,
                    &self.stop,
                    &self.adherence,
                ]
                .iter()
                .any(|s| !s.is_empty())
                {
                    return Err(ec::INPUT_INVALID);
                }
            }
            _ => return Err(ec::INPUT_INVALID),
        }
        Ok(())
    }
}
fn link_keys(db: &Connection, events: &[MedicationEvent]) -> Result<HashMap<String, bool>> {
    let mut keys = episode::encounter_keys(db)?;
    keys.extend(encounter::advice_keys(db)?);
    for e in events {
        let k = format!("medication:{}", e.edit.id);
        if e.edit.row.as_ref().is_some_and(|r| r.kind == "medication") || keys.contains_key(&k) {
            keys.insert(k, e.edit.action != "voidResult");
        }
    }
    Ok(keys)
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MedicationChange {
    id: String,
    operation: String,
    expected: usize,
    action: String,
    row: Option<Medication>,
    reason: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MedicationEvent {
    edit: MedicationChange,
    at: String,
}

// Only the authorized cabinet receives this projection. Keep links out of public data.
pub(crate) fn linked_dose_labels(db: &Connection) -> Result<std::collections::BTreeMap<String, String>> {
    let mut doses = std::collections::BTreeMap::new();
    let mut active = HashSet::new();
    for event in list(db, None)? {
        let edit = event.edit;
        if let Some(row) = edit.row {
            if row.kind != "medication" { continue; }
            doses.insert(edit.id.clone(), format!("{} {} · {} · {}",row.date,row.time,row.name,row.dose));
        }
        if edit.action == "voidResult" {
            active.remove(&edit.id);
        } else {
            active.insert(edit.id);
        }
    }
    doses.retain(|id, _| active.contains(id));
    Ok(doses)
}

fn validate(events: &[MedicationEvent]) -> Result<()> {
    let mut rows: HashMap<&String, (usize, bool, Option<&Medication>)> = HashMap::new();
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
        match (edit.action.as_str(), *version, *active, &edit.row) {
            ("create", 0, false, Some(new)) | ("correct", 1.., true, Some(new)) => {
                new.check()?;
                if row.is_some_and(|old| old.kind != new.kind) || *row == Some(new) {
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
    Ok(())
}

/// Current active ordinary row and its exact native revision.
pub(super) struct OrdinaryMedicationView<'a> {
    pub(super) id: &'a str,
    pub(super) revision: usize,
    pub(super) row: &'a Medication,
}
pub(super) fn ordinary_export_records(events: &[MedicationEvent]) -> Result<Vec<OrdinaryMedicationView<'_>>> {
    validate(events)?;
    let mut states = Vec::<(OrdinaryMedicationView<'_>, bool)>::new();
    let mut positions = HashMap::new();
    for event in events {
        let c = &event.edit;
        let i = *positions.entry(c.id.as_str()).or_insert(states.len());
        if i == states.len() {
            states.push((OrdinaryMedicationView { id: &c.id,revision: c.expected + 1,
                row: c.row.as_ref().ok_or(ec::INPUT_INVALID)?, }, true));
        } else {
            let (value, active) = &mut states[i];
            value.revision = c.expected + 1;
            if let Some(row) = &c.row { value.row = row; }
            *active = c.action != "voidResult";
        }
    }
    let mut out: Vec<_> = states.into_iter().filter_map(|(row,active)| active.then_some(row)).collect();
    out.sort_by(|a,b| b.row.date.cmp(&a.row.date).then_with(|| b.row.utc.cmp(&a.row.utc)));
    Ok(out)
}

fn insert(db: &Connection, event: &MedicationEvent) -> Result<()> {
    db.execute(
        "INSERT INTO medication_events(payload) VALUES(?)",
        [serde_json::to_string(event).storage()?],
    )
    .storage()?;
    Ok(())
}
pub fn list(db: &Connection, copy: Option<&Connection>) -> Result<Vec<MedicationEvent>> {
    let version = db
        .query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
        .storage()?;
    if version < 10 {
        return Ok(Vec::new());
    }
    let mut stmt = db
        .prepare("SELECT payload FROM medication_events ORDER BY seq")
        .storage()?;
    let mut rows = stmt.query([]).storage()?;
    let mut events = Vec::new();
    while let Some(row) = rows.next().storage()? {
        let raw: String = row.get(0).storage()?;
        events.push(serde_json::from_str(&raw).map_err(|_| ec::INPUT_INVALID)?);
    }
    validate(&events)?;
    if let Some(target) = copy {
        let keys = link_keys(db, &events)?;
        for row in events.iter().filter_map(|e| e.edit.row.as_ref()) {
            if row.links.iter().any(|k| !keys.contains_key(k)) {
                return Err(ec::INPUT_INVALID);
            }
        }
        for event in &events {
            insert(target, event)?;
        }
    }
    Ok(events)
}

impl Vault {
    pub fn save_medication(
        &mut self,
        token: &str,
        change: MedicationChange,
    ) -> Result<Vec<MedicationEvent>> {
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
        if let Some(row) = &change.row {
            row.check()?;
            let keys = link_keys(&tx, &events)?;
            let old = events.iter().rev().find_map(|e| {
                if e.edit.id == change.id {
                    e.edit.row.as_ref()
                } else {
                    None
                }
            });
            for k in &row.links {
                if keys.get(k) != Some(&true) && !old.is_some_and(|prior| prior.links.contains(k)) {
                    return Err(ec::RECORD_LINK_LOST);
                }
            }
        }
        let at = tx
            .query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ','now')", [], |r| {
                r.get(0)
            })
            .storage()?;
        events.push(MedicationEvent { edit: change, at });
        validate(&events)?;
        insert(&tx, events.last().ok_or(ec::INPUT_INVALID)?)?;
        guard.check()?;
        tx.commit().storage()?;
        guard.check()?;
        Ok(events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn medication_reaction_isolation_restore() -> Result<()> {
        let directory = std::env::temp_dir().join(format!("healthdesk-med-{}", id()?));
        let result = (|| {
            let mut v = Vault::new(directory.clone())?;
            let s = v.unlock(None, "synthetic-password")?;
            let mut row = Medication {
                kind: "medication".into(),
                name: "sample".into(),
                date: "2026-12-19".into(),
                time: "09:30".into(),
                zone: "Asia/Shanghai".into(),
                offset: 480,
                utc: "2026-12-19T01:30:00.000Z".into(),
                dose: "0.50 unit".into(),
                frequency: "as recorded".into(),
                start: String::new(),
                end: String::new(),
                adherence: "unknown".into(),
                stop: String::new(),
                note: String::new(),
                links: vec![],
            };
            let create = |row| MedicationChange {
                id: id().unwrap(),
                operation: id().unwrap(),
                expected: 0,
                action: "create".into(),
                row: Some(row),
                reason: String::new(),
            };
            row.end = "2026-12-18".into();
            assert!(v.save_medication(&s.token, create(row.clone())).is_err());
            row.end.clear();
            let med = create(row.clone());
            let first = v.save_medication(&s.token, med.clone())?;
            assert_eq!(first, v.save_medication(&s.token, med.clone())?);
            row.kind = "reaction".into();
            row.adherence.clear();
            row.dose.clear();
            row.frequency.clear();
            row.links.push(format!("medication:{}", med.id));
            let reaction = create(row);
            v.save_medication(&s.token, reaction.clone())?;
            let void = MedicationChange {
                id: med.id,
                operation: id()?,
                expected: 1,
                action: "voidResult".into(),
                row: None,
                reason: "test".into(),
            };
            let events = v.save_medication(&s.token, void.clone())?;
            let file = v.backup(&s.token, "synthetic-backup-pass")?;
            v.lock();
            assert!(v.save_medication(&s.token, void).is_err());
            let other = v.unlock(None, "synthetic-password")?;
            assert_eq!(
                v.save_medication(&other.token, reaction).unwrap_err(),
                ec::RECORD_LINK_LOST
            );
            v.lock();
            let profile = v.restore(&file, "synthetic-backup-pass", "synthetic-password")?;
            assert_eq!(
                v.unlock(Some(profile), "synthetic-password")?.medications,
                events
            );
            Ok(())
        })();
        fs::remove_dir_all(directory).storage()?;
        result
    }
}
