//! Member-side storage. No decoded archive can construct a publication.
use super::*;
use crate::{error_codes as ec, p4_weather_history as schema, Result, Storage};
use rusqlite::{params, Connection, OptionalExtension, Transaction};
const BAD: &str = ec::INPUT_INVALID;

pub(super) fn hex(bytes: [u8; 32]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

// Integrity only: frozen evidence and every redundant index, not today's grant.
fn validate_row(row: &rusqlite::Row<'_>) -> Result<HistoricalSource> {
    validate_projection(row, 0)
}
pub(super) fn validate_projection(row: &rusqlite::Row<'_>, offset: usize) -> Result<HistoricalSource> {
    let text = |i: usize| row.get::<_, String>(offset + i).storage();
    let num = |i: usize| row.get::<_, i64>(offset + i).storage();
    let raw = text(12)?;
    let p: WeatherHistoryPayloadV1 = serde_json::from_str(&raw).map_err(|_| BAD)?;
    let k = p.keys().ok_or(BAD)?;
    let evidence = HistoricalSource::known(&p).ok_or(BAD)?;
    let basis = match (p.basis, p.source_clock_kind) {
        OBSERVED if p.source_at_ms == p.applicable_at_ms => 0,
        ISSUED | INITIALIZED if p.valid_from_ms == p.applicable_at_ms => 1,
        _ => return Err(BAD),
    };
    let saved = num(9)?;
    let anchor = if basis == 0 {
        p.source_at_ms
    } else {
        p.fetched_at_ms
    };
    let end = anchor
        .checked_add(Product::Current.ttl() * 1000)
        .ok_or(BAD)?
        .min(p.valid_until_ms);
    let z = tz::TimeZone::from_tz_data(jiff_tzdb::get(p.zone).ok_or(BAD)?.1).map_err(|_| BAD)?;
    if p.schema_version != 1
        || p.product_id != CURRENT_PRODUCT
        || p.city_id != "101"
        || p.zone != "Asia/Shanghai"
        || !super::super::model::token(p.source_revision, 64)
        || [
            p.source_at_ms,
            p.fetched_at_ms,
            p.valid_from_ms,
            p.valid_until_ms,
            p.applicable_at_ms,
        ]
        .iter()
        .any(|v| *v <= 0 || v % 1000 != 0)
        || p.source_at_ms > p.fetched_at_ms
        || !(p.valid_from_ms..p.valid_until_ms).contains(&p.applicable_at_ms)
        || saved < p.fetched_at_ms
        || saved < p.valid_from_ms
        || saved >= end
        || [saved, p.applicable_at_ms].iter().any(|v| {
            !super::super::model::day_at(&z, v / 1000).is_ok_and(|d| d.to_string() == p.city_day)
        })
        || p.temperature_c.is_none() && p.humidity_pct.is_none()
        || p.temperature_c
            .is_some_and(|v| !(-150.0..=150.0).contains(&v) || v == 0.0 && v.is_sign_negative())
        || p.humidity_pct
            .is_some_and(|v| !(0.0..=100.0).contains(&v) || v == 0.0 && v.is_sign_negative())
        || serde_json::to_string(&p).storage()? != raw
        || !crate::is_id(&text(0)?)
        || text(1)? != p.provider_id
        || text(2)? != p.product_id
        || num(3)? != basis
        || text(4)? != p.city_id
        || text(5)? != p.zone
        || text(6)? != p.city_day
        || num(7)? != p.applicable_at_ms
        || num(8)? != p.source_at_ms
        || text(10)? != hex(k.source)
        || text(11)? != hex(k.digest)
        || !(0..=1).contains(&num(13)?)
        || num(14)? < 1
        || num(14)? % 2 == num(13)?
    {
        return Err(BAD);
    }
    Ok(evidence)
}

fn require_access(evidence: HistoricalSource, access: journal::HistoryAccess) -> Result<()> {
    if !evidence.permitted(access) {
        return Err(ec::INTERNAL_UNAVAILABLE);
    }
    Ok(())
}

// W12 has exactly one authored fixture producer. Check this before any
// historical lookup so a denied source cannot be detected by ID, count or links.
// Future real-source policy needs a separately reviewed, per-source read plan.
pub(super) fn require_fixture_access(access: journal::HistoryAccess) -> Result<()> {
    require_access(HistoricalSource::OwnedFixtureV1, access)
}

pub(super) fn validate_projection_for_action(
    row: &rusqlite::Row<'_>,
    offset: usize,
    access: journal::HistoryAccess,
) -> Result<()> {
    require_access(validate_projection(row, offset)?, access)
}

pub(crate) mod journal;
pub(super) fn verify(db: &Connection) -> Result<i64> {
    journal::verify_all(db)
}

pub(super) fn enable(tx: &Transaction<'_>, actor: &str, time: i64) -> Result<()> {
    require_fixture_access(journal::HistoryAccess::Archive)?;
    schema::create(tx)?;
    tx.execute(
        "UPDATE weather_history_settings_v1 SET enabled=1,revision=2 WHERE slot=1 AND revision=1",
        [],
    )
    .storage()?;
    tx.execute("INSERT INTO weather_history_event_v1 VALUES(NULL,?,0,1,'settings','enable','1',1,2,?,?,'manual')",params![crate::id()?,time,actor]).storage()?;
    verify(tx)?;
    Ok(())
}

pub(super) fn save(
    tx: &Transaction<'_>,
    f: &FrozenWeather,
    actor: &str,
    time: i64,
    gate: impl Fn() -> bool,
) -> Result<(String, bool)> {
    save_with_links(tx, f, actor, time, &[], gate)
}
pub(super) fn save_with_links(
    tx: &Transaction<'_>,
    f: &FrozenWeather,
    actor: &str,
    time: i64,
    targets: &[journal::Target],
    gate: impl Fn() -> bool,
) -> Result<(String, bool)> {
    if targets.len() > 16 {
        return Err(BAD);
    }
    require_fixture_access(journal::HistoryAccess::Archive)?;
    let count = journal::verify_for_action(tx, journal::HistoryAccess::Archive)?;
    if !journal::enabled(tx)? || !f.admitted() || !crate::is_id(actor) {
        return Err(BAD);
    }
    let p = f.payload().ok_or(BAD)?;
    let k = p.keys().ok_or(BAD)?;
    let source = hex(k.source);
    let old: Option<(String, String)> = tx
        .query_row(
            "SELECT snapshot_id,payload FROM weather_history_v1 WHERE source_key=?",
            [&source],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .storage()?;
    if let Some((id, raw)) = old {
        let prior: WeatherHistoryPayloadV1 = serde_json::from_str(&raw).map_err(|_| BAD)?;
        if (prior.temperature_c, prior.humidity_pct) != (p.temperature_c, p.humidity_pct) || !gate()
        {
            return Err(BAD);
        }
        return Ok((id, false));
    }
    if count >= 4096 {
        return Err(BAD);
    }
    let id = crate::id()?;
    tx.execute(
        "INSERT INTO weather_history_v1 VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,0,1)",
        params![
            id,
            p.provider_id,
            p.product_id,
            i64::from(f.basis == Basis::ModelEstimate),
            p.city_id,
            p.zone,
            p.city_day,
            p.applicable_at_ms,
            p.source_at_ms,
            time,
            source,
            hex(k.digest),
            serde_json::to_string(&p).storage()?
        ],
    )
    .storage()?;
    let op = crate::id()?;
    tx.execute("INSERT INTO weather_history_event_v1 VALUES(NULL,?,0,?,'snapshot','save',?,0,1,?,?,'manual')",params![op,targets.len()+1,id,time,actor]).storage()?;
    if !targets.is_empty() {
        journal::append_links(tx, &id, targets, actor, time, &op, 1)?;
    }
    journal::verify_for_action(tx, journal::HistoryAccess::Archive)?;
    if !gate() {
        return Err(ec::SESSION_LOCKED);
    }
    Ok((id, true))
}
