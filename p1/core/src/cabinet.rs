//! Ordinary member cabinet. Medication events never mutate a lot's balance.
use super::*;
use crate::error_codes::INPUT_INVALID;
use chrono::NaiveDate;
use zeroize::Zeroize;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Category {
    Medicine,
    Supplement,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Lot {
    category: Category,
    name: String,
    owner: String,
    batch: String,
    pub(super) purchased: String,
    opened: String,
    pub(super) expires: String,
    location: String,
    unit: String,
    pub(super) balance: String,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Direction {
    Receive,
    Issue,
    Count,
    Correct,
    Dispose,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Movement {
    direction: Direction,
    amount: String,
    pub(super) date: String,
}

fn valid_date(s: &str) -> bool {
    s.len() == 10 && !s.starts_with("0000")
        && NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok_and(|d| d.to_string() == s)
}

// Exact millionths. Preserve the user's original decimal string on the movement.
const SCALE: u64 = 1_000_000;
pub(super) fn quantity(s: &str) -> Option<u64> {
    let (whole, fraction) = match s.split_once('.') {
        Some((_, "")) => return None,
        Some(pair) => pair,
        None => (s, ""),
    };
    if whole.is_empty() || whole.len() > 12 || fraction.len() > 6
        || !whole.bytes().chain(fraction.bytes()).all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some(whole.parse::<u64>().ok()? * SCALE
        + format!("{fraction:0<6}").parse::<u64>().ok()?)
}

impl Lot {
    pub(super) fn cabinet_link_label(&self)->String { format!("{} · {} · {} · {}",self.name,self.batch,self.owner,self.location) }
    pub(super) fn identity(&self) -> (Category, String, String, String) {
        (self.category, self.name.trim().to_lowercase(), self.batch.trim().to_lowercase(),
            self.owner.trim().to_lowercase())
    }

    pub(super) fn valid(&self) -> bool {
        [&self.name, &self.owner, &self.batch, &self.location, &self.unit]
            .iter().all(|s| !s.trim().is_empty() && s.chars().count() <= 120 && !s.chars().any(char::is_control))
            && self.unit.chars().count() <= 24
            && quantity(&self.balance).is_some()
            && valid_date(&self.expires)
            && (self.purchased.is_empty() || valid_date(&self.purchased))
            && (self.opened.is_empty() || valid_date(&self.opened) && self.opened >= self.purchased)
    }

    pub(super) fn recorded_by(&self, today: &str) -> bool {
        self.opened.as_str() <= today && self.purchased.as_str() <= today
    }

    pub(super) fn covers(&self, movement: &Movement) -> bool {
        movement.date >= self.purchased
            && (!matches!(movement.direction, Direction::Dispose) || movement.date > self.expires)
    }

    pub(super) fn metadata_edit(&self, next: &Self) -> bool {
        self.unit == next.unit && self.balance == next.balance && self != next
    }

    pub(super) fn apply(&self, movement: &Movement) -> Result<Self> {
        let old = quantity(&self.balance).ok_or(INPUT_INVALID)?;
        let amount = quantity(&movement.amount).ok_or(INPUT_INVALID)?;
        if !valid_date(&movement.date) || movement.date < self.purchased {
            return Err(INPUT_INVALID);
        }
        let next = match movement.direction {
            Direction::Receive if amount > 0 => old + amount,
            Direction::Issue if amount > 0 && amount <= old => old - amount,
            Direction::Dispose if amount > 0 && amount <= old && movement.date > self.expires => old - amount,
            Direction::Count => amount,
            Direction::Correct if amount != old => amount,
            _ => return Err(INPUT_INVALID),
        };
        if next >= SCALE * 1_000_000_000_000 {
            return Err(INPUT_INVALID);
        }
        let mut lot = self.clone();
        let decimal = format!("{}.{:06}", next / SCALE, next % SCALE);
        lot.balance = decimal.trim_end_matches('0').trim_end_matches('.').to_owned();
        Ok(lot)
    }
}

impl Drop for Lot {
    fn drop(&mut self) {
        for s in [&mut self.name, &mut self.owner, &mut self.batch, &mut self.purchased,
            &mut self.opened, &mut self.expires, &mut self.location, &mut self.unit, &mut self.balance] {
            s.zeroize();
        }
    }
}
