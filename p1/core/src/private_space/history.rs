//! A v13/v14 envelope holds the complete revision history, including tombstones.
//! The outer SQLCipher schema has no per-record index or plaintext metadata.
use super::*;
#[path="safety_projection.rs"] mod safety_projection;
pub use safety_projection::SafetyBookView;
use super::safety::SafetyCard;
use std::collections::HashSet;
use zeroize::Zeroize;

pub(super) const BLOCK: usize = 16 * 1024;
pub(super) const CAP: usize = 4 * 1024 * 1024;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(super) enum Action {
    Create,
    Edit,
    Void,
    Restore,
    Attach,
    Detach,
    Link,
    Unlink,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Revision {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    card: Option<SafetyCard>,
    action: Action,
    at: Option<String>,
    text: String,
    reason: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    file: Option<files::Asset>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    target: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PeerEvent {
    target: String,
    linked: bool,
    reason: String,
    at: String,
}

fn endpoint(target: &str) -> (&str, Option<usize>) {
    match target.split_once('@') {
        Some((base, n)) => (base, Some(n.parse().unwrap_or(0))),
        None => (target, None),
    }
}

impl Record {
    fn validate_peers(&self, format: i64) -> Result<()> {
        let mut live = std::collections::BTreeMap::new();
        for event in &self.peers {
            let (base, version) = endpoint(&event.target);
            if format != 15 || !base.strip_prefix("peer:").is_some_and(is_id)
                || version == Some(0) || !valid_text(&event.reason)
                || chrono::DateTime::parse_from_rfc3339(&event.at).is_err() {
                return Err(crate::error_codes::INPUT_INVALID);
            }
            if event.linked {
                if live.insert(base, &event.target).is_some() {
                    return Err(crate::error_codes::PRIVATE_DUPLICATE);
                }
            } else if live.remove(base) != Some(&event.target) {
                return Err(crate::error_codes::INPUT_INVALID);
            }
        }
        Ok(())
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrivateScope {
    pub stamp: String,
    pub bodies: Vec<String>,
    pub history: Vec<String>,
    pub files: Vec<String>,
    pub reviewed: bool,
}

#[derive(Serialize)]
struct TextRevision<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    card: Option<SafetyCard>,
    version: usize,
    at: Option<&'a str>,
    action: Action,
    text: &'a str,
    reason: &'a str,
}

#[derive(Serialize)]
struct SelectedNote<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    card: Option<SafetyCard>,
    owner: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    body: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    history: Option<Vec<TextRevision<'a>>>,
}

impl PrivateBook {
    #[cfg(feature = "sexual-health-candidate")]
    pub(super) fn b2_section(&self, id: &str) -> Result<u8> {
        let r = self.records.iter().find(|r| r.id == id).and_then(|r| r.revisions.last())
            .ok_or(crate::error_codes::INPUT_INVALID)?;
        Ok(super::sexual_health::Event::decode(r.text.as_bytes(), chrono::NaiveDate::MAX)?.section)
    }

    #[cfg(feature = "sexual-health-candidate")]
    pub(super) fn visit_rows(&self, ids:&[String]) -> Result<Vec<(String,String)>> {
        let mut seen=std::collections::HashSet::new();
        if ids.is_empty() || ids.len()>100 {return Err(crate::error_codes::INPUT_INVALID);}
        ids.iter().map(|id|{
            let r=self.records.iter().find(|r|&r.id==id).and_then(|r|r.revisions.last())
                .filter(|r|r.action!=Action::Void && seen.insert(id))
                .ok_or(crate::error_codes::INPUT_INVALID)?;
            Ok(super::sexual_health::Event::decode(r.text.as_bytes(), chrono::NaiveDate::MAX)?.summary_fields())
        }).collect()
    }

    // Project text only. Never serialize the internal record, links or file metadata.
    pub(super) fn selected_text(&self, scope: &PrivateScope) -> Result<String> {
        if self.stamp != scope.stamp {
            return Err(crate::error_codes::RECORD_REVISION_CONFLICT);
        }
        if scope.bodies.is_empty() && scope.history.is_empty() && scope.files.is_empty()
            || !scope.files.is_empty() && !scope.reviewed {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        for list in [&scope.bodies, &scope.history, &scope.files] {
            if list.iter().collect::<HashSet<_>>().len() != list.len() {
                return Err(crate::error_codes::INPUT_INVALID);
            }
        }
        if scope.bodies.iter().chain(&scope.history).any(|id| !self.active(id))
            || scope.files.iter().any(|id| !self.attached.contains(id)) {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        let mut notes = Vec::new();
        for record in &self.records {
            let body = scope.bodies.contains(&record.id);
            let history = scope.history.contains(&record.id);
            if !body && !history { continue; }
            let revisions = record.revisions.iter().enumerate()
                .filter(|(_, r)| matches!(r.action, Action::Create | Action::Edit | Action::Void | Action::Restore))
                .map(|(i,r)| TextRevision {
                    card: r.card.as_ref().map(SafetyCard::for_export),
                    version: i + 1, at: r.at.as_deref(), action: r.action, text: &r.text, reason: &r.reason,
                });
            notes.push(SelectedNote {
                owner: &record.id,
                card: record.revisions.last().filter(|_| body).and_then(|r| r.card.as_ref()).map(SafetyCard::for_export),
                body: record.revisions.last().filter(|r| body && r.card.is_none()).map(|r| r.text.as_str()),
                history: history.then(|| revisions.collect()),
            });
        }
        serde_json::to_string(&notes).storage()
    }

    pub(super) fn hide_peers(&mut self) {
        for record in &mut self.records {
            record.peers.clear();
        }
    }

    fn valid_endpoint(&self, id: &str, version: Option<usize>) -> bool {
        self.active(id) && self.records.iter().any(|r| r.id == id &&
            version.is_none_or(|n| n > 0 && r.revisions.get(n - 1).is_some_and(|v| v.action != Action::Void)))
    }

    pub(super) fn apply_peer(&mut self, change: &PrivateChange, peer: &Self) -> Result<()> {
        let (base, version) = endpoint(&change.target);
        let id = base.strip_prefix("peer:").ok_or(crate::error_codes::INPUT_INVALID)?;
        if change.peer_stamp != peer.stamp {
            return Err(crate::error_codes::RECORD_REVISION_CONFLICT);
        }
        if !matches!(change.action, Action::Link | Action::Unlink) || !change.text.is_empty()
            || !change.replace.is_empty() || !self.active(&change.id) || !peer.valid_endpoint(id, version) {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        let other = peer.records.iter().find(|r| r.id == id).ok_or(crate::error_codes::INPUT_INVALID)?;
        let reverse = format!("peer:{}", change.id);
        if other.peers.iter().rev().find(|e| endpoint(&e.target).0 == reverse).is_some_and(|e| e.linked) {
            return Err(crate::error_codes::PRIVATE_DUPLICATE);
        }
        let record = self.records.iter_mut().find(|r| r.id == change.id).ok_or(crate::error_codes::INPUT_INVALID)?;
        record.peers.push(PeerEvent {
            target: change.target.clone(), linked: change.action == Action::Link,
            reason: change.reason.clone(), at: now(),
        });
        record.validate_peers(self.format)
    }
}

impl Drop for Revision {
    fn drop(&mut self) {
        self.text.zeroize();
        self.reason.zeroize();
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Record {
    id: String,
    revisions: Vec<Revision>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    peers: Vec<PeerEvent>,
}

#[derive(Serialize, Deserialize)]
pub struct PrivateBook {
    legacy: bool,
    pub(super) stamp: String,
    pub(super) records: Vec<Record>,
    format: i64,
    daily: Vec<Measurement>,
    links: Vec<(String, String)>,
    attached: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct Measurement {
    id: String,
    kind: String,
    date: String,
    time: String,
    values: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    versions: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrivateChange {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) card: Option<SafetyCard>,
    pub(super) stamp: String,
    pub(super) action: Action,
    pub(super) id: String,
    pub(super) text: String,
    pub(super) reason: String,
    #[serde(default)]
    pub(super) target: String,
    #[serde(default)]
    pub(super) name: String,
    #[serde(default)]
    pub(super) data: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub(super) replace: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub(super) peer_stamp: String,
    #[serde(default, skip_serializing)]
    pub(super) peer_nonce: String,
}

impl Drop for PrivateChange {
    fn drop(&mut self) {
        self.peer_nonce.zeroize();
        self.data.zeroize();
        self.name.zeroize();
        self.text.zeroize();
        self.reason.zeroize();
    }
}

// Only the v15 B2 body is a structured JSON event. Reasons and legacy
// free text retain the existing bound.
fn valid_body_text(s: &str, module: PrivateModule, format: i64) -> bool {
    #[cfg(feature = "sexual-health-candidate")]
    if format == 15 && module == PrivateModule::SexualHealth {
        return s.len() <= super::sexual_health::EVENT_BYTES && !s.trim().is_empty() && !s.contains('\0');
    }
    #[cfg(not(feature = "sexual-health-candidate"))]
    let _ = (module, format);
    valid_text(s)
}

#[cfg(feature = "sexual-health-candidate")]
#[cfg(test)]
mod capacity_tests {
    use super::*;
    #[test]
    fn extended_capacity_is_exclusive_to_v15_b2_bodies() {
        let over = "x".repeat(LIMIT + 1);
        assert!(valid_body_text(&over, PrivateModule::SexualHealth, 15));
        assert!(!valid_body_text(&over, PrivateModule::SexualHealth, 14));
        assert!(!valid_body_text(&over, PrivateModule::SafetyCard, 15));
        assert!(!valid_body_text(&over, PrivateModule::LinkTest, 15));
        assert!(!valid_text(&over));
    }
}

fn valid_text(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= LIMIT && !s.contains('\0')
}

fn now() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

impl Record {
    fn first(id: String, text: &str, at: Option<String>) -> Self {
        Self {
            id,
            peers: Vec::new(),
            revisions: vec![Revision {
                card: None,
                action: Action::Create,
                at,
                text: text.to_owned(),
                reason: String::new(),
                file: None,
                target: String::new(),
            }],
        }
    }
    fn validate(&self, first: bool, module: PrivateModule, format: i64) -> Result<()> {
        if !is_id(&self.id) || self.revisions.is_empty() {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        let mut previous: Option<&Revision> = None;
        for r in &self.revisions {
            let valid_body = match &r.card {
                Some(card) => r.text.is_empty() && card.valid(),
                None => valid_body_text(&r.text, module, format),
            };
            if !valid_body
                || match &r.at {
                    Some(s) => chrono::DateTime::parse_from_rfc3339(s).is_err(),
                    None => !first || previous.is_some(),
                }
            {
                return Err(crate::error_codes::INPUT_INVALID);
            }
            if r.file.is_some() != (r.action == Action::Attach)
                || r.target.is_empty()
                    == matches!(r.action, Action::Link | Action::Unlink | Action::Detach)
            {
                return Err(crate::error_codes::INPUT_INVALID);
            }
            let ok = match previous {
                None => r.action == Action::Create && r.reason.is_empty(),
                Some(p) => {
                    valid_text(&r.reason)
                        && p.card.is_some() == r.card.is_some()
                        && (r.action == Action::Edit || p.card == r.card)
                        && match r.action {
                            Action::Create => false,
                            Action::Edit => p.action != Action::Void && (p.text != r.text || p.card != r.card),
                            Action::Attach
                            | Action::Detach
                            | Action::Link
                            | Action::Unlink
                            | Action::Void => p.action != Action::Void && p.text == r.text,
                            Action::Restore => p.action == Action::Void && p.text == r.text,
                        }
                }
            };
            if !ok {
                return Err(crate::error_codes::INPUT_INVALID);
            }
            previous = Some(r);
        }
        Ok(())
    }
}

pub(super) fn encode(
    key: &[u8; 32],
    module: PrivateModule,
    salt: &[u8; 16],
    records: &[Record],
    format: i64,
) -> Result<Vec<u8>> {
    let mut bytes = Zeroizing::new(serde_json::to_vec(records).storage()?);
    let len = bytes.len().next_multiple_of(BLOCK);
    if len > CAP {
        return Err(crate::error_codes::PRIVATE_FULL);
    }
    bytes.resize(len, 0);
    seal(
        key,
        &module.context(
            match format {
                12 => b"/record".as_slice(),
                15 => b"/history-v15".as_slice(),
                14 => b"/history-v14".as_slice(),
                _ => b"/history-v13".as_slice(),
            },
            salt,
        ),
        &bytes,
    )
}

pub(super) fn initial(
    key: &[u8; 32],
    module: PrivateModule,
    salt: &[u8; 16],
    text: &str,
    format: i64,
) -> Result<Vec<u8>> {
    encode(
        key,
        module,
        salt,
        &[Record::first(id()?, text, Some(now()))],
        format,
    )
}

impl Envelope {
    pub(super) fn version(&self) -> i64 {
        self.format
    }

    pub(super) fn book(&self, key: &[u8; 32], module: PrivateModule) -> Result<PrivateBook> {
        let legacy = self.version() == 12;
        let purpose = match self.format {
            12 => b"/record".as_slice(),
            13 => b"/history-v13".as_slice(),
            14 => b"/history-v14".as_slice(),
            15 => b"/history-v15".as_slice(),
            _ => return Err(crate::error_codes::INPUT_INVALID),
        };
        let raw = unseal(key, &module.context(purpose, &self.salt), &self.record)?;
        let end = raw.iter().rposition(|b| *b != 0).ok_or(crate::error_codes::INPUT_INVALID)? + 1;
        let records: Vec<Record> = if legacy {
            let text = std::str::from_utf8(&raw[..end]).map_err(|_| crate::error_codes::INPUT_INVALID)?;
            // The original format has a unique random salt but no creation date.
            let stable_id = self.salt.iter().map(|b| format!("{b:02x}")).collect();
            vec![Record::first(stable_id, text, None)]
        } else {
            serde_json::from_slice(&raw[..end]).map_err(|_| crate::error_codes::INPUT_INVALID)?
        };
        let safety = self.format == 15 && module == PrivateModule::SafetyCard;
        let linktest = self.format == 15 && module == PrivateModule::LinkTest;
        #[cfg(feature = "sexual-health-candidate")]
        let b2 = self.format == 15 && module == PrivateModule::SexualHealth;
        #[cfg(not(feature = "sexual-health-candidate"))]
        let b2 = false;
        if records.is_empty() && !safety && !linktest && !b2 {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        let mut ids = HashSet::new();
        let mut has_card = false;
        for (index, r) in records.iter().enumerate() {
            if !ids.insert(&r.id) {
                return Err(crate::error_codes::INPUT_INVALID);
            }
            r.validate(index == 0, module, self.format)?;
            r.validate_peers(self.format)?;
            #[cfg(feature = "sexual-health-candidate")]
            if module == PrivateModule::SexualHealth {
                let mut section = None;
                for rev in &r.revisions {
                    // A clock rollback must not invalidate an existing encrypted history.
                    let event = super::sexual_health::Event::decode(rev.text.as_bytes(), chrono::NaiveDate::MAX)?;
                    if section.replace(event.section).is_some_and(|prior| prior != event.section)
                        || !match rev.action {
                            Action::Create | Action::Edit | Action::Void | Action::Restore => true,
                            Action::Attach | Action::Detach => event.section == 4,
                            _ => false,
                        }
                    {
                        return Err(crate::error_codes::INPUT_INVALID);
                    }

                }
            }
            if r.revisions[0].card.is_some() {
                if !safety || has_card {
                    return Err(crate::error_codes::PRIVATE_DUPLICATE);
                }
                has_card = true;
                for card in r.revisions.iter().filter_map(|v| v.card.as_ref()) {
                    if card.evidence().any(|id| !self.files.as_ref().is_some_and(|index| index.contains_key(id))) {
                        return Err(crate::error_codes::INPUT_INVALID);
                    }
                }
            }
        }
        let mut book = PrivateBook {
            legacy,
            stamp: self.checksum().iter().map(|b| format!("{b:02x}")).collect(),
            records,
            format: self.version(),
            daily: Vec::new(),
            links: Vec::new(),
            attached: Vec::new(),
        };
        book.replay(self)?;
        Ok(book)
    }
}

impl PrivateBook {
    pub(super) fn stamp(&self) -> &str {
        &self.stamp
    }
    pub(super) fn first_text(&self) -> Result<Zeroizing<String>> {
        let latest = self.records.first().and_then(|r| r.revisions.last()).ok_or(crate::error_codes::INPUT_INVALID)?;
        if latest.action == Action::Void {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        Ok(Zeroizing::new(latest.text.clone()))
    }
    pub(super) fn apply(
        &mut self,
        module: PrivateModule,
        change: &PrivateChange,
        file: Option<files::Asset>,
    ) -> Result<()> {
        if let Some(card) = &change.card {
            if self.format != 15 || !matches!(change.action, Action::Create | Action::Edit)
                || !change.text.is_empty() || !card.valid() {
                return Err(crate::error_codes::INPUT_INVALID);
            }
            let previous = self.records.iter().find(|r| r.id == change.id)
                .and_then(|r| r.revisions.last()).and_then(|r| r.card.as_ref());
            for id in card.evidence() {
                if !self.attached.iter().any(|file| file == id)
                    && !previous.is_some_and(|card| card.evidence().any(|old| old == id)) {
                    return Err(crate::error_codes::INPUT_INVALID);
                }
            }
        }
        if !change.replace.is_empty() {
            if self.format != 15 || change.action != Action::Attach || !self.attached.contains(&change.replace) {
                return Err(crate::error_codes::INPUT_INVALID);
            }
            let old = self.find_asset(&change.id, &change.replace).ok_or(crate::error_codes::INPUT_INVALID)?;
            if file.as_ref().is_some_and(|f| f.digest == old.digest) {
                return Err(crate::error_codes::PRIVATE_DUPLICATE);
            }
            let record = self.records.iter_mut().find(|r| r.id == change.id).ok_or(crate::error_codes::INPUT_INVALID)?;
            record.revisions.push(Revision {
                card: record.revisions.last().unwrap().card.clone(),
                action: Action::Detach, at: Some(now()),
                text: record.revisions.last().unwrap().text.clone(),
                reason: change.reason.clone(), file: None, target: old.id,
            });
        }
        if change.action == Action::Link && !self.available(&change.id, &change.target) {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        if change.action == Action::Create {
            if !change.id.is_empty() || !change.reason.is_empty() || (change.card.is_none() && !valid_body_text(&change.text, module, self.format)) {
                return Err(crate::error_codes::INPUT_INVALID);
            }
            let mut record = Record::first(id()?, &change.text, Some(now()));
            record.revisions[0].card = change.card.clone();
            self.records.push(record);
        } else {
            let r = self
                .records
                .iter_mut()
                .find(|r| r.id == change.id)
                .ok_or(crate::error_codes::INPUT_INVALID)?;
            let text = if change.action == Action::Edit {
                change.text.clone()
            } else {
                if !change.text.is_empty() {
                    return Err(crate::error_codes::INPUT_INVALID);
                }
                r.revisions.last().ok_or(crate::error_codes::INPUT_INVALID)?.text.clone()
            };
            let card = if change.action == Action::Edit {
                change.card.clone()
            } else {
                r.revisions.last().and_then(|v| v.card.clone())
            };
            r.revisions.push(Revision {
                card,
                action: change.action,
                at: Some(now()),
                text,
                reason: change.reason.clone(),
                file,
                target: change.target.clone(),
            });
        }
        Ok(())
    }
}

impl PrivateBook {
    fn available(&self, owner: &str, target: &str) -> bool {
        let (base, version) = endpoint(target);
        if let Some(id) = base.strip_prefix("daily:") {
            self.daily.iter().any(|d| d.id == id && version.is_none_or(|n|
                n > 0 && d.versions.get(n - 1).is_some_and(|value| !value.is_empty())))
        } else if let Some(id) = base.strip_prefix("from-daily:") {
            self.format == 15 && self.daily.iter().any(|d| d.id == id) && self.valid_endpoint(owner, version)
        } else if let Some(id) = base.strip_prefix("private:") {
            self.valid_endpoint(id, version)
        } else {
            false
        }
    }
    pub(super) fn active(&self, id: &str) -> bool {
        self.records
            .iter()
            .any(|r| r.id == id && r.revisions.last().is_some_and(|v| v.action != Action::Void))
    }
    pub(super) fn active_assets(&self) -> Vec<(String, files::Asset)> {
        let mut result = Vec::new();
        for record in &self.records {
            if !self.active(&record.id) {
                continue;
            }
            let mut live: std::collections::BTreeMap<String, files::Asset> =
                std::collections::BTreeMap::new();
            for revision in &record.revisions {
                match revision.action {
                    Action::Attach => {
                        if let Some(asset) = &revision.file {
                            live.insert(asset.id.clone(), asset.clone());
                        }
                    }
                    Action::Detach => {
                        live.remove(&revision.target);
                    }
                    _ => (),
                }
            }
            result.extend(live.into_values().map(|asset| (record.id.clone(), asset)));
        }
        result.sort_by(|(_, a), (_, b)| a.id.cmp(&b.id));
        result
    }
    pub(super) fn find_asset(&self, owner: &str, file: &str) -> Option<files::Asset> {
        self.records
            .iter()
            .find(|record| record.id == owner)?
            .revisions
            .iter()
            .filter_map(|revision| revision.file.as_ref())
            .find(|asset| asset.id == file)
            .cloned()
    }
    // Only encrypted history owns edges. Neither endpoint is copied into a public snapshot.
    fn replay(&mut self, e: &Envelope) -> Result<()> {
        let mut all = HashSet::new();
        let mut pairs = HashSet::new();
        for r in &self.records {
            let mut live = std::collections::BTreeMap::new();
            let mut targets = std::collections::BTreeSet::new();
            for v in &r.revisions {
                if matches!(
                    v.action,
                    Action::Attach | Action::Detach | Action::Link | Action::Unlink
                ) && e.files.is_none()
                {
                    return Err(crate::error_codes::INPUT_INVALID);
                }
                match v.action {
                    Action::Attach => {
                        let f = v.file.as_ref().ok_or(crate::error_codes::INPUT_INVALID)?;
                        if !f.validate(e.module)
                            || !all.insert(&f.id)
                            || !e.files.as_ref().is_some_and(|i| i.contains_key(&f.id))
                        {
                            return Err(crate::error_codes::INPUT_INVALID);
                        }
                        if live.values().any(|digest| *digest == &f.digest) {
                            return Err(crate::error_codes::PRIVATE_DUPLICATE);
                        }
                        live.insert(&f.id, &f.digest);
                    }
                    Action::Detach => {
                        if live.remove(&v.target).is_none() {
                            return Err(crate::error_codes::INPUT_INVALID);
                        }
                    }
                    Action::Link => {
                        let (base, version) = endpoint(&v.target);
                        if version == Some(0) || (version.is_some() && self.format != 15) {
                            return Err(crate::error_codes::INPUT_INVALID);
                        }
                        if let Some(other) = base.strip_prefix("private:") {
                            if other == r.id || !self.records.iter().any(|item| item.id == other && version.is_none_or(|n| n <= item.revisions.len())) {
                                return Err(crate::error_codes::INPUT_INVALID);
                            }
                        } else if let Some(id) = base.strip_prefix("from-daily:") {
                            if self.format != 15 || !is_id(id) || version.is_some_and(|n| n > r.revisions.len()) {
                                return Err(crate::error_codes::INPUT_INVALID);
                            }
                        } else if !base.strip_prefix("daily:").is_some_and(is_id) {
                            return Err(crate::error_codes::INPUT_INVALID);
                        }
                        if !targets.insert(&v.target) {
                            return Err(crate::error_codes::PRIVATE_DUPLICATE);
                        }
                    }
                    Action::Unlink => {
                        if !targets.remove(&v.target) {
                            return Err(crate::error_codes::INPUT_INVALID);
                        }
                    }
                    _ => (),
                }
            }
            if self.active(&r.id) {
                self.attached.extend(live.into_keys().cloned());
                for target in targets {
                    if let Some(other) = endpoint(target).0.strip_prefix("private:") {
                        let mut pair = [r.id.as_str(), other];
                        pair.sort();
                        if !pairs.insert(pair) {
                            return Err(crate::error_codes::PRIVATE_DUPLICATE);
                        }
                    }
                    self.links.push((r.id.clone(), target.clone()));
                }
            }
        }
        if all.len() != e.files.as_ref().map_or(0, |i| i.len()) {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        Ok(())
    }

    pub(super) fn resolve(&mut self, db: &Connection) -> Result<()> {
        let entries = read(db)?;
        let edits = daily::list(db, &entries, None)?;
        let mut latest = std::collections::HashMap::new();
        const VOID: &str = "voidResult";
        let mut versions = std::collections::HashMap::<_, Vec<String>>::new();
        let display = |r: &Entry| format!("{} {} · {}", r.date, r.time, r.values.join(" / "));
        for ev in &edits {
            latest.insert(&ev.edit.row.id, &ev.edit);
            if self.format == 15 {
                versions.entry(&ev.edit.row.id).or_default().push(
                    if ev.edit.action == VOID { String::new() } else { display(&ev.edit.row) }
                );
            }
        }
        for original in &entries {
            let row = match latest.get(&original.id) {
                Some(edit) if edit.action == VOID => continue,
                Some(edit) => &edit.row,
                None => original,
            };
            self.daily.push(Measurement {
                id: row.id.clone(),
                kind: row.kind.clone(),
                date: row.date.clone(),
                time: row.time.clone(),
                values: row.values.clone(),
                versions: if self.format == 15 {
                    std::iter::once(display(original))
                        .chain(versions.remove(&original.id).unwrap_or_default()).collect()
                } else { vec![] },
            });
        }
        self.links = std::mem::take(&mut self.links)
            .into_iter()
            .filter(|(owner, target)| self.available(owner, target))
            .collect();
        Ok(())
    }
}

impl Vault {
    pub fn private_book(
        &mut self,
        token: &str,
        module: PrivateModule,
        credential: PrivateCredential<'_>,
        change: Option<PrivateChange>,
    ) -> Result<PrivateBook> {
        let guard=self.operation_guard(token)?;
        self.lock_private(token)?;
        let mut e = snapshot(self.db(token)?)?.ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
        let key = e.unwrap_key(module, credential)?;
        let mut book = e.book(&key, module)?;
        let Some(change) = change else {
            book.resolve(self.db(token)?)?;
            guard.check()?;
            return Ok(book);
        };
        let previous = e.checksum();
        if change.stamp != book.stamp {
            return Err(crate::error_codes::RECORD_REVISION_CONFLICT);
        }
        if change.target.is_empty()
            == matches!(
                change.action,
                Action::Link | Action::Unlink | Action::Detach
            )
        {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        let upload = if change.action == Action::Attach {
            if !book.active(&change.id) {
                return Err(crate::error_codes::INPUT_INVALID);
            }
            Some(files::Asset::prepare(
                module,
                &key,
                &e.salt,
                &change.id,
                &change.name,
                &change.data,
            )?)
        } else {
            if !change.data.is_empty() || !change.name.is_empty() {
                return Err(crate::error_codes::INPUT_INVALID);
            }
            None
        };
        let tx = self
            .db(token)?
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .storage()?;
        book.resolve(&tx)?;
        let needs_files =
            e.files.is_none() && matches!(change.action, Action::Attach | Action::Link);
        if needs_files {
            tx.execute_batch(files::SQL).storage()?;
            e.files = Some(files::Index::new());
        }
        if e.format == 12 {
            e.format = 13;
        }
        if needs_files && e.format == 13 {
            e.format = 14;
        }
        let file = if let Some((file, data)) = upload {
            file.insert(&tx, &data)?;
            e.files = Some(files::index(&tx)?);
            Some(file)
        } else {
            None
        };
        book.apply(module, &change, file)?;
        e.record = encode(&key, module, &e.salt, &book.records, e.format)?;
        let mut checked = e.book(&key, module)?;
        checked.resolve(&tx)?;
        if tx
            .execute(
                "UPDATE private_space SET record=?,checksum=? WHERE id=1 AND checksum=?",
                params![e.record, e.checksum(), previous],
            )
            .storage()?
            != 1
        {
            return Err(crate::error_codes::RECORD_REVISION_CONFLICT);
        }
        member_records::set_base(&tx, e.version())?;
        guard.check()?;
        tx.commit().storage()?;
        guard.check()?;
        Ok(checked)
    }

    pub fn private_original(
        &mut self,
        token: &str,
        module: PrivateModule,
        credential: PrivateCredential<'_>,
        stamp: &str,
        owner: &str,
        file: &str,
    ) -> Result<Zeroizing<Vec<u8>>> {
        let guard=self.operation_guard(token)?;
        self.lock_private(token)?;
        let db = self.db(token)?;
        let e = snapshot(db)?.ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
        let key = e.unwrap_key(module, credential)?;
        let book = e.book(&key, module)?;
        if book.stamp != stamp {
            return Err(crate::error_codes::RECORD_REVISION_CONFLICT);
        }
        if !book.active(owner) {
            return Err(crate::error_codes::PRIVATE_GRANT_EXPIRED);
        }
        let asset = book
            .records
            .iter()
            .find(|r| r.id == owner)
            .ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?
            .revisions
            .iter()
            .filter_map(|r| r.file.as_ref())
            .find(|f| f.id == file)
            .ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
        let result=asset.load(db, module, &key, &e.salt, owner)?;
        guard.check()?;
        Ok(result)
    }
}
