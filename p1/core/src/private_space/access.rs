//! v15 native-only private access for the two independent modules.
//! A grant only permits reads; writes and exports have separate confirmations.
//! The locked manifest is authenticated without a key so backups can verify it.
use super::*;
use crate::{Opened, Vault};
use base64::{engine::general_purpose::STANDARD, Engine};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{BufWriter, Write};
#[cfg(test)] use std::path::PathBuf;

const GRANT_TTL: Duration = Duration::from_secs(300);
const CONFIRM_TTL: Duration = Duration::from_secs(120);

struct Grant {
    nonce: String,
    issued: Instant,
    key: Key,
}

struct WriteTicket {
    // Only the independently re-authenticated safety-card path sets this.
    bound_change: Option<[u8;32]>,
    module: PrivateModule,
    grant: String,
    operation: String,
    expires: Instant,
}

#[derive(Clone)]
struct ExportPermit {
    credential_confirmed: bool,
    module: PrivateModule,
    grant: String,
    operation: String,
    stamp: String,
    manifest: Vec<PrivateExportEntry>,
    scope: PrivateScope,
    expires: Instant,
}

struct ExportBatch {
    module: PrivateModule,
    expires: Instant,
    stage: Option<crate::staging::PlaintextStage>,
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

    #[cfg(test)]
    pub(crate) fn counts_for_test(&self)->(usize,usize,usize) {
        (self.grants.len(),self.writes.len(),self.exports.len())
    }
    fn abort_batch(&mut self) {
        if let Some(mut batch) = self.batch.take() {
            // Drop the open handle before deleting a partially written file.
            batch.writer = None;
            drop(batch.stage.take());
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
        let grant = self.grants.get(&module).ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
        if grant.issued + GRANT_TTL <= now || grant.nonce != nonce {
            return Err(crate::error_codes::PRIVATE_GRANT_EXPIRED);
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
                Err(crate::error_codes::PRIVATE_GRANT_EXPIRED)
            }
            "revoke" => {
                self.clear_grants();
                Err(crate::error_codes::PRIVATE_REVOKED)
            }
            "switch" => {
                self.clear_grants();
                Err(crate::error_codes::PRIVATE_REVOKED)
            }
            "disable" => {
                self.sim_disabled.insert(module);
                self.clear_grants();
                Err(crate::error_codes::PRIVATE_DISABLED)
            }
            "lock" => {
                self.lock_requested = true;
                self.clear_grants();
                Err(crate::error_codes::SESSION_LOCKED)
            }
            _ => Err(crate::error_codes::INPUT_INVALID),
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

fn peer_module(module: PrivateModule) -> Result<PrivateModule> {
    Ok(match module {
        PrivateModule::SafetyCard => PrivateModule::LinkTest,
        PrivateModule::LinkTest => PrivateModule::SafetyCard,
        #[cfg(feature = "sexual-health-candidate")]
        PrivateModule::SexualHealth => return Err(crate::error_codes::INPUT_INVALID),
    })
}

fn export_manifest(book: &PrivateBook, scope: &PrivateScope) -> Vec<PrivateExportEntry> {
    book.active_assets()
        .into_iter()
        .filter(|(_, asset)| scope.files.contains(&asset.id))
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
        self.validate_session(token)?;
        let active = self.active.as_ref().ok_or(crate::error_codes::SESSION_LOCKED)?;
        let store = snapshot_multi(&active.db)?;
        Ok([PrivateModule::SafetyCard, PrivateModule::LinkTest]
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
        let guard=self.operation_guard(token)?;
        #[cfg(feature = "sexual-health-candidate")]
        if module == PrivateModule::SexualHealth {
            if !text.is_empty() { return Err(crate::error_codes::INPUT_INVALID); }
            let db = self.db(token)?;
            if member_records::base_version(db)? == 15 {
                let schema:String=db.query_row("SELECT sql FROM sqlite_schema WHERE name='private_spaces'",[],|r|r.get(0)).storage()?;
                if !schema.contains("'b2-event'") { return Err(crate::error_codes::PRIVATE_LEGACY_UNSUPPORTED); }
            }
        }
        let empty_space = text.is_empty();
        if (!empty_space && text.trim().is_empty()) || text.len() > LIMIT || text.contains('\0') {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        let exists = {
            let db = self.db(token)?;
            snapshot_multi(db)?.is_some_and(|store| store.spaces.contains_key(&module))
        };
        if exists {
            return Err(crate::error_codes::PRIVATE_EXISTS);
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
            record: if empty_space {
                history::encode(&data_key, module, &salt, &[], 15)?
            } else {
                history::initial(&data_key, module, &salt, text, 15)?
            },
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
            return Err(crate::error_codes::PRIVATE_EXISTS);
        }
        insert_v15_space(&tx, module, &envelope)?;
        tx.execute(
            "DELETE FROM private_module_state WHERE module=?",
            [module.code()],
        )
        .storage()?;
        guard.check()?;
        tx.commit().storage()?;
        guard.check()?;
        Ok(recovery)
    }

    pub fn private_authorize(
        &mut self,
        token: &str,
        module: PrivateModule,
        credential: PrivateCredential<'_>,
    ) -> Result<String> {
        let guard=self.operation_guard(token)?;
        let active = self.active.as_mut().ok_or(crate::error_codes::SESSION_LOCKED)?;
        if active.private_access.sim_disabled.contains(&module) {
            return Err(crate::error_codes::PRIVATE_DISABLED);
        }
        let store = snapshot_multi(&active.db)?.ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
        if store.disabled.contains(&module) {
            return Err(crate::error_codes::PRIVATE_DISABLED);
        }
        let envelope = store.spaces.get(&module).ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
        let key = envelope.unwrap_key(module, credential)?;
        let _ = envelope.book(&key, module)?;
        guard.check()?;
        let nonce = id()?;
        let now = active.private_access.now();
        active
            .private_access
            .insert_grant(module, nonce.clone(), key, now);
        Ok(nonce)
    }

    /// Validates only the module read grant. Delivery of an original additionally
    /// validates its current owner, attachment and record using private_original_grant.
    pub fn validate_private_grant(&mut self,token:&str,module:PrivateModule,nonce:&str)->Result<()> {
        let guard=self.operation_guard(token)?;
        let a=self.active.as_mut().ok_or(crate::error_codes::SESSION_LOCKED)?;
        let disabled:bool=a.private_access.sim_disabled.contains(&module) || {
            // A nonce must exist before accessing optional v15 tables.
            a.private_access.grant_for(module,nonce,a.private_access.now())?;
            a.db.query_row("SELECT EXISTS(SELECT 1 FROM private_module_state WHERE module=?)",
                            [module.code()],|r|r.get(0)).storage()?
        };
        if disabled {return Err(crate::error_codes::PRIVATE_DISABLED);}
        a.private_access.grant_for(module,nonce,a.private_access.now())?;
        guard.check()
    }

    pub fn private_read(
        &mut self,
        token: &str,
        module: PrivateModule,
        nonce: &str,
    ) -> Result<Zeroizing<String>> {
        self.validate_session(token)?;
        let active = self.active.as_mut().ok_or(crate::error_codes::SESSION_LOCKED)?;
        let now = active.private_access.now();
        let key = active.private_access.grant_for(module, nonce, now)?;
        if active.private_access.sim_disabled.contains(&module) {
            return Err(crate::error_codes::PRIVATE_DISABLED);
        }
        let store = snapshot_multi(&active.db)?.ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
        if store.disabled.contains(&module) {
            return Err(crate::error_codes::PRIVATE_DISABLED);
        }
        let envelope = store.spaces.get(&module).ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
        let result=envelope.book(&key,module)?.first_text()?;
        self.validate_private_grant(token,module,nonce)?;
        Ok(result)
    }

    /// Read the unlocked module's history and current version stamp under a
    /// read-only grant. The returned book contains no original file bytes.
    pub fn private_view(
        &mut self, token: &str, module: PrivateModule, nonce: &str,
    ) -> Result<PrivateBook> {
        self.private_view_with_peer(token, module, nonce, None)
    }

    pub fn private_view_with_peer(
        &mut self, token: &str, module: PrivateModule, nonce: &str, peer_nonce: Option<&str>,
    ) -> Result<PrivateBook> {
        let mut book = self.read_book(token, module, nonce)?;
        if let Some(other) = peer_nonce {
            self.read_book(token, peer_module(module)?, other)?;
        } else {
            book.hide_peers();
        }
        self.validate_session(token)?;
        let access = &mut self.active.as_mut().ok_or(crate::error_codes::SESSION_LOCKED)?.private_access;
        let now = access.now();
        access.grant_for(module, nonce, now)?;
        if let Some(other) = peer_nonce {
            access.grant_for(peer_module(module)?, other, now)?;
        }
        Ok(book)
    }

    fn read_book(
        &mut self,
        token: &str,
        module: PrivateModule,
        nonce: &str,
    ) -> Result<PrivateBook> {
        let mut book=self.read_book_native(token,module,nonce)?;
        book.resolve(self.db(token)?)?;
        Ok(book)
    }

    fn read_book_native(
        &mut self,
        token: &str,
        module: PrivateModule,
        nonce: &str,
    ) -> Result<PrivateBook> {
        self.validate_session(token)?;
        let active = self.active.as_mut().ok_or(crate::error_codes::SESSION_LOCKED)?;
        let now = active.private_access.now();
        let key = active.private_access.grant_for(module, nonce, now)?;
        if active.private_access.sim_disabled.contains(&module) {
            return Err(crate::error_codes::PRIVATE_DISABLED);
        }
        let store = snapshot_multi(&active.db)?.ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
        if store.disabled.contains(&module) {
            return Err(crate::error_codes::PRIVATE_DISABLED);
        }
        let envelope = store.spaces.get(&module).ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
        envelope.book(&key, module)
    }

    pub fn private_revoke(
        &mut self,
        token: &str,
        module: PrivateModule,
        nonce: &str,
    ) -> Result<()> {
        self.validate_session(token)?;
        let active = self.active.as_mut().ok_or(crate::error_codes::SESSION_LOCKED)?;
        let now = active.private_access.now();
        active.private_access.prune(now);
        if !active.private_access.grant_nonce_matches(module, nonce) {
            return Err(crate::error_codes::PRIVATE_GRANT_EXPIRED);
        }
        active.private_access.clear_module(module);
        Ok(())
    }

    pub fn private_disable(&mut self, token: &str, module: PrivateModule) -> Result<()> {
        let guard=self.operation_guard(token)?;
        let active = self.active.as_mut().ok_or(crate::error_codes::SESSION_LOCKED)?;
        let exists = snapshot_multi(&active.db)?
            .ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?
            .spaces
            .contains_key(&module);
        if !exists {
            return Err(crate::error_codes::PRIVATE_MISSING);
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
        guard.check()?;
        tx.commit().storage()?;
        active.private_access.sim_disabled.insert(module);
        active.private_access.clear_module(module);
        guard.check()?;
        Ok(())
    }

    pub fn private_enable(&mut self, token: &str, module: PrivateModule) -> Result<()> {
        let guard=self.operation_guard(token)?;
        let active = self.active.as_mut().ok_or(crate::error_codes::SESSION_LOCKED)?;
        let exists = snapshot_multi(&active.db)?
            .ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?
            .spaces
            .contains_key(&module);
        if !exists {
            return Err(crate::error_codes::PRIVATE_MISSING);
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
        guard.check()?;
        tx.commit().storage()?;
        active.private_access.sim_disabled.remove(&module);
        // Old grants and permits were cleared by disable; re-enabling is not a restore.
        guard.check()?;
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
            return Err(crate::error_codes::INPUT_INVALID);
        }
        self.validate_session(token)?;
        let active = self.active.as_mut().ok_or(crate::error_codes::SESSION_LOCKED)?;
        let now = active.private_access.now();
        active.private_access.prune(now);
        let _ = active.private_access.grant_for(module, nonce, now)?;
        if active.private_access.sim_disabled.contains(&module) {
            return Err(crate::error_codes::PRIVATE_DISABLED);
        }
        let store = snapshot_multi(&active.db)?.ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
        if store.disabled.contains(&module) {
            return Err(crate::error_codes::PRIVATE_DISABLED);
        }
        let ticket = id()?;
        active.private_access.writes.insert(
            ticket.clone(),
            WriteTicket {
                bound_change: None,
                module,
                grant: nonce.to_owned(),
                operation: operation.to_owned(),
                expires: now + CONFIRM_TTL,
            },
        );
        Ok(ticket)
    }

    pub fn private_confirm_write(&mut self,token:&str,module:PrivateModule,ticket:&str,change:PrivateChange)->Result<PrivateBook> {
        self.private_confirm_write_guarded(token,module,ticket,change,||false)
    }
    pub fn private_confirm_write_guarded(&mut self,token:&str,module:PrivateModule,ticket:&str,change:PrivateChange,
                                         interrupted:impl Fn()->bool)->Result<PrivateBook> {
        let result=self.private_write_inner(token,module,ticket,&change,interrupted);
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
        interrupted:impl Fn()->bool,
    ) -> Result<PrivateBook> {
        let guard=self.operation_guard(token)?;
        let active = self.active.as_mut().ok_or(crate::error_codes::SESSION_LOCKED)?;
        let now = active.private_access.now();
        active.private_access.prune(now);
        let ticket = active
            .private_access
            .writes
            .remove(ticket)
            .ok_or(crate::error_codes::PRIVATE_OPERATION_INVALID)?;
        // This same check is run immediately before COMMIT and again before delivering
        // any replay/result. It does not hold the outer Accounts mutex in the OS callback.
        let allowed=|access:&mut Access|->Result<()> {
            if interrupted(){return Err(crate::error_codes::PRIVATE_GRANT_EXPIRED);}
            guard.check()?;
            let now=access.now();
            if now>=ticket.expires {return Err(crate::error_codes::PRIVATE_GRANT_EXPIRED);}
            access.grant_for(module,&ticket.grant,now)?;
            if change.target.starts_with("peer:"){access.grant_for(peer_module(module)?,&change.peer_nonce,now)?;}
            Ok(())
        };
        if ticket.module != module
            || ticket.expires <= now
            || !active
                .private_access
                .grant_nonce_matches(module, &ticket.grant)
        {
            return Err(crate::error_codes::PRIVATE_GRANT_EXPIRED);
        }
        let key = active
            .private_access
            .grant_for(module, &ticket.grant, now)?;
        if active.private_access.sim_disabled.contains(&module) {
            return Err(crate::error_codes::PRIVATE_DISABLED);
        }
        let mut store = snapshot_multi(&active.db)?.ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
        if store.disabled.contains(&module) {
            return Err(crate::error_codes::PRIVATE_DISABLED);
        }
        #[cfg(feature = "sexual-health-candidate")]
        if module == PrivateModule::SexualHealth && ticket.bound_change.is_none() {
            return Err(crate::error_codes::PRIVATE_OPERATION_INVALID);
        }
        if change.card.is_some() && (module != PrivateModule::SafetyCard
            || !matches!(change.action, history::Action::Create | history::Action::Edit)) {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        let request = Zeroizing::new(serde_json::to_vec(change).storage()?);
        let request_digest: [u8; 32] = Sha256::digest(&request).into();
        if let Some(tag)=ticket.bound_change {
            if tag!=request_digest || change.target.starts_with("peer:") || !change.peer_nonce.is_empty() || !change.peer_stamp.is_empty() {
                return Err(crate::error_codes::PRIVATE_OPERATION_INVALID);
            }
            let envelope=store.spaces.get(&module).ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
            if envelope.book(&key,module)?.stamp()!=change.stamp {
                return Err(crate::error_codes::RECORD_REVISION_CONFLICT);
            }
        }
        // Replay snapshots contain private content too. Bind them to the module and request.
        let mut aad = module.context(b"/operation-v15", &store.spaces.get(&module)
            .ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?.salt);
        aad.extend_from_slice(&request_digest);
        aad.extend_from_slice(ticket.operation.as_bytes());
        if let Some(previous) = store
            .operations
            .iter()
            .find(|row| row.module == module && row.operation == ticket.operation)
        {
            if previous.request != request_digest {
                return Err(crate::error_codes::OPERATION_CONFLICT);
            }
            let result = if let Some(ciphertext) = previous.result.strip_prefix(b"HD15:") {
                unseal(&key, &aad, ciphertext)?
            } else {
                // Compatibility with previously written v15 note snapshots.
                Zeroizing::new(previous.result.clone())
            };
            let response=serde_json::from_slice(result.as_slice()).map_err(|_|crate::error_codes::INPUT_INVALID)?;
            allowed(&mut active.private_access)?;
            return Ok(response);
        }
        let mut envelope = store.spaces.remove(&module).ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
        let previous_checksum = envelope.checksum();
        let mut book = envelope.book(&key, module)?;
        if change.stamp != book.stamp() {
            return Err(crate::error_codes::RECORD_REVISION_CONFLICT);
        }
        if change.target.is_empty()
            == matches!(
                change.action,
                history::Action::Link | history::Action::Unlink | history::Action::Detach
            )
        {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        let upload = if change.action == history::Action::Attach {
            if !book.active(&change.id) {
                return Err(crate::error_codes::INPUT_INVALID);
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
                return Err(crate::error_codes::INPUT_INVALID);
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
            return Err(crate::error_codes::PRIVATE_DISABLED);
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
            return Err(crate::error_codes::PRIVATE_DISABLED);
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
        if change.target.starts_with("peer:") {
            let peer = peer_module(module)?;
            let access = &mut active.private_access;
            let peer_key = access.grant_for(peer, &change.peer_nonce, access.now())?;
            if store.disabled.contains(&peer) || access.sim_disabled.contains(&peer) {
                return Err(crate::error_codes::PRIVATE_DISABLED);
            }
            let other = store.spaces.get(&peer).ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
            book.apply_peer(change, &other.book(&peer_key, peer)?)?;
        } else {
            book.apply(module, change, file)?;
        }
        envelope.record = history::encode(&key, module, &envelope.salt, &book.records, 15)?;
        let mut checked = envelope.book(&key, module)?;
        checked.resolve(&tx)?;
        checked.hide_peers();
        let plaintext = Zeroizing::new(serde_json::to_vec(&checked).storage()?);
        let mut result = b"HD15:".to_vec();
        result.extend(seal(&key, &aad, plaintext.as_slice())?);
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
            return Err(crate::error_codes::RECORD_REVISION_CONFLICT);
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
        allowed(&mut active.private_access)?;
        tx.commit().storage()?;
        allowed(&mut active.private_access)?;
        Ok(checked)
    }

    #[cfg(test)]
    pub fn private_prepare_export(
        &mut self, token: &str, module: PrivateModule, nonce: &str, operation: &str,
    ) -> Result<String> {
        let book = self.private_view(token, module, nonce)?;
        let scope = PrivateScope {
            stamp: book.stamp().to_owned(), bodies: vec![], history: vec![],
            files: book.active_assets().into_iter().map(|(_, f)| f.id).collect(), reviewed: true,
        };
        self.private_prepare_selected(token, module, nonce, operation, scope)
    }

    pub fn private_prepare_selected(
        &mut self,
        token: &str,
        module: PrivateModule,
        nonce: &str,
        operation: &str,
        scope: PrivateScope,
    ) -> Result<String> {
        if !operation_valid(operation) {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        self.validate_session(token)?;
        let active = self.active.as_mut().ok_or(crate::error_codes::SESSION_LOCKED)?;
        let now = active.private_access.now();
        active.private_access.prune(now);
        let key = active.private_access.grant_for(module, nonce, now)?;
        if active.private_access.batch.is_some() {
            return Err(crate::error_codes::EXPORT_BUSY);
        }
        if active.private_access.sim_disabled.contains(&module) {
            return Err(crate::error_codes::PRIVATE_DISABLED);
        }
        let store = snapshot_multi(&active.db)?.ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
        if store.disabled.contains(&module) {
            return Err(crate::error_codes::PRIVATE_DISABLED);
        }
        if let Some(previous) = store
            .operations
            .iter()
            .find(|row| row.module == module && row.operation == operation)
        {
            return Err(if previous.result == b"exported" {
                crate::error_codes::EXPORT_ALREADY_USED
            } else {
                crate::error_codes::OPERATION_CONFLICT
            });
        }
        let envelope = store.spaces.get(&module).ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
        let book = envelope.book(&key, module)?;
        book.selected_text(&scope)?;
        let now = active.private_access.now();
        active.private_access.grant_for(module, nonce, now)?;
        let permit = id()?;
        active.private_access.exports.insert(
            permit.clone(),
            ExportPermit {
                credential_confirmed: false,
                module,
                grant: nonce.to_owned(),
                operation: operation.to_owned(),
                stamp: book.stamp().to_owned(),
                manifest: export_manifest(&book, &scope),
                scope,
                expires: now + CONFIRM_TTL,
            },
        );
        Ok(permit)
    }

    #[cfg(test)]
    pub fn private_confirm_export(
        &mut self, token: &str, module: PrivateModule, permit: &str,
    ) -> Result<String> {
        self.private_confirm_guarded(token, module, permit, || false)
    }

    pub fn private_confirm_guarded(
        &mut self,
        token: &str,
        module: PrivateModule,
        permit: &str,
        interrupted: impl Fn() -> bool,
    ) -> Result<String> {
        let result = self.private_export_inner(token, module, permit, interrupted);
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
        interrupted: impl Fn() -> bool,
    ) -> Result<String> {
        let guard=self.operation_guard(token)?;
        if interrupted(){return Err(crate::error_codes::PRIVATE_GRANT_EXPIRED);}
        let root = self.root.clone();
        let active = self.active.as_mut().ok_or(crate::error_codes::SESSION_LOCKED)?;
        let now = active.private_access.now();
        active.private_access.prune(now);
        let permit = active
            .private_access
            .exports
            .get(permit_id)
            .cloned()
            .ok_or(crate::error_codes::EXPORT_ALREADY_USED)?;
        if permit.module != module {
            return Err(crate::error_codes::PRIVATE_GRANT_EXPIRED);
        }
        if active.private_access.sim_disabled.contains(&module) {
            return Err(crate::error_codes::PRIVATE_DISABLED);
        }
        let key = active
            .private_access
            .grant_for(module, &permit.grant, now)?;
        let store = snapshot_multi(&active.db)?.ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
        if store.disabled.contains(&module) {
            return Err(crate::error_codes::PRIVATE_DISABLED);
        }
        if store
            .operations
            .iter()
            .any(|row| row.module == module && row.operation == permit.operation)
        {
            return Err(crate::error_codes::EXPORT_ALREADY_USED);
        }
        let envelope = store.spaces.get(&module).ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
        let book = envelope.book(&key, module)?;
        if book.stamp() != permit.stamp || export_manifest(&book, &permit.scope) != permit.manifest {
            return Err(crate::error_codes::RECORD_REVISION_CONFLICT);
        }
        active.private_access.exports.remove(permit_id);
        let notes = Zeroizing::new(book.selected_text(&permit.scope)?);
        let dir = root.join("exports").join(&active.profile);
        fs::create_dir_all(&dir).storage()?;
        crate::staging::recover_plaintext_stages(&dir)?;
        let export_id=id()?;
        let name = format!("HealthDesk-{export_id}.json");
        let final_path = dir.join(&name);

        guard.check()?;
        if interrupted() || active.private_access.now()>=permit.expires {return Err(crate::error_codes::PRIVATE_GRANT_EXPIRED);}
        active.private_access.grant_for(module,&permit.grant,active.private_access.now())?;
        let (stage,file)=crate::staging::PlaintextStage::new(&dir,&export_id)?;
        let mut writer = BufWriter::new(file);
        let header = format!(
            "{{\"format\":\"healthdesk-private-export-v1\",\"module\":\"{}\",\"notes\":{},\"entries\":[",
            module.code(), notes.as_str()
        );
        if let Err(error) = writer.write_all(header.as_bytes()).storage() {
            drop(writer);
            drop(stage);
            return Err(error);
        }
        active.private_access.batch = Some(ExportBatch {
            module,
            expires: permit.expires,
            stage: Some(stage),
            writer: Some(writer),
            written: 0,
        });
        for (index, entry) in permit.manifest.iter().enumerate() {
            let now = active.private_access.now();
            active.private_access.prune(now);
            if let Err(e)=guard.check(){return abort_err(active,e);}
            if interrupted() || now >= permit.expires {
                return abort_err(active, crate::error_codes::PRIVATE_GRANT_EXPIRED);
            }
            if active.private_access.sim_disabled.contains(&module) {
                return abort_err(active, crate::error_codes::PRIVATE_DISABLED);
            }
            let key_result = active.private_access.grant_for(module, &permit.grant, now);
            let key = match key_result {
                Ok(key) => key,
                Err(error) => return abort_err(active, error),
            };
            let store_result = snapshot_multi(&active.db);
            let store = match store_result {
                Ok(Some(store)) => store,
                Ok(None) => return abort_err(active, crate::error_codes::PRIVATE_GRANT_EXPIRED),
                Err(error) => return abort_err(active, error),
            };
            if store.disabled.contains(&module) {
                return abort_err(active, crate::error_codes::PRIVATE_DISABLED);
            }
            let Some(envelope) = store.spaces.get(&module) else {
                return abort_err(active, crate::error_codes::PRIVATE_GRANT_EXPIRED);
            };
            let book = match envelope.book(&key, module) {
                Ok(book) => book,
                Err(error) => return abort_err(active, error),
            };
            if book.stamp() != permit.stamp || export_manifest(&book, &permit.scope) != permit.manifest {
                return abort_err(active, crate::error_codes::RECORD_REVISION_CONFLICT);
            }
            let Some(asset) = book.find_asset(&entry.owner, &entry.id) else {
                return abort_err(active, crate::error_codes::INPUT_INVALID);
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
            if let Err(e)=guard.check(){return abort_err(active,e);}
            if interrupted() || active.private_access.now()>=permit.expires {
                return abort_err(active,crate::error_codes::PRIVATE_GRANT_EXPIRED);
            }
            {
                let Some(batch) = active.private_access.batch.as_mut() else {
                    return Err(crate::error_codes::PRIVATE_GRANT_EXPIRED);
                };
                let Some(writer) = batch.writer.as_mut() else {
                    return abort_err(active, crate::error_codes::PRIVATE_GRANT_EXPIRED);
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
            return abort_err(active, crate::error_codes::PRIVATE_GRANT_EXPIRED);
        }
        if active.private_access.sim_disabled.contains(&module) {
            return abort_err(active, crate::error_codes::PRIVATE_DISABLED);
        }
        let key_result = active.private_access.grant_for(module, &permit.grant, now);
        let key = match key_result {
            Ok(key) => key,
            Err(error) => return abort_err(active, error),
        };
        let store_result = snapshot_multi(&active.db);
        let store = match store_result {
            Ok(Some(store)) => store,
            Ok(None) => return abort_err(active, crate::error_codes::PRIVATE_GRANT_EXPIRED),
            Err(error) => return abort_err(active, error),
        };
        if store.disabled.contains(&module) {
            return abort_err(active, crate::error_codes::PRIVATE_DISABLED);
        }
        let Some(envelope) = store.spaces.get(&module) else {
            return abort_err(active, crate::error_codes::PRIVATE_GRANT_EXPIRED);
        };
        let book = match envelope.book(&key, module) {
            Ok(book) => book,
            Err(error) => return abort_err(active, error),
        };
        if book.stamp() != permit.stamp || export_manifest(&book, &permit.scope) != permit.manifest {
            return abort_err(active, crate::error_codes::RECORD_REVISION_CONFLICT);
        }
        {
            let Some(batch) = active.private_access.batch.as_mut() else {
                return Err(crate::error_codes::PRIVATE_GRANT_EXPIRED);
            };
            let Some(writer) = batch.writer.as_mut() else {
                return abort_err(active, crate::error_codes::PRIVATE_GRANT_EXPIRED);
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
                return Err(crate::error_codes::PRIVATE_DISABLED);
            }
            let exists: bool = tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM private_operations WHERE module=? AND operation=?)",
                    params![module.code(), permit.operation],
                    |row| row.get(0),
                )
                .storage()?;
            if exists {
                return Err(crate::error_codes::EXPORT_ALREADY_USED);
            }
            let checksum: Vec<u8> = tx.query_row(
                "SELECT checksum FROM private_spaces WHERE module=?", [module.code()], |row| row.get(0)
            ).storage()?;
            if checksum != envelope.checksum() {
                return Err(crate::error_codes::RECORD_REVISION_CONFLICT);
            }
            let request = Sha256::digest(serde_json::to_vec(&(module.code(), &permit.operation, &permit.scope)).storage()?).to_vec();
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
            if interrupted() || active.private_access.now()>=permit.expires {return Err(crate::error_codes::PRIVATE_GRANT_EXPIRED);}
            guard.check()?;
            tx.commit().storage()?;
            Ok(())
        })();
        if let Err(error) = recorded {
            return abort_err(active, error);
        }
        let now = active.private_access.now();
        let publish = if let Err(e)=guard.check(){Err(e)} else if interrupted() || now >= permit.expires || active.private_access.grant_for(module, &permit.grant, now).is_err() {
            Err(crate::error_codes::PRIVATE_GRANT_EXPIRED)
        } else {
            active.private_access.batch.as_mut().and_then(|b|b.stage.take())
                .ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED).and_then(|stage|stage.finish(&final_path))
        };
        if let Err(error) = publish {
            let _ = active.db.execute(
                "DELETE FROM private_operations WHERE module=? AND operation=? AND result=?",
                params![module.code(), permit.operation, b"exported".as_slice()],
            );
            return abort_err(active, error);
        }
        active.private_access.batch = None;
        // A lock can win just after publication; never hand the path back.
        let after=guard.check().and_then(|_| if interrupted() || active.private_access.now()>=permit.expires {
            Err(crate::error_codes::PRIVATE_GRANT_EXPIRED)
        }else{active.private_access.grant_for(module,&permit.grant,active.private_access.now()).map(|_|())});
        if let Err(error)=after {fs::remove_file(&final_path).storage()?;return Err(error)}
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
        let guard=self.operation_guard(token)?;
        let active = self.active.as_mut().ok_or(crate::error_codes::SESSION_LOCKED)?;
        let now = active.private_access.now();
        let key = active.private_access.grant_for(module, nonce, now)?;
        if active.private_access.sim_disabled.contains(&module) {
            return Err(crate::error_codes::PRIVATE_DISABLED);
        }
        let store = snapshot_multi(&active.db)?.ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
        if store.disabled.contains(&module) {
            return Err(crate::error_codes::PRIVATE_DISABLED);
        }
        let envelope = store.spaces.get(&module).ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
        let book = envelope.book(&key, module)?;
        if !book.active(owner) {
            return Err(crate::error_codes::PRIVATE_GRANT_EXPIRED);
        }
        let asset = book.find_asset(owner, file).ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
        let bytes = asset.load_v15(&active.db, module, &key, &envelope.salt, owner)?;
        active.private_access.grant_for(module, nonce, active.private_access.now())?;
        guard.check()?;
        Ok(bytes)
    }

    pub fn private_test_advance(&mut self, token: &str, seconds: u64) -> Result<()> {
        self.validate_session(token)?;
        let active = self.active.as_mut().ok_or(crate::error_codes::SESSION_LOCKED)?;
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
            return Err(crate::error_codes::INPUT_INVALID);
        }
        self.validate_session(token)?;
        let active = self.active.as_mut().ok_or(crate::error_codes::SESSION_LOCKED)?;
        active
            .private_access
            .set_hook(operation, point, fault, after);
        Ok(())
    }
}

include!("safety_grants.rs");
#[cfg(feature = "sexual-health-candidate")]
include!("b2_grants.rs");
#[cfg(test)]
#[path="safety_grants_tests.rs"]
mod candidate_tests;
