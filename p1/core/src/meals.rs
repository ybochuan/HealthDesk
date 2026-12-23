//! C3 meals are member records. Templates are versioned recipes, never live views.
use super::*;
use crate::error_codes::{INPUT_INVALID as INVALID, RECORD_STATE_CONFLICT as CONFLICT};
use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Kind {
    Breakfast,
    Lunch,
    Dinner,
    Snack,
    Drink,
    Other,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Food {
    name: String,
    drink: bool,
    amount: Option<String>,
    unit: String,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Origin {
    id: String,
    revision: usize,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Timing {
    start: String,
    end: Option<String>,
    day: String,
    origin: Option<Origin>,
    links: Vec<String>,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    kind: Kind,
    foods: Vec<Food>,
    tags: Vec<String>,
    source: String,
    note: String,
    name: Option<String>,
    meal: Option<Timing>,
}
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Action {
    Create,
    Edit,
    Void,
    Restore,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MealChange {
    pub(super) operation: String,
    id: String,
    expected: usize,
    action: Action,
    row: Option<Row>,
    reason: String,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Event {
    pub food: MealChange,
    at: String,
}
#[derive(Default, Serialize)]
pub struct MealBook {
    events: Vec<Event>,
    #[serde(skip)]
    states: BTreeMap<String, State>,
    #[serde(skip)]
    operations: BTreeMap<String, usize>,
    symptoms: BTreeMap<String, String>,
    doses: BTreeMap<String, String>,
    oral: Vec<OralDay>,
}
struct State {
    index: usize,
    version: usize,
    voided: bool,
}
#[derive(Serialize)]
pub struct MealDay {
    id: String,
    date: String,
    time: String,
    kind: Kind,
}

fn clean(s: &str, n: usize) -> bool {
    s.chars().count() <= n && !s.chars().any(char::is_control)
}
fn amount(s: &str) -> bool {
    let digits = |v: &str| !v.is_empty() && v.bytes().all(|c| c.is_ascii_digit());
    s.split_once('.').map_or_else(
        || s.len() <= 12 && digits(s),
        |(a, b)| a.len() <= 12 && b.len() <= 6 && digits(a) && digits(b),
    )
}
fn timestamp(s: &str) -> Result<chrono::NaiveDateTime> {
    let dt = chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M").map_err(|_| INVALID)?;
    if s.len() != 16 || s.starts_with("0000") || dt.format("%Y-%m-%dT%H:%M").to_string() != s {
        return Err(INVALID);
    }
    Ok(dt)
}
impl Row {
    fn validate(&self, now: Option<chrono::NaiveDateTime>) -> Result<()> {
        if !(1..=40).contains(&self.foods.len())
            || self.tags.len() > 20
            || !clean(&self.source, 100)
            || !clean(&self.note, 1000)
            || self.foods.iter().any(|f| {
                !clean(&f.name, 100)
                    || f.name.trim().is_empty()
                    || !clean(&f.unit, 20)
                    || f.amount.as_ref().map_or(!f.unit.is_empty(), |v| {
                        !amount(v) || f.unit.trim().is_empty()
                    })
            })
        {
            return Err(INVALID);
        }
        let mut seen = HashSet::new();
        if self
            .tags
            .iter()
            .any(|s| !clean(s, 32) || s.trim().is_empty() || !seen.insert(s.trim()))
        {
            return Err(INVALID);
        }
        match (&self.name, &self.meal) {
            (Some(n), None) if !n.trim().is_empty() && clean(n, 60) => Ok(()),
            (None, Some(m)) => {
                let start = timestamp(&m.start)?;
                let end = m
                    .end
                    .as_deref()
                    .map(timestamp)
                    .transpose()?
                    .unwrap_or(start);
                let day = timestamp(&format!("{}T00:00", m.day))?;
                if end < start || now.is_some_and(|n| end > n || day > n) || m.links.len() > 30 {
                    return Err(INVALID);
                }
                let mut keys = HashSet::new();
                for key in &m.links {
                    let (kind, id) = key.split_once(':').ok_or(INVALID)?;
                    if !matches!(kind, "symptom" | "dose" | "oral")
                        || !is_id(id)
                        || !keys.insert(key)
                    {
                        return Err(INVALID);
                    }
                }
                Ok(())
            }
            _ => Err(INVALID),
        }
    }
}
impl MealBook {
    pub(super) fn push(&mut self, event: Event, now: Option<chrono::NaiveDateTime>) -> Result<()> {
        use Action::*;
        let c = &event.food;
        let old = self.states.get(&c.id);
        let prior = old.and_then(|s| self.events[s.index].food.row.as_ref());
        if !is_id(&c.id)
            || !is_id(&c.operation)
            || !clean(&c.reason, 200)
            || (c.action == Create) != c.reason.trim().is_empty()
            || c.row.is_some() != matches!(c.action, Create | Edit)
            || chrono::DateTime::parse_from_rfc3339(&event.at).is_err()
        {
            return Err(INVALID);
        }
        if c.expected != old.map_or(0, |s| s.version) {
            return Err(error_codes::RECORD_REVISION_CONFLICT);
        }
        if (c.action == Create) != old.is_none()
            || old.is_some_and(|s| s.voided) != (c.action == Restore)
        {
            return Err(CONFLICT);
        }
        if let Some(row) = &c.row {
            row.validate(now)?;
            if prior.is_some_and(|r| r == row || r.name.is_some() != row.name.is_some()) {
                return Err(CONFLICT);
            }
            let origin = |r: &Row| r.meal.as_ref().and_then(|m| m.origin.clone());
            if let Some(r) = prior {
                if origin(r) != origin(row) {
                    return Err(CONFLICT);
                }
            } else if let Some(o) = origin(row) {
                let template = self
                    .states
                    .get(&o.id)
                    .filter(|s| !s.voided && s.version == o.revision)
                    .ok_or(CONFLICT)?;
                if self.events[template.index]
                    .food
                    .row
                    .as_ref()
                    .is_none_or(|r| r.name.is_none())
                {
                    return Err(CONFLICT);
                }
            }
        }
        let index = self.events.len();
        if self.operations.insert(c.operation.clone(), index).is_some() {
            return Err(error_codes::OPERATION_CONFLICT);
        }
        let latest = if c.row.is_some() {
            index
        } else {
            old.ok_or(CONFLICT)?.index
        };
        self.states.insert(
            c.id.clone(),
            State {
                index: latest,
                version: c.expected + 1,
                voided: c.action == Void,
            },
        );
        self.events.push(event);
        Ok(())
    }

    fn active_link(&self, key: &str) -> bool {
        match key.split_once(':') {
            Some(("symptom", id)) => self.symptoms.contains_key(id),
            Some(("dose", id)) => self.doses.contains_key(id),
            Some(("oral", id)) => self.oral.iter().any(|o| o.id == id),
            _ => false,
        }
    }
}
impl Vault {
    pub fn meal_calendar(&mut self, token: &str) -> Result<Vec<MealDay>> {
        let guard = self.operation_guard(token)?;
        let book = member_records::read_ledger(self.db(token)?, None)?.4;
        let days = book
            .states
            .iter()
            .filter(|(_, s)| !s.voided)
            .filter_map(|(id, s)| {
                let row = book.events[s.index].food.row.as_ref()?;
                let m = row.meal.as_ref()?;
                Some(MealDay {
                    id: id.clone(),
                    date: m.day.clone(),
                    time: m.start[11..].to_string(),
                    kind: row.kind,
                })
            })
            .collect();
        guard.check()?;
        Ok(days)
    }
    pub fn meal_records(&mut self, token: &str, change: Option<MealChange>) -> Result<MealBook> {
        let guard = self.operation_guard(token)?;
        let behavior = if change.is_some() {
            rusqlite::TransactionBehavior::Immediate
        } else {
            rusqlite::TransactionBehavior::Deferred
        };
        let tx = self
            .db(token)?
            .transaction_with_behavior(behavior)
            .storage()?;
        let (_, _, _, oral, mut book, _, _) = member_records::read_ledger(&tx, None)?;
        book.oral = oral.days()?;
        book.doses = medication::linked_dose_labels(&tx)?;
        book.symptoms = episode::symptom_labels(&tx)?;
        if let Some(c) = change {
            if let Some(i) = book.operations.get(&c.operation) {
                if book.events[*i].food != c {
                    return Err(error_codes::OPERATION_CONFLICT);
                }
            } else {
                if let Some(m) = c.row.as_ref().and_then(|r| r.meal.as_ref()) {
                    if m.links.iter().any(|key| !book.active_link(key)) {
                        return Err(CONFLICT);
                    }
                }
                let event = Event {
                    food: c,
                    at: chrono::Utc::now().to_rfc3339(),
                };
                book.push(event.clone(), Some(chrono::Local::now().naive_local()))?;
                member_records::ensure(&tx)?;
                insert(&tx, &event)?;
            }
        }
        guard.check()?;
        tx.commit().storage()?;
        guard.check()?;
        Ok(book)
    }
}
pub(super) fn insert(db: &Connection, event: &Event) -> Result<()> {
    db.execute(
        "INSERT INTO member_records(operation,payload,original) VALUES(?,?,NULL)",
        params![
            event.food.operation,
            serde_json::to_string(event).storage()?
        ],
    )
    .storage()?;
    Ok(())
}
