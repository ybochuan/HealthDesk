use super::*;
use crate::error_codes as ec;
use std::collections::{HashMap, HashSet};
pub const SQL:&str="BEGIN IMMEDIATE; CREATE TABLE encounter_events(seq INTEGER PRIMARY KEY,payload TEXT NOT NULL); PRAGMA user_version=9; COMMIT;";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Encounter {
    pub(super) date: String,
    pub(super) hospital: String,
    pub(super) department: String,
    pub(super) doctor: String,
    pub(super) reason: String,
    pub(super) diagnosis: String,
    pub(super) advice: String,
    pub(super) revisit: String,
    pub(super) note: String,
    pub(super) links: Vec<String>,
}
impl Encounter {
    fn check(&self) -> Result<()> {
        if chrono::NaiveDate::parse_from_str(&self.date,"%Y-%m-%d").map_err(|_|ec::INPUT_INVALID)?.to_string()!=self.date
  || self.hospital.trim().is_empty() ||self.reason.trim().is_empty()
  || [&self.hospital,&self.department,&self.doctor].iter().any(|s|s.chars().count()>120||s.chars().any(char::is_control))
  || [&self.reason,&self.diagnosis,&self.advice,&self.revisit,&self.note].iter().any(|s|s.chars().count()>2000||s.contains('\0'))
  || self.links.len()>500 ||self.links.iter().collect::<HashSet<_>>().len()!=self.links.len()
  || self.links.iter().any(|k|!matches!(k.split_once(':'),Some(("episode"|"symptom"|"report"|"plan",v)) if is_id(v))){return Err(ec::INPUT_INVALID);}
        Ok(())
    }
}
// Resolve references only from the member database in this transaction.
fn link_keys(db: &Connection) -> Result<HashMap<String, bool>> {
    let mut keys = episode::encounter_keys(db)?;
    for event in follow::list(db, None)? {
        keys.insert(format!("plan:{}", event.edit.plan), true);
    }
    let mut stmt = db.prepare("SELECT id FROM reports").storage()?;
    for key in stmt.query_map([], |r| r.get::<_, String>(0)).storage()? {
        keys.insert(format!("report:{}", key.storage()?), true);
    }
    Ok(keys)
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EncounterChange {
    id: String,
    operation: String,
    expected: usize,
    action: String,
    row: Option<Encounter>,
    reason: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EncounterEvent {
    edit: EncounterChange,
    at: String,
}

fn validate(events: &[EncounterEvent]) -> Result<()> {
    let mut rows = HashMap::new();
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
    Ok(())
}

/// Current active ordinary row and its exact native revision.
pub(super) struct OrdinaryEncounterView<'a> {
    pub(super) id: &'a str,
    pub(super) revision: usize,
    pub(super) row: &'a Encounter,
    pub(super) body_operation: &'a str,
}
pub(super) fn ordinary_export_records(events: &[EncounterEvent]) -> Result<Vec<OrdinaryEncounterView<'_>>> {
    validate(events)?;
    let mut states = Vec::<(OrdinaryEncounterView<'_>, bool)>::new();
    let mut positions = HashMap::new();
    for event in events {
        let c = &event.edit;
        let i = *positions.entry(c.id.as_str()).or_insert(states.len());
        if i == states.len() {
            states.push((OrdinaryEncounterView { id: &c.id,revision: c.expected + 1,
                row: c.row.as_ref().ok_or(ec::INPUT_INVALID)?, body_operation: &c.operation, }, true));
        } else {
            let (value, active) = &mut states[i];
            value.revision = c.expected + 1;
            if let Some(row) = &c.row { value.row = row; value.body_operation = &c.operation; }
            *active = c.action != "voidResult";
        }
    }
    let mut out: Vec<_> = states.into_iter().filter_map(|(row,active)| active.then_some(row)).collect();
    out.sort_by(|a,b| b.row.date.cmp(&a.row.date));
    Ok(out)
}

fn insert(db: &Connection, event: &EncounterEvent) -> Result<()> {
    db.execute(
        "INSERT INTO encounter_events(payload) VALUES(?)",
        [serde_json::to_string(event).storage()?],
    )
    .storage()?;
    Ok(())
}
pub fn list(db: &Connection, copy: Option<&Connection>) -> Result<Vec<EncounterEvent>> {
    let version = db
        .query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
        .storage()?;
    if version < 9 {
        return Ok(Vec::new());
    }
    let mut stmt = db
        .prepare("SELECT payload FROM encounter_events ORDER BY seq")
        .storage()?;
    let mut rows = stmt.query([]).storage()?;
    let mut events = Vec::new();
    while let Some(row) = rows.next().storage()? {
        let raw: String = row.get(0).storage()?;
        events.push(serde_json::from_str(&raw).map_err(|_| ec::INPUT_INVALID)?);
    }
    validate(&events)?;
    if let Some(target) = copy {
        let keys = link_keys(db)?;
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
    pub fn save_encounter(
        &mut self,
        token: &str,
        change: EncounterChange,
    ) -> Result<Vec<EncounterEvent>> {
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
            let keys = link_keys(&tx)?;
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
        events.push(EncounterEvent { edit: change, at });
        validate(&events)?;
        insert(&tx, events.last().ok_or(ec::INPUT_INVALID)?)?;
        guard.check()?;
        tx.commit().storage()?;
        guard.check()?;
        Ok(events)
    }
}

// Bind to the original instruction text, never silently substitute a later revision.
pub(crate) fn encounter_labels(db: &Connection) -> Result<std::collections::BTreeMap<String,String>> {
    let mut labels = std::collections::BTreeMap::new();
    let mut inactive = HashSet::new();
    for event in list(db,None)? {
        let edit = event.edit;
        if let Some(row) = edit.row {
            labels.insert(edit.id.clone(),format!("{} · {} · {}", row.date,row.hospital,row.department));
        }
        if edit.action == "voidResult" { inactive.insert(edit.id); } else { inactive.remove(&edit.id); }
    }
    labels.retain(|id,_| !inactive.contains(id));
    Ok(labels)
}

pub(super) fn advice_keys(db: &Connection) -> Result<HashMap<String, bool>> {
    let mut keys = HashMap::new();
    let mut current = HashMap::new();
    for e in list(db, None)? {
        let c = e.edit;
        if let Some(row) = c.row {
            if let Some(previous) = current.remove(&c.id) {
                keys.insert(previous, false);
            }
            if !row.advice.trim().is_empty() {
                let k = format!("encounter:{}@{}", c.id, c.operation);
                keys.insert(k.clone(), true);
                current.insert(c.id, k);
            }
        } else if let Some(k) = current.get(&c.id) {
            keys.insert(k.clone(), c.action == "reinstate");
        }
    }
    Ok(keys)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn encounter_member_links_backup() -> Result<()> {
        let directory = std::env::temp_dir().join(format!("healthdesk-encounter-{}", id()?));
        let result = (|| {
            let mut v = Vault::new(directory.clone())?;
            let s = v.unlock(None, "synthetic-password")?;
            let r = v.import_pdf(
                &s.token,
                "synthetic.pdf".into(),
                1,
                include_bytes!("../../../p0/fixtures/sample.pdf").to_vec(),
                vec![],
                Default::default(),
            )?;
            let row = Encounter {
                date: "2026-12-19".into(),
                hospital: "sample".into(),
                department: String::new(),
                doctor: String::new(),
                reason: "synthetic".into(),
                diagnosis: String::new(),
                advice: String::new(),
                revisit: String::new(),
                note: String::new(),
                links: vec![format!("report:{}", r.id)],
            };
            let change = EncounterChange {
                id: id()?,
                operation: id()?,
                expected: 0,
                action: "create".into(),
                row: Some(row),
                reason: String::new(),
            };
            let events = v.save_encounter(&s.token, change.clone())?;
            assert_eq!(events, v.save_encounter(&s.token, change.clone())?);
            let file = v.backup(&s.token, "synthetic-backup-pass")?;
            v.lock();
            assert!(v.save_encounter(&s.token, change.clone()).is_err());
            let other = v.unlock(None, "synthetic-password")?;
            assert_eq!(
                v.save_encounter(&other.token, change).unwrap_err(),
                ec::RECORD_LINK_LOST
            );
            v.lock();
            let profile = v.restore(&file, "synthetic-backup-pass", "synthetic-password")?;
            assert_eq!(
                v.unlock(Some(profile), "synthetic-password")?.encounters,
                events
            );
            Ok(())
        })();
        fs::remove_dir_all(directory).storage()?;
        result
    }
}
