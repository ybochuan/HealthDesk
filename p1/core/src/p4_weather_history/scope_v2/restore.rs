//! Native restore only. Bind the selected archive independently of the inner
//! manifest. The caller owns the authenticated recipient and staging directory.
use super::*;
use crate::p4_weather::journal;
use std::path::Path;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) enum RestoreMode {
    Full,
    HealthOnlyRestore,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Binding {
    expected: ExpectedArchive,
    header: String,
}
impl Binding {
    pub(super) fn new(expected: ExpectedArchive, header: String) -> Self {
        Self { expected, header }
    }
    pub(crate) fn matches(&self, account: &str, member: Option<&str>, backup: &str) -> bool {
        let e = &self.expected;
        e.valid()
            && e.account == account
            && e.backup == backup
            && e.family == member.is_some()
            && member.is_none_or(|id| id == e.member)
            && self.header.len() == 64
    }
    pub(crate) fn scope(&self) -> RequestedScope {
        self.expected.scope
    }
}

pub(crate) fn pack(
    source: &Connection,
    path: &Path,
    key: &str,
    account: &str,
    member: &str,
    backup: &str,
    scope: RequestedScope,
    gate: &impl Fn() -> Result<()>,
) -> Result<Binding> {
    let snapshot = source.unchecked_transaction().storage()?;
    let weather = super::super::layout(&snapshot)?;
    let e = ExpectedArchive {
        account: account.into(),
        member: member.into(),
        backup: backup.into(),
        family: true,
        scope,
        created_ms: chrono::Utc::now().timestamp_millis(),
        source: if weather {
            SourceWeather::CompleteHistory
        } else {
            SourceWeather::NoWeatherPresent
        },
    };
    let full = scope_copy::preflight_source(&snapshot, &e, gate)?;
    let evidence = CoreEvidence::capture_fixture(&snapshot, &e, gate)?;
    crate::copy_rebuilt_known_core(
        &snapshot,
        path,
        key,
        false,
        gate,
        |p, k| crate::open(p, k, true, false),
        |tx| {
            if let Some(mode) = &full {
                transfer::rebuild_full_weather(tx, mode, gate)?;
            } else if weather {
                super::super::create(tx)?;
            }
            seal_fixture(tx, &evidence, e.clone(), gate)
        },
        |p, k| crate::encrypted_db(p, k, false, true),
        |db, _| read_metadata(db, &evidence, gate).map(|_| ()),
    )?;
    drop(full);
    snapshot.commit().storage()?;
    fs::OpenOptions::new()
        .write(true)
        .open(path)
        .storage()?
        .sync_all()
        .storage()?;
    let proof = scope_copy::StageProof::build(path, path, key, evidence, gate)?;
    proof.verify(path, key, gate)?;
    Ok(proof.binding())
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TargetProof {
    version: u8,
    member: String,
    mode: RestoreMode,
    weather: bool,
    file: String,
}
impl TargetProof {
    pub(crate) fn check(
        &self,
        path: &Path,
        key: &str,
        member: &str,
        gate: &impl Fn() -> Result<()>,
    ) -> Result<()> {
        gate()?;
        if self.version != 2
            || member != self.member
            || transfer::file_hash(path, gate)? != self.file
        {
            return Err(BAD);
        }
        let db = crate::open(path, key, false, true)?;
        crate::verify(&db)?;
        if crate::alerts::load(&db, None)?.enabled || super::super::layout(&db)? != self.weather {
            return Err(BAD);
        }
        if self.weather {
            if self.mode != RestoreMode::Full || journal::enabled(&db)? || settings(&db)?.2 != 0 {
                return Err(BAD);
            }
            journal::verify_for_action(&db, journal::HistoryAccess::LegacyRestore)?;
        }
        if transfer::file_hash(path, gate)? != self.file {
            return Err(BAD);
        }
        gate()
    }
}

pub(crate) fn restore_member(
    source: &Connection,
    path: &Path,
    key: &str,
    member: &str,
    actor: &str,
    binding: &Binding,
    mode: RestoreMode,
    gate: &impl Fn() -> Result<()>,
) -> Result<transfer::StageProof> {
    gate()?;
    let e = &binding.expected;
    if !e.valid()
        || !crate::is_id(member)
        || !crate::is_id(actor)
        || member == e.member
        || (mode == RestoreMode::Full && e.scope != RequestedScope::Full)
    {
        return Err(BAD);
    }
    let snapshot = source.unchecked_transaction().storage()?;
    let (weather, evidence) = verify_inner(&snapshot, binding, gate)?;
    let include = mode == RestoreMode::Full && weather;
    if include {
        journal::verify_for_action(&snapshot, journal::HistoryAccess::LegacyRestore)?;
    }
    crate::copy_rebuilt_known_core(
        &snapshot,
        path,
        key,
        true,
        gate,
        |p, k| crate::open(p, k, true, false),
        |tx| {
            if evidence.schema != core_schema(tx, false, false)? {
                return Err(BAD);
            }
            if include {
                journal::verify_for_action(&snapshot, journal::HistoryAccess::LegacyRestore)?;
                tx.execute_batch(super::super::DDL).storage()?;
                transfer::copy_weather_rows(&snapshot, tx, gate)?;
                evidence.check_complete(tx, &partition(&transfer::domains(tx, gate)?).1)?;
                transfer::lock_restored_weather(tx, actor)?;
            }
            gate()
        },
        |p, k| crate::open(p, k, false, true),
        |db, _| {
            if super::super::layout(db)? != include
                || evidence.schema != core_schema(db, false, include)?
            {
                return Err(BAD);
            }
            gate()
        },
    )?;
    snapshot.commit().storage()?;
    let proof = TargetProof {
        version: 2,
        member: member.into(),
        mode,
        weather: include,
        file: transfer::file_hash(path, gate)?,
    };
    proof.check(path, key, member, gate)?;
    Ok(transfer::StageProof::Scoped(proof))
}

fn verify_inner(
    snapshot: &Connection,
    binding: &Binding,
    gate: &impl Fn() -> Result<()>,
) -> Result<(bool, CoreEvidence)> {
    let e = &binding.expected;
    if !layout_header(snapshot)? {
        return Err(BAD);
    }
    let weather = super::super::layout(snapshot)?;
    let (core, mut history) = partition(&transfer::scoped_domains(snapshot, gate)?);
    let complete_weather = if weather && e.scope == RequestedScope::Full {
        let (on, rev, _, _) = settings(snapshot)?;
        history.remove(WEATHER_NAMES[0]);
        Some((on, rev, history))
    } else {
        None
    };
    let evidence = CoreEvidence {
        expected: e.clone(),
        version: snapshot
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .storage()?,
        schema: core_schema(snapshot, true, weather)?,
        domains: core,
        complete_weather,
    };
    let manifest = read_metadata(snapshot, &evidence, gate)?;
    if manifest_hash(&serde_json::to_string(&manifest).storage()?) != binding.header {
        return Err(BAD);
    }
    Ok((weather, evidence))
}
pub(crate) fn verify_scope(
    db: &Connection,
    binding: &Binding,
    gate: &impl Fn() -> Result<()>,
) -> Result<()> {
    verify_inner(db, binding, gate).map(|_| ())
}
