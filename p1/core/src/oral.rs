//! Member-owned oral records. The cabinet remains authoritative for visible lot labels.
use super::*;
use crate::error_codes::{INPUT_INVALID as INVALID, RECORD_STATE_CONFLICT as CONFLICT};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
enum Kind {
    Brush,
    Floss,
    Rinse,
    OtherCare,
    Open,
    Replace,
    Symptom,
    Cleaning,
    Checkup,
    Treatment,
    Review,
    Profile,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Row {
    kind: Kind,
    date: String,
    time: String,
    teeth: Vec<u8>,
    seconds: Option<u32>,
    product: String,
    detail: String,
    note: String,
    lot: Option<String>,
    visit: Option<String>,
    plan: Option<String>,
}
fn tooth(n: u8) -> bool {
    match n / 10 {
        1..=4 => (1..=8).contains(&(n % 10)),
        5..=8 => (1..=5).contains(&(n % 10)),
        _ => false,
    }
}
fn text(s: &str, max: usize) -> bool {
    s.chars().count() <= max && !s.chars().any(char::is_control)
}
impl Row {
    fn valid(&self, now: Option<chrono::NaiveDateTime>) -> bool {
        use Kind::*;
        let raw = format!("{} {}", self.date, self.time);
        let Ok(dt) = chrono::NaiveDateTime::parse_from_str(&raw, "%Y-%m-%d %H:%M") else {
            return false;
        };
        let care = matches!(self.kind, Brush | Floss | Rinse | OtherCare);
        let supply = matches!(self.kind, Open | Replace);
        dt.format("%Y-%m-%d %H:%M").to_string() == raw
            && !self.date.starts_with("0000")
            && now.is_none_or(|v| dt <= v)
            && self.teeth.len() <= 52
            && self.teeth.iter().all(|n| tooth(*n))
            && self.teeth.windows(2).all(|w| w[0] < w[1])
            && self.seconds.is_none_or(|n| care && n <= 86400)
            && text(&self.product, 120)
            && text(&self.detail, 200)
            && text(&self.note, 1000)
            && (!supply || !self.product.trim().is_empty())
            && (care || supply || !self.detail.trim().is_empty())
            && (self.kind != Profile || !self.teeth.is_empty())
            && (care || supply || (self.product.is_empty() && self.lot.is_none()))
            && [&self.lot, &self.visit, &self.plan]
                .iter()
                .all(|id| id.as_ref().is_none_or(|s| is_id(s)))
    }
}
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
enum Action {
    Create,
    Edit,
    Void,
    Restore,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct OralChange {
    pub(super) operation: String,
    id: String,
    expected: usize,
    action: Action,
    row: Option<Row>,
    reason: String,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct OralEvent {
    pub oral: OralChange,
    account: String,
    member: String,
    at: String,
}
#[derive(Default)]
pub(super) struct Ledger {
    events: Vec<OralEvent>,
    revisions: BTreeMap<String, usize>,
    operations: BTreeMap<String, usize>,
}
#[derive(Serialize)]
pub struct OralDay {
    pub(super) id: String,
    date: String,
    time: String,
    kind: Kind,
}
impl Vault {
    pub fn oral_calendar(&mut self, token: &str) -> Result<Vec<OralDay>> {
        let guard = self.operation_guard(token)?;
        let ledger = member_records::read_ledger(self.db(token)?, None)?.3;
        let result = ledger.days()?;
        guard.check()?;
        Ok(result)
    }
}
impl Ledger {
    pub(super) fn days(self) -> Result<Vec<OralDay>> {
        let mut days = BTreeMap::new();
        for event in self.events {
            let c = event.oral;
            if let Some(r) = c.row {
                days.insert(
                    c.id.clone(),
                    (
                        OralDay {
                            id: c.id,
                            date: r.date,
                            time: r.time,
                            kind: r.kind,
                        },
                        false,
                    ),
                );
            } else {
                days.get_mut(&c.id).ok_or(INVALID)?.1 = c.action == Action::Void;
            }
        }
        let result = days
            .into_values()
            .filter_map(|(day, voided)| (!voided).then_some(day))
            .collect();
        Ok(result)
    }
}
impl Ledger {
    pub(super) fn push(
        &mut self,
        event: OralEvent,
        now: Option<chrono::NaiveDateTime>,
    ) -> Result<()> {
        use Action::*;
        let c = &event.oral;
        let new = c.action == Create;
        if ![&event.account, &event.member, &c.id, &c.operation]
            .iter()
            .all(|v| is_id(v))
            || !text(&c.reason, 200)
            || new != c.reason.trim().is_empty()
            || c.row.is_some() != matches!(c.action, Create | Edit)
            || c.row.as_ref().is_some_and(|r| !r.valid(now))
            || chrono::DateTime::parse_from_rfc3339(&event.at).is_err()
        {
            return Err(INVALID);
        }
        let n = self.revisions.get(&c.id).copied().unwrap_or(0);
        if c.expected != n {
            return Err(error_codes::RECORD_REVISION_CONFLICT);
        }
        if new != (n == 0) {
            return Err(CONFLICT);
        }
        if !new {
            let mut history = self.events.iter().rev().filter(|e| e.oral.id == c.id);
            let last = history.next().ok_or(CONFLICT)?;
            if (last.oral.action == Void) != (c.action == Restore) {
                return Err(CONFLICT);
            }
            if c.action == Edit {
                let old = std::iter::once(last)
                    .chain(history)
                    .find_map(|e| e.oral.row.as_ref())
                    .ok_or(CONFLICT)?;
                if c.row.as_ref() == Some(old) {
                    return Err(CONFLICT);
                }
            }
        }
        if self
            .operations
            .insert(c.operation.clone(), self.events.len())
            .is_some()
        {
            return Err(error_codes::OPERATION_CONFLICT);
        }
        self.revisions.insert(c.id.clone(), n + 1);
        self.events.push(event);
        Ok(())
    }
}
#[derive(Serialize)]
struct View {
    change: OralChange,
    at: String,
}
#[derive(Serialize)]
pub struct OralBook {
    events: Vec<View>,
    lots: BTreeMap<String, String>,
    visits: BTreeMap<String, String>,
}

pub(super) fn access(
    db: &mut Connection,
    account_db: &Connection,
    account: &str,
    member: &str,
    guard: &OperationGuard,
    change: Option<OralChange>,
) -> Result<OralBook> {
    guard.check()?;
    let behavior = if change.is_some() {
        rusqlite::TransactionBehavior::Immediate
    } else {
        rusqlite::TransactionBehavior::Deferred
    };
    let household = rusqlite::Transaction::new_unchecked(account_db, behavior).storage()?;
    let tx = db.transaction_with_behavior(behavior).storage()?;
    let lots = shared_cabinet::active_link_choices(&household, guard)?;
    let visits = encounter::encounter_labels(&tx)?;
    let mut ledger = member_records::read_ledger(&tx, None)?.3;
    if let Some(c) = change {
        if let Some(index) = ledger.operations.get(&c.operation) {
            let old = &ledger.events[*index];
            if old.account != account || old.member != member || old.oral != c {
                return Err(error_codes::OPERATION_CONFLICT);
            }
        } else {
            if let Some(r) = &c.row {
                if r.lot.as_ref().is_some_and(|k| !lots.contains_key(k))
                    || r.visit.as_ref().is_some_and(|k| !visits.contains_key(k))
                {
                    return Err(CONFLICT);
                }
                if let Some(plan) = &r.plan {
                    if !follow::list(&tx, None)?
                        .iter()
                        .any(|e| &e.edit.plan == plan)
                    {
                        return Err(CONFLICT);
                    }
                }
            }
            let event = OralEvent {
                oral: c,
                account: account.into(),
                member: member.into(),
                at: chrono::Utc::now().to_rfc3339(),
            };
            ledger.push(event.clone(), Some(chrono::Local::now().naive_local()))?;
            member_records::ensure(&tx)?;
            insert(&tx, &event)?;
        }
    }
    let events = ledger
        .events
        .into_iter()
        .map(|mut e| {
            if let Some(row) = &mut e.oral.row {
                row.lot = row.lot.take().filter(|id| {
                    e.account == account && e.member == member && lots.contains_key(id)
                });
                row.visit = row.visit.take().filter(|id| visits.contains_key(id));
            }
            View {
                change: e.oral,
                at: e.at,
            }
        })
        .collect();
    guard.check()?;
    tx.commit().storage()?;
    guard.check()?;
    Ok(OralBook {
        events,
        lots,
        visits,
    })
}
pub(super) fn insert(db: &Connection, e: &OralEvent) -> Result<()> {
    db.execute(
        "INSERT INTO member_records(operation,payload,original) VALUES(?,?,NULL)",
        params![e.oral.operation, serde_json::to_string(e).storage()?],
    )
    .storage()?;
    Ok(())
}
