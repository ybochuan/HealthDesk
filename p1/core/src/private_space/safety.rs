//! Member safety card. Evidence is an immutable original ID in the same module.
use super::*;
use zeroize::Zeroize;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SafetyCard {
    contacts: Vec<Contact>,
    allergies: Vec<Allergy>,
    notes: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Contact {
    name: String,
    relationship: String,
    phone: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Allergy {
    substance: String,
    source: String,
    confirmed: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    evidence: String,
}

fn field(value: &str, max: usize) -> bool {
    value.chars().count() <= max && !value.chars().any(char::is_control)
}

impl SafetyCard {
    pub(super) fn valid(&self) -> bool {
        self.contacts.len() <= 10
            && self.allergies.len() <= 32
            && self.notes.chars().count() <= 1000
            && !self.notes.contains('\0')
            && !(self.contacts.is_empty() && self.allergies.is_empty() && self.notes.trim().is_empty())
            && self.contacts.iter().all(|c| {
                field(&c.name, 80) && !c.name.trim().is_empty()
                    && field(&c.relationship, 60) && field(&c.phone, 48)
                    && c.phone.chars().any(|ch| ch.is_ascii_digit())
            })
            && self.allergies.iter().all(|a| {
                a.confirmed && field(&a.substance, 120) && !a.substance.trim().is_empty()
                    && field(&a.source, 240) && !a.source.trim().is_empty()
                    && (a.evidence.is_empty() || is_id(&a.evidence))
            })
    }

    pub(super) fn evidence(&self) -> impl Iterator<Item = &str> {
        self.allergies.iter().map(|a| a.evidence.as_str()).filter(|id| !id.is_empty())
    }

    pub(super) fn for_candidate(&self, owns: impl Fn(&str)->bool) -> Self {
        let mut card = self.clone();
        for a in &mut card.allergies {
            if !owns(&a.evidence) { a.evidence.clear(); }
        }
        card
    }

    // A7 exports text and original files independently. Do not leak unselected IDs.
    pub(super) fn for_export(&self) -> Self {
        let mut card = self.clone();
        for a in &mut card.allergies {
            a.evidence.clear();
        }
        card
    }
}

impl Drop for SafetyCard {
    fn drop(&mut self) {
        self.notes.zeroize();
        for c in &mut self.contacts {
            c.name.zeroize();
            c.relationship.zeroize();
            c.phone.zeroize();
        }
        for a in &mut self.allergies {
            a.substance.zeroize();
            a.source.zeroize();
            a.evidence.zeroize();
        }
    }
}
