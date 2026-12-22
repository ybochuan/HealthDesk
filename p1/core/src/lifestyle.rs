//! C1 event projection. One transaction and one revision per confirmed batch.
use super::*;
use crate::error_codes::{INPUT_INVALID as INVALID, RECORD_STATE_CONFLICT as CONFLICT};
use std::collections::BTreeMap;

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
enum Kind {
    Quantity,
    Duration,
    State,
    Event,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Template {
    name: String,
    kind: Kind,
    unit: String,
    enabled: bool,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Reading {
    date: String,
    time: String,
    value: Option<String>,
    note: String,
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
enum Action {
    Define,
    Configure,
    Add,
    Import,
    Edit,
    Void,
    Restore,
    Undo,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LifeChange {
    pub(super) operation: String,
    expected: usize,
    action: Action,
    target: String,
    template: Option<Template>,
    rows: Vec<Reading>,
    reason: String,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct LifeEvent {
    pub life: LifeChange,
    at: String,
}

#[derive(Serialize)]
struct Entry {
    metric: String,
    batch: Option<String>,
    reading: Reading,
    voided: bool,
    revisions: Vec<usize>,
}

#[derive(Default, Serialize)]
pub struct LifeBook {
    templates: BTreeMap<String, Template>,
    entries: BTreeMap<String, Entry>,
    events: Vec<LifeEvent>,
}

fn text_ok(s: &str, n: usize) -> bool {
    s.chars().count() <= n && !s.chars().any(char::is_control)
}
impl Reading {
    fn validate(&self, kind: &Kind, cutoff: Option<chrono::NaiveDateTime>) -> Result<()> {
        let raw = format!("{} {}", self.date, self.time);
        let start =
            chrono::NaiveDateTime::parse_from_str(&raw, "%Y-%m-%d %H:%M").map_err(|_| INVALID)?;
        if self.date.starts_with("0000")
            || start.format("%Y-%m-%d %H:%M").to_string() != raw
            || !text_ok(&self.note, 500)
        {
            return Err(INVALID);
        }
        let mut minutes = 0;
        if let Some(v) = &self.value {
            if !text_ok(v, 100) || v.trim().is_empty() {
                return Err(INVALID);
            }
            let digits = |s: &str| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit());
            match kind {
                Kind::Quantity => {
                    let valid = v.split_once('.').map_or_else(
                        || digits(v) && v.len() <= 12,
                        |(a, b)| digits(a) && digits(b) && a.len() <= 12 && b.len() <= 6,
                    );
                    if !valid {
                        return Err(INVALID);
                    }
                }
                Kind::Duration => {
                    if !digits(v) || v.len() > 4 {
                        return Err(INVALID);
                    }
                    minutes = v.parse::<i64>().map_err(|_| INVALID)?;
                    if minutes > 1440 {
                        return Err(INVALID);
                    }
                }
                Kind::State | Kind::Event => {}
            }
        }
        let end = start
            .checked_add_signed(chrono::Duration::minutes(minutes))
            .ok_or(INVALID)?;
        if cutoff.is_some_and(|limit| end > limit) {
            return Err(INVALID);
        }
        Ok(())
    }
}

impl LifeBook {
    pub(super) fn push(
        &mut self,
        event: LifeEvent,
        cutoff: Option<chrono::NaiveDateTime>,
    ) -> Result<()> {
        use Action::*;
        let c = &event.life;
        let idx = self.events.len();
        if c.expected != idx {
            return Err(error_codes::RECORD_REVISION_CONFLICT);
        }
        if !is_id(&c.operation)
            || chrono::DateTime::parse_from_rfc3339(&event.at).is_err()
            || !text_ok(&c.reason, 200)
            || c.reason.trim().is_empty() != matches!(c.action, Define | Add | Import)
            || c.template.is_some() != matches!(c.action, Define | Configure)
            || !match c.action {
                Add | Edit => c.rows.len() == 1,
                Import => (1..=500).contains(&c.rows.len()),
                _ => c.rows.is_empty(),
            }
        {
            return Err(INVALID);
        }
        match c.action {
            Define | Configure => {
                let t = c.template.as_ref().ok_or(INVALID)?;
                if !text_ok(&t.name, 48)
                    || t.name.trim() != t.name
                    || t.name.is_empty()
                    || !text_ok(&t.unit, 16)
                    || t.unit.trim() != t.unit
                    || (t.kind == Kind::Quantity) != !t.unit.is_empty()
                {
                    return Err(INVALID);
                }
                let id = if c.action == Define {
                    if !c.target.is_empty() || !t.enabled {
                        return Err(INVALID);
                    }
                    &c.operation
                } else {
                    let old = self.templates.get(&c.target).ok_or(CONFLICT)?;
                    if old == t || old.kind != t.kind || old.unit != t.unit {
                        return Err(INVALID);
                    }
                    &c.target
                };
                if self
                    .templates
                    .iter()
                    .any(|(k, v)| k != id && v.name.to_lowercase() == t.name.to_lowercase())
                {
                    return Err(CONFLICT);
                }
                self.templates.insert(id.clone(), t.clone());
            }
            Add | Import => {
                let t = self
                    .templates
                    .get(&c.target)
                    .filter(|t| t.enabled)
                    .ok_or(CONFLICT)?;
                for (i, row) in c.rows.iter().enumerate() {
                    row.validate(&t.kind, cutoff)?;
                    self.entries.insert(
                        format!("{}-{i}", c.operation),
                        Entry {
                            metric: c.target.clone(),
                            batch: (c.action == Import).then(|| c.operation.clone()),
                            reading: row.clone(),
                            voided: false,
                            revisions: vec![idx],
                        },
                    );
                }
            }
            Edit | Void | Restore => {
                let entry = self.entries.get_mut(&c.target).ok_or(CONFLICT)?;
                if entry.voided != (c.action == Restore) {
                    return Err(CONFLICT);
                }
                if c.action == Edit {
                    let t = self
                        .templates
                        .get(&entry.metric)
                        .filter(|t| t.enabled)
                        .ok_or(CONFLICT)?;
                    c.rows[0].validate(&t.kind, cutoff)?;
                    if c.rows[0] == entry.reading {
                        return Err(INVALID);
                    }
                    entry.reading = c.rows[0].clone();
                } else {
                    entry.voided = c.action == Void;
                }
                entry.revisions.push(idx);
            }
            Undo => {
                let mut found = false;
                for entry in self
                    .entries
                    .values_mut()
                    .filter(|e| e.batch.as_ref() == Some(&c.target))
                {
                    if entry.revisions.len() != 1 {
                        return Err(CONFLICT);
                    }
                    found = true;
                    entry.voided = true;
                    entry.revisions.push(idx);
                }
                if !found {
                    return Err(CONFLICT);
                }
            }
        }
        self.events.push(event);
        Ok(())
    }
}

impl Vault {
    pub fn lifestyle(&mut self, token: &str) -> Result<LifeBook> {
        let guard = self.operation_guard(token)?;
        let book = member_records::read_ledger(self.db(token)?, None)?.2;
        guard.check()?;
        Ok(book)
    }
    pub fn save_lifestyle(&mut self, token: &str, change: LifeChange) -> Result<LifeBook> {
        let guard = self.operation_guard(token)?;
        let tx = self
            .db(token)?
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .storage()?;
        let mut book = member_records::read_ledger(&tx, None)?.2;
        if let Some(old) = book
            .events
            .iter()
            .find(|e| e.life.operation == change.operation)
        {
            if old.life != change {
                return Err(error_codes::OPERATION_CONFLICT);
            }
            guard.check()?;
            return Ok(book);
        }
        let event = LifeEvent {
            life: change,
            at: chrono::Utc::now().to_rfc3339(),
        };
        book.push(event.clone(), Some(chrono::Local::now().naive_local()))?;
        member_records::ensure(&tx)?;
        member_records::insert_life(&tx, &event)?;
        guard.check()?;
        tx.commit().storage()?;
        guard.check()?;
        Ok(book)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn life_import_atomic_revision_undo_and_restore() -> Result<()> {
        let root = std::env::temp_dir().join(format!("hd-life-{}", id()?));
        let result = (|| {
            let mut vault = Vault::new(root.clone())?;
            let session = vault.unlock(None, "Synthetic pass 123!")?;
            let token = &session.token;
            let cycle: RecordChange = serde_json::from_value(json!({
                "collection":"cycle","operation":id()?,"id":id()?,"expected":0,
                "action":"create","reason":"","period":{"start":"2020-01-01","end":"2020-01-01",
                "gap":"complete","notes":"synthetic","confirmed":true,"summary":""}
            }))
            .unwrap();
            let original =
                serde_json::to_value(vault.save_member_record(token, cycle, None)?).unwrap();
            let metric = id()?;
            let define:LifeChange=serde_json::from_value(json!({"action":"define","operation":metric,"target":"","rows":[],"reason":"","expected":0,"template":{"name":"Water","unit":"mL","kind":"quantity","enabled":true}})).unwrap();
            vault.save_lifestyle(token, define.clone())?;
            assert_eq!(vault.save_lifestyle(token, define)?.events.len(), 1);
            let row = |v| Reading {
                date: "2020-02-29".into(),
                time: "23:55".into(),
                note: String::new(),
                value: v,
            };
            let mut batch = LifeChange {
                operation: id()?,
                action: Action::Import,
                expected: 1,
                template: None,
                target: metric.clone(),
                reason: String::new(),
                rows: vec![row(Some("0.00".into())), row(None), row(Some("-1".into()))],
            };
            assert!(vault.save_lifestyle(token, batch.clone()).is_err());
            assert!(vault.lifestyle(token)?.entries.is_empty());
            batch.rows.pop();
            let book = vault.save_lifestyle(token, batch.clone())?;
            assert_eq!(book.entries.len(), 2);
            let mut undo = LifeChange {
                operation: id()?,
                action: Action::Undo,
                expected: 1,
                template: None,
                target: batch.operation.clone(),
                reason: "undo".into(),
                rows: vec![],
            };
            assert!(vault.save_lifestyle(token, undo.clone()).is_err());
            undo.expected = 2;
            assert!(vault
                .save_lifestyle(token, undo)?
                .entries
                .values()
                .all(|r| r.voided));
            batch.operation = id()?;
            batch.expected = 3;
            let record = format!("{}-0", batch.operation);
            vault.save_lifestyle(token, batch.clone())?;
            vault.save_lifestyle(
                token,
                LifeChange {
                    operation: id()?,
                    action: Action::Edit,
                    expected: 4,
                    template: None,
                    target: record.clone(),
                    reason: "fix".into(),
                    rows: vec![row(Some("20.300".into()))],
                },
            )?;
            assert!(vault
                .save_lifestyle(
                    token,
                    LifeChange {
                        operation: id()?,
                        action: Action::Undo,
                        expected: 5,
                        template: None,
                        target: batch.operation.clone(),
                        reason: "undo".into(),
                        rows: vec![]
                    }
                )
                .is_err());
            let backup = vault.backup(token, "Synthetic backup 123!")?;
            vault.lock();
            assert!(vault.lifestyle(token).is_err());
            let target = vault.restore(&backup, "Synthetic backup 123!", "Synthetic pass 123!")?;
            let restored = vault.unlock(Some(target), "Synthetic pass 123!")?;
            assert_eq!(
                original,
                serde_json::to_value(vault.member_book(&restored.token, Collection::Cycle)?)
                    .unwrap()
            );
            let book = vault.lifestyle(&restored.token)?;
            assert_eq!(
                book.entries[&record].reading.value.as_deref(),
                Some("20.300")
            );
            assert_eq!(book.events.len(), 5);
            Ok(())
        })();
        let _ = std::fs::remove_dir_all(root);
        result
    }
    #[test]
    fn duration_end_and_missing() {
        let now =
            chrono::NaiveDateTime::parse_from_str("2026-01-01 00:00", "%Y-%m-%d %H:%M").unwrap();
        let mut row = Reading {
            date: "2025-12-31".into(),
            time: "23:50".into(),
            value: Some("11".into()),
            note: String::new(),
        };
        assert!(row.validate(&Kind::Duration, Some(now)).is_err());
        for value in [Some("10".into()), Some("0".into()), None] {
            row.value = value;
            assert!(row.validate(&Kind::Duration, Some(now)).is_ok());
        }
    }
}
