//! Member-side storage. No decoded archive can construct a publication.
use super::*;
use crate::{error_codes as ec, p4_weather_history as schema, Result, Storage};
use rusqlite::{params, Connection, OptionalExtension, Transaction};
const BAD: &str = ec::INPUT_INVALID;

fn hex(bytes: [u8; 32]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

// Recheck closed policy and every redundant index before considering a duplicate.
fn validate_row(row: &rusqlite::Row<'_>) -> Result<()> {
    let text = |i: usize| row.get::<_, String>(i).storage();
    let num = |i: usize| row.get::<_, i64>(i).storage();
    let raw = text(12)?;
    let p: WeatherHistoryPayloadV1 = serde_json::from_str(&raw).map_err(|_| BAD)?;
    let k = p.keys().ok_or(BAD)?;
    let origin = [
        NativeOrigin::OpenMeteo,
        NativeOrigin::WeatherApi,
        NativeOrigin::QWeather,
        NativeOrigin::MetNorway,
        NativeOrigin::VisualCrossing,
        #[cfg(test)]
        NativeOrigin::OwnedFixture,
    ]
    .into_iter()
    .find(|o| o.provider_id() == p.provider_id)
    .ok_or(BAD)?;
    check_policy(origin, &p)?;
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
        || num(13)? != 0
        || num(14)? != 1
    {
        return Err(BAD);
    }
    Ok(())
}

fn check_policy(origin: NativeOrigin, p: &WeatherHistoryPayloadV1) -> Result<()> {
    let rights = origin.archival_rights().ok_or(BAD)?;
    if rights.terms != p.terms_version
        || rights.policy != p.policy_id
        || [rights.credit] != p.attributions
    {
        return Err(BAD);
    }
    Ok(())
}

// Only the initial enable/save event vocabulary is admitted in this slice.
pub(super) fn verify(db: &Connection) -> Result<i64> {
    if !schema::layout(db)? {
        return Err(BAD);
    }
    let valid:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM weather_history_settings_v1 WHERE slot=1 AND enabled=1 AND revision=2 AND archive_kind=0 AND backup_manifest IS NULL)
        AND NOT EXISTS(SELECT 1 FROM weather_context_link_v1)
        AND NOT EXISTS(SELECT 1 FROM weather_history_v1 WHERE length(CAST(payload AS BLOB))>8192)",[],|r|r.get(0)).storage()?;
    if !valid {
        return Err(BAD);
    }
    let mut q = db
        .prepare("SELECT * FROM weather_history_v1 LIMIT 4097")
        .storage()?;
    let mut rows = q.query([]).storage()?;
    let mut saved = std::collections::HashMap::new();
    while let Some(row) = rows.next().storage()? {
        if saved.len() >= 4096 {
            return Err(BAD);
        }
        validate_row(row)?;
        saved.insert(
            row.get::<_, String>(0).storage()?,
            row.get::<_, i64>(9).storage()?,
        );
    }
    let n = saved.len() as i64;
    let mut q=db.prepare("SELECT seq,op_id,actor_ref,object_id,happened_at_ms,
      event_index=0 AND op_event_count=1 AND reason_code='manual' AND
      ((seq=1 AND object_kind='settings' AND object_id='1' AND action_code='enable' AND before_revision=1 AND after_revision=2)
      OR (seq>1 AND object_kind='snapshot' AND action_code='save' AND before_revision=0 AND after_revision=1))
      FROM weather_history_event_v1 ORDER BY seq LIMIT 65537").storage()?;
    let mut rows = q.query([]).storage()?;
    let mut seq = 0;
    while let Some(row) = rows.next().storage()? {
        seq += 1;
        if row.get::<_, i64>(0).storage()? != seq
            || !crate::is_id(&row.get::<_, String>(1).storage()?)
            || !crate::is_id(&row.get::<_, String>(2).storage()?)
            || !row.get::<_, bool>(5).storage()?
            || seq > 1
                && saved.remove(&row.get::<_, String>(3).storage()?)
                    != Some(row.get::<_, i64>(4).storage()?)
        {
            return Err(BAD);
        }
    }
    if seq != n + 1 || !saved.is_empty() || seq + n + 1 > 65536 {
        return Err(BAD);
    }
    Ok(n)
}

pub(super) fn enable(tx: &Transaction<'_>, actor: &str, time: i64) -> Result<()> {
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
    let count = verify(tx)?;
    if !f.admitted() || !crate::is_id(actor) {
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
    tx.execute("INSERT INTO weather_history_event_v1 VALUES(NULL,?,0,1,'snapshot','save',?,0,1,?,?,'manual')",params![crate::id()?,id,time,actor]).storage()?;
    verify(tx)?;
    if !gate() {
        return Err(ec::SESSION_LOCKED);
    }
    Ok((id, true))
}
