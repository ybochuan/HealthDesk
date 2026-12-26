//! Test-only exact-row migration candidate, using real SQLite IMMEDIATE transactions
//! over the old on-disk table contract. Not a production credential-store adapter.
//! Delete is a synthetic opaque-handle oracle (no read/write/real WinCred).
//! No old host/credential becomes an application-service key. Host row is retained
//! as inert historical identity/CAS metadata until a separate schema migration.
use super::service_legacy::{LegacyProvider, LegacyState};
use crate::{error_codes as ec, OperationGuard, Result};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use std::sync::atomic::{AtomicU64, Ordering};
pub const WEATHER:&str="CREATE TABLE p4_weather_credentials(provider TEXT PRIMARY KEY NOT NULL CHECK(provider IN ('qweather','weatherapi')),account TEXT NOT NULL,installation TEXT NOT NULL,revision INTEGER NOT NULL CHECK(revision BETWEEN 1 AND 9007199254740991),host TEXT NOT NULL CHECK(length(host) BETWEEN 1 AND 253)) STRICT";
pub const SLOTS:&str="CREATE TABLE p4_credential_slots(account TEXT NOT NULL,installation TEXT NOT NULL,service TEXT NOT NULL,revision INTEGER NOT NULL CHECK(revision>0),origin TEXT,protocol TEXT,handle TEXT UNIQUE,CHECK((handle IS NULL AND origin IS NULL AND protocol IS NULL) OR (handle IS NOT NULL AND origin IS NOT NULL AND protocol IS NOT NULL)),PRIMARY KEY(account,installation,service)) STRICT";
pub const GC:&str="CREATE TABLE p4_credential_gc(handle TEXT PRIMARY KEY NOT NULL,account TEXT NOT NULL,installation TEXT NOT NULL,service TEXT NOT NULL,intent INTEGER NOT NULL CHECK(intent IN (0,1))) STRICT";
const MAX: i64 = 9_007_199_254_740_991;
const TTL: u64 = 60_000;
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Scope {
    pub account: u128,
    pub installation: u128,
    pub member: u128,
    pub principal: u128,
    pub generation: u64,
}
impl Scope {
    fn valid(self) -> bool {
        self.account != 0
            && self.installation != 0
            && self.principal != 0
            && self.member != 0
            && self.generation != 0
    }
    fn auth(self, g: &OperationGuard) -> Result<()> {
        if !self.valid() || g.network_stamp()?.0 != self.generation {
            return Err(ec::SESSION_LOCKED);
        }
        Ok(())
    }
}
fn sql<T>(r: rusqlite::Result<T>) -> Result<T> {
    r.map_err(|_| ec::STORAGE_FAILED)
}
fn hex(n: u128) -> String {
    format!("{n:032x}")
}
fn id(p: LegacyProvider) -> &'static str {
    match p {
        LegacyProvider::Qweather => "qweather",
        LegacyProvider::Weatherapi => "weatherapi",
    }
}
pub fn service(p: LegacyProvider) -> String {
    hex(match p {
        LegacyProvider::Qweather => u128::from_be_bytes(*b"weather-qw-v1   "),
        LegacyProvider::Weatherapi => u128::from_be_bytes(*b"weather-api-v1  "),
    })
}
fn valid_handle(h: &str) -> bool {
    h.len() == 32
        && h.bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
        && h.bytes().any(|b| b != b'0')
}
fn reviewed_host(p: LegacyProvider, h: &str) -> bool {
    // Fixture mirrors the actual fixed host grammar; eventual adapter must reuse
    // WeatherCredentialProvider::validate_host, not trust these fixture values.
    match p {
        LegacyProvider::Weatherapi => h == "api.weatherapi.com",
        LegacyProvider::Qweather => {
            if h.len() > 253 {
                return false;
            }
            h.strip_suffix(".qweatherapi.com").is_some_and(|prefix| {
                let ls: Vec<_> = prefix.split('.').collect();
                (1..=2).contains(&ls.len())
                    && ls.iter().all(|l| {
                        (1..=63).contains(&l.len())
                            && l.bytes()
                                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
                    })
            })
        }
    }
}
fn provider(s: &str) -> Result<LegacyProvider> {
    match s {
        "qweather" => Ok(LegacyProvider::Qweather),
        "weatherapi" => Ok(LegacyProvider::Weatherapi),
        _ => Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED),
    }
}
fn schema(db: &Connection, s: Scope) -> Result<()> {
    if !s.valid() {
        return Err(ec::SESSION_LOCKED);
    }
    let owner: String = sql(db.query_row(
        "SELECT account_id FROM main.account_meta WHERE singleton=1",
        [],
        |r| r.get(0),
    ))?;
    if owner != hex(s.account) {
        return Err(ec::SESSION_LOCKED);
    }
    for (name, ddl) in [
        ("p4_weather_credentials", WEATHER),
        ("p4_credential_slots", SLOTS),
        ("p4_credential_gc", GC),
    ] {
        let actual: Option<String> = sql(db
            .query_row(
                "SELECT sql FROM main.sqlite_schema WHERE name=?1 COLLATE NOCASE",
                [name],
                |r| r.get(0),
            )
            .optional())?;
        let extras:bool=sql(db.query_row("SELECT EXISTS(SELECT 1 FROM main.sqlite_schema WHERE tbl_name=?1 COLLATE NOCASE AND (type='trigger' OR (type='index' AND sql IS NOT NULL))) OR EXISTS(SELECT 1 FROM temp.sqlite_schema WHERE name=?1 COLLATE NOCASE OR tbl_name=?1 COLLATE NOCASE)",[name],|r|r.get(0)))?;
        if actual.as_deref() != Some(ddl) || extras {
            return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED);
        }
    }
    let shadow:bool=sql(db.query_row("SELECT EXISTS(SELECT 1 FROM temp.sqlite_schema WHERE lower(name) IN ('account_meta','p4_ai_profiles'))",[],|r|r.get(0)))?;
    if shadow {
        return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED);
    }
    let ai: bool = sql(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM main.sqlite_schema WHERE lower(name)='p4_ai_profiles')",
        [],
        |r| r.get(0),
    ))?;
    if ai {
        let collision: bool = sql(db.query_row(
            "SELECT EXISTS(SELECT 1 FROM main.p4_ai_profiles WHERE id IN (?1,?2))",
            params![
                service(LegacyProvider::Qweather),
                service(LegacyProvider::Weatherapi)
            ],
            |r| r.get(0),
        ))?;
        if collision {
            return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED);
        }
    }
    let foreign:bool=sql(db.query_row("SELECT EXISTS(SELECT 1 FROM main.p4_weather_credentials WHERE account!=?1 OR installation!=?2) OR EXISTS(SELECT 1 FROM main.p4_credential_slots WHERE account!=?1 OR installation!=?2) OR EXISTS(SELECT 1 FROM main.p4_credential_gc WHERE account!=?1 OR installation!=?2)",params![hex(s.account),hex(s.installation)],|r|r.get(0)))?;
    if foreign {
        return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED);
    }
    let mut q =
        sql(db.prepare("SELECT provider,revision,host FROM main.p4_weather_credentials LIMIT 3"))?;
    let rows = sql(sql(q.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, i64>(1)?,
            r.get::<_, String>(2)?,
        ))
    }))?
    .collect::<rusqlite::Result<Vec<_>>>())?;
    if rows.len() > 2 {
        return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED);
    }
    for (id, r, h) in rows {
        let p = provider(&id)?;
        if !(1..=MAX).contains(&r) || !reviewed_host(p, &h) {
            return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED);
        }
    }
    Ok(())
}
#[derive(Clone, Eq, PartialEq)]
struct Profile {
    rev: i64,
    host: String,
}
#[derive(Clone, Eq, PartialEq)]
struct Binding {
    profile: Profile,
    slot_rev: i64,
    handle: String,
}
#[derive(Default)]
struct Slot {
    rev: i64,
    origin: Option<String>,
    protocol: Option<String>,
    handle: Option<String>,
}
fn profile(db: &Connection, s: Scope, p: LegacyProvider) -> Result<Option<Profile>> {
    sql(db.query_row("SELECT revision,host FROM main.p4_weather_credentials WHERE provider=?1 AND account=?2 AND installation=?3",params![id(p),hex(s.account),hex(s.installation)],|r|Ok(Profile{rev:r.get(0)?,host:r.get(1)?})).optional())
}
fn slot(db: &Connection, s: Scope, p: LegacyProvider) -> Result<Slot> {
    Ok(sql(db.query_row("SELECT revision,origin,protocol,handle FROM main.p4_credential_slots WHERE account=?1 AND installation=?2 AND service=?3",params![hex(s.account),hex(s.installation),service(p)],|r|Ok(Slot{rev:r.get(0)?,origin:r.get(1)?,protocol:r.get(2)?,handle:r.get(3)?})).optional())?.unwrap_or_default())
}
fn journal(db: &Connection, s: Scope, p: LegacyProvider) -> Result<Vec<(String, i64)>> {
    let mut q=sql(db.prepare("SELECT handle,intent FROM main.p4_credential_gc WHERE account=?1 AND installation=?2 AND service=?3 LIMIT 3"))?;
    let rows = sql(sql(q.query_map(
        params![hex(s.account), hex(s.installation), service(p)],
        |r| Ok((r.get(0)?, r.get(1)?)),
    ))?
    .collect());
    rows
}
fn protocol(p: LegacyProvider, r: i64) -> Result<String> {
    serde_json::to_string(&("weather-config-v1", id(p), r)).map_err(|_| ec::INTERNAL_UNAVAILABLE)
}
fn inspect(db: &Connection, s: Scope, p: LegacyProvider) -> Result<(LegacyState, Option<Binding>)> {
    schema(db, s)?;
    let r = profile(db, s, p)?;
    let v = slot(db, s, p)?;
    let pending = journal(db, s, p)?;
    if !pending.is_empty() {
        // The old journal does not independently prove the original target.
        // Existing unknown/pending intents are never drained by this migration.
        return Ok((LegacyState::CleanupPending, None));
    }
    let Some(profile) = r else {
        if v.rev != 0 || v.handle.is_some() {
            return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED);
        }
        return Ok((LegacyState::Absent, None));
    };
    let Some(h) = v.handle else {
        if v.origin.is_some() || v.protocol.is_some() {
            return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED);
        }
        return Ok((LegacyState::Configured, None));
    };
    if !(1..MAX).contains(&v.rev)
        || !valid_handle(&h)
        || v.origin.as_deref() != Some(format!("https://{}", profile.host).as_str())
        || v.protocol.as_deref() != Some(protocol(p, profile.rev)?.as_str())
    {
        return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED);
    }
    Ok((
        LegacyState::BoundMetadata,
        Some(Binding {
            profile,
            slot_rev: v.rev,
            handle: h,
        }),
    ))
}
pub fn metadata(db: &Connection, s: Scope, p: LegacyProvider) -> Result<LegacyState> {
    inspect(db, s, p).map(|r| r.0).or(Ok(LegacyState::Unknown))
}
pub trait Delete {
    fn delete(&mut self, h: &str) -> Result<()>;
    fn contains(&mut self, h: &str) -> Result<bool>;
}
#[derive(Debug, Eq, PartialEq)]
pub enum Outcome {
    Removed,
    CleanupPending,
}
fn exact_remove(
    db: &mut Connection,
    s: Scope,
    p: LegacyProvider,
    b: &Binding,
    os: &mut impl Delete,
    g: &OperationGuard,
) -> Result<Outcome> {
    s.auth(g)?;
    let tx = sql(db.transaction_with_behavior(TransactionBehavior::Immediate))?;
    let (_, actual) = inspect(&tx, s, p)?;
    if actual.as_ref() != Some(b) {
        return Err(ec::RECORD_REVISION_CONFLICT);
    }
    let next = b
        .slot_rev
        .checked_add(1)
        .filter(|v| *v <= MAX)
        .ok_or(ec::RECORD_REVISION_CONFLICT)?;
    let updated=sql(tx.execute("UPDATE main.p4_credential_slots SET revision=?1,origin=NULL,protocol=NULL,handle=NULL WHERE account=?2 AND installation=?3 AND service=?4 AND revision=?5 AND handle=?6 AND origin=?7 AND protocol=?8",params![next,hex(s.account),hex(s.installation),service(p),b.slot_rev,b.handle,format!("https://{}",b.profile.host),protocol(p,b.profile.rev)?]))?;
    if updated != 1 {
        return Err(ec::RECORD_REVISION_CONFLICT);
    }
    let inserted = sql(tx.execute(
        "INSERT INTO main.p4_credential_gc VALUES(?1,?2,?3,?4,0)",
        params![b.handle, hex(s.account), hex(s.installation), service(p)],
    ))?;
    if inserted != 1 {
        return Err(ec::STORAGE_FAILED);
    }
    s.auth(g)?;
    sql(tx.commit())?; // Durable negative authority before OS action.
    s.auth(g)?;
    let tx = sql(db.transaction_with_behavior(TransactionBehavior::Immediate))?;
    schema(&tx, s)?;
    let current = slot(&tx, s, p)?;
    if profile(&tx, s, p)?.as_ref() != Some(&b.profile)
        || current.rev != next
        || current.handle.is_some()
        || current.origin.is_some()
        || current.protocol.is_some()
        || journal(&tx, s, p)? != vec![(b.handle.clone(), 0)]
    {
        return Err(ec::RECORD_REVISION_CONFLICT);
    }
    let used: bool = sql(tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM main.p4_credential_slots WHERE handle=?1)",
        [b.handle.as_str()],
        |r| r.get(0),
    ))?;
    if used {
        return Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED);
    }
    s.auth(g)?;
    // Only this newly committed, exact journal item may reach the fake OS.
    // Error or uncertainty leaves a durable tombstone and journal, not success.
    if os.delete(&b.handle).is_err() {
        s.auth(g)?;
        return Ok(Outcome::CleanupPending);
    }
    s.auth(g)?;
    match os.contains(&b.handle) {
        Ok(false) => {}
        _ => {
            s.auth(g)?;
            return Ok(Outcome::CleanupPending);
        }
    }
    s.auth(g)?;
    let forgotten=sql(tx.execute("DELETE FROM main.p4_credential_gc WHERE account=?1 AND installation=?2 AND service=?3 AND handle=?4 AND intent=0",params![hex(s.account),hex(s.installation),service(p),b.handle]))?;
    if forgotten != 1 {
        return Err(ec::RECORD_REVISION_CONFLICT);
    }
    s.auth(g)?;
    sql(tx.commit())?;
    s.auth(g)?;
    Ok(Outcome::Removed)
}
struct Prepared {
    ticket: String,
    scope: Scope,
    guard: OperationGuard,
    provider: LegacyProvider,
    binding: Binding,
    mono: u64,
}
pub struct Preview {
    pub ticket: String,
    pub provider_id: LegacyProvider,
}
#[derive(Default)]
pub struct Migration {
    pending: Option<Prepared>,
}
impl Migration {
    pub fn prepare(
        &mut self,
        db: &mut Connection,
        s: Scope,
        g: OperationGuard,
        p: LegacyProvider,
        mono: u64,
    ) -> Result<Preview> {
        s.auth(&g)?;
        if self.pending.is_some() {
            return Err(ec::OPERATION_CONFLICT);
        }
        let tx = sql(db.transaction())?;
        let (state, b) = inspect(&tx, s, p)?;
        if state != LegacyState::BoundMetadata {
            return Err(ec::OPERATION_CONFLICT);
        }
        let binding = b.ok_or(ec::OPERATION_CONFLICT)?;
        s.auth(&g)?;
        sql(tx.commit())?;
        s.auth(&g)?;
        static NEXT: AtomicU64 = AtomicU64::new(1);
        #[allow(deprecated)]
        let seq = NEXT
            .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_add(1))
            .map_err(|_| ec::INTERNAL_UNAVAILABLE)?;
        let ticket = format!("fixture-cleanup-{seq}");
        self.pending = Some(Prepared {
            ticket: ticket.clone(),
            scope: s,
            guard: g,
            provider: p,
            binding,
            mono,
        });
        Ok(Preview {
            ticket,
            provider_id: p,
        })
    }
    fn take(&mut self, t: &str) -> Result<Prepared> {
        if !self.pending.as_ref().is_some_and(|p| p.ticket == t) {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        self.pending.take().ok_or(ec::OPERATION_CONFLICT)
    }
    pub fn confirm(
        &mut self,
        db: &mut Connection,
        s: Scope,
        t: &str,
        confirmed: bool,
        mono: u64,
        os: &mut impl Delete,
    ) -> Result<Outcome> {
        let p = self.take(t)?; // exact one-shot even on denial, mismatch or failure
        if !confirmed || s != p.scope || !mono.checked_sub(p.mono).is_some_and(|d| d < TTL) {
            return Err(ec::OPERATION_CONFLICT);
        }
        exact_remove(db, s, p.provider, &p.binding, os, &p.guard)
    }
    pub fn cancel(&mut self, t: &str) -> Result<()> {
        self.take(t).map(|_| ())
    }
    pub fn invalidate(&mut self) {
        self.pending = None;
    }
}
