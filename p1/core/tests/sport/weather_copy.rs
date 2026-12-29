//! Candidate-only bridge to the existing W12 archive implementation.
use super::*;
use crate::p4_weather::journal;
use crate::{OperationGuard, Storage};
use rusqlite::Transaction;

pub(crate) fn reference(db: &Connection, weather: bool, archive: bool) -> Result<()> {
    if weather {
        db.execute_batch(super::super::DDL).storage()?;
    }
    if archive {
        db.execute_batch(HEADER_DDL).storage()?;
    }
    Ok(())
}

pub(crate) fn copy(
    source: &Connection,
    tx: &Transaction<'_>,
    actor: Option<&str>,
    full: bool,
    gate: &OperationGuard,
) -> Result<()> {
    gate.check()?;
    if !super::super::layout(source)? {
        return Ok(());
    }
    if !full {
        if actor.is_none() {
            super::super::create(tx)?;
        }
        return Ok(());
    }
    let access = if actor.is_some() {
        journal::HistoryAccess::LegacyRestore
    } else {
        journal::HistoryAccess::PrivateBackup
    };
    journal::verify_for_action(source, access)?;
    tx.execute_batch(super::super::DDL).storage()?;
    transfer::copy_weather_rows(source, tx, &|| gate.check())?;
    compare_weather(source, tx, gate)?;
    if let Some(actor) = actor {
        transfer::lock_restored_weather(tx, actor)?;
    }
    journal::verify_for_action(tx, access)?;
    gate.check()
}

pub(crate) fn compare_weather(
    source: &Connection,
    copy: &Connection,
    g: &OperationGuard,
) -> Result<()> {
    for name in WEATHER_NAMES {
        let sql = format!("SELECT * FROM {name} ORDER BY 1");
        let mut a = source.prepare(&sql).storage()?;
        let mut b = copy.prepare(&sql).storage()?;
        let columns = a.column_count();
        let mut left = a.query([]).storage()?;
        let mut right = b.query([]).storage()?;
        while let Some(row) = left.next().storage()? {
            g.check()?;
            let other = right.next().storage()?.ok_or(BAD)?;
            for i in 0..columns {
                if row.get_ref(i).storage()? != other.get_ref(i).storage()? {
                    return Err(BAD);
                }
            }
        }
        if right.next().storage()?.is_some() {
            return Err(BAD);
        }
    }
    Ok(())
}

pub(crate) fn seal(
    source: &Transaction<'_>,
    tx: &Transaction<'_>,
    account: &str,
    member: &str,
    backup: &str,
    family: bool,
    scope: RequestedScope,
    g: &OperationGuard,
) -> Result<Binding> {
    let expected = ExpectedArchive {
        account: account.into(),
        member: member.into(),
        backup: backup.into(),
        family,
        scope,
        created_ms: chrono::Utc::now().timestamp_millis(),
        source: if super::super::layout(source)? {
            SourceWeather::CompleteHistory
        } else {
            SourceWeather::NoWeatherPresent
        },
    };
    let gate = || g.check();
    let _prepared = scope_copy::preflight_source(source, &expected, &gate)?;
    let evidence = CoreEvidence::capture_fixture(source, &expected, &gate)?;
    seal_fixture(tx, &evidence, expected.clone(), &gate)?;
    let digest = tx
        .query_row(
            "SELECT digest FROM member_archive_scope_v2 WHERE slot=1",
            [],
            |r| r.get(0),
        )
        .storage()?;
    Ok(Binding::new(expected, digest))
}

pub(crate) fn weather_digest(db: &Connection, g: &OperationGuard) -> Result<String> {
    let history = partition(&transfer::domains(db, &|| g.check())?).1;
    hash_domains(WEATHER_DIGEST_DOMAIN, &history)
}

pub(crate) fn archive_header(db: &Connection) -> Result<bool> {
    layout_header(db)
}

pub(crate) fn weather_table(name: &str) -> bool {
    WEATHER_NAMES.contains(&name)
}
