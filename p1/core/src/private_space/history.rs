//! A v13/v14 envelope holds the complete revision history, including tombstones.
//! The outer SQLCipher schema has no per-record index or plaintext metadata.
use super::*;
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
    action: Action,
    at: Option<String>,
    text: String,
    reason: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    file: Option<files::Asset>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    target: String,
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
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrivateChange {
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
}

impl Drop for PrivateChange {
    fn drop(&mut self) {
        self.data.zeroize();
        self.name.zeroize();
        self.text.zeroize();
        self.reason.zeroize();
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
            revisions: vec![Revision {
                action: Action::Create,
                at,
                text: text.to_owned(),
                reason: String::new(),
                file: None,
                target: String::new(),
            }],
        }
    }
    fn validate(&self, first: bool) -> Result<()> {
        if !is_id(&self.id) || self.revisions.is_empty() {
            return Err("invalid");
        }
        let mut previous: Option<&Revision> = None;
        for r in &self.revisions {
            if !valid_text(&r.text)
                || match &r.at {
                    Some(s) => chrono::DateTime::parse_from_rfc3339(s).is_err(),
                    None => !first || previous.is_some(),
                }
            {
                return Err("invalid");
            }
            if r.file.is_some() != (r.action == Action::Attach)
                || r.target.is_empty()
                    == matches!(r.action, Action::Link | Action::Unlink | Action::Detach)
            {
                return Err("invalid");
            }
            let ok = match previous {
                None => r.action == Action::Create && r.reason.is_empty(),
                Some(p) => {
                    valid_text(&r.reason)
                        && match r.action {
                            Action::Create => false,
                            Action::Edit => p.action != Action::Void && p.text != r.text,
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
                return Err("invalid");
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
        return Err("privateFull");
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
            _ => return Err("invalid"),
        };
        let raw = unseal(key, &module.context(purpose, &self.salt), &self.record)?;
        let end = raw.iter().rposition(|b| *b != 0).ok_or("invalid")? + 1;
        let records: Vec<Record> = if legacy {
            let text = std::str::from_utf8(&raw[..end]).map_err(|_| "invalid")?;
            // The original format has a unique random salt but no creation date.
            let stable_id = self.salt.iter().map(|b| format!("{b:02x}")).collect();
            vec![Record::first(stable_id, text, None)]
        } else {
            serde_json::from_slice(&raw[..end]).map_err(|_| "invalid")?
        };
        if records.is_empty() {
            return Err("invalid");
        }
        let mut ids = HashSet::new();
        for (index, r) in records.iter().enumerate() {
            if !ids.insert(&r.id) {
                return Err("invalid");
            }
            r.validate(index == 0)?;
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
        let latest = self.records[0].revisions.last().ok_or("invalid")?;
        if latest.action == Action::Void {
            return Err("invalid");
        }
        Ok(Zeroizing::new(latest.text.clone()))
    }
    pub(super) fn apply(
        &mut self,
        change: &PrivateChange,
        file: Option<files::Asset>,
    ) -> Result<()> {
        if change.action == Action::Link && !self.available(&change.target) {
            return Err("invalid");
        }
        if change.action == Action::Create {
            if !change.id.is_empty() || !change.reason.is_empty() || !valid_text(&change.text) {
                return Err("invalid");
            }
            self.records
                .push(Record::first(id()?, &change.text, Some(now())));
        } else {
            let r = self
                .records
                .iter_mut()
                .find(|r| r.id == change.id)
                .ok_or("invalid")?;
            let text = if change.action == Action::Edit {
                change.text.clone()
            } else {
                if !change.text.is_empty() {
                    return Err("invalid");
                }
                r.revisions.last().ok_or("invalid")?.text.clone()
            };
            r.revisions.push(Revision {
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
    fn available(&self, target: &str) -> bool {
        if let Some(id) = target.strip_prefix("daily:") {
            self.daily.iter().any(|d| d.id == id)
        } else if let Some(id) = target.strip_prefix("private:") {
            self.active(id)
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
                    return Err("invalid");
                }
                match v.action {
                    Action::Attach => {
                        let f = v.file.as_ref().ok_or("invalid")?;
                        if !f.validate()
                            || !all.insert(&f.id)
                            || !e.files.as_ref().is_some_and(|i| i.contains_key(&f.id))
                        {
                            return Err("invalid");
                        }
                        if live.values().any(|digest| *digest == &f.digest) {
                            return Err("privateDuplicate");
                        }
                        live.insert(&f.id, &f.digest);
                    }
                    Action::Detach => {
                        if live.remove(&v.target).is_none() {
                            return Err("invalid");
                        }
                    }
                    Action::Link => {
                        if let Some(other) = v.target.strip_prefix("private:") {
                            if other == r.id || !self.records.iter().any(|item| item.id == other) {
                                return Err("invalid");
                            }
                        } else if !v.target.strip_prefix("daily:").is_some_and(is_id) {
                            return Err("invalid");
                        }
                        if !targets.insert(&v.target) {
                            return Err("privateDuplicate");
                        }
                    }
                    Action::Unlink => {
                        if !targets.remove(&v.target) {
                            return Err("invalid");
                        }
                    }
                    _ => (),
                }
            }
            if self.active(&r.id) {
                self.attached.extend(live.into_keys().cloned());
                for target in targets {
                    if let Some(other) = target.strip_prefix("private:") {
                        let mut pair = [r.id.as_str(), other];
                        pair.sort();
                        if !pairs.insert(pair) {
                            return Err("privateDuplicate");
                        }
                    }
                    self.links.push((r.id.clone(), target.clone()));
                }
            }
        }
        if all.len() != e.files.as_ref().map_or(0, |i| i.len()) {
            return Err("invalid");
        }
        Ok(())
    }

    pub(super) fn resolve(&mut self, db: &Connection) -> Result<()> {
        let entries = read(db)?;
        let edits = daily::list(db, &entries, None)?;
        let mut latest = std::collections::HashMap::new();
        for ev in &edits {
            latest.insert(&ev.edit.row.id, &ev.edit);
        }
        for original in &entries {
            let row = match latest.get(&original.id) {
                Some(edit) if edit.action == "voidResult" => continue,
                Some(edit) => &edit.row,
                None => original,
            };
            self.daily.push(Measurement {
                id: row.id.clone(),
                kind: row.kind.clone(),
                date: row.date.clone(),
                time: row.time.clone(),
                values: row.values.clone(),
            });
        }
        self.links = std::mem::take(&mut self.links)
            .into_iter()
            .filter(|(_, target)| self.available(target))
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
        self.lock_private(token)?;
        let mut e = snapshot(self.db(token)?)?.ok_or(LOCKED)?;
        let key = e.unwrap_key(module, credential)?;
        let mut book = e.book(&key, module)?;
        let Some(change) = change else {
            book.resolve(self.db(token)?)?;
            return Ok(book);
        };
        let previous = e.checksum();
        if change.stamp != book.stamp {
            return Err("revisionConflict");
        }
        if change.target.is_empty()
            == matches!(
                change.action,
                Action::Link | Action::Unlink | Action::Detach
            )
        {
            return Err("invalid");
        }
        let upload = if change.action == Action::Attach {
            if !book.active(&change.id) {
                return Err("invalid");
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
                return Err("invalid");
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
        book.apply(&change, file)?;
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
            return Err("revisionConflict");
        }
        tx.pragma_update(None, "user_version", e.version())
            .storage()?;
        tx.commit().storage()?;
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
        self.lock_private(token)?;
        let db = self.db(token)?;
        let e = snapshot(db)?.ok_or(LOCKED)?;
        let key = e.unwrap_key(module, credential)?;
        let book = e.book(&key, module)?;
        if book.stamp != stamp {
            return Err("revisionConflict");
        }
        if !book.active(owner) {
            return Err(LOCKED);
        }
        let asset = book
            .records
            .iter()
            .find(|r| r.id == owner)
            .ok_or(LOCKED)?
            .revisions
            .iter()
            .filter_map(|r| r.file.as_ref())
            .find(|f| f.id == file)
            .ok_or(LOCKED)?;
        asset.load(db, module, &key, &e.salt, owner)
    }
}
