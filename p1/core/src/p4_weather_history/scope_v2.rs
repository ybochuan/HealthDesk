//! Archive-only scope metadata namespace. Legacy readers/copiers must reject it,
//! not infer Full from the absence of the old W12 bundle.
#![allow(dead_code)] // Unmounted v2 reader reserved for the next staged-archive candidate.
use crate::{error_codes as ec, Result, Storage};
use rusqlite::Connection;

const BAD: &str = ec::RESTORE_SCHEMA_UNSUPPORTED;

fn main_reserved(db: &Connection) -> Result<bool> {
    db.prepare(
        "SELECT 1 FROM main.sqlite_schema
        WHERE lower(name) GLOB 'member_archive_scope_*'
           OR lower(tbl_name) GLOB 'member_archive_scope_*'",
    )
    .storage()?
    .exists([])
    .storage()
}

fn temp_reserved(db: &Connection) -> Result<bool> {
    db.prepare(
        "SELECT 1 FROM temp.sqlite_schema
        WHERE lower(name) GLOB 'member_archive_scope_*'
           OR lower(tbl_name) GLOB 'member_archive_scope_*'",
    )
    .storage()?
    .exists([])
    .storage()
}

/// This candidate intentionally has no v2 archive copy/restore route. Both
/// ordinary live profiles and every legacy Full reader fail closed even if a
/// scope header's bytes or its case/future version otherwise look valid.
pub(crate) fn reject_legacy_header(db: &Connection) -> Result<()> {
    if main_reserved(db)? || temp_reserved(db)? {
        return Err(BAD);
    }
    Ok(())
}

// Reserved v2 schema/reader contract. A future staged archive owner must
// construct independent native evidence before readback; public/live/legacy
// readers still reject all of it. The only constructor and writer today are
// compiled exclusively for synthetic tests.
use super::transfer::{self, Domains, RequestedScope};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs, io::Read};

pub(super) const HEADER_DDL: &str = r#"
CREATE TABLE member_archive_scope_v2(
 slot INTEGER PRIMARY KEY CHECK(slot=1),
 payload TEXT NOT NULL CHECK(length(CAST(payload AS BLOB)) BETWEEN 1 AND 131072),
 digest TEXT NOT NULL CHECK(length(digest)=64 AND digest NOT GLOB '*[^a-f0-9]*')
) STRICT;
"#;
const FORMAT: &str = "HealthDesk-member-archive-scope/2";
const HEADER_DIGEST_DOMAIN: &[u8] = b"HealthDesk-member-archive-scope/2";
const CORE_DIGEST_DOMAIN: &[u8] = b"HealthDesk/member-archive-scope/v2/core";
const MEMBER_DIGEST_DOMAIN: &[u8] = b"HealthDesk/member-archive-scope/v2/included";
const WEATHER_DIGEST_DOMAIN: &[u8] = b"HealthDesk/member-archive-scope/v2/weather";
const WEATHER_NAMES: [&str; 4] = [
    "weather_history_settings_v1",
    "weather_history_v1",
    "weather_context_link_v1",
    "weather_history_event_v1",
];

type SchemaObjects = Vec<(String, String, String, Option<String>)>;

fn reserved(s: &str) -> bool {
    s.to_ascii_lowercase().starts_with("member_archive_scope_")
}

fn check_isolated(db: &Connection) -> Result<()> {
    if db
        .prepare("SELECT 1 FROM pragma_database_list WHERE name NOT IN ('main','temp')")
        .storage()?
        .exists([])
        .storage()?
        || db
            .prepare("SELECT 1 FROM temp.sqlite_schema")
            .storage()?
            .exists([])
            .storage()?
    {
        return Err(BAD);
    }
    Ok(())
}

pub(super) fn layout_header(db: &Connection) -> Result<bool> {
    check_isolated(db)?;
    if !main_reserved(db)? {
        return Ok(false);
    }
    let reference = Connection::open_in_memory().storage()?;
    reference.execute_batch(HEADER_DDL).storage()?;
    let actual: SchemaObjects = crate::schema_objects(db)?
        .into_iter()
        .filter(|(_, name, table, _)| reserved(name) || reserved(table))
        .collect();
    if actual != crate::schema_objects(&reference)? {
        return Err(BAD);
    }
    let count: i64 = db
        .query_row(
            "SELECT count(*) FROM main.member_archive_scope_v2",
            [],
            |r| r.get(0),
        )
        .storage()?;
    if count != 1 {
        return Err(BAD);
    }
    Ok(true)
}

// Validate a real SQLCipher file opened by a native owner, not a plaintext or
// in-memory lookalike. B3 still needs native staged-file ownership/lease checks;
// this contract neither takes a path from the renderer nor opens it itself.
fn check_encrypted_file(db: &Connection) -> Result<()> {
    let path = db.path().filter(|s| !s.is_empty()).ok_or(BAD)?;
    if !crate::regular_path(&fs::symlink_metadata(path).storage()?, false) {
        return Err(BAD);
    }
    let mut magic = [0u8; 16];
    fs::File::open(path)
        .storage()?
        .read_exact(&mut magic)
        .storage()?;
    if &magic == b"SQLite format 3\0" {
        return Err(BAD);
    }
    let cipher: String = db
        .query_row("PRAGMA cipher_version", [], |r| r.get(0))
        .map_err(|_| BAD)?;
    if cipher.is_empty() {
        return Err(BAD);
    }
    crate::verify(db)
}

fn hex_digest(domain: &[u8], data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(domain);
    h.update([0]);
    h.update(data);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}
fn manifest_hash(raw: &str) -> String {
    hex_digest(HEADER_DIGEST_DOMAIN, raw.as_bytes())
}
fn hash_domains(domain: &[u8], data: &Domains) -> Result<String> {
    Ok(hex_digest(domain, &serde_json::to_vec(data).storage()?))
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
enum SourceWeather {
    NoWeatherPresent,
    CompleteHistory,
    PreviouslyOmitted,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
enum OmissionReason {
    ExplicitHealthOnly,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum IncludedWeather {
    NoWeatherPresent,
    Complete {
        weather_domains: Domains,
        weather_digest: String,
    },
    OmittedByExplicitScope {
        reason: OmissionReason,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ScopeManifestV2 {
    format: String,
    version: u8,
    source_account: String,
    source_member: String,
    backup_id: String,
    family: bool,
    created_ms: i64,
    schema_version: i64,
    requested_scope: RequestedScope,
    source_weather: SourceWeather,
    included_weather: IncludedWeather,
    core_domains: Domains,
    core_digest: String,
    included_member_digest: String,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ArchivePointer<'a> {
    version: u8,
    scope_manifest_digest: &'a str,
}
fn pointer(digest: &str) -> Result<String> {
    serde_json::to_string(&ArchivePointer {
        version: 2,
        scope_manifest_digest: digest,
    })
    .storage()
}

// Expected fields are supplied by an independent owned native proof, never
// parsed from the same header and accepted back as authorization.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ExpectedArchive {
    account: String,
    member: String,
    backup: String,
    family: bool,
    created_ms: i64,
    scope: RequestedScope,
    source: SourceWeather,
}
#[cfg(test)]
type FixtureInput = ExpectedArchive;
impl ExpectedArchive {
    fn valid(&self) -> bool {
        self.created_ms > 0
            && [&self.account, &self.member, &self.backup]
                .into_iter()
                .all(|s| crate::is_id(s))
            && !(self.scope == RequestedScope::Full
                && self.source == SourceWeather::PreviouslyOmitted)
    }
    fn matches(&self, m: &ScopeManifestV2) -> bool {
        self.valid()
            && self.account == m.source_account
            && self.member == m.source_member
            && self.backup == m.backup_id
            && self.family == m.family
            && self.created_ms == m.created_ms
            && self.scope == m.requested_scope
            && self.source == m.source_weather
    }
}

fn partition(all: &Domains) -> (Domains, Domains) {
    all.iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .partition(|(k, _)| !WEATHER_NAMES.contains(&k.as_str()))
}

fn core_schema(db: &Connection, header: bool, weather: bool) -> Result<SchemaObjects> {
    let mut excluded = SchemaObjects::new();
    if header || weather {
        let expected = Connection::open_in_memory().storage()?;
        if header {
            expected.execute_batch(HEADER_DDL).storage()?;
        }
        if weather {
            expected.execute_batch(super::DDL).storage()?;
        }
        excluded = crate::schema_objects(&expected)?;
    }
    Ok(crate::schema_objects(db)?
        .into_iter()
        .filter(|object| !excluded.contains(object))
        .collect())
}

fn settings(db: &Connection) -> Result<(i64, i64, i64, Option<String>)> {
    db.query_row("SELECT enabled,revision,archive_kind,backup_manifest FROM main.weather_history_settings_v1 WHERE slot=1",
        [], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).storage()
}

fn empty_weather(db: &Connection, weather: &Domains, archive_kind: i64) -> Result<()> {
    let (enabled, revision, kind, _) = settings(db)?;
    if (enabled, revision, kind) != (0, 1, archive_kind)
        || WEATHER_NAMES[1..]
            .iter()
            .any(|k| weather.get(*k).map(|v| v.0) != Some(0))
        || crate::p4_weather::journal::verify_all(db)? != 0
    {
        return Err(BAD);
    }
    Ok(())
}

struct CoreEvidence {
    expected: ExpectedArchive,
    version: i64,
    schema: SchemaObjects,
    domains: Domains,
    // Complete fixtures also freeze included history content other than the
    // settings pointer/archive-kind, which changes only during sealing.
    complete_weather: Option<(i64, i64, Domains)>,
}
impl CoreEvidence {
    #[cfg(test)]
    fn capture_fixture(
        db: &Connection,
        expected: &FixtureInput,
        gate: &impl Fn() -> Result<()>,
    ) -> Result<Self> {
        gate()?;
        check_isolated(db)?;
        reject_legacy_header(db)?;
        check_encrypted_file(db)?;
        if !expected.valid() {
            return Err(BAD);
        }
        let weather = super::layout(db)?;
        let (domains, mut weather_domains) = partition(&transfer::domains(db, gate)?);
        let complete_weather = if expected.scope == RequestedScope::Full
            && expected.source == SourceWeather::CompleteHistory
        {
            if !weather || weather_domains.len() != 4 {
                return Err(BAD);
            }
            crate::p4_weather::journal::verify_all(db)?;
            let (on, rev, kind, _) = settings(db)?;
            if kind != 0 {
                return Err(BAD);
            }
            weather_domains.remove(WEATHER_NAMES[0]);
            Some((on, rev, weather_domains))
        } else {
            None
        };
        Ok(Self {
            expected: expected.clone(),
            version: db
                .pragma_query_value(None, "user_version", |r| r.get(0))
                .storage()?,
            schema: core_schema(db, false, weather)?,
            domains,
            complete_weather,
        })
    }
    fn check_core(
        &self,
        db: &Connection,
        header: bool,
        weather: bool,
        core: &Domains,
    ) -> Result<()> {
        let version: i64 = db
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .storage()?;
        if self.version != version
            || &self.domains != core
            || self.schema != core_schema(db, header, weather)?
        {
            return Err(BAD);
        }
        Ok(())
    }
    fn check_complete(&self, db: &Connection, included: &Domains) -> Result<()> {
        let (on, rev, _, _) = settings(db)?;
        let mut content = included.clone();
        content.remove(WEATHER_NAMES[0]);
        if self.complete_weather.as_ref() != Some(&(on, rev, content)) {
            return Err(BAD);
        }
        crate::p4_weather::journal::verify_all(db)?;
        Ok(())
    }
}

// Not public API. Checked independently from transfer permission; no caller can
// use a parsed manifest as a generic permit, and legacy profile opening refuses
// this namespace. v2 reader is deliberately not registered in native commands.
fn read_metadata(
    db: &Connection,
    evidence: &CoreEvidence,
    gate: &impl Fn() -> Result<()>,
) -> Result<ScopeManifestV2> {
    gate()?;
    if !layout_header(db)? {
        return Err(BAD);
    }
    check_encrypted_file(db)?;
    let (raw, digest): (String, String) = db
        .query_row(
            "SELECT payload,digest FROM main.member_archive_scope_v2 WHERE slot=1
         AND typeof(payload)='text' AND typeof(digest)='text'
         AND length(CAST(payload AS BLOB)) BETWEEN 1 AND 131072",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|_| BAD)?;
    let m: ScopeManifestV2 = serde_json::from_str(&raw).map_err(|_| BAD)?;
    if m.format != FORMAT
        || m.version != 2
        || !evidence.expected.matches(&m)
        || m.schema_version != evidence.version
        || serde_json::to_string(&m).storage()? != raw
        || manifest_hash(&raw) != digest
    {
        return Err(BAD);
    }
    let weather = super::layout(db)?;
    let all = transfer::scoped_domains(db, gate)?;
    let (core, weather_domains) = partition(&all);
    evidence.check_core(db, true, weather, &core)?;
    if m.core_domains != core
        || m.core_digest != hash_domains(CORE_DIGEST_DOMAIN, &core)?
        || m.included_member_digest != hash_domains(MEMBER_DIGEST_DOMAIN, &all)?
        || weather_domains.len() != if weather { 4 } else { 0 }
    {
        return Err(BAD);
    }
    if weather {
        let (_, _, kind, stored) = settings(db)?;
        if kind != 1 || stored.as_deref() != Some(pointer(&digest)?.as_str()) {
            return Err(BAD);
        }
    }
    match (
        m.requested_scope,
        m.source_weather,
        &m.included_weather,
        weather,
    ) {
        (_, SourceWeather::NoWeatherPresent, IncludedWeather::NoWeatherPresent, false) => {}
        (
            RequestedScope::Full,
            SourceWeather::CompleteHistory,
            IncludedWeather::Complete {
                weather_domains: claimed,
                weather_digest,
            },
            true,
        ) => {
            if *claimed != weather_domains
                || *weather_digest != hash_domains(WEATHER_DIGEST_DOMAIN, &weather_domains)?
            {
                return Err(BAD);
            }
            evidence.check_complete(db, &weather_domains)?;
        }
        (
            RequestedScope::HealthOnly,
            SourceWeather::CompleteHistory | SourceWeather::PreviouslyOmitted,
            IncludedWeather::OmittedByExplicitScope {
                reason: OmissionReason::ExplicitHealthOnly,
            },
            true,
        ) => {
            empty_weather(db, &weather_domains, 1)?;
        }
        _ => return Err(BAD),
    }
    gate()?;
    Ok(m)
}

// Test-only sealer for a newly owned encrypted staging fixture. No source copy,
// public archive publication, or real transfer authorization occurs here.
#[cfg(test)]
fn seal_fixture(
    tx: &rusqlite::Transaction<'_>,
    evidence: &CoreEvidence,
    expected: FixtureInput,
    gate: &impl Fn() -> Result<()>,
) -> Result<()> {
    use rusqlite::params;
    gate()?;
    check_isolated(tx)?;
    reject_legacy_header(tx)?;
    check_encrypted_file(tx)?;
    if !expected.valid() || expected != evidence.expected {
        return Err(BAD);
    }
    let weather = super::layout(tx)?;
    let (core, before_weather) = partition(&transfer::domains(tx, gate)?);
    evidence.check_core(tx, false, weather, &core)?;
    if before_weather.len() != if weather { 4 } else { 0 } {
        return Err(BAD);
    }
    if weather {
        let (_, _, kind, old) = settings(tx)?;
        if kind != 0 || old.is_some() {
            return Err(BAD);
        }
    }
    match (expected.scope, expected.source, weather) {
        (_, SourceWeather::NoWeatherPresent, false) => {}
        (RequestedScope::Full, SourceWeather::CompleteHistory, true) => {
            evidence.check_complete(tx, &before_weather)?
        }
        (
            RequestedScope::HealthOnly,
            SourceWeather::CompleteHistory | SourceWeather::PreviouslyOmitted,
            true,
        ) => empty_weather(tx, &before_weather, 0)?,
        _ => return Err(BAD),
    }
    // Still inside the writer transaction: changing archive_kind is reflected
    // in included-member digest. The pointer itself is excluded from the typed
    // domain digest and is bound separately to the sole canonical header.
    if weather {
        tx.execute("UPDATE main.weather_history_settings_v1 SET archive_kind=1,backup_manifest=? WHERE slot=1",
            [pointer(&"0".repeat(64))?]).storage()?;
    }
    let all = transfer::domains(tx, gate)?;
    let (core, weather_domains) = partition(&all);
    let included_weather = match (expected.scope, expected.source) {
        (_, SourceWeather::NoWeatherPresent) => IncludedWeather::NoWeatherPresent,
        (RequestedScope::Full, SourceWeather::CompleteHistory) => IncludedWeather::Complete {
            weather_digest: hash_domains(WEATHER_DIGEST_DOMAIN, &weather_domains)?,
            weather_domains,
        },
        (
            RequestedScope::HealthOnly,
            SourceWeather::CompleteHistory | SourceWeather::PreviouslyOmitted,
        ) => IncludedWeather::OmittedByExplicitScope {
            reason: OmissionReason::ExplicitHealthOnly,
        },
        _ => return Err(BAD),
    };
    let m = ScopeManifestV2 {
        format: FORMAT.into(),
        version: 2,
        source_account: expected.account,
        source_member: expected.member,
        backup_id: expected.backup,
        family: expected.family,
        created_ms: expected.created_ms,
        schema_version: evidence.version,
        requested_scope: expected.scope,
        source_weather: expected.source,
        included_weather,
        core_digest: hash_domains(CORE_DIGEST_DOMAIN, &core)?,
        included_member_digest: hash_domains(MEMBER_DIGEST_DOMAIN, &all)?,
        core_domains: core,
    };
    let raw = serde_json::to_string(&m).storage()?;
    let digest = manifest_hash(&raw);
    tx.execute_batch(HEADER_DDL).storage()?;
    tx.execute(
        "INSERT INTO main.member_archive_scope_v2 VALUES(1,?,?)",
        params![raw, digest],
    )
    .storage()?;
    if weather {
        tx.execute(
            "UPDATE main.weather_history_settings_v1 SET backup_manifest=? WHERE slot=1",
            [pointer(&digest)?],
        )
        .storage()?;
    }
    read_metadata(tx, evidence, gate)?;
    Ok(())
}

#[cfg(test)]
mod tests;

#[cfg(test)]
pub(crate) mod scope_copy;
