//! Offline by default. Only check/install perform network I/O, and only on explicit consent.
//! This ledger is local to the app, outside all member databases and backups.
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use ring::{digest, signature};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use healthdesk::error_codes as ec;

type R<T> = Result<T, &'static str>;
const STORE: &str = ec::STORAGE_FAILED;
const PACK: &str = ec::REFERENCE_UPDATE_INVALID_PACKAGE;
const META: &str = ec::REFERENCE_UPDATE_INVALID_MANIFEST;
const NET: &str = ec::REFERENCE_UPDATE_NETWORK;
const REVOKED: &str = ec::REFERENCE_UPDATE_REVOKED;
const OLD: &str = ec::REFERENCE_UPDATE_STALE;
const CONFIG: &str = ec::REFERENCE_UPDATE_NOT_CONFIGURED;
const CONSENT: &str = ec::REFERENCE_UPDATE_CONSENT;
const MAX_PACK: usize = 16 * 1024 * 1024;
const MAX_META: usize = 64 * 1024;
#[derive(Clone)]
struct Channel {
    origin: String,
    key: [u8; 32],
}
#[derive(Clone)]
pub struct Updater {
    dir: PathBuf,
    builtin: u32,
    channel: Option<Channel>,
}
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub configured: bool,
    pub active_version: u32,
    pub rollback_version: Option<u32>,
    pub revoked: bool,
}
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Check {
    pub version: u32,
    pub available: bool,
    pub summary_zh: String,
    pub summary_en: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    payload: String,
    signature: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    format: u32,
    channel: String,
    sequence: u32,
    version: u32,
    issued: i64,
    expires: i64,
    sha256: String,
    size: usize,
    summary_zh: String,
    summary_en: String,
    revoked: Vec<u32>,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|v| format!("{v:02x}")).collect()
}
fn hash(bytes: &[u8]) -> String {
    hex(digest::digest(&digest::SHA256, bytes).as_ref())
}
fn random_id() -> R<String> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|_| STORE)?;
    Ok(hex(&bytes))
}
fn now() -> R<i64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| META)?
        .as_secs()
        .try_into()
        .map_err(|_| META)
}
fn origin_ok(value: &str) -> bool {
    let Some(host) = value.strip_prefix("https://") else {
        return false;
    };
    host.contains('.')
        && host.len() <= 253
        && host.split('.').all(|s| {
            !s.is_empty()
                && s.len() <= 63
                && !s.starts_with('-')
                && !s.ends_with('-')
                && s.bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        })
}
fn public_channel() -> Option<Channel> {
    let origin = option_env!("HEALTHDESK_REFERENCE_ORIGIN")?;
    if !origin_ok(origin) {
        return None;
    }
    Some(Channel {
        origin: origin.to_owned(),
        key: B64
            .decode(option_env!("HEALTHDESK_REFERENCE_PUBLIC_KEY_B64")?)
            .ok()?
            .try_into()
            .ok()?,
    })
}
fn get_https(url: &str, limit: usize) -> R<Vec<u8>> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .https_only(true)
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(35)))
        .proxy(None)
        .build()
        .into();
    let mut response = agent
        .get(url)
        .header("Accept-Encoding", "identity")
        .call()
        .map_err(|_| NET)?;
    if response.status().as_u16() != 200 {
        return Err(NET);
    }
    response
        .body_mut()
        .with_config()
        .limit(limit as u64)
        .read_to_vec()
        .map_err(|_| NET)
}
fn parse(bytes: &[u8], key: &[u8; 32], at: i64) -> R<(Manifest, String)> {
    if bytes.len() > MAX_META {
        return Err(META);
    }
    let e: Envelope = serde_json::from_slice(bytes).map_err(|_| META)?;
    let body = B64.decode(e.payload).map_err(|_| META)?;
    let sig = B64.decode(e.signature).map_err(|_| META)?;
    signature::UnparsedPublicKey::new(&signature::ED25519, key)
        .verify(&body, &sig)
        .map_err(|_| META)?;
    let m: Manifest = serde_json::from_slice(&body).map_err(|_| META)?;
    let plain_note = |s: &str| {
        !s.trim().is_empty()
            && s.len() <= 1024
            && !s.chars().any(|c| {
                c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
            })
    };
    if !plain_note(&m.summary_zh)
        || !plain_note(&m.summary_en)
        || m.format != 1
        || m.channel != "healthdesk-medref"
        || m.sequence == 0
        || m.version == 0
        || m.issued < 0
        || m.expires <= at
        || m.issued > at.saturating_add(300)
        || m.expires <= m.issued
        || m.expires.saturating_sub(m.issued) > 31 * 86400
        || m.size == 0
        || m.size > MAX_PACK
        || m.sha256.len() != 64
        || !m
            .sha256
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        || m.revoked.len() > 2048
        || m.revoked.contains(&0)
    {
        return Err(META);
    }
    Ok((m, hash(&body)))
}

impl Updater {
    pub fn new(dir: PathBuf, builtin: u32) -> Self {
        Self {
            dir,
            builtin,
            channel: public_channel(),
        }
    }
    fn db(&self) -> R<Connection> {
        fs::create_dir_all(&self.dir).map_err(|_| STORE)?;
        let db = Connection::open(self.dir.join("state.sqlite")).map_err(|_| STORE)?;
        db.busy_timeout(Duration::from_secs(4)).map_err(|_| STORE)?;
        db.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA synchronous=FULL;
            CREATE TABLE IF NOT EXISTS head(id INTEGER PRIMARY KEY CHECK(id=1),seq INTEGER NOT NULL, latest INTEGER NOT NULL,manifest TEXT NOT NULL,active INTEGER NOT NULL);
            CREATE TABLE IF NOT EXISTS known(version INTEGER PRIMARY KEY, digest TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS installed(version INTEGER PRIMARY KEY, slot TEXT NOT NULL, size INTEGER NOT NULL);
            CREATE TABLE IF NOT EXISTS revoked(version INTEGER PRIMARY KEY);").map_err(|_|STORE)?;
        db.execute(
            "INSERT OR IGNORE INTO head VALUES (1,0,0,'',?1)",
            [self.builtin],
        )
        .map_err(|_| STORE)?;
        // An application upgrade cannot silently reactivate an older pack than its bundled baseline.
        db.execute("UPDATE head SET active=?1 WHERE active<?1", [self.builtin])
            .map_err(|_| STORE)?;
        Ok(db)
    }
    fn denied(db: &Connection, v: u32) -> R<bool> {
        db.query_row(
            "SELECT EXISTS(SELECT 1 FROM revoked WHERE version=?1)",
            [v],
            |r| r.get(0),
        )
        .map_err(|_| STORE)
    }
    fn state(&self, db: &Connection) -> R<Status> {
        let active: u32 = db
            .query_row("SELECT active FROM head WHERE id=1", [], |r| r.get(0))
            .map_err(|_| STORE)?;
        let rollback:Option<u32>=db.query_row("SELECT max(version) FROM (SELECT version FROM installed UNION ALL SELECT ?1 AS version)
          WHERE version>=?1 AND version<?2 AND version NOT IN(SELECT version FROM revoked)",params![self.builtin,active],|r|r.get(0)).map_err(|_|STORE)?;
        Ok(Status {
            configured: self.channel.is_some(),
            active_version: active,
            rollback_version: rollback,
            revoked: Self::denied(db, active)?,
        })
    }
    fn pristine(&self) -> R<bool> {
        // No network, directory creation or writes just to read the shipped package.
        match fs::symlink_metadata(&self.dir) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(true),
            Ok(meta) if meta.is_dir() => {
                match fs::symlink_metadata(self.dir.join("state.sqlite")) {
                    Ok(f) if f.is_file() => Ok(false),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                        if fs::read_dir(&self.dir).map_err(|_| STORE)?.next().is_none() {
                            Ok(true)
                        } else {
                            Err(STORE)
                        }
                    }
                    _ => Err(STORE),
                }
            }
            _ => Err(STORE),
        }
    }
    pub fn status(&self) -> R<Status> {
        if self.pristine()? {
            return Ok(Status {
                active_version: self.builtin,
                rollback_version: None,
                configured: self.channel.is_some(),
                revoked: false,
            });
        }
        self.state(&self.db()?)
    }
    fn path_for(&self, db: &Connection, v: u32) -> R<Option<PathBuf>> {
        if Self::denied(db, v)? {
            return Err(REVOKED);
        }
        if v == self.builtin {
            return Ok(None);
        }
        let (slot, size, want): (String, usize, String) = db
            .query_row(
                "SELECT slot,size,digest FROM installed JOIN known USING(version) WHERE version=?1",
                [v],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .map_err(|_| STORE)?;
        if slot.len() != 32 || !slot.bytes().all(|b| b.is_ascii_hexdigit()) || size > MAX_PACK {
            return Err(PACK);
        }
        let path = self.dir.join(format!("pack-{slot}.sqlite"));
        let meta = fs::symlink_metadata(&path).map_err(|_| PACK)?;
        if !meta.is_file() || meta.len() != size as u64 {
            return Err(PACK);
        }
        let mut bytes = Vec::with_capacity(size);
        fs::File::open(&path)
            .and_then(|f| f.take(size as u64 + 1).read_to_end(&mut bytes))
            .map_err(|_| PACK)?;
        if bytes.len() != size || hash(&bytes) != want {
            return Err(PACK);
        }
        Ok(Some(path))
    }
    pub fn active_path(&self) -> R<Option<PathBuf>> {
        if self.pristine()? {
            return Ok(None);
        }
        let db = self.db()?;
        self.path_for(&db, self.state(&db)?.active_version)
    }
    fn remember(&self, db: &Connection, m: &Manifest, id: &str) -> R<()> {
        let (seq, latest, last): (u32, u32, String) = db
            .query_row("SELECT seq,latest,manifest FROM head WHERE id=1", [], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })
            .map_err(|_| STORE)?;
        if m.sequence < seq || m.version < latest || (m.sequence == seq && id != last) {
            return Err(OLD);
        }
        let previous: Option<String> = db
            .query_row(
                "SELECT digest FROM known WHERE version=?1",
                [m.version],
                |r| r.get(0),
            )
            .optional()
            .map_err(|_| STORE)?;
        if previous.as_deref().is_some_and(|p| p != m.sha256) {
            return Err(META);
        }
        db.execute(
            "INSERT OR IGNORE INTO known VALUES(?1,?2)",
            params![m.version, m.sha256],
        )
        .map_err(|_| STORE)?;
        db.execute(
            "UPDATE head SET seq=?1,latest=?2,manifest=?3 WHERE id=1",
            params![m.sequence, m.version, id],
        )
        .map_err(|_| STORE)?;
        for v in &m.revoked {
            db.execute("INSERT OR IGNORE INTO revoked VALUES(?1)", [v])
                .map_err(|_| STORE)?;
        }
        Ok(())
    }
    fn manifest(
        &self,
        consent: bool,
        fetch: &dyn Fn(&str, usize) -> R<Vec<u8>>,
        at: i64,
    ) -> R<Manifest> {
        if !consent {
            return Err(CONSENT);
        }
        let ch = self.channel.as_ref().ok_or(CONFIG)?;
        let data = fetch(
            &format!("{}/medical-reference/manifest.json", ch.origin),
            MAX_META,
        )?;
        let (m, id) = parse(&data, &ch.key, at)?;
        let mut db = self.db()?;
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| STORE)?;
        self.remember(&tx, &m, &id)?;
        tx.commit().map_err(|_| STORE)?;
        Ok(m)
    }
    fn perform_check(
        &self,
        consent: bool,
        fetch: &dyn Fn(&str, usize) -> R<Vec<u8>>,
        at: i64,
    ) -> R<Check> {
        let m = self.manifest(consent, fetch, at)?;
        let db = self.db()?;
        let s = self.state(&db)?;
        let available = m.version > self.builtin
            && !Self::denied(&db, m.version)?
            && (m.version != s.active_version || self.path_for(&db, m.version).is_err());
        Ok(Check {
            version: m.version,
            available,
            summary_zh: m.summary_zh,
            summary_en: m.summary_en,
        })
    }
    pub fn check(&self, consent: bool) -> R<Check> {
        self.perform_check(consent, &get_https, now()?)
    }
    fn perform_install(
        &self,
        consent: bool,
        expected: u32,
        fetch: &dyn Fn(&str, usize) -> R<Vec<u8>>,
        at: i64,
        validate: &dyn Fn(&Path) -> R<u32>,
    ) -> R<Status> {
        // No client URLs, paths, clinical measurements, identities, locale, or queries on the wire.
        let m = self.manifest(consent, fetch, at)?;
        if expected != m.version || expected <= self.builtin {
            return Err(OLD);
        }
        let db = self.db()?;
        if Self::denied(&db, expected)? {
            return Err(REVOKED);
        }
        let ch = self.channel.as_ref().ok_or(CONFIG)?;
        let bytes = fetch(
            &format!("{}/medical-reference/packs/{}.sqlite", ch.origin, expected),
            m.size,
        )?;
        if bytes.len() != m.size || hash(&bytes) != m.sha256 {
            return Err(PACK);
        }
        drop(db);
        let mut db = self.db()?;
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| STORE)?;
        let seq: u32 = tx
            .query_row("SELECT seq FROM head WHERE id=1", [], |r| r.get(0))
            .map_err(|_| STORE)?;
        if seq != m.sequence {
            return Err(OLD);
        }
        if Self::denied(&tx, expected)? {
            return Err(REVOKED);
        }
        let slot = random_id()?;
        let path = self.dir.join(format!("pack-{slot}.sqlite"));
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|_| STORE)?;
        let result = (|| {
            file.write_all(&bytes)
                .and_then(|_| file.sync_all())
                .map_err(|_| STORE)?;
            drop(file);
            if validate(&path)? != expected {
                return Err(PACK);
            }
            #[cfg(unix)]
            fs::File::open(&self.dir)
                .and_then(|f| f.sync_all())
                .map_err(|_| STORE)?;
            tx.execute(
                "INSERT OR REPLACE INTO installed VALUES(?1,?2,?3)",
                params![expected, slot, m.size],
            )
            .map_err(|_| STORE)?;
            tx.execute("UPDATE head SET active=?1 WHERE id=1", [expected])
                .map_err(|_| STORE)?;
            tx.commit().map_err(|_| STORE)
        })();
        if let Err(e) = result {
            let _ = fs::remove_file(path);
            return Err(e);
        }
        self.cleanup();
        self.status()
    }
    fn cleanup(&self) {
        // File creation is serialized with this GC by the SAME state transaction. A crash before
        // commit leaves only an unreachable file. Never remove anything outside this namespace.
        let Ok(mut db) = self.db() else { return };
        let Ok(tx) = db.transaction_with_behavior(TransactionBehavior::Immediate) else {
            return;
        };
        // First commit removal of references while holding the write lock: a sudden exit
        // can only leave unreachable files, never a referenced-but-deleted pack.
        let Ok(s) = self.state(&tx) else { return };
        if tx
            .execute(
                "DELETE FROM installed WHERE version<>?1 AND version<>?2",
                params![s.active_version, s.rollback_version.unwrap_or(0)],
            )
            .is_err()
        {
            return;
        }
        if tx.commit().is_err() {
            return;
        }
        let Ok(tx) = db.transaction_with_behavior(TransactionBehavior::Immediate) else {
            return;
        };
        let Ok(entries) = fs::read_dir(&self.dir) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(slot) = name
                .to_str()
                .and_then(|n| n.strip_prefix("pack-"))
                .and_then(|n| n.strip_suffix(".sqlite"))
            else {
                continue;
            };
            if slot.len() != 32 || !slot.bytes().all(|b| b.is_ascii_hexdigit()) {
                continue;
            }
            if matches!(
                tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM installed WHERE slot=?1)",
                    [slot],
                    |r| r.get::<_, bool>(0)
                ),
                Ok(false)
            ) {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
    pub fn install(&self, consent: bool, expected: u32) -> R<Status> {
        self.perform_install(
            consent,
            expected,
            &get_https,
            now()?,
            &super::medical_reference::Catalog::validate,
        )
    }
    pub fn rollback_expected(&self, expected_active:u32, expected:u32)->R<Status>{
        self.rollback_inner(Some(expected_active),expected)
    }
    #[cfg(test)]
    pub fn rollback(&self, expected:u32)->R<Status>{
        self.rollback_inner(None,expected)
    }
    fn rollback_inner(&self, expected_active:Option<u32>,expected: u32) -> R<Status> {
        let mut db = self.db()?;
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| STORE)?;
        let current=self.state(&tx)?;
        if current.rollback_version != Some(expected)||expected_active.is_some_and(|active|active!=current.active_version) {
            return Err(OLD);
        }
        self.path_for(&tx, expected)?;
        tx.execute("UPDATE head SET active=?1 WHERE id=1", [expected])
            .map_err(|_| STORE)?;
        tx.commit().map_err(|_| STORE)?;
        self.cleanup();
        self.status()
    }
}

#[cfg(test)]
mod tests {
    include!("medical_reference_update/tests.rs");
}
