//! Private data remains opaque to ordinary sessions, exports and locked backups.
pub(crate) mod access;
pub(crate) mod files;
mod history;
mod safety;
#[cfg(feature = "sexual-health-candidate")]
mod sexual_health;
use super::*;
use argon2::{Algorithm, Argon2, Params, Version};
pub(super) use files::copy_files;
pub use history::{SafetyBookView, PrivateBook, PrivateChange, PrivateScope};
pub use access::PrivateModuleStatus;
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM};
use std::collections::{BTreeMap, BTreeSet};
use zeroize::Zeroizing;

type Key = Zeroizing<[u8; 32]>;
const LIMIT: usize = 1024;
const OVERHEAD: usize = 12 + 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PrivateModule {
    SafetyCard,
    LinkTest,
    #[cfg(feature = "sexual-health-candidate")]
    SexualHealth,
}

pub enum PrivateCredential<'a> {
    Password(&'a str),
    Recovery(&'a [u8; 32]),
}

// Grants live only inside Opened and authorize reading this one module.
// Never serialize them into Session, a backup, or a normal export permit.
pub(super) struct Grant {
    nonce: String,
    module: PrivateModule,
    pub(super) issued: Instant,
    key: Key,
}
impl Grant {
    pub(super) fn expired(&self) -> bool {
        self.issued.elapsed() >= Duration::from_secs(300)
    }
}

#[derive(PartialEq)]
pub(super) struct Envelope {
    salt: [u8; 16],
    password: Vec<u8>,
    recovery: Vec<u8>,
    record: Vec<u8>,
    files: Option<files::Index>,
    refs: Option<files::Index>,
    format: i64,
    module: Option<PrivateModule>,
}

impl Envelope {
    // Detect accidental damage during locked restore. Authentication of the
    // selected key wrapper and record still requires private unlock.
    fn checksum(&self) -> [u8; 32] {
        if self.format == 15 {
            return self.checksum_v15();
        }
        use sha2::{Digest, Sha256};
        let mut hash = Sha256::new()
            .chain_update(self.salt)
            .chain_update(&self.password)
            .chain_update(&self.recovery)
            .chain_update(&self.record);
        if let Some(files) = &self.files {
            hash.update(b"/files-v14");
            for (id, digest) in files {
                hash.update(id.as_bytes());
                hash.update(digest);
            }
        }
        hash.finalize().into()
    }

    // v15 stores one space per module. The locked manifest binds the opaque
    // object list to the separately stored reference list without a key.
    fn checksum_v15(&self) -> [u8; 32] {
        use sha2::{Digest, Sha256};
        let module = self.module.expect("v15 envelope has module");
        let mut hash = Sha256::new()
            .chain_update(b"/space-v15")
            .chain_update(module.code())
            .chain_update(self.salt)
            .chain_update(&self.password)
            .chain_update(&self.recovery)
            .chain_update(&self.record);
        for (id, digest) in self.files.as_ref().expect("v15 envelope has objects") {
            hash.update(b"/object-v15");
            hash.update(id.as_bytes());
            hash.update(digest);
        }
        for (id, digest) in self.refs.as_ref().expect("v15 envelope has refs") {
            hash.update(b"/ref-v15");
            hash.update(id.as_bytes());
            hash.update(digest);
        }
        hash.finalize().into()
    }
}

const V15_TABLES: &str = "
CREATE TABLE IF NOT EXISTS private_spaces(
    module TEXT PRIMARY KEY NOT NULL CHECK(module IN ('card','linktest')),
    salt BLOB NOT NULL, password BLOB NOT NULL, recovery BLOB NOT NULL,
    record BLOB NOT NULL, checksum BLOB NOT NULL);
CREATE TABLE IF NOT EXISTS private_objects(
    module TEXT NOT NULL, id TEXT NOT NULL, payload BLOB NOT NULL,
    PRIMARY KEY(module,id));
CREATE TABLE IF NOT EXISTS private_refs(
    module TEXT NOT NULL, id TEXT NOT NULL, digest BLOB NOT NULL,
    PRIMARY KEY(module,id));
CREATE TABLE IF NOT EXISTS private_module_state(
    module TEXT PRIMARY KEY NOT NULL, enabled INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS private_operations(
    module TEXT NOT NULL, operation TEXT NOT NULL,
    request BLOB NOT NULL, result BLOB NOT NULL,
    PRIMARY KEY(module,operation));
";

#[derive(PartialEq, Eq)]
pub(super) struct OperationRow {
    pub(super) module: PrivateModule,
    pub(super) operation: String,
    pub(super) request: Vec<u8>,
    pub(super) result: Vec<u8>,
}

#[derive(PartialEq)]
pub(super) struct MultiStore {
    pub(super) spaces: BTreeMap<PrivateModule, Envelope>,
    pub(super) disabled: BTreeSet<PrivateModule>,
    pub(super) operations: Vec<OperationRow>,
}

#[derive(PartialEq)]
pub(super) enum Store {
    Legacy(Envelope),
    Multi(MultiStore),
}

pub(super) fn create_v15(tx: &rusqlite::Transaction<'_>) -> Result<()> {
    #[cfg(feature = "sexual-health-candidate")]
    let schema = V15_TABLES.replace("'card','linktest'", "'card','linktest','b2-event'");
    #[cfg(not(feature = "sexual-health-candidate"))]
    let schema = V15_TABLES;
    tx.execute_batch(&schema).storage()?;
    Ok(())
}

pub(super) fn ensure_v15(tx: &rusqlite::Transaction<'_>) -> Result<()> {
    let version = member_records::base_version(tx)?;
    if version == 15 {
        create_v15(tx)?;
        return Ok(());
    }
    for table in ["private_space", "private_files", "private_spaces"] {
        if tx
            .prepare("SELECT 1 FROM sqlite_schema WHERE name=? COLLATE NOCASE")
            .storage()?
            .exists([table])
            .storage()?
        {
            return Err(crate::error_codes::PRIVATE_LEGACY_UNSUPPORTED);
        }
    }
    create_v15(tx)?;
    member_records::set_base(tx, 15)?;
    Ok(())
}

pub(super) fn insert_v15_space(
    tx: &rusqlite::Transaction<'_>,
    module: PrivateModule,
    e: &Envelope,
) -> Result<()> {
    tx.execute(
        "INSERT INTO private_spaces VALUES(?,?,?,?,?,?)",
        params![
            module.code(),
            e.salt,
            e.password,
            e.recovery,
            e.record,
            e.checksum_v15()
        ],
    )
    .storage()?;
    for (id, digest) in e.refs.as_ref().ok_or(crate::error_codes::INPUT_INVALID)? {
        tx.execute(
            "INSERT INTO private_refs VALUES(?,?,?)",
            params![module.code(), id, digest.as_slice()],
        )
        .storage()?;
    }
    Ok(())
}

fn module_row(value: &str) -> Result<PrivateModule> {
    PrivateModule::parse(value)
}

pub(super) fn snapshot_multi(db: &Connection) -> Result<Option<MultiStore>> {
    let version = member_records::base_version(db)?;
    if version != 15 {
        return Ok(None);
    }
    for table in ["private_space", "private_files"] {
        if db
            .prepare("SELECT 1 FROM sqlite_schema WHERE name=? COLLATE NOCASE")
            .storage()?
            .exists([table])
            .storage()?
        {
            return Err(crate::error_codes::INPUT_INVALID);
        }
    }
    let mut spaces = BTreeMap::new();
    let mut stmt = db
        .prepare("SELECT module,salt,password,recovery,record,checksum FROM private_spaces")
        .storage()?;
    let mut rows = stmt.query([]).storage()?;
    while let Some(row) = rows.next().storage()? {
        let module = module_row(&row.get::<_, String>(0).storage()?)?;
        let blob = |index: usize| -> Result<Vec<u8>> {
            Ok(row
                .get_ref(index)
                .storage()?
                .as_blob()
                .map_err(|_| crate::error_codes::INPUT_INVALID)?
                .to_vec())
        };
        let salt: [u8; 16] = blob(1)?.try_into().map_err(|_| crate::error_codes::INPUT_INVALID)?;
        let password = blob(2)?;
        let recovery = blob(3)?;
        let record = blob(4)?;
        let checksum = blob(5)?;
        let payload = record.len().checked_sub(OVERHEAD).ok_or(crate::error_codes::INPUT_INVALID)?;
        if password.len() != 32 + OVERHEAD
            || recovery.len() != 32 + OVERHEAD
            || checksum.len() != 32
            || !(history::BLOCK..=history::CAP).contains(&payload)
            || !payload.is_multiple_of(history::BLOCK)
        {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        let files = files::index_v15(db, module)?;
        let refs = files::refs_v15(db, module)?;
        if files != refs {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        let e = Envelope {
            salt,
            password,
            recovery,
            record,
            files: Some(files),
            refs: Some(refs),
            format: 15,
            module: Some(module),
        };
        let expected = e.checksum_v15();
        if checksum != expected || spaces.insert(module, e).is_some() {
            return Err(crate::error_codes::INPUT_INVALID);
        }
    }
    if spaces.is_empty() {
        return Err(crate::error_codes::INPUT_INVALID);
    }
    for table in [
        "private_objects",
        "private_refs",
        "private_module_state",
        "private_operations",
    ] {
        let mut q = db
            .prepare(&format!("SELECT DISTINCT module FROM {table}"))
            .storage()?;
        let mut rows = q.query([]).storage()?;
        while let Some(row) = rows.next().storage()? {
            if !spaces.contains_key(&module_row(&row.get::<_, String>(0).storage()?)?) {
                return Err(crate::error_codes::INPUT_INVALID);
            }
        }
    }
    let mut disabled = BTreeSet::new();
    let mut state = db
        .prepare("SELECT module,enabled FROM private_module_state")
        .storage()?;
    let mut rows = state.query([]).storage()?;
    while let Some(row) = rows.next().storage()? {
        let module = module_row(&row.get::<_, String>(0).storage()?)?;
        if row.get::<_, i64>(1).storage()? != 0 || !disabled.insert(module) {
            return Err(crate::error_codes::INPUT_INVALID);
        }
    }
    let mut operations = Vec::new();
    let mut ops = db
        .prepare("SELECT module,operation,request,result FROM private_operations ORDER BY module,operation")
        .storage()?;
    let mut rows = ops.query([]).storage()?;
    while let Some(row) = rows.next().storage()? {
        let module = module_row(&row.get::<_, String>(0).storage()?)?;
        let operation: String = row.get(1).storage()?;
        if operation.is_empty() || operation.len() > 128 {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        let request = row
            .get_ref(2)
            .storage()?
            .as_blob()
            .map_err(|_| crate::error_codes::INPUT_INVALID)?
            .to_vec();
        let result = row
            .get_ref(3)
            .storage()?
            .as_blob()
            .map_err(|_| crate::error_codes::INPUT_INVALID)?
            .to_vec();
        operations.push(OperationRow {
            module,
            operation,
            request,
            result,
        });
    }
    Ok(Some(MultiStore {
        spaces,
        disabled,
        operations,
    }))
}

pub(super) fn snapshot_any(db: &Connection) -> Result<Option<Store>> {
    let version = member_records::base_version(db)?;
    if version == 15 {
        Ok(snapshot_multi(db)?.map(Store::Multi))
    } else {
        Ok(snapshot(db)?.map(Store::Legacy))
    }
}

// Preserve the format on locked copy. Older apps must
// reject the newer profile instead of creating a backup missing its private data.
pub(super) fn install(tx: &rusqlite::Transaction<'_>, e: &Envelope) -> Result<()> {
    tx.execute_batch(
        "CREATE TABLE private_space(id INTEGER PRIMARY KEY CHECK(id=1),
        salt BLOB NOT NULL, password BLOB NOT NULL, recovery BLOB NOT NULL, record BLOB NOT NULL, checksum BLOB NOT NULL);",
    )
    .storage()?;
    if e.files.is_some() {
        tx.execute_batch(files::SQL).storage()?;
    }
    member_records::set_base(tx, e.version())?;
    tx.execute(
        "INSERT INTO private_space VALUES(1,?,?,?,?,?)",
        params![e.salt, e.password, e.recovery, e.record, e.checksum()],
    )
    .storage()?;
    Ok(())
}

pub(super) fn install_store(tx: &rusqlite::Transaction<'_>, store: &Store) -> Result<()> {
    match store {
        Store::Legacy(e) => install(tx, e),
        Store::Multi(m) => {
            create_v15(tx)?;
            for (module, e) in &m.spaces {
                insert_v15_space(tx, *module, e)?;
            }
            for module in &m.disabled {
                tx.execute(
                    "INSERT INTO private_module_state VALUES(?,0)",
                    [module.code()],
                )
                .storage()?;
            }
            for op in &m.operations {
                tx.execute(
                    "INSERT INTO private_operations VALUES(?,?,?,?)",
                    params![op.module.code(), op.operation, op.request, op.result],
                )
                .storage()?;
            }
            member_records::set_base(tx, 15)?;
            Ok(())
        }
    }
}

pub(super) fn copy_store_files(
    src: &Connection,
    tx: &rusqlite::Transaction<'_>,
    store: &Store,
) -> Result<()> {
    match store {
        Store::Legacy(e) => copy_files(src, tx, e),
        Store::Multi(m) => {
            for (module, e) in &m.spaces {
                files::copy_objects_v15(src, tx, *module, e.files.as_ref().ok_or(crate::error_codes::INPUT_INVALID)?)?;
            }
            Ok(())
        }
    }
}

pub(super) fn snapshot(db: &Connection) -> Result<Option<Envelope>> {
    let version = member_records::base_version(db)?;
    if version < 14
        && db
            .prepare("SELECT 1 FROM sqlite_schema WHERE name='private_files' COLLATE NOCASE")
            .storage()?
            .exists([])
            .storage()?
    {
        return Err(crate::error_codes::INPUT_INVALID);
    }
    if version == 15 {
        return Err(crate::error_codes::INPUT_INVALID);
    }
    if version < 12 {
        if db
            .prepare("SELECT 1 FROM sqlite_schema WHERE name='private_space' COLLATE NOCASE")
            .storage()?
            .exists([])
            .storage()?
        {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        return Ok(None);
    }
    let mut stmt = db
        .prepare("SELECT id, salt, password, recovery, record, checksum FROM private_space LIMIT 2")
        .storage()?;
    let mut rows = stmt.query([]).storage()?;
    let row = rows.next().storage()?.ok_or(crate::error_codes::INPUT_INVALID)?;
    if row.get::<_, i64>(0).storage()? != 1 {
        return Err(crate::error_codes::INPUT_INVALID);
    }
    let bytes = |index: usize, len: usize| -> Result<Vec<u8>> {
        let value = row
            .get_ref(index)
            .storage()?
            .as_blob()
            .map_err(|_| crate::error_codes::INPUT_INVALID)?;
        if value.len() != len {
            return Err(crate::error_codes::INPUT_INVALID);
        }
        Ok(value.to_vec())
    };
    let size = row
        .get_ref(4)
        .storage()?
        .as_blob()
        .map_err(|_| crate::error_codes::INPUT_INVALID)?
        .len();
    let payload = size.checked_sub(OVERHEAD).ok_or(crate::error_codes::INPUT_INVALID)?;
    match version {
        12 if payload == LIMIT => (),
        13 | 14
            if (history::BLOCK..=history::CAP).contains(&payload)
                && payload.is_multiple_of(history::BLOCK) =>
        {
            ()
        }
        _ => return Err(crate::error_codes::INPUT_INVALID),
    }
    let e = Envelope {
        salt: bytes(1, 16)?.try_into().map_err(|_| crate::error_codes::INPUT_INVALID)?,
        password: bytes(2, 32 + OVERHEAD)?,
        recovery: bytes(3, 32 + OVERHEAD)?,
        record: bytes(4, size)?,
        files: if version == 14 {
            Some(files::index(db)?)
        } else {
            None
        },
        refs: None,
        format: version,
        module: None,
    };
    if bytes(5, 32)? != e.checksum() || rows.next().storage()?.is_some() {
        return Err(crate::error_codes::INPUT_INVALID);
    }
    Ok(Some(e))
}

fn random<const N: usize>() -> Result<Zeroizing<[u8; N]>> {
    let mut key = Zeroizing::new([0; N]);
    getrandom::fill(key.as_mut()).storage()?;
    Ok(key)
}

// v12 fixes the KDF parameters. Never take resource limits from an imported file.
fn derive(pass: &str, salt: &[u8; 16]) -> Result<Key> {
    if !valid_pass(pass) {
        return Err(crate::error_codes::PRIVATE_CREDENTIAL_INVALID);
    }
    let params = Params::new(19456, 2, 1, Some(32)).storage()?;
    let mut key = Key::default();
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(pass.as_bytes(), salt, key.as_mut())
        .storage()?;
    Ok(key)
}

fn cipher(key: &[u8; 32]) -> Result<LessSafeKey> {
    Ok(LessSafeKey::new(
        UnboundKey::new(&AES_256_GCM, key).storage()?,
    ))
}

fn seal(key: &[u8; 32], aad: &[u8], data: &[u8]) -> Result<Vec<u8>> {
    let nonce = *random::<12>()?;
    let mut out = Zeroizing::new(data.to_vec());
    cipher(key)?
        .seal_in_place_append_tag(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(aad),
            &mut *out,
        )
        .storage()?;
    Ok([nonce.as_slice(), out.as_slice()].concat())
}

fn unseal(key: &[u8; 32], aad: &[u8], data: &[u8]) -> Result<Zeroizing<Vec<u8>>> {
    let (nonce, body) = data.split_at_checked(12).ok_or(crate::error_codes::PRIVATE_CREDENTIAL_INVALID)?;
    let mut out = Zeroizing::new(body.to_vec());
    let len = cipher(key)?
        .open_in_place(
            Nonce::try_assume_unique_for_key(nonce).storage()?,
            Aad::from(aad),
            &mut out,
        )
        .map_err(|_| crate::error_codes::PRIVATE_CREDENTIAL_INVALID)?
        .len();
    out.truncate(len);
    Ok(out)
}

impl PrivateModule {
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::SafetyCard => "card",
            Self::LinkTest => "linktest",
            #[cfg(feature = "sexual-health-candidate")]
            Self::SexualHealth => "b2-event",
        }
    }

    pub(crate) fn parse(value: &str) -> Result<Self> {
        match value {
            "card" => Ok(Self::SafetyCard),
            "linktest" => Ok(Self::LinkTest),
            #[cfg(feature = "sexual-health-candidate")]
            "b2-event" => Ok(Self::SexualHealth),
            _ => Err(crate::error_codes::INPUT_INVALID),
        }
    }

    fn context(self, purpose: &[u8], salt: &[u8; 16]) -> Vec<u8> {
        let module = self.code().as_bytes();
        [b"HealthDesk/v12/".as_slice(), module, purpose, salt].concat()
    }
}

impl Vault {
    pub fn has_private(&mut self, token: &str) -> Result<bool> {
        Ok(snapshot_any(self.db(token)?)?.is_some())
    }

    // The caller keeps the recovery key separately. Creation does not grant access.
    pub fn create_private(
        &mut self,
        token: &str,
        module: PrivateModule,
        pass: &str,
        text: &str,
    ) -> Result<Key> {
        let key = self.prepare_private(token, module, pass, text)?;
        self.confirm_private(token, &key)?;
        Ok(key)
    }

    pub fn prepare_private(
        &mut self,
        token: &str,
        module: PrivateModule,
        pass: &str,
        text: &str,
    ) -> Result<Key> {
        self.lock_private(token)?;
        if self.has_private(token)? {
            return Err(crate::error_codes::PRIVATE_EXISTS);
        }
        if text.trim().is_empty() || text.len() > LIMIT || text.contains('\0') {
            return Err(crate::error_codes::INPUT_INVALID);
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
            files: None,
            refs: None,
            format: 13,
            module: Some(module),
            record: history::initial(&data_key, module, &salt, text, 13)?,
        };
        self.active.as_mut().ok_or(crate::error_codes::SESSION_LOCKED)?.pending_private = Some(Pending {
            module,
            envelope,
            issued: Instant::now(),
        });
        Ok(recovery)
    }

    pub fn confirm_private(&mut self, token: &str, recovery: &[u8; 32]) -> Result<()> {
        let guard=self.operation_guard(token)?;
        let pending = self
            .active
            .as_mut()
            .ok_or(crate::error_codes::SESSION_LOCKED)?
            .pending_private
            .take()
            .ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
        if pending.issued.elapsed() >= Duration::from_secs(300) {
            return Err(crate::error_codes::PRIVATE_GRANT_EXPIRED);
        }
        let envelope = pending.envelope;
        unseal(
            recovery,
            &pending.module.context(b"/recovery", &envelope.salt),
            &envelope.recovery,
        )?;
        let tx = self
            .db(token)?
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .storage()?;
        if snapshot_any(&tx)?.is_some() {
            return Err(crate::error_codes::PRIVATE_EXISTS);
        }
        install(&tx, &envelope)?;
        guard.check()?;
        if pending.issued.elapsed()>=Duration::from_secs(300) {return Err(crate::error_codes::PRIVATE_GRANT_EXPIRED);}
        tx.commit().storage()?;
        guard.check()?;
        Ok(())
    }

    pub fn lock_private(&mut self, token: &str) -> Result<()> {
        self.validate_session(token)?;
        let active = self.active.as_mut().ok_or(crate::error_codes::SESSION_LOCKED)?;
        active.private = None;
        active.pending_private = None;
        active.permit = None;
        active.private_access.clear();
        Ok(())
    }

    pub fn unlock_private(
        &mut self,
        token: &str,
        module: PrivateModule,
        credential: PrivateCredential<'_>,
    ) -> Result<String> {
        self.lock_private(token)?;
        let e = snapshot(self.db(token)?)?.ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
        let key = e.unwrap_key(module, credential)?;
        e.book(&key, module)?;
        let nonce = id()?;
        self.validate_session(token)?;
        self.active.as_mut().ok_or(crate::error_codes::SESSION_LOCKED)?.private = Some(Grant {
            nonce: nonce.clone(),
            module,
            issued: Instant::now(),
            key,
        });
        Ok(nonce)
    }

    pub fn read_private(
        &mut self,
        token: &str,
        module: PrivateModule,
        nonce: &str,
    ) -> Result<Zeroizing<String>> {
        self.validate_session(token)?;
        let active = self.active.as_ref().ok_or(crate::error_codes::SESSION_LOCKED)?;
        let grant = active
            .private
            .as_ref()
            .filter(|g| g.module == module && g.nonce == nonce)
            .ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
        let e = snapshot(&active.db)?.ok_or(crate::error_codes::PRIVATE_GRANT_EXPIRED)?;
        let value=e.book(&grant.key,module)?.first_text()?;
        if grant.expired(){return Err(crate::error_codes::PRIVATE_GRANT_EXPIRED);}
        self.validate_session(token)?;
        Ok(value)
    }
}

impl Envelope {
    fn unwrap_key(&self, module: PrivateModule, credential: PrivateCredential<'_>) -> Result<Key> {
        let raw = match credential {
            PrivateCredential::Password(pass) => unseal(
                &*derive(pass, &self.salt)?,
                &module.context(b"/password", &self.salt),
                &self.password,
            )?,
            PrivateCredential::Recovery(key) => unseal(
                key,
                &module.context(b"/recovery", &self.salt),
                &self.recovery,
            )?,
        };
        let mut key = Key::default();
        key.copy_from_slice(&raw);
        Ok(key)
    }
}

// Until proof of possession, only ciphertext is staged in the current session.
pub(super) struct Pending {
    module: PrivateModule,
    envelope: Envelope,
    issued: Instant,
}

impl Pending {
    pub(super) fn expired(&self)->bool {self.issued.elapsed()>=Duration::from_secs(300)}
}
#[cfg(test)]
pub(crate) fn legacy_fixture(
    db: &mut Connection,
    module: PrivateModule,
    pass: &str,
    text: &str,
) -> Result<Key> {
    let salt = *random::<16>()?;
    let key = random::<32>()?;
    let recovery = random::<32>()?;
    let mut padded = Zeroizing::new([0; LIMIT]);
    padded[..text.len()].copy_from_slice(text.as_bytes());
    let e = Envelope {
        salt,
        password: seal(
            &*derive(pass, &salt)?,
            &module.context(b"/password", &salt),
            key.as_ref(),
        )?,
        recovery: seal(
            &recovery,
            &module.context(b"/recovery", &salt),
            key.as_ref(),
        )?,
        files: None,
        refs: None,
        format: 12,
        module: Some(module),
        record: seal(&key, &module.context(b"/record", &salt), padded.as_ref())?,
    };
    let tx = db.transaction().storage()?;
    install(&tx, &e)?;
    tx.commit().storage()?;
    Ok(recovery)
}
