//! v15 native-only private access for the two independent modules.
//! A grant only permits reads; writes and exports have separate confirmations.
//! The locked manifest is authenticated without a key so backups can verify it.
use super::*;
use crate::{Opened, Vault};
use base64::{engine::general_purpose::STANDARD, Engine};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;

const GRANT_TTL: Duration = Duration::from_secs(300);
const CONFIRM_TTL: Duration = Duration::from_secs(120);

struct Grant {
    nonce: String,
    issued: Instant,
    key: Key,
}

struct WriteTicket {
    module: PrivateModule,
    grant: String,
    operation: String,
    expires: Instant,
}

#[derive(Clone)]
struct ExportPermit {
    module: PrivateModule,
    grant: String,
    operation: String,
    stamp: String,
    manifest: Vec<PrivateExportEntry>,
    expires: Instant,
}

struct ExportBatch {
    module: PrivateModule,
    expires: Instant,
    temp_path: PathBuf,
    writer: Option<BufWriter<File>>,
    written: usize,
}

struct Hook {
    fault: String,
    after: u32,
}

#[derive(Default)]
pub(crate) struct Access {
    grants: BTreeMap<PrivateModule, Grant>,
    writes: BTreeMap<String, WriteTicket>,
    exports: BTreeMap<String, ExportPermit>,
    clock: Option<Instant>,
    hooks: BTreeMap<String, Hook>,
    sim_disabled: BTreeSet<PrivateModule>,
    batch: Option<ExportBatch>,
    lock_requested: bool,
}

impl Drop for Access {
    fn drop(&mut self) {
        self.abort_batch();
    }
}

impl Access {
    pub(crate) fn now(&self) -> Instant {
        self.clock.unwrap_or_else(Instant::now)
    }

    pub(crate) fn prune(&mut self, now: Instant) {
        self.grants
            .retain(|_, grant| now < grant.issued + GRANT_TTL);
        let valid_grants = self.grants.keys().copied().collect::<BTreeSet<_>>();
        self.writes
            .retain(|_, ticket| now < ticket.expires && valid_grants.contains(&ticket.module));
        self.exports
            .retain(|_, permit| now < permit.expires && valid_grants.contains(&permit.module));
        let invalid_batch = self.batch.as_ref().is_some_and(|batch| {
            now >= batch.expires
                || self.sim_disabled.contains(&batch.module)
                || !self
                    .grants
                    .get(&batch.module)
                    .is_some_and(|grant| grant.issued + GRANT_TTL > now)
        });
        if invalid_batch {
            self.abort_batch();
        }
    }

    fn abort_batch(&mut self) {
        if let Some(mut batch) = self.batch.take() {
            // Drop the open handle before deleting a partially written file.
            batch.writer = None;
            let _ = fs::remove_file(&batch.temp_path);
        }
    }

    fn clear_grants(&mut self) {
        self.grants.clear();
        self.writes.clear();
        self.exports.clear();
        self.abort_batch();
    }

    pub(super) fn clear_module(&mut self, module: PrivateModule) {
        self.grants.remove(&module);
        self.writes.retain(|_, ticket| ticket.module != module);
        self.exports.retain(|_, permit| permit.module != module);
        if self
            .batch
            .as_ref()
            .is_some_and(|batch| batch.module == module)
        {
            self.abort_batch();
        }
    }

    pub(super) fn clear(&mut self) {
        self.clear_grants();
        self.sim_disabled.clear();
        self.hooks.clear();
        self.lock_requested = false;
        self.clock = None;
    }

    fn insert_grant(&mut self, module: PrivateModule, nonce: String, key: Key, now: Instant) {
        self.clear_module(module);
        self.grants.insert(
            module,
            Grant {
                nonce,
                issued: now,
                key,
            },
        );
    }

    fn grant_for(&mut self, module: PrivateModule, nonce: &str, now: Instant) -> Result<Key> {
        self.prune(now);
        let grant = self.grants.get(&module).ok_or(LOCKED)?;
        if grant.issued + GRANT_TTL <= now || grant.nonce != nonce {
            return Err(LOCKED);
        }
        Ok(Zeroizing::new((*grant.key).clone()))
    }

    fn grant_nonce_matches(&self, module: PrivateModule, nonce: &str) -> bool {
        self.grants
            .get(&module)
            .is_some_and(|grant| grant.nonce == nonce)
    }

    fn set_hook(&mut self, operation: &str, point: &str, fault: &str, after: u32) {
        self.hooks.insert(
            format!("{operation}|{point}"),
            Hook {
                fault: fault.to_owned(),
                after,
            },
        );
    }

    fn fire(
        &mut self,
        module: PrivateModule,
        operation: &str,
        point: &str,
        seen: u32,
    ) -> Result<()> {
        let key = format!("{operation}|{point}");
        let Some(hook) = self.hooks.get(&key) else {
            return Ok(());
        };
        if seen < hook.after {
            return Ok(());
        }
        let fault = hook.fault.clone();
        self.hooks.remove(&key);
        match fault.as_str() {
            "expire" => {
                let base = self.now();
                self.clock = Some(base + GRANT_TTL + Duration::from_secs(1));
                self.clear_grants();
                Err("privateExpired")
            }
            "revoke" => {
                self.clear_grants();
                Err("revoked")
            }
            "switch" => {
                self.clear_grants();
                Err("revoked")
            }
            "disable" => {
                self.sim_disabled.insert(module);
                self.clear_grants();
                Err("privateDisabled")
            }
            "lock" => {
                self.lock_requested = true;
                self.clear_grants();
                Err("locked")
            }
            _ => Err("invalid"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrivateExportEntry {
    pub owner: String,
    pub id: String,
    pub name: String,
    pub size: usize,
    pub digest: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PrivateModuleStatus {
    pub code: String,
    pub exists: bool,
    pub enabled: bool,
}

#[derive(Serialize)]
struct PrivateExportRecord {
    owner: String,
    id: String,
    name: String,
    size: usize,
    digest: String,
    data: String,
}

fn export_manifest(book: &PrivateBook) -> Vec<PrivateExportEntry> {
    book.active_assets()
        .into_iter()
        .map(|(owner, asset)| PrivateExportEntry {
            owner,
            id: asset.id,
            name: asset.name,
            size: asset.size,
            digest: asset.digest,
        })
        .collect()
}

fn abort_err<T>(active: &mut Opened, error: &'static str) -> Result<T> {
    active.private_access.abort_batch();
    Err(error)
}

fn operation_valid(operation: &str) -> bool {
    !operation.is_empty() && operation.len() <= 128 && !operation.chars().any(char::is_control)
}

impl Vault {
    /// Read-only module availability for the native preview surface. This does
    /// not create the v15 schema or enable legacy spaces.
    pub fn private_status(&mut self, token: &str) -> Result<Vec<PrivateModuleStatus>> {
        self.touch(token)?;
        let active = self.active.as_ref().ok_or("locked")?;
        let store = snapshot_multi(&active.db)?;
        Ok([PrivateModule::SafetyCard, PrivateModule::MedicineCabinet]
            .into_iter()
            .map(|module| PrivateModuleStatus {
                code: module.code().to_owned(),
                exists: store
                    .as_ref()
                    .is_some_and(|store| store.spaces.contains_key(&module)),
                enabled: store
                    .as_ref()
                    .is_none_or(|store| !store.disabled.contains(&module)),
            })
            .collect())
    }

    /// Create one independent v15 module space. Existing v12-v14 spaces are
    /// never silently migrated by this entry point.
    pub fn private_init(
        &mut self,
        token: &str,
        module: PrivateModule,
        pass: &str,
        text: &str,
    ) -> Result<Key> {
        self.touch(token)?;
        if text.trim().is_empty() || text.len() > LIMIT || text.contains('\0') {
            return Err("invalid");
        }
        let exists = {
            let db = self.db(token)?;
            snapshot_multi(db)?.is_some_and(|store| store.spaces.contains_key(&module))
        };
        if exists {
            return Err("privateExists");
        }
        let salt = *random::<16>()?;
        let data_key = random::<32>()?;
        let recovery = random::<32>()?;
        let envelope = Envelope {
            salt,
            password: seal(
                &*derive(pass, &salt)?,
                &module.context(b"/password", &salt),
                data_key.as_ref(),
            )?,
            recovery: seal(
                &recovery,
                &module.context(b"/recovery", &salt),
                data_key.as_ref(),
            )?,
            record: history::initial(&data_key, module, &salt, text, 15)?,
            files: Some(files::Index::new()),
            refs: Some(files::Index::new()),
            format: 15,
            module: Some(module),
        };
        let tx = {
            let db = self.db(token)?;
            db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        }
        .storage()?;
        ensure_v15(&tx)?;
        let exists: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM private_spaces WHERE module=?)",
                [module.code()],
                |row| row.get(0),
            )
            .storage()?;
        if exists {
            return Err("privateExists");
        }
        insert_v15_space(&tx, module, &envelope)?;
        tx.execute(
            "DELETE FROM private_module_state WHERE module=?",
            [module.code()],
        )
        .storage()?;
        tx.commit().storage()?;
        Ok(recovery)
    }

    pub fn private_authorize(
        &mut self,
        token: &str,
        module: PrivateModule,
        credential: PrivateCredential<'_>,
    ) -> Result<String> {
        self.touch(token)?;
        let active = self.active.as_mut().ok_or("locked")?;
        if active.private_access.sim_disabled.contains(&module) {
            return Err("privateDisabled");
        }
        let store = snapshot_multi(&active.db)?.ok_or(LOCKED)?;
        if store.disabled.contains(&module) {
            return Err("privateDisabled");
        }
        let envelope = store.spaces.get(&module).ok_or(LOCKED)?;
        let key = envelope.unwrap_key(module, credential)?;
        let _ = envelope.book(&key, module)?;
        let nonce = id()?;
        let now = active.private_access.now();
        active
            .private_access
            .insert_grant(module, nonce.clone(), key, now);
        Ok(nonce)
    }

    pub fn private_read(
        &mut self,
        token: &str,
        module: PrivateModule,
        nonce: &str,
    ) -> Result<Zeroizing<String>> {
        self.touch(token)?;
        let active = self.active.as_mut().ok_or("locked")?;
        let now = active.private_access.now();
        let key = active.private_access.grant_for(module, nonce, now)?;
        if active.private_access.sim_disabled.contains(&module) {
            return Err("privateDisabled");
        }
        let store = snapshot_multi(&active.db)?.ok_or(LOCKED)?;
        if store.disabled.contains(&module) {
            return Err("privateDisabled");
        }
        let envelope = store.spaces.get(&module).ok_or(LOCKED)?;
        envelope.book(&key, module)?.first_text()
    }

    /// Read the unlocked module's history and current version stamp under a
    /// read-only grant. The returned book contains no original file bytes.
    pub fn private_view(
        &mut self,
        token: &str,
        module: PrivateModule,
        nonce: &str,
    ) -> Result<PrivateBook> {
        self.touch(token)?;
        let active = self.active.as_mut().ok_or("locked")?;
        let now = active.private_access.now();
        let key = active.private_access.grant_for(module, nonce, now)?;
        if active.private_access.sim_disabled.contains(&module) {
            return Err("privateDisabled");
        }
        let store = snapshot_multi(&active.db)?.ok_or(LOCKED)?;
        if store.disabled.contains(&module) {
            return Err("privateDisabled");
        }
        let envelope = store.spaces.get(&module).ok_or(LOCKED)?;
        let mut book = envelope.book(&key, module)?;
        book.resolve(&active.db)?;
        Ok(book)
    }

    pub fn private_revoke(
        &mut self,
        token: &str,
        module: PrivateModule,
        nonce: &str,
    ) -> Result<()> {
        self.touch(token)?;
        let active = self.active.as_mut().ok_or("locked")?;
        let now = active.private_access.now();
        active.private_access.prune(now);
        if !active.private_access.grant_nonce_matches(module, nonce) {
            return Err(LOCKED);
        }
        active.private_access.clear_module(module);
        Ok(())
    }

    pub fn private_disable(&mut self, token: &str, module: PrivateModule) -> Result<()> {
        self.touch(token)?;
        let active = self.active.as_mut().ok_or("locked")?;
        let exists = snapshot_multi(&active.db)?
            .ok_or(LOCKED)?
            .spaces
            .contains_key(&module);
        if !exists {
            return Err("privateMissing");
        }
        let tx = active
            .db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .storage()?;
        tx.execute(
            "INSERT OR REPLACE INTO private_module_state VALUES(?,0)",
            [module.code()],
        )
        .storage()?;
        tx.commit().storage()?;
        active.private_access.sim_disabled.insert(module);
        active.private_access.clear_module(module);
        Ok(())
    }

    pub fn private_enable(&mut self, token: &str, module: PrivateModule) -> Result<()> {
        self.touch(token)?;
        let active = self.active.as_mut().ok_or("locked")?;
        let exists = snapshot_multi(&active.db)?
            .ok_or(LOCKED)?
            .spaces
            .contains_key(&module);
        if !exists {
            return Err("privateMissing");
        }
        let tx = active
            .db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .storage()?;
        tx.execute(
            "DELETE FROM private_module_state WHERE module=?",
            [module.code()],
        )
        .storage()?;
        tx.commit().storage()?;
        active.private_access.sim_disabled.remove(&module);
        // Old grants and permits were cleared by disable; re-enabling is not a restore.
        Ok(())
    }

    pub fn private_prepare_write(
        &mut self,
        token: &str,
        module: PrivateModule,
        nonce: &str,
        operation: &str,
    ) -> Result<String> {
        if !operation_valid(operation) {
            return Err("invalid");
        }
        self.touch(token)?;
        let active = self.active.as_mut().ok_or("locked")?;
        let now = active.private_access.now();
        active.private_access.prune(now);
        let _ = active.private_access.grant_for(module, nonce, now)?;
        if active.private_access.sim_disabled.contains(&module) {
            return Err("privateDisabled");
        }
        let store = snapshot_multi(&active.db)?.ok_or(LOCKED)?;
        if store.disabled.contains(&module) {
            return Err("privateDisabled");
        }
        let ticket = id()?;
        active.private_access.writes.insert(
            ticket.clone(),
            WriteTicket {
                module,
                grant: nonce.to_owned(),
                operation: operation.to_owned(),
                expires: now + CONFIRM_TTL,
            },
        );
        Ok(ticket)
    }

    pub fn private_confirm_write(
        &mut self,
        token: &str,
        module: PrivateModule,
        ticket: &str,
        change: PrivateChange,
    ) -> Result<PrivateBook> {
        let result = self.private_write_inner(token, module, ticket, &change);
        if self
            .active
            .as_ref()
            .is_some_and(|active| active.private_access.lock_requested)
        {
            self.lock();
        }
        result
    }

    fn private_write_inner(
        &mut self,
        token: &str,
        module: PrivateModule,
        ticket: &str,
        change: &PrivateChange,
    ) -> Result<PrivateBook> {
        self.touch(token)?;
        let active = self.active.as_mut().ok_or("locked")?;
        let now = active.private_access.now();
        active.private_access.prune(now);
        let ticket = active
            .private_access
            .writes
            .remove(ticket)
            .ok_or("privateOperation")?;
        if ticket.module != module
            || ticket.expires <= now
            || !active
                .private_access
                .grant_nonce_matches(module, &ticket.grant)
        {
            return Err(LOCKED);
        }
        let key = active
            .private_access
            .grant_for(module, &ticket.grant, now)?;
        if active.private_access.sim_disabled.contains(&module) {
            return Err("privateDisabled");
        }
        let mut store = snapshot_multi(&active.db)?.ok_or(LOCKED)?;
        if store.disabled.contains(&module) {
            return Err("privateDisabled");
        }
        let request: Vec<u8> = serde_json::to_vec(change).storage()?;
        let request_digest: [u8; 32] = Sha256::digest(&request).into();
        if let Some(previous) = store
            .operations
            .iter()
            .find(|row| row.module == module && row.operation == ticket.operation)
        {
            if previous.request != request_digest {
                return Err("operationConflict");
            }
            return serde_json::from_slice(&previous.result).map_err(|_| "invalid".into());
        }
        let mut envelope = store.spaces.remove(&module).ok_or(LOCKED)?;
        let previous_checksum = envelope.checksum();
        let mut book = envelope.book(&key, module)?;
        if change.stamp != book.stamp() {
            return Err("revisionConflict");
        }
        if change.target.is_empty()
            == matches!(
                change.action,
                history::Action::Link | history::Action::Unlink | history::Action::Detach
            )
        {
            return Err("invalid");
        }
        let upload = if change.action == history::Action::Attach {
            if !book.active(&change.id) {
                return Err("invalid");
            }
            Some(files::Asset::prepare(
                module,
                &key,
                &envelope.salt,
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
        active
            .private_access
            .fire(module, &ticket.operation, "before-commit", 0)?;
        let now = active.private_access.now();
        active.private_access.prune(now);
        let key = active
            .private_access
            .grant_for(module, &ticket.grant, now)?;
        if active.private_access.sim_disabled.contains(&module) {
            return Err("privateDisabled");
        }
        let tx = active
            .db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .storage()?;
        let disabled: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM private_module_state WHERE module=?)",
                [module.code()],
                |row| row.get(0),
            )
            .storage()?;
        if disabled {
            return Err("privateDisabled");
        }
        book.resolve(&tx)?;
        let file = if let Some((asset, data)) = upload {
            asset.insert_v15(&tx, module, &data)?;
            let index = files::index_v15(&tx, module)?;
            tx.execute("DELETE FROM private_refs WHERE module=?", [module.code()])
                .storage()?;
            for (id, digest) in &index {
                tx.execute(
                    "INSERT INTO private_refs VALUES(?,?,?)",
                    params![module.code(), id, digest.as_slice()],
                )
                .storage()?;
            }
            envelope.files = Some(index.clone());
            envelope.refs = Some(index);
            Some(asset)
        } else {
            None
        };
        book.apply(change, file)?;
        envelope.record = history::encode(&key, module, &envelope.salt, &book.records, 15)?;
        let mut checked = envelope.book(&key, module)?;
        checked.resolve(&tx)?;
        let result = serde_json::to_vec(&checked).storage()?;
        if tx
            .execute(
                "UPDATE private_spaces SET record=?,checksum=? WHERE module=? AND checksum=?",
                params![
                    envelope.record,
                    envelope.checksum(),
                    module.code(),
                    previous_checksum
                ],
            )
            .storage()?
            != 1
        {
            return Err("revisionConflict");
        }
        tx.execute(
            "INSERT INTO private_operations VALUES(?,?,?,?)",
            params![
                module.code(),
                ticket.operation,
                request_digest.as_slice(),
                result
            ],
        )
        .storage()?;
        tx.commit().storage()?;
        Ok(checked)
    }

    pub fn private_prepare_export(
        &mut self,
        token: &str,
        module: PrivateModule,
        nonce: &str,
        operation: &str,
    ) -> Result<String> {
        if !operation_valid(operation) {
            return Err("invalid");
        }
        self.touch(token)?;
        let active = self.active.as_mut().ok_or("locked")?;
        let now = active.private_access.now();
        active.private_access.prune(now);
        let key = active.private_access.grant_for(module, nonce, now)?;
        if active.private_access.batch.is_some() {
            return Err("exportBusy");
        }
        if active.private_access.sim_disabled.contains(&module) {
            return Err("privateDisabled");
        }
        let store = snapshot_multi(&active.db)?.ok_or(LOCKED)?;
        if store.disabled.contains(&module) {
            return Err("privateDisabled");
        }
        if let Some(previous) = store
            .operations
            .iter()
            .find(|row| row.module == module && row.operation == operation)
        {
            return Err(if previous.result == b"exported" {
                "exportUsed"
            } else {
                "operationConflict"
            });
        }
        let envelope = store.spaces.get(&module).ok_or(LOCKED)?;
        let book = envelope.book(&key, module)?;
        let permit = id()?;
        active.private_access.exports.insert(
            permit.clone(),
            ExportPermit {
                module,
                grant: nonce.to_owned(),
                operation: operation.to_owned(),
                stamp: book.stamp().to_owned(),
                manifest: export_manifest(&book),
                expires: now + CONFIRM_TTL,
            },
        );
        Ok(permit)
    }

    pub fn private_confirm_export(
        &mut self,
        token: &str,
        module: PrivateModule,
        permit: &str,
    ) -> Result<String> {
        let result = self.private_export_inner(token, module, permit);
        if self
            .active
            .as_ref()
            .is_some_and(|active| active.private_access.lock_requested)
        {
            self.lock();
        }
        result
    }

    fn private_export_inner(
        &mut self,
        token: &str,
        module: PrivateModule,
        permit_id: &str,
    ) -> Result<String> {
        self.touch(token)?;
        let root = self.root.clone();
        let active = self.active.as_mut().ok_or("locked")?;
        let now = active.private_access.now();
        active.private_access.prune(now);
        let permit = active
            .private_access
            .exports
            .get(permit_id)
            .cloned()
            .ok_or("exportUsed")?;
        if permit.module != module {
            return Err(LOCKED);
        }
        if active.private_access.sim_disabled.contains(&module) {
            return Err("privateDisabled");
        }
        let key = active
            .private_access
            .grant_for(module, &permit.grant, now)?;
        let store = snapshot_multi(&active.db)?.ok_or(LOCKED)?;
        if store.disabled.contains(&module) {
            return Err("privateDisabled");
        }
        if store
            .operations
            .iter()
            .any(|row| row.module == module && row.operation == permit.operation)
        {
            return Err("exportUsed");
        }
        let envelope = store.spaces.get(&module).ok_or(LOCKED)?;
        let book = envelope.book(&key, module)?;
        if book.stamp() != permit.stamp || export_manifest(&book) != permit.manifest {
            return Err("revisionConflict");
        }
        active.private_access.exports.remove(permit_id);
        let dir = root.join("exports").join(&active.profile);
        fs::create_dir_all(&dir).storage()?;
        let name = format!("HealthDesk-{}.json", id()?);
        let final_path = dir.join(&name);
        let temp_path = dir.join(format!("{name}.part"));
        let file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)
            .storage()?;
        let mut writer = BufWriter::new(file);
        let header = format!(
            "{{\"format\":\"healthdesk-private-export-v1\",\"module\":\"{}\",\"entries\":[",
            module.code()
        );
        if let Err(error) = writer.write_all(header.as_bytes()).storage() {
            let _ = fs::remove_file(&temp_path);
            return Err(error);
        }
        active.private_access.batch = Some(ExportBatch {
            module,
            expires: permit.expires,
            temp_path: temp_path.clone(),
            writer: Some(writer),
            written: 0,
        });
        for (index, entry) in permit.manifest.iter().enumerate() {
            let now = active.private_access.now();
            active.private_access.prune(now);
            if now >= permit.expires {
                return abort_err(active, "privateExpired");
            }
            if active.private_access.sim_disabled.contains(&module) {
                return abort_err(active, "privateDisabled");
            }
            let key_result = active.private_access.grant_for(module, &permit.grant, now);
            let key = match key_result {
                Ok(key) => key,
                Err(error) => return abort_err(active, error),
            };
            let store_result = snapshot_multi(&active.db);
            let store = match store_result {
                Ok(Some(store)) => store,
                Ok(None) => return abort_err(active, LOCKED),
                Err(error) => return abort_err(active, error),
            };
            if store.disabled.contains(&module) {
                return abort_err(active, "privateDisabled");
            }
            let Some(envelope) = store.spaces.get(&module) else {
                return abort_err(active, LOCKED);
            };
            let book = match envelope.book(&key, module) {
                Ok(book) => book,
                Err(error) => return abort_err(active, error),
            };
            if book.stamp() != permit.stamp || export_manifest(&book) != permit.manifest {
                return abort_err(active, "revisionConflict");
            }
            let Some(asset) = book.find_asset(&entry.owner, &entry.id) else {
                return abort_err(active, "invalid");
            };
            let bytes = match asset.load_v15(&active.db, module, &key, &envelope.salt, &entry.owner)
            {
                Ok(bytes) => bytes,
                Err(error) => return abort_err(active, error),
            };
            let record = PrivateExportRecord {
                owner: entry.owner.clone(),
                id: entry.id.clone(),
                name: entry.name.clone(),
                size: entry.size,
                digest: entry.digest.clone(),
                data: STANDARD.encode(bytes.as_slice()),
            };
            let json = match serde_json::to_string(&record).storage() {
                Ok(json) => json,
                Err(error) => return abort_err(active, error),
            };
            {
                let Some(batch) = active.private_access.batch.as_mut() else {
                    return Err(LOCKED);
                };
                let Some(writer) = batch.writer.as_mut() else {
                    return abort_err(active, LOCKED);
                };
                if index > 0 {
                    if let Err(error) = writer.write_all(b",").storage() {
                        return abort_err(active, error);
                    }
                }
                if let Err(error) = writer.write_all(json.as_bytes()).storage() {
                    return abort_err(active, error);
                }
                batch.written += 1;
            }
            if let Err(error) = active.private_access.fire(
                module,
                &permit.operation,
                "first-entry",
                index as u32 + 1,
            ) {
                return abort_err(active, error);
            }
        }
        if let Err(error) =
            active
                .private_access
                .fire(module, &permit.operation, "before-finish", 0)
        {
            return abort_err(active, error);
        }
        let now = active.private_access.now();
        active.private_access.prune(now);
        if now >= permit.expires {
            return abort_err(active, "privateExpired");
        }
        if active.private_access.sim_disabled.contains(&module) {
            return abort_err(active, "privateDisabled");
        }
        let key_result = active.private_access.grant_for(module, &permit.grant, now);
        let key = match key_result {
            Ok(key) => key,
            Err(error) => return abort_err(active, error),
        };
        let store_result = snapshot_multi(&active.db);
        let store = match store_result {
            Ok(Some(store)) => store,
            Ok(None) => return abort_err(active, LOCKED),
            Err(error) => return abort_err(active, error),
        };
        if store.disabled.contains(&module) {
            return abort_err(active, "privateDisabled");
        }
        let Some(envelope) = store.spaces.get(&module) else {
            return abort_err(active, LOCKED);
        };
        let book = match envelope.book(&key, module) {
            Ok(book) => book,
            Err(error) => return abort_err(active, error),
        };
        if book.stamp() != permit.stamp || export_manifest(&book) != permit.manifest {
            return abort_err(active, "revisionConflict");
        }
        {
            let Some(batch) = active.private_access.batch.as_mut() else {
                return Err(LOCKED);
            };
            let Some(writer) = batch.writer.as_mut() else {
                return abort_err(active, LOCKED);
            };
            if let Err(error) = writer.write_all(b"]}").storage() {
                return abort_err(active, error);
            }
            if let Err(error) = writer.flush().storage() {
                return abort_err(active, error);
            }
            if let Err(error) = writer.get_ref().sync_all().storage() {
                return abort_err(active, error);
            }
            batch.writer = None;
        }
        let recorded: Result<()> = (|| {
            let tx = active
                .db
                .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
                .storage()?;
            let disabled: bool = tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM private_module_state WHERE module=?)",
                    [module.code()],
                    |row| row.get(0),
                )
                .storage()?;
            if disabled {
                return Err("privateDisabled");
            }
            let exists: bool = tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM private_operations WHERE module=? AND operation=?)",
                    params![module.code(), permit.operation],
                    |row| row.get(0),
                )
                .storage()?;
            if exists {
                return Err("exportUsed");
            }
            let request =
                Sha256::digest(format!("export:{}:{}", module.code(), permit.operation).as_bytes())
                    .to_vec();
            tx.execute(
                "INSERT INTO private_operations VALUES(?,?,?,?)",
                params![
                    module.code(),
                    permit.operation,
                    request,
                    b"exported".as_slice()
                ],
            )
            .storage()?;
            tx.commit().storage()?;
            Ok(())
        })();
        if let Err(error) = recorded {
            return abort_err(active, error);
        }
        if let Err(error) = fs::rename(&temp_path, &final_path).storage() {
            let _ = active.db.execute(
                "DELETE FROM private_operations WHERE module=? AND operation=? AND result=?",
                params![module.code(), permit.operation, b"exported".as_slice()],
            );
            return abort_err(active, error);
        }
        active.private_access.batch = None;
        Ok(name)
    }

    pub fn private_original_grant(
        &mut self,
        token: &str,
        module: PrivateModule,
        nonce: &str,
        owner: &str,
        file: &str,
    ) -> Result<Zeroizing<Vec<u8>>> {
        self.touch(token)?;
        let active = self.active.as_mut().ok_or("locked")?;
        let now = active.private_access.now();
        let key = active.private_access.grant_for(module, nonce, now)?;
        if active.private_access.sim_disabled.contains(&module) {
            return Err("privateDisabled");
        }
        let store = snapshot_multi(&active.db)?.ok_or(LOCKED)?;
        if store.disabled.contains(&module) {
            return Err("privateDisabled");
        }
        let envelope = store.spaces.get(&module).ok_or(LOCKED)?;
        let book = envelope.book(&key, module)?;
        if !book.active(owner) {
            return Err(LOCKED);
        }
        let asset = book.find_asset(owner, file).ok_or(LOCKED)?;
        asset.load_v15(&active.db, module, &key, &envelope.salt, owner)
    }

    pub fn private_test_advance(&mut self, token: &str, seconds: u64) -> Result<()> {
        self.touch(token)?;
        let active = self.active.as_mut().ok_or("locked")?;
        let now = active.private_access.now();
        active.private_access.clock = Some(now + Duration::from_secs(seconds));
        Ok(())
    }

    pub fn private_hook(
        &mut self,
        token: &str,
        operation: &str,
        point: &str,
        fault: &str,
        after: u32,
    ) -> Result<()> {
        if !operation_valid(operation)
            || !matches!(point, "before-commit" | "first-entry" | "before-finish")
            || !matches!(fault, "expire" | "revoke" | "switch" | "disable" | "lock")
        {
            return Err("invalid");
        }
        self.touch(token)?;
        let active = self.active.as_mut().ok_or("locked")?;
        active
            .private_access
            .set_hook(operation, point, fault, after);
        Ok(())
    }
}
