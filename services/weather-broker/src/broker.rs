//! SQLite-backed fixture-only broker. No production HTTP or external credentials.
use crate::{
    adapter::Capability,
    budget::{self, Windows},
    contract::{self, Normalized},
    Admission, ErrorCode, FixtureObservation, FixturePolicy, Provider, Query, Result, Success,
    Usage,
};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

const APP_ID: i64 = 0x48445742; // HDWB; independent, never a HealthDesk profile DB.
const SCHEMA: i64 = 1;
const MAX_RECORDS: i64 = 16_384;
const MAX_IN_FLIGHT: i64 = 128;
const MAX_GRANTS_PER_MINUTE: i64 = 32;
const MAX_GRANT_SECONDS: i64 = 120;
const FLIGHT_SECONDS: i64 = 60;
/// Service-owned time. Wire callers cannot submit a clock or quota window.
/// Returning None means time authority is uncertain: stop rather than reset.
pub trait Clock: Send + Sync {
    fn now(&self) -> Option<i64>;
}

#[derive(Clone)]
pub struct Broker {
    path: PathBuf,
    clock: Arc<dyn Clock>,
    // Shared by clones of this synthetic instance. A failed negative write
    // is not a durable revocation acknowledgement; do not allow this instance
    // to resume positive work after an uncertain write.
    negative_write_fence: Arc<Mutex<bool>>,
}
#[derive(Debug)]
pub struct Flight {
    #[cfg(test)]
    transport_nonce: Option<String>,
    path: PathBuf,
    id: i64,
    identity: String,
    query: Query,
    generation: i64,
}
impl Flight {
    pub fn id(&self) -> i64 {
        self.id
    }
}
#[derive(Debug)]
pub struct SendTicket {
    flight: Flight,
}
#[derive(Debug)]
struct Grant {
    generation: i64,
    dispatch_id: Option<i64>,
    hit: bool,
}
#[derive(Debug)]
struct Dispatch {
    provider: String,
    generation: i64,
    state: String,
    scope_key: String,
    deadline: i64,
    day: i64,
    month: i64,
    cost: i64,
    had_cache: bool,
}

const DDL: &str = r#"
CREATE TABLE broker_clock(singleton INTEGER PRIMARY KEY CHECK(singleton=1), high_water INTEGER NOT NULL);
INSERT INTO broker_clock(singleton,high_water) VALUES(1,0);
CREATE TABLE fixture_policy(provider TEXT PRIMARY KEY, revision TEXT NOT NULL, generation INTEGER NOT NULL, body TEXT NOT NULL);
CREATE TABLE fixture_policy_revision(provider TEXT NOT NULL,revision TEXT NOT NULL,PRIMARY KEY(provider,revision));
CREATE TABLE provider_budget_window(
 provider TEXT NOT NULL, scope TEXT NOT NULL, kind TEXT NOT NULL CHECK(kind IN ('daily','monthly')),
 start_at INTEGER NOT NULL, end_at INTEGER NOT NULL CHECK(end_at>start_at), unit TEXT NOT NULL,
 reserved INTEGER NOT NULL CHECK(reserved>=0), consumed INTEGER NOT NULL CHECK(consumed>=0),
 PRIMARY KEY(provider,scope,kind,start_at));
CREATE TABLE provider_dispatch(
 id INTEGER PRIMARY KEY, scope_key TEXT NOT NULL, provider TEXT NOT NULL, generation INTEGER NOT NULL,
 state TEXT NOT NULL CHECK(state IN ('pending','consumed','unknown','done')),
 deadline INTEGER NOT NULL, day_start INTEGER NOT NULL, month_start INTEGER NOT NULL, cost INTEGER NOT NULL CHECK(cost>0),
 had_cache INTEGER NOT NULL DEFAULT 0 CHECK(had_cache IN (0,1)));
CREATE INDEX dispatch_scope ON provider_dispatch(scope_key,id DESC);
CREATE TABLE authorized_nonce(
 identity TEXT NOT NULL, nonce TEXT NOT NULL, digest BLOB NOT NULL CHECK(length(digest)=32), provider TEXT NOT NULL,
 generation INTEGER NOT NULL, issued_at INTEGER NOT NULL, expires_at INTEGER NOT NULL CHECK(expires_at>issued_at),
 cancelled INTEGER NOT NULL DEFAULT 0 CHECK(cancelled IN (0,1)), dispatch_id INTEGER REFERENCES provider_dispatch(id),
 cache_hit INTEGER NOT NULL DEFAULT 0 CHECK(cache_hit IN (0,1)), PRIMARY KEY(identity,nonce));
CREATE INDEX waiter_by_dispatch ON authorized_nonce(dispatch_id);
CREATE INDEX access_by_identity_time ON authorized_nonce(identity,issued_at);
CREATE TABLE normalized_result(dispatch_id INTEGER PRIMARY KEY REFERENCES provider_dispatch(id),
 expires_at INTEGER NOT NULL, body TEXT NOT NULL);
"#;

fn open_connection(path: &Path) -> Result<Connection> {
    let db = Connection::open(path)?;
    db.busy_timeout(Duration::from_secs(30))?;
    db.pragma_update(None, "foreign_keys", "ON")?;
    db.pragma_update(None, "synchronous", "FULL")?;
    Ok(db)
}
fn count(db: &Connection, table: &str) -> Result<i64> {
    // table names are internal constants, not external input.
    let sql = format!("SELECT count(*) FROM {table}");
    Ok(db.query_row(&sql, [], |r| r.get(0))?)
}
fn valid_schema(db: &Connection, version: i64) -> Result<bool> {
    let n: i64 = db.query_row(
        "SELECT count(*) FROM sqlite_schema WHERE type='table' AND name GLOB 'fixture_operator_*'",
        [],
        |r| r.get(0),
    )?;
    #[cfg(test)]
    if version == 2 {
        return operator::layout(db, n);
    }
    Ok(version == SCHEMA && n == 0)
}
#[cfg(test)]
#[path = "operator.rs"]
mod operator;

fn policy(db: &Connection, provider: Provider) -> Result<Option<(i64, FixturePolicy)>> {
    let pair = raw_policy(db, provider)?;
    #[cfg(test)]
    if operator::managed(db)? {
        operator::verified(db, provider, &pair)?;
    }
    Ok(pair)
}

fn raw_policy(db: &Connection, provider: Provider) -> Result<Option<(i64, FixturePolicy)>> {
    let row = db
        .query_row(
            "SELECT generation,body FROM fixture_policy WHERE provider=?1",
            [provider.id()],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
        )
        .optional()?;
    row.map(|(g, b)| {
        let p: FixturePolicy =
            serde_json::from_str(&b).map_err(|_| ErrorCode::SourceUnavailable)?;
        if p.provider != provider {
            return Err(ErrorCode::SourceUnavailable);
        }
        Ok((g, p))
    })
    .transpose()
}
fn verify_grant(db: &Connection, identity: &str, q: &Query, now: i64) -> Result<Grant> {
    if !contract::fixture_identity(identity) {
        return Err(ErrorCode::PermissionRevoked);
    }
    let row=db.query_row(
        "SELECT digest, generation, expires_at, cancelled, dispatch_id,cache_hit FROM authorized_nonce WHERE identity=?1 AND nonce=?2",
        params![identity,q.request_id()],|r|Ok((r.get::<_,Vec<u8>>(0)?,r.get::<_,i64>(1)?,r.get::<_,i64>(2)?,
            r.get::<_,bool>(3)?,r.get::<_,Option<i64>>(4)?,r.get::<_,bool>(5)?))).optional()?;
    let (digest, generation, expires_at, cancelled, dispatch_id, hit) =
        row.ok_or(ErrorCode::PermissionRevoked)?;
    if cancelled || digest != q.digest()? {
        return Err(ErrorCode::PermissionRevoked);
    }
    if now >= expires_at {
        return Err(ErrorCode::Expired);
    }
    Ok(Grant {
        generation,
        dispatch_id,
        hit,
    })
}
fn verify_scope(
    db: &Connection,
    q: &Query,
    grant: &Grant,
    now: i64,
) -> Result<(i64, FixturePolicy)> {
    let (g, p) = policy(db, q.provider())?.ok_or(ErrorCode::LicensePending)?;
    if p.revision != q.revision() {
        return Err(ErrorCode::PermissionRevoked);
    }
    p.admit(q, now)?;
    if g != grant.generation {
        return Err(ErrorCode::PermissionRevoked);
    }
    Ok((g, p))
}
fn dispatch(db: &Connection, id: i64) -> Result<Dispatch> {
    db.query_row("SELECT provider,generation,state,scope_key,deadline,day_start,month_start,cost,had_cache FROM provider_dispatch WHERE id=?1",[id],
        |r|Ok(Dispatch{provider:r.get(0)?,generation:r.get(1)?,state:r.get(2)?,scope_key:r.get(3)?,deadline:r.get(4)?,
            day:r.get(5)?,month:r.get(6)?,cost:r.get(7)?,had_cache:r.get(8)?})).optional()?.ok_or(ErrorCode::SourceUnavailable)
}
fn scope_key(q: &Query, generation: i64, day: i64) -> String {
    // Fixed contract V1, city-directory V1 and normalized current field/unit variant.
    format!("v1|city-directory-v1|{}|{}|{}|public-weather-display|metric-observation-v1|{}|{generation}|{day}",
        q.provider().id(),q.product().id(),q.city().id(),q.revision())
}
fn verify_dispatch_binding(d: &Dispatch, q: &Query, generation: i64) -> Result<()> {
    if d.generation != generation {
        return Err(ErrorCode::PermissionRevoked);
    }
    // Replays may legitimately use a still-fresh previous-day result. Bind
    // to the original dispatch day, not to the day on which the row is read.
    if d.provider != q.provider().id() || d.scope_key != scope_key(q, generation, d.day) {
        return Err(ErrorCode::SourceUnavailable);
    }
    Ok(())
}
fn payload(
    db: &Connection,
    id: i64,
    d: &Dispatch,
    q: &Query,
    p: &FixturePolicy,
    now: i64,
) -> Result<Option<Normalized>> {
    // SQL alone cannot prove that stored JSON is still the same normalized
    // fixture result. Recheck the exact stored scope, shape, source facts and
    // expiry against the publication invariants. This is not cryptographic
    // authenticity for an arbitrarily compromised ledger.
    if d.state != "done" {
        return Err(ErrorCode::SourceUnavailable);
    }
    let value = db
        .query_row(
            "SELECT expires_at, CASE WHEN length(CAST(body AS BLOB))<=65536 THEN body END FROM normalized_result WHERE dispatch_id=?1 AND expires_at>?2",
            params![id, now],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Option<String>>(1)?)),
        )
        .optional()?;
    let Some((row_expiry, body)) = value else {
        return Ok(None);
    };
    if !d.had_cache || p.operational_cache != Capability::Allow {
        return Err(ErrorCode::SourceUnavailable);
    }
    let body = body.ok_or(ErrorCode::SourceUnavailable)?;
    let stored: Normalized =
        serde_json::from_str(&body).map_err(|_| ErrorCode::SourceUnavailable)?;
    // The producer writes canonical whole-second UTC instants internally.
    // The external decoder may allow milliseconds, but these stored values
    // must round-trip exactly to the producer's representation.
    let instant = |s: &str| -> Result<i64> {
        let ts = chrono::DateTime::parse_from_rfc3339(s)
            .map_err(|_| ErrorCode::SourceUnavailable)?
            .timestamp();
        if contract::iso(ts).map_err(|_| ErrorCode::SourceUnavailable)? != s {
            return Err(ErrorCode::SourceUnavailable);
        }
        Ok(ts)
    };
    let observation = FixtureObservation {
        provider: q.provider(),
        city: q.city(),
        source_at: instant(&stored.source.source_at)?,
        received_at: instant(&stored.source.received_at)?,
        expires_at: instant(&stored.source.expires_at)?,
        temperature_c: stored.values.temperature_c,
        relative_humidity_pct: stored.values.relative_humidity_pct,
    };
    let (normalized, expiry) = observation
        .normalize(q, p, now, id)
        .map_err(|_| ErrorCode::SourceUnavailable)?;
    if expiry != row_expiry || normalized != stored {
        return Err(ErrorCode::SourceUnavailable);
    }
    Ok(Some(stored))
}
fn attach_grant(db: &Connection, identity: &str, q: &Query, id: i64, hit: bool) -> Result<()> {
    if db.execute("UPDATE authorized_nonce SET dispatch_id=?3,cache_hit=?4 WHERE identity=?1 AND nonce=?2 AND dispatch_id IS NULL AND cancelled=0",
        params![identity,q.request_id(),id,hit])?!=1{return Err(ErrorCode::PermissionRevoked)}
    Ok(())
}
fn set_unknown(db: &Connection, id: i64) -> Result<()> {
    if db.execute(
        "UPDATE provider_dispatch SET state='unknown' WHERE id=?1 AND state='consumed'",
        [id],
    )? != 1
    {
        return Err(ErrorCode::SourceUnavailable);
    }
    Ok(())
}
fn authorize_nonce(
    db: &Connection,
    identity: &str,
    q: &Query,
    now: i64,
    expires_at: i64,
) -> Result<()> {
    if expires_at <= now || expires_at > now + MAX_GRANT_SECONDS {
        return Err(ErrorCode::Expired);
    }
    let digest = q.digest()?;
    let current = policy(db, q.provider())?;
    #[cfg(test)]
    if operator::managed(db)? {
        let (_, p) = current.as_ref().ok_or(ErrorCode::LicensePending)?;
        p.admit(q, now)?;
        if expires_at > p.expires_at {
            return Err(ErrorCode::Expired);
        }
    }
    let generation = current.map_or(0, |(g, _)| g);
    let previous=db.query_row("SELECT digest,generation,expires_at,cancelled FROM authorized_nonce WHERE identity=?1 AND nonce=?2",
                params![identity,q.request_id()],|r|Ok((r.get::<_,Vec<u8>>(0)?,r.get::<_,i64>(1)?,
                    r.get::<_,i64>(2)?,r.get::<_,bool>(3)?))).optional()?;
    if let Some((old, old_gen, deadline, cancelled)) = previous {
        if cancelled
            || old != digest
            || old_gen != generation
            || deadline <= now
            || deadline != expires_at
        {
            return Err(ErrorCode::PermissionRevoked);
        }
        return Ok(());
    }
    if count(db, "authorized_nonce")? >= MAX_RECORDS {
        return Err(ErrorCode::RateLimited);
    }
    let recent: i64 = db.query_row(
        "SELECT count(*) FROM authorized_nonce WHERE identity=?1 AND issued_at>?2",
        params![identity, now - 60],
        |r| r.get(0),
    )?;
    if recent >= MAX_GRANTS_PER_MINUTE {
        return Err(ErrorCode::RateLimited);
    }
    db.execute("INSERT INTO authorized_nonce(identity,nonce,digest,provider,generation,issued_at,expires_at) VALUES(?1,?2,?3,?4,?5,?6,?7)",
                params![identity,q.request_id(),digest,q.provider().id(),generation,now,expires_at])?;
    Ok(())
}

impl Broker {
    /// Explicitly open a new fixture ledger or a matching existing fixture ledger.
    /// No other app DB may be initialized or read as this service.
    pub fn open(path: &Path, clock: Arc<dyn Clock>) -> Result<Self> {
        if !path.is_absolute() {
            return Err(ErrorCode::ContractInvalid);
        }
        let mut db = open_connection(path)?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let app: i64 = tx.pragma_query_value(None, "application_id", |r| r.get(0))?;
        let version: i64 = tx.pragma_query_value(None, "user_version", |r| r.get(0))?;
        if app == 0 && version == 0 {
            let n: i64 = tx.query_row(
                "SELECT count(*) FROM sqlite_schema WHERE name NOT LIKE 'sqlite_%'",
                [],
                |r| r.get(0),
            )?;
            if n != 0 {
                return Err(ErrorCode::SourceUnavailable);
            }
            tx.execute_batch(DDL)?;
            tx.pragma_update(None, "application_id", APP_ID)?;
            tx.pragma_update(None, "user_version", SCHEMA)?;
        } else if app != APP_ID || !valid_schema(&tx, version)? {
            return Err(ErrorCode::SourceUnavailable);
        }
        // An unexpectedly missing clock row is not a fresh budget.
        let _: i64 = tx.query_row(
            "SELECT high_water FROM broker_clock WHERE singleton=1",
            [],
            |r| r.get(0),
        )?;
        tx.commit()?;
        let path = path
            .canonicalize()
            .map_err(|_| ErrorCode::SourceUnavailable)?;
        Ok(Self {
            path,
            clock,
            negative_write_fence: Arc::new(Mutex::new(false)),
        })
    }
    /// Durable clock high-water and all admission/budget/cache transitions are
    /// linearized by the same immediate transaction. The operation savepoint
    /// rolls back partial changes but does not forget a trusted later clock.
    fn transaction<T>(&self, f: impl FnOnce(&Connection, i64) -> Result<T>) -> Result<T> {
        // The mutex serializes the local failure latch with positive
        // transactions across clones. SQLite still linearizes other instances.
        let fence = self
            .negative_write_fence
            .lock()
            .map_err(|_| ErrorCode::SourceUnavailable)?;
        if *fence {
            return Err(ErrorCode::SourceUnavailable);
        }
        let mut db = open_connection(&self.path)?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let app: i64 = tx.pragma_query_value(None, "application_id", |r| r.get(0))?;
        let version: i64 = tx.pragma_query_value(None, "user_version", |r| r.get(0))?;
        if app != APP_ID || !valid_schema(&tx, version)? {
            return Err(ErrorCode::SourceUnavailable);
        }
        let now = self
            .clock
            .now()
            .filter(|v| (946684800..4102444800).contains(v))
            .ok_or(ErrorCode::Expired)?;
        let prior: i64 = tx.query_row(
            "SELECT high_water FROM broker_clock WHERE singleton=1",
            [],
            |r| r.get(0),
        )?;
        if now < prior {
            return Err(ErrorCode::Expired);
        }
        tx.execute(
            "UPDATE broker_clock SET high_water=?1 WHERE singleton=1",
            [now],
        )?;
        tx.execute("DELETE FROM normalized_result WHERE expires_at<=?1", [now])?;
        tx.execute_batch("SAVEPOINT broker_operation")?;
        let result = f(&tx, now);
        if result.is_err() {
            tx.execute_batch("ROLLBACK TO broker_operation")?;
        }
        tx.execute_batch("RELEASE broker_operation")?;
        tx.commit()?;
        result
    }
    /// Narrow negative authority transaction: never reads the untrusted
    /// wall clock, advances/resets high_water, reserves, refunds or publishes
    /// budget/data. It shares the same SQLite IMMEDIATE linearization point.
    /// A storage error closes this instance and its clones to positive work.
    /// Independent instances/restarts still require verified durable
    /// revocation or an external control-plane stop if the write was unknown.
    fn negative_transaction<T>(&self, f: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
        let mut fence = self
            .negative_write_fence
            .lock()
            .map_err(|_| ErrorCode::SourceUnavailable)?;
        let result: Result<T> = (|| {
            let mut db = open_connection(&self.path)?;
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let app: i64 = tx.pragma_query_value(None, "application_id", |r| r.get(0))?;
            let version: i64 = tx.pragma_query_value(None, "user_version", |r| r.get(0))?;
            if app != APP_ID || !valid_schema(&tx, version)? {
                return Err(ErrorCode::SourceUnavailable);
            }
            let result = f(&tx)?;
            tx.commit()?;
            Ok(result)
        })();
        if matches!(&result, Err(ErrorCode::SourceUnavailable)) {
            *fence = true;
        }
        // An explicit successful retry of a negative operation may establish
        // the durable denial, but does not silently reopen this instance.
        result
    }
    /// Explicit fixture operator stop; always a downgrade, never an
    /// alternative policy-installation entrance. Original revisions and
    /// reservations/consumption remain as durable tombstones.
    pub fn revoke_provider(&self, provider: Provider) -> Result<()> {
        self.negative_transaction(|db| {
            #[cfg(test)]
            if operator::managed(db)? {
                return operator::stop(db, provider, None).map(|_| ());
            }
            Self::stop_tx(db, provider)
        })
    }
    fn stop_tx(db: &Connection, provider: Provider) -> Result<()> {
        if let Some((generation, mut p)) = policy(db, provider)? {
            if p.display != Capability::Deny || p.operational_cache != Capability::Deny {
                let next = generation
                    .checked_add(1)
                    .ok_or(ErrorCode::SourceUnavailable)?;
                p.display = Capability::Deny;
                p.operational_cache = Capability::Deny;
                if db.execute(
                        "UPDATE fixture_policy SET generation=?2,body=?3 WHERE provider=?1 AND generation=?4",
                        params![provider.id(), next, serde_json::to_string(&p)?, generation],
                    )? != 1 {
                        return Err(ErrorCode::SourceUnavailable);
                    }
            }
        }
        db.execute(
            "UPDATE authorized_nonce SET cancelled=1 WHERE provider=?1 AND cancelled=0",
            [provider.id()],
        )?;
        db.execute("DELETE FROM normalized_result WHERE dispatch_id IN(SELECT id FROM provider_dispatch WHERE provider=?1)",[provider.id()])?;
        Ok(())
    }
    /// Explicit trusted fixture control-plane operation, never a wire method.
    /// Changes require a fresh revision; old revisions cannot be restored.
    pub fn install_fixture_policy(&self, p: FixturePolicy) -> Result<()> {
        p.structural_check()?;
        self.transaction(|db, _| {
            #[cfg(test)]
            if operator::managed(db)? {
                return Err(ErrorCode::PermissionRevoked);
            }
            Self::install_tx(db, p)
        })
    }
    fn install_tx(db: &Connection, p: FixturePolicy) -> Result<()> {
        let current = policy(db, p.provider)?;
        if let Some((_, prior)) = &current {
            if prior.revision == p.revision {
                return if prior == &p {
                    Ok(())
                } else {
                    Err(ErrorCode::ContractInvalid)
                };
            }
        }
        let used:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM fixture_policy_revision WHERE provider=?1 AND revision=?2)",
                params![p.provider.id(),p.revision],|r|r.get(0))?;
        if used {
            return Err(ErrorCode::PermissionRevoked);
        }
        if count(db, "fixture_policy_revision")? >= MAX_RECORDS {
            return Err(ErrorCode::RateLimited);
        }
        let generation = current.map_or(Ok(1), |(g, _)| {
            g.checked_add(1).ok_or(ErrorCode::SourceUnavailable)
        })?;
        db.execute(
            "INSERT INTO fixture_policy_revision(provider,revision) VALUES(?1,?2)",
            params![p.provider.id(), p.revision],
        )?;
        db.execute("INSERT INTO fixture_policy(provider,revision,generation,body) VALUES(?1,?2,?3,?4)
                ON CONFLICT(provider) DO UPDATE SET revision=excluded.revision,generation=excluded.generation,body=excluded.body",
                params![p.provider.id(),p.revision,generation,serde_json::to_string(&p)?])?;
        // A changed policy invalidates old normalized public payloads. Old
        // receipts/budget/unknown sends are never reset.
        db.execute("DELETE FROM normalized_result WHERE dispatch_id IN(SELECT id FROM provider_dispatch WHERE provider=?1)",[p.provider.id()])?;
        Ok(())
    }
    /// Test harness authorization, not an authentication endpoint. Identity is
    /// out-of-wire and restricted to synthetic IDs. A nonce binds the exact
    /// typed request and generation, cannot extend its lifetime or be revived.
    pub fn authorize_fixture(&self, identity: &str, raw: &[u8], expires_at: i64) -> Result<()> {
        let q = Query::parse(raw)?;
        if !contract::fixture_identity(identity) {
            return Err(ErrorCode::PermissionRevoked);
        }
        self.transaction(|db, now| authorize_nonce(db, identity, &q, now, expires_at))
    }
    /// Repeated exact requests check their individual authorization before
    /// touching cache or their durable flight. A fresh request also needs a
    /// fresh explicit fixture grant; no automatic retry or provider fallback.
    pub fn admit(&self, identity: &str, raw: &[u8]) -> Result<Admission> {
        let q = Query::parse(raw)?;
        self.transaction(|db,now|{
            let grant=verify_grant(db,identity,&q,now)?;
            let (g,p)=verify_scope(db,&q,&grant,now)?;
            let w=Windows::at(now)?;
            let flight=|id|Admission::Flight(Flight{#[cfg(test)] transport_nonce:None,path:self.path.clone(),id,identity:identity.into(),query:q.clone(),generation:g});
            let key=scope_key(&q,g,w.day);
            if let Some(id)=grant.dispatch_id{
                let d=dispatch(db,id)?;
                verify_dispatch_binding(&d,&q,g)?;
                return match d.state.as_str(){
                    "done"=>match payload(db,id,&d,&q,&p,now)? {
                        Some(n) if p.operational_cache==Capability::Allow=>Ok(Admission::Ready(Success::from_normalized(&q,n,grant.hit))),
                        _ if d.had_cache=>Err(ErrorCode::Expired),
                        _=>Err(ErrorCode::SourceUnavailable)
                    },
                    "pending"|"consumed" if now<d.deadline && d.scope_key==key=>Ok(flight(id)),
                    _=>Err(ErrorCode::SourceUnavailable)
                }
            }
            let same=db.query_row("SELECT id FROM provider_dispatch WHERE scope_key=?1 ORDER BY id DESC LIMIT 1",[&key],|r|r.get::<_,i64>(0)).optional()?;
            if let Some(id)=same{
                let d=dispatch(db,id)?;
                verify_dispatch_binding(&d,&q,g)?;
                match d.state.as_str(){
                    "done"=>if p.operational_cache==Capability::Allow {
                        if let Some(n)=payload(db,id,&d,&q,&p,now)?{
                            attach_grant(db,identity,&q,id,true)?;
                            return Ok(Admission::Ready(Success::from_normalized(&q,n,true)));
                        }
                    },
                    "pending"|"consumed" if now<d.deadline=>{
                        attach_grant(db,identity,&q,id,false)?;
                        return Ok(flight(id));
                    },
                    _=>return Err(ErrorCode::SourceUnavailable)
                }
            }
            let outstanding:i64=db.query_row("SELECT count(*) FROM provider_dispatch WHERE state IN ('pending','consumed') AND deadline>?1",[now],|r|r.get(0))?;
            if outstanding>=MAX_IN_FLIGHT || count(db,"provider_dispatch")?>=MAX_RECORDS
                || count(db,"provider_budget_window")?>=MAX_RECORDS-4{return Err(ErrorCode::RateLimited)}
            #[cfg(test)]
            operator::ensure_spend_known(db, q.provider(), now)?;
            budget::reserve(db,&p,q.product(),w)?;
            db.execute("INSERT INTO provider_dispatch(scope_key,provider,generation,state,deadline,day_start,month_start,cost)
                VALUES(?1,?2,?3,'pending',?4,?5,?6,?7)",params![key,q.provider().id(),g,now+FLIGHT_SECONDS,w.day,w.month,p.worst_cost])?;
            let id=db.last_insert_rowid();
            attach_grant(db,identity,&q,id,false)?;
            Ok(flight(id))
        })
    }
    /// The synthetic send boundary: atomically move all four reservations to
    /// consumed before issuing one non-cloneable ticket. No real network call.
    /// A different valid waiter can claim a still-pending flight after cancel.
    pub fn begin_send(&self, f: &Flight) -> Result<Option<SendTicket>> {
        if self.path != f.path {
            return Err(ErrorCode::PermissionRevoked);
        }
        self.transaction(|db, now| {
            let grant = verify_grant(db, &f.identity, &f.query, now)?;
            let (g, p) = verify_scope(db, &f.query, &grant, now)?;
            if g != f.generation || grant.dispatch_id != Some(f.id) {
                return Err(ErrorCode::PermissionRevoked);
            }
            let d = dispatch(db, f.id)?;
            verify_dispatch_binding(&d, &f.query, g)?;
            if d.state != "pending" {
                return Ok(None);
            }
            let w = Windows::at(now)?;
            if now >= d.deadline
                || d.day != w.day
                || d.month != w.month
                || d.scope_key != scope_key(&f.query, g, w.day)
                || d.cost != p.worst_cost
            {
                return Err(ErrorCode::Expired);
            }
            #[cfg(test)]
            operator::ensure_spend_known(db, f.query.provider(), now)?;
            budget::consume(db, f.query.provider(), f.query.product(), w, d.cost)?;
            if db.execute(
                "UPDATE provider_dispatch SET state='consumed' WHERE id=?1 AND state='pending'",
                [f.id],
            )? != 1
            {
                return Err(ErrorCode::SourceUnavailable);
            }
            Ok(Some(SendTicket {
                flight: Flight {
                    #[cfg(test)]
                    transport_nonce: f.transport_nonce.clone(),
                    path: f.path.clone(),
                    id: f.id,
                    identity: f.identity.clone(),
                    query: f.query.clone(),
                    generation: g,
                },
            }))
        })
    }
    /// Atomically validate normalized fixture facts and publish only if the
    /// policy and at least one waiting authorization remain valid. A cancelled
    /// sender gets nothing, but another still-authorized waiter can read cache.
    /// Errors never refund consumed budget.
    pub fn complete(&self, ticket: SendTicket, obs: FixtureObservation) -> Result<Option<Success>> {
        self.complete_with(ticket, obs, |_, _, _, _, _, _| Ok(()), |_, _| Ok(()))
    }
    // Shared broker completion transaction. The optional internal fixture
    // control callbacks cannot publish outside this authority/savepoint.
    fn complete_with(
        &self,
        ticket: SendTicket,
        obs: FixtureObservation,
        on_done: impl FnOnce(&Connection, &Flight, &Dispatch, &Normalized, i64, i64) -> Result<()>,
        on_unknown: impl Fn(&Connection, &Flight) -> Result<()>,
    ) -> Result<Option<Success>> {
        let f = ticket.flight;
        if self.path != f.path {
            return Err(ErrorCode::PermissionRevoked);
        }
        self.transaction(|db,now|{
            let d=dispatch(db,f.id)?;
            if d.state!="consumed" || d.generation!=f.generation{return Err(ErrorCode::SourceUnavailable)}
            // Commit consumed -> unknown even if source or policy validation fails.
            let failed=|code|->Result<Result<Option<Success>>>{set_unknown(db,f.id)?;on_unknown(db,&f)?;Ok(Err(code))};
            let Some((g,p))=policy(db,f.query.provider())? else {return failed(ErrorCode::PermissionRevoked)};
            if g!=f.generation || p.revision!=f.query.revision(){return failed(ErrorCode::PermissionRevoked)}
            if let Err(e)=verify_dispatch_binding(&d,&f.query,g){return failed(e)}
            if let Err(e)=p.admit(&f.query,now){return failed(e)}
            if now>=d.deadline{return failed(ErrorCode::Expired)}
            let active:i64=db.query_row("SELECT count(*) FROM authorized_nonce WHERE dispatch_id=?1 AND generation=?2 AND cancelled=0 AND expires_at>?3",
                params![f.id,g,now],|r|r.get(0))?;
            if active==0{return failed(ErrorCode::PermissionRevoked)}
            let (n,expiry)=match obs.normalize(&f.query,&p,now,f.id){Ok(v)=>v,Err(e)=>return failed(e)};
            on_done(db,&f,&d,&n,expiry,now)?;
            let hit_allowed=p.operational_cache==Capability::Allow;
            if hit_allowed {
                db.execute("INSERT INTO normalized_result(dispatch_id,expires_at,body) VALUES(?1,?2,?3)",params![f.id,expiry,serde_json::to_string(&n)?])?;
            }
            if db.execute("UPDATE provider_dispatch SET state='done',had_cache=?2 WHERE id=?1 AND state='consumed'",params![f.id,hit_allowed])?!=1{return Err(ErrorCode::SourceUnavailable)}
            let sender=verify_grant(db,&f.identity,&f.query,now).is_ok_and(|x|x.generation==g && x.dispatch_id==Some(f.id));
            Ok(Ok(sender.then(||Success::from_normalized(&f.query,n,false))))
        })?
    }
    /// Unknown (lost/failed send) remains consumed; no replay-triggered send.
    pub fn mark_unknown(&self, ticket: SendTicket) -> Result<()> {
        if self.path != ticket.flight.path {
            return Err(ErrorCode::PermissionRevoked);
        }
        self.negative_transaction(|db| set_unknown(db, ticket.flight.id))
    }
    pub fn cancel(&self, identity: &str, nonce: &str) -> Result<()> {
        if !contract::fixture_identity(identity) || !contract::identifier(nonce) {
            return Err(ErrorCode::ContractInvalid);
        }
        self.negative_transaction(|db| {
            if db.execute(
                "UPDATE authorized_nonce SET cancelled=1 WHERE identity=?1 AND nonce=?2",
                params![identity, nonce],
            )? != 1
            {
                return Err(ErrorCode::PermissionRevoked);
            }
            Ok(())
        })
    }
    /// Fixture aggregate, not a user-visible individual quota endpoint.
    pub fn usage(&self, provider: Provider) -> Result<Usage> {
        self.transaction(|db, now| budget::usage(db, provider, Windows::at(now)?))
    }
}

#[cfg(test)]
#[path = "transport_fixture.rs"]
mod transport_fixture;
