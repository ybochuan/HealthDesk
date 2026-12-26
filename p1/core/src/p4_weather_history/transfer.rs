//! The enclosing copier rebuilds known domains into a new encrypted file.
//! No SQL from a source database is executed. Only fixed W12 tables are copied.
use super::*;
use crate::p4_weather::journal;
use rusqlite::{types::ValueRef, Transaction};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, io::Read, path::Path};
// This is only the requested content coverage, never authority. No default:
// each existing native route specifies Full explicitly; a future v2 request
// must supply its scope. HealthOnly is handled only by the separate scoped owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum RequestedScope {
    Full,
    HealthOnly,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ScopeIntentV2 {
    schema_version: u8,
    requested_scope: RequestedScope,
}

/// Reserved request-intent parser, deliberately not a Tauri command or grant.
/// Legacy call sites keep their existing signatures and explicitly use Full.
pub(crate) fn parse_scope_intent(raw: &str) -> Result<RequestedScope> {
    if raw.len() > 256 {
        return Err(ec::INPUT_INVALID);
    }
    let request: ScopeIntentV2 = serde_json::from_str(raw).map_err(|_| ec::INPUT_INVALID)?;
    if request.schema_version != 2 {
        return Err(BAD);
    }
    Ok(request.requested_scope)
}

#[derive(Clone, Copy)]
pub(crate) enum CopyIntent<'a> {
    Backup {
        scope: RequestedScope,
        account: &'a str,
        member: &'a str,
        backup: &'a str,
        family: bool,
    },
    Restore {
        scope: RequestedScope,
        backup: &'a str,
        family_source: Option<(&'a str, &'a str)>,
        target: &'a str,
        actor: &'a str,
    },
}
impl CopyIntent<'_> {
    // Check even for ordinary members without the W12 bundle. Previously their
    // mismatched typed Restore/Backup intents were silently ignored by the common copier.
    fn validate(self, restore: bool) -> Result<()> {
        let scope = match self {
            Self::Backup {
                scope,
                account,
                member,
                backup,
                ..
            } => {
                if restore || ![account, member, backup].into_iter().all(crate::is_id) {
                    return Err(BAD);
                }
                scope
            }
            Self::Restore {
                scope,
                backup,
                family_source,
                target,
                actor,
            } => {
                if !restore
                    || ![backup, target, actor].into_iter().all(crate::is_id)
                    || family_source.is_some_and(|(a, m)| !crate::is_id(a) || !crate::is_id(m))
                {
                    return Err(BAD);
                }
                scope
            }
        };
        if scope != RequestedScope::Full {
            // HealthOnly backup and HealthOnlyRestore require a new encrypted
            // coverage manifest, target proof and a separate explicit approval.
            // Never run the existing full/ordinary copier as a fallback.
            return Err(ec::INTERNAL_UNAVAILABLE);
        }
        Ok(())
    }

    fn history_access(self) -> journal::HistoryAccess {
        match self {
            Self::Backup { .. } => journal::HistoryAccess::PrivateBackup,
            Self::Restore { .. } => journal::HistoryAccess::LegacyRestore,
        }
    }
}

/// Internal scope/layout preflight proof, not a new independent transfer
/// permission. Only a live source read transaction can construct it; the actual
/// copy rechecks permission and source manifest and does not accept raw intent.
pub(crate) struct PreparedFullCopy<'source, 'intent> {
    source: &'source Connection,
    intent: CopyIntent<'intent>,
}

#[derive(serde::Serialize, serde::Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Manifest {
    version: u8,
    source_account: String,
    source_member: String,
    backup_id: String,
    family: bool,
    created_ms: i64,
    schema_version: i64,
    domains: BTreeMap<String, (usize, String)>,
    member_digest: String,
    weather_digest: String,
}
fn hex(bytes: impl AsRef<[u8]>) -> String {
    bytes.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}
fn sha(bytes: &[u8]) -> String {
    hex(Sha256::digest(bytes))
}
fn add(h: &mut Sha256, bytes: &[u8]) {
    h.update((bytes.len() as u64).to_be_bytes());
    h.update(bytes)
}
pub(crate) fn file_hash(path: &Path, gate: &impl Fn() -> Result<()>) -> Result<String> {
    if !crate::regular_path(&std::fs::symlink_metadata(path).storage()?, false) {
        return Err(BAD);
    }
    for ext in ["-wal", "-shm", "-journal"] {
        let mut side = path.as_os_str().to_owned();
        side.push(ext);
        match std::fs::symlink_metadata(side) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            _ => return Err(BAD),
        }
    }
    let mut file = std::fs::File::open(path).storage()?;
    let mut h = Sha256::new();
    let mut buf = [0; 65536];
    let mut size = 0u64;
    loop {
        gate()?;
        let n = file.read(&mut buf).storage()?;
        if n == 0 {
            break;
        }
        size += n as u64;
        if size > 256 * 1024 * 1024 {
            return Err(BAD);
        }
        h.update(&buf[..n]);
    }
    gate()?;
    Ok(hex(h.finalize()))
}
pub(super) type Domains = BTreeMap<String, (usize, String)>;
// Digest typed cells, including all stored sequence numbers, IDs, and blobs.
// Sort fixed-size row fingerprints to ignore physical SQLite insertion order.
pub(super) fn domains(db: &Connection, gate: &impl Fn() -> Result<()>) -> Result<Domains> {
    scope_v2::reject_legacy_header(db)?;
    domains_impl(db, gate, false)
}
/// Only the exact, separately checked scope header is excluded from the
/// domain digest. Legacy callers keep rejecting the entire reserved namespace.
pub(super) fn scoped_domains(db: &Connection, gate: &impl Fn() -> Result<()>) -> Result<Domains> {
    if !scope_v2::layout_header(db)? {
        return Err(BAD);
    }
    domains_impl(db, gate, true)
}
fn domains_impl(db: &Connection, gate: &impl Fn() -> Result<()>, scoped: bool) -> Result<Domains> {
    let mut out = BTreeMap::new();
    let mut names=db.prepare("SELECT name FROM sqlite_schema WHERE type='table' AND name NOT GLOB 'sqlite_*' ORDER BY name LIMIT 257").storage()?;
    let mut rows = names.query([]).storage()?;
    while let Some(row) = rows.next().storage()? {
        gate()?;
        let name: String = row.get(0).storage()?;
        if scoped && name == "member_archive_scope_v2" {
            continue;
        }
        if out.len() >= 256
            || name.len() > 96
            || name.is_empty()
            || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
        {
            return Err(BAD);
        }
        // The native alerts copier materializes an absent row as its documented default.
        if name == "alert_settings" {
            let value = crate::alerts::load(db, None)?;
            out.insert(name, (1, sha(&serde_json::to_vec(&value).storage()?)));
            continue;
        }
        let sql = if name == "weather_history_settings_v1" {
            "SELECT slot,enabled,revision,archive_kind FROM main.weather_history_settings_v1"
                .to_owned()
        } else {
            format!("SELECT * FROM main.[{name}]")
        };
        let mut q = db.prepare(&sql).storage()?;
        let n = q.column_count();
        let mut records = q.query([]).storage()?;
        let mut hashes: Vec<[u8; 32]> = Vec::new();
        while let Some(record) = records.next().storage()? {
            gate()?;
            let mut h = Sha256::new();
            for i in 0..n {
                match record.get_ref(i).storage()? {
                    ValueRef::Null => h.update([0]),
                    ValueRef::Integer(v) => {
                        h.update([1]);
                        h.update(v.to_be_bytes())
                    }
                    ValueRef::Real(v) => {
                        h.update([2]);
                        h.update(v.to_bits().to_be_bytes())
                    }
                    ValueRef::Text(v) => {
                        h.update([3]);
                        add(&mut h, v)
                    }
                    ValueRef::Blob(v) => {
                        h.update([4]);
                        for chunk in v.chunks(65536) {
                            gate()?;
                            add(&mut h, chunk)
                        }
                    }
                }
            }
            hashes.push(h.finalize().into());
        }
        hashes.sort_unstable();
        let mut h = Sha256::new();
        for r in &hashes {
            h.update(r)
        }
        out.insert(name, (hashes.len(), hex(h.finalize())));
    }
    Ok(out)
}
fn digest(d: &Domains) -> Result<String> {
    Ok(sha(&serde_json::to_vec(d).storage()?))
}
fn weather(d: &Domains) -> Result<String> {
    let subset: Domains = d
        .iter()
        .filter(|(k, _)| k.starts_with("weather_history_") || k.starts_with("weather_context_"))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    if subset.len() != 4 {
        return Err(BAD);
    }
    digest(&subset)
}
fn version(db: &Connection) -> Result<i64> {
    db.query_row("PRAGMA user_version", [], |r| r.get(0))
        .storage()
}
fn manifest(
    db: &Connection,
    backup: &str,
    family: Option<(&str, &str)>,
    gate: &impl Fn() -> Result<()>,
) -> Result<Manifest> {
    scope_v2::reject_legacy_header(db)?;
    let raw:String=db.query_row("SELECT backup_manifest FROM weather_history_settings_v1 WHERE archive_kind=1 AND length(CAST(backup_manifest AS BLOB)) BETWEEN 1 AND 131072",[],|r|r.get(0)).map_err(|_|BAD)?;
    let m: Manifest = serde_json::from_str(&raw).map_err(|_| BAD)?;
    if m.version != 1
        || m.created_ms <= 0
        || m.backup_id != backup
        || !crate::is_id(backup)
        || !crate::is_id(&m.source_account)
        || !crate::is_id(&m.source_member)
        || m.family != family.is_some()
        || family.is_some_and(|(a, b)| a != m.source_account || b != m.source_member)
        || m.schema_version != version(db)?
        || serde_json::to_string(&m).storage()? != raw
    {
        return Err(BAD);
    }
    journal::verify_all(db)?;
    let actual = domains(db, gate)?;
    if actual != m.domains
        || digest(&actual)? != m.member_digest
        || weather(&actual)? != m.weather_digest
    {
        return Err(BAD);
    }
    gate()?;
    Ok(m)
}
pub(crate) fn verify_backup(
    db: &Connection,
    backup: &str,
    family: Option<(&str, &str)>,
    gate: &impl Fn() -> Result<()>,
) -> Result<()> {
    scope_v2::reject_legacy_header(db)?;
    if layout(db)? {
        manifest(db, backup, family, gate)?;
    }
    gate()
}
pub(crate) fn preflight<'source, 'db, 'intent>(
    snapshot: &'source Transaction<'db>,
    restore: bool,
    intent: Option<CopyIntent<'intent>>,
    gate: &impl Fn() -> Result<()>,
) -> Result<Option<PreparedFullCopy<'source, 'intent>>> {
    gate()?;
    if let Some(intent) = intent {
        intent.validate(restore)?;
    }
    scope_v2::reject_legacy_header(snapshot)?;
    // The only None result means a known ordinary source, never "weather
    // omitted" or "partial requested". Unsupported scope was rejected above.
    if !layout(snapshot)? {
        gate()?;
        return Ok(None);
    }
    let intent = intent.ok_or(BAD)?;
    let kind: i64 = snapshot
        .query_row(
            "SELECT archive_kind FROM weather_history_settings_v1 WHERE slot=1",
            [],
            |r| r.get(0),
        )
        .storage()?;
    if kind != i64::from(restore) {
        return Err(BAD);
    }
    journal::verify_for_action(snapshot, intent.history_access())?;
    if let CopyIntent::Restore {
        backup,
        family_source,
        target,
        ..
    } = intent
    {
        let m = manifest(snapshot, backup, family_source, gate)?;
        if target == m.source_member {
            return Err(BAD);
        }
    }
    gate()?;
    Ok(Some(PreparedFullCopy {
        source: snapshot,
        intent,
    }))
}

pub(super) fn rebuild_full_weather(
    to: &Transaction<'_>,
    prepared: &PreparedFullCopy<'_, '_>,
    gate: &impl Fn() -> Result<()>,
) -> Result<(Domains, Domains)> {
    gate()?;
    let source = prepared.source;
    let intent = prepared.intent;
    journal::verify_for_action(source, intent.history_access())?;
    to.execute_batch(DDL).storage()?;
    crate::same_layout(source, to)?;
    let initial = domains(source, gate)?;
    copy_weather_rows(source, to, gate)?;
    let rebuilt = domains(to, gate)?;
    if weather(&initial)? != weather(&rebuilt)? {
        return Err(BAD);
    }
    Ok((initial, rebuilt))
}
pub(crate) fn copy_guarded(
    to: &Transaction<'_>,
    prepared: &PreparedFullCopy<'_, '_>,
    gate: &impl Fn() -> Result<()>,
) -> Result<String> {
    let source = prepared.source;
    let intent = prepared.intent;
    let (mut initial, rebuilt) = rebuild_full_weather(to, prepared, gate)?;
    match intent {
        CopyIntent::Backup {
            account,
            member,
            backup,
            family,
            ..
        } => {
            if ![account, member, backup].iter().all(|s| crate::is_id(s)) || initial != rebuilt {
                return Err(BAD);
            }
            if to.execute("UPDATE weather_history_settings_v1 SET archive_kind=1,backup_manifest='{}' WHERE archive_kind=0 AND backup_manifest IS NULL",[]).storage()?!=1{return Err(BAD)}
            let d = domains(to, gate)?;
            let m = Manifest {
                version: 1,
                source_account: account.into(),
                source_member: member.into(),
                backup_id: backup.into(),
                family,
                created_ms: chrono::Utc::now().timestamp_millis(),
                schema_version: version(to)?,
                member_digest: digest(&d)?,
                weather_digest: weather(&d)?,
                domains: d,
            };
            to.execute(
                "UPDATE weather_history_settings_v1 SET backup_manifest=?",
                [serde_json::to_string(&m).storage()?],
            )
            .storage()?;
        }
        CopyIntent::Restore {
            backup,
            family_source,
            target,
            actor,
            ..
        } => {
            let m = manifest(source, backup, family_source, gate)?;
            if !crate::is_id(actor) || !crate::is_id(target) || target == m.source_member {
                return Err(BAD);
            }
            lock_restored_weather(to, actor)?;
        }
    }
    journal::verify_for_action(to, intent.history_access())?;
    initial = domains(to, gate)?;
    gate()?;
    digest(&initial)
}
pub(crate) fn verify_output(
    db: &Connection,
    prepared: &PreparedFullCopy<'_, '_>,
    expected: &str,
    gate: &impl Fn() -> Result<()>,
) -> Result<()> {
    let intent = prepared.intent;
    if !layout(db)? || digest(&domains(db, gate)?)? != expected {
        return Err(BAD);
    }
    journal::verify_for_action(db, intent.history_access())?;
    match intent {
        CopyIntent::Backup {
            account,
            member,
            backup,
            family,
            ..
        } => {
            let m = manifest(db, backup, family.then_some((account, member)), gate)?;
            if m.source_account != account || m.source_member != member {
                return Err(BAD);
            }
        }
        CopyIntent::Restore { .. } => {
            if journal::enabled(db)? {
                return Err(BAD);
            }
        }
    }
    gate()
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    backup: String,
    member: String,
    account: String,
    file: String,
    manifest: String,
}

pub(crate) fn record_backup(
    account_db: &Connection,
    principal: &str,
    account: &str,
    member: &str,
    backup: &str,
    path: &Path,
    pass: &str,
    gate: &impl Fn() -> Result<()>,
) -> Result<()> {
    let db = crate::open(path, pass, false, true)?;
    let m = manifest(&db, backup, None, gate)?;
    journal::verify_for_action(&db, journal::HistoryAccess::PrivateBackup)?;
    if m.source_member != member || m.source_account != account {
        return Err(BAD);
    }
    let r = Receipt {
        backup: backup.into(),
        member: member.into(),
        account: account.into(),
        file: file_hash(path, gate)?,
        manifest: sha(&serde_json::to_vec(&m).storage()?),
    };
    account_db.execute("INSERT INTO events(action,principal_id,member_id,source_account_id,source_manifest) VALUES('member.w12-backup',?,?,?,?)",
      rusqlite::params![principal,member,account,serde_json::to_vec(&r).storage()?]).storage()?;
    gate()
}
pub(crate) fn check_known(
    account_db: &Connection,
    db: &Connection,
    path: &Path,
    backup: &str,
    gate: &impl Fn() -> Result<()>,
) -> Result<()> {
    scope_v2::reject_legacy_header(db)?;
    let mut q=account_db.prepare("SELECT member_id,source_account_id,source_manifest FROM events WHERE action='member.w12-backup' AND json_extract(CAST(source_manifest AS TEXT),'$.backup')=? LIMIT 2").storage()?;
    let mut rows = q.query([backup]).storage()?;
    if let Some(row) = rows.next().storage()? {
        let raw: Vec<u8> = row.get(2).storage()?;
        let r: Receipt = serde_json::from_slice(&raw).map_err(|_| BAD)?;
        if r.backup != backup
            || r.member != row.get::<_, String>(0).storage()?
            || r.account != row.get::<_, String>(1).storage()?
            || r.file != file_hash(path, gate)?
            || rows.next().storage()?.is_some()
        {
            return Err(BAD);
        }
        let m = manifest(db, backup, None, gate)?;
        if r.account != m.source_account
            || r.member != m.source_member
            || sha(&serde_json::to_vec(&m).storage()?) != r.manifest
        {
            return Err(BAD);
        }
    } else {
        verify_backup(db, backup, None, gate)?;
    }
    gate()
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LegacyStageProof {
    policy: u32,
    source: Manifest,
    file: String,
    logical: String,
    member: String,
}
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub(crate) enum StageProof {
    Legacy(LegacyStageProof),
    Scoped(scope_v2::TargetProof),
}
pub(crate) fn proof(
    path: &Path,
    key: &str,
    member: &str,
    expected: Option<&str>,
    source: Option<(&Connection, &str, Option<(&str, &str)>)>,
    gate: &impl Fn() -> Result<()>,
) -> Result<Option<StageProof>> {
    let db = crate::open(path, key, false, true)?;
    if layout(&db)? != expected.is_some() {
        return Err(BAD);
    }
    if !layout(&db)? {
        return Ok(None);
    }
    journal::verify_for_action(&db, journal::HistoryAccess::LegacyRestore)?;
    if journal::enabled(&db)? {
        return Err(BAD);
    }
    let logical = digest(&domains(&db, gate)?)?;
    if Some(logical.as_str()) != expected {
        return Err(BAD);
    }
    let (archive, backup, family) = source.ok_or(BAD)?;
    let source = manifest(archive, backup, family, gate)?;
    journal::verify_for_action(archive, journal::HistoryAccess::LegacyRestore)?;
    Ok(Some(StageProof::Legacy(LegacyStageProof {
        source,
        policy: 1,
        file: file_hash(path, gate)?,
        logical,
        member: member.into(),
    })))
}
pub(crate) fn check_stage(
    path: &Path,
    key: &str,
    member: &str,
    proof: Option<&StageProof>,
    gate: &impl Fn() -> Result<()>,
) -> Result<()> {
    let proof = match proof {
        Some(StageProof::Scoped(p)) => return p.check(path, key, member, gate),
        Some(StageProof::Legacy(p)) => Some(p),
        None => None,
    };
    gate()?;
    if let Some(p) = proof {
        if p.policy != 1
            || p.source.version != 1
            || !crate::is_id(&p.source.backup_id)
            || p.member != member
            || file_hash(path, gate)? != p.file
        {
            return Err(BAD);
        }
    }
    let db = crate::open(path, key, false, true)?;
    crate::verify(&db)?;
    if layout(&db)? != proof.is_some() {
        return Err(BAD);
    }
    if let Some(p) = proof {
        journal::verify_for_action(&db, journal::HistoryAccess::LegacyRestore)?;
        if journal::enabled(&db)? || digest(&domains(&db, gate)?)? != p.logical {
            return Err(BAD);
        }
        if file_hash(path, gate)? != p.file {
            return Err(BAD);
        }
    }
    gate()
}
pub(crate) fn registered(
    account: &Connection,
    path: &Path,
    key: &str,
    member: &str,
    gate: &impl Fn() -> Result<()>,
) -> Result<()> {
    let mut q=account.prepare("SELECT source_manifest FROM events WHERE action='member.w12-stage' AND member_id=? LIMIT 2").storage()?;
    let mut rows = q.query([member]).storage()?;
    let p: Option<StageProof> = rows
        .next()
        .storage()?
        .map(|r| -> Result<_> {
            let bytes: Vec<u8> = r.get(0).storage()?;
            serde_json::from_slice(&bytes).map_err(|_| BAD)
        })
        .transpose()?;
    if rows.next().storage()?.is_some() {
        return Err(BAD);
    }
    check_stage(path, key, member, p.as_ref(), gate)
}

pub(super) fn copy_weather_rows(
    source: &Connection,
    to: &Transaction<'_>,
    gate: &impl Fn() -> Result<()>,
) -> Result<()> {
    for table in [
        "weather_history_settings_v1",
        "weather_history_v1",
        "weather_context_link_v1",
        "weather_history_event_v1",
    ] {
        let mut q = source
            .prepare(&format!("SELECT * FROM {table}"))
            .storage()?;
        let n = q.column_count();
        let marks = vec!["?"; n].join(",");
        let mut ins = to
            .prepare(&format!("INSERT INTO {table} VALUES({marks})"))
            .storage()?;
        let mut rows = q.query([]).storage()?;
        while let Some(r) = rows.next().storage()? {
            gate()?;
            let values = (0..n)
                .map(|i| r.get::<_, rusqlite::types::Value>(i))
                .collect::<rusqlite::Result<Vec<_>>>()
                .storage()?;
            ins.execute(rusqlite::params_from_iter(values)).storage()?;
        }
    }
    Ok(())
}
pub(super) fn lock_restored_weather(to: &Transaction<'_>, actor: &str) -> Result<()> {
    to.execute(
        "UPDATE weather_history_settings_v1 SET archive_kind=0,backup_manifest=NULL",
        [],
    )
    .storage()?;
    if journal::enabled(to)? {
        let rev = to
            .query_row(
                "SELECT revision FROM weather_history_settings_v1",
                [],
                |r| r.get(0),
            )
            .storage()?;
        journal::setting(
            to,
            rev,
            false,
            true,
            actor,
            chrono::Utc::now().timestamp_millis(),
        )?;
    }
    Ok(())
}
