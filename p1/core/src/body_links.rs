//! C4: stable region numbers and current-version, ordinary member targets only.
use super::*;
use error_codes::{INPUT_INVALID as INVALID, RECORD_STATE_CONFLICT as CONFLICT};
use std::collections::{BTreeMap, HashSet};

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
enum Metric {
    Bp,
    Pulse,
    Weight,
    Glucose,
    Temp,
}
#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase", tag = "action", deny_unknown_fields)]
enum Edit {
    Show {
        visible: bool,
    },
    Map {
        region: u8,
        metrics: Vec<Metric>,
    },
    Link {
        region: u8,
        key: String,
    },
    Unlink {
        region: u8,
        key: String,
    },
    Hide {
        region: u8,
        key: String,
        hidden: bool,
    },
}
#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BodyChange {
    pub(super) operation: String,
    expected: usize,
    edit: Edit,
}
#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Event {
    pub body: BodyChange,
    at: String,
}

#[derive(Serialize, Default)]
pub struct BodyLinks {
    revision: usize,
    visible: Option<bool>,
    mapped: BTreeMap<u8, Vec<Metric>>,
    links: BTreeMap<u8, BTreeMap<String, bool>>,
    #[serde(skip)]
    events: BTreeMap<String, BodyChange>,
}
fn valid_key(key: &str) -> bool {
    match key.split_once(':') {
        Some(("symptom" | "episode" | "encounter", id)) => is_id(id),
        Some(("report", tail)) => tail.split_once(':').is_some_and(|(id, n)| {
            is_id(id)
                && n.parse::<usize>()
                    .is_ok_and(|v| v < 500 && v.to_string() == n)
        }),
        _ => false,
    }
}
fn active(db: &Connection) -> Result<HashSet<String>> {
    let mut keys: HashSet<_> = episode::encounter_keys(db)?
        .into_iter()
        .filter_map(|(k, on)| on.then_some(k))
        .collect();
    keys.extend(
        encounter::encounter_labels(db)?
            .into_keys()
            .map(|id| format!("encounter:{id}")),
    );
    keys.extend(reports::body_keys(db)?);
    Ok(keys)
}
impl BodyLinks {
    pub(super) fn push(&mut self, event: Event) -> Result<()> {
        let c = event.body;
        if !is_id(&c.operation)
            || chrono::DateTime::parse_from_rfc3339(&event.at).is_err()
            || self.events.contains_key(&c.operation)
        {
            return Err(INVALID);
        }
        if self.revision != c.expected {
            return Err(error_codes::RECORD_REVISION_CONFLICT);
        }
        match &c.edit {
            Edit::Show { visible } => self.visible = Some(*visible),
            Edit::Map { region, metrics } => {
                if *region >= 11
                    || metrics.len() > 5
                    || metrics.iter().collect::<HashSet<_>>().len() != metrics.len()
                {
                    return Err(INVALID);
                }
                self.mapped.insert(*region, metrics.clone());
            }
            Edit::Link { region, key }
            | Edit::Unlink { region, key }
            | Edit::Hide { region, key, .. } => {
                if *region >= 11 || !valid_key(key) {
                    return Err(INVALID);
                }
                let links = self.links.entry(*region).or_default();
                match &c.edit {
                    Edit::Link { .. } if !links.contains_key(key) => {
                        links.insert(key.clone(), false);
                    }
                    Edit::Unlink { .. } if links.remove(key).is_some() => {}
                    Edit::Hide { hidden, .. } => {
                        let value = links.get_mut(key).ok_or(CONFLICT)?;
                        if *value == *hidden {
                            return Err(CONFLICT);
                        }
                        *value = *hidden;
                    }
                    _ => return Err(CONFLICT),
                }
            }
        }
        self.revision += 1;
        self.events.insert(c.operation.clone(), c);
        Ok(())
    }
}
pub(super) fn insert(db: &Connection, e: &Event) -> Result<()> {
    db.execute(
        "INSERT INTO member_records(operation,payload,original) VALUES(?,?,NULL)",
        params![e.body.operation, serde_json::to_string(e).storage()?],
    )
    .storage()?;
    Ok(())
}
impl Vault {
    pub fn body_links(&mut self, token: &str, change: Option<BodyChange>) -> Result<BodyLinks> {
        let guard = self.operation_guard(token)?;
        let tx = self
            .db(token)?
            .transaction_with_behavior(if change.is_some() {
                rusqlite::TransactionBehavior::Immediate
            } else {
                rusqlite::TransactionBehavior::Deferred
            })
            .storage()?;
        let mut state = member_records::read_ledger(&tx, None)?.5;
        let keys = if state.links.is_empty() && change.is_none() {
            HashSet::new()
        } else {
            active(&tx)?
        };
        if let Some(c) = change {
            if let Some(prior) = state.events.get(&c.operation) {
                if prior != &c {
                    return Err(error_codes::OPERATION_CONFLICT);
                }
            } else {
                if let Edit::Link { key, .. } | Edit::Hide { key, .. } = &c.edit {
                    if !keys.contains(key) {
                        return Err(CONFLICT);
                    }
                }
                let e = Event {
                    body: c,
                    at: chrono::Utc::now().to_rfc3339(),
                };
                state.push(e.clone())?;
                member_records::ensure(&tx)?;
                insert(&tx, &e)?;
            }
        }
        state.links.retain(|_, links| {
            links.retain(|k, _| keys.contains(k));
            !links.is_empty()
        });
        guard.check()?;
        tx.commit().storage()?;
        guard.check()?;
        Ok(state)
    }
}
