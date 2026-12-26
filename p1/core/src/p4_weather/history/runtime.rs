//! A single native member slot. The caller owns Accounts before acquiring
//! this owner. No request variant accepts weather facts, actors or clocks.
use super::{synthetic_owner::PublishedHistory, *};
use crate::{
    error_codes as ec, p4_weather_history as schema, Accounts, MemberAuthority, Result, Storage,
};
use journal::{Pages, Query, Target};
use rusqlite::{Connection, Transaction};
use serde::{Deserialize, Serialize};
use serde_json::Value;
const BAD: &str = ec::INPUT_INVALID;
const DENY: &str = ec::AI_PERMISSION_DENIED;
const STALE: &str = ec::RECORD_REVISION_CONFLICT;
fn value<T: Serialize>(t: T) -> Result<Value> {
    serde_json::to_value(t).storage()
}

#[test]
fn w12_debug_author_uses_actual_clock_and_decoder() {
    assert!(authored(chrono::Utc::now().timestamp()).is_some());
}
pub(super) fn authored(now: i64) -> Option<FrozenWeather> {
    use super::super::model::{day_at, CacheKey};
    let zone = "Asia/Shanghai";
    let z = tz::TimeZone::from_tz_data(jiff_tzdb::get(zone)?.1).ok()?;
    let day = day_at(&z, now).ok()?.to_string();
    let origin = NativeOrigin::OwnedFixture;
    let key = CacheKey::for_basis(
        origin.provider_id(),
        "101",
        Product::Current,
        &day,
        Some(Basis::Observation),
    )
    .ok()?;
    #[derive(Serialize)]
    struct Envelope<'a> {
        provider: &'a str,
        city: &'a str,
        zone: &'a str,
        valid_from: i64,
        valid_until: i64,
        source_at: i64,
        source_revision: String,
        data: Data,
    }
    let data: Data = serde_json::from_str(
        r#"{"current":{"basis":"observation","values":{"temperature_c":0.0,"humidity_pct":55}}}"#,
    )
    .ok()?;
    let bytes = serde_json::to_vec(&Envelope {
        provider: origin.provider_id(),
        city: "101",
        zone,
        valid_from: now,
        valid_until: now.checked_add(1800)?,
        source_at: now,
        source_revision: format!("fixture-{now}"),
        data,
    })
    .ok()?;
    let snapshot = Snapshot::decode(&key, &bytes, now).ok()?;
    freeze(
        origin,
        ArchiveInput::Snapshot {
            value: &snapshot,
            clock: SourceClock::ObservationAt(now),
        },
        now,
    )
    .ok()
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
enum Change {
    Link {
        snapshot: String,
        revision: i64,
        targets: Vec<Target>,
    },
    Unlink {
        id: String,
        revision: i64,
    },
    Void {
        id: String,
        revision: i64,
    },
    Revive {
        id: String,
        revision: i64,
    },
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
enum Request {
    Open,
    Settings,
    Set {
        expected: i64,
        enabled: bool,
    },
    Activate {
        expected: i64,
    },
    Receive,
    Prepare {
        receipt: String,
        targets: Vec<Target>,
    },
    Change(Change),
    Cancel(String),
    Confirm(String),
    Page {
        query: Query,
        cursor: Option<String>,
        limit: usize,
    },
    Detail(String),
    Resolve {
        id: String,
        revision: i64,
    },
    Close,
}
impl Change {
    fn adds(&self) -> bool {
        matches!(self, Self::Link { .. } | Self::Revive { .. })
    }
    fn validate(&self, db: &Connection) -> Result<()> {
        let access = if self.adds() {
            journal::HistoryAccess::Archive
        } else {
            journal::HistoryAccess::Read
        };
        store::require_fixture_access(access)?;
        journal::verify_for_action(db, access)?;
        let (id, rev) = match self {
            Self::Link {
                snapshot, revision, ..
            } => (snapshot, revision),
            Self::Void { id, revision }
            | Self::Revive { id, revision }
            | Self::Unlink { id, revision } => (id, revision),
        };
        if !crate::is_id(id) || *rev <= 0 {
            return Err(BAD);
        }
        if matches!(self, Self::Unlink { .. }) {
            if !db.query_row("SELECT EXISTS(SELECT 1 FROM weather_context_link_v1 WHERE link_id=? AND revision=? AND state=0)",rusqlite::params![id,rev],|r|r.get::<_,bool>(0)).storage()?{return Err(STALE)}
        } else {
            let day:String=db.query_row("SELECT city_day FROM weather_history_v1 WHERE snapshot_id=? AND revision=? AND state=?",rusqlite::params![id,rev,matches!(self,Self::Revive{..})],|r|r.get(0)).map_err(|_|STALE)?;
            if let Self::Link { targets, .. } = self {
                if targets.is_empty() {
                    return Err(BAD);
                }
                journal::validate_targets(db, &day, targets)?;
            }
        }
        Ok(())
    }
}
enum Mutation {
    Change(Change),
    Save([u8; 32], Vec<Target>),
}
struct Grant {
    token: String,
    member: MemberAuthority,
    expires: Instant,
    settings: i64,
    mutation: Mutation,
}
#[derive(Default)]
pub struct Owner {
    session: String,
    view: String,
    pages: Pages,
    slot: PublishedHistory,
    active: Option<i64>,
    grant: Option<Grant>,
    #[cfg(test)]
    hook: Option<(u8, crate::AccessBarrier)>,
    #[cfg(test)]
    pub(super) test_committed: bool,
}
#[derive(Serialize)]
struct Settings {
    enabled: bool,
    revision: i64,
}
fn settings(db: &Connection) -> Result<Settings> {
    if !schema::layout(db)? {
        return Ok(Settings {
            enabled: false,
            revision: 0,
        });
    }
    db.query_row(
        "SELECT enabled,revision FROM weather_history_settings_v1 WHERE slot=1 AND archive_kind=0",
        [],
        |r| {
            Ok(Settings {
                enabled: r.get(0)?,
                revision: r.get(1)?,
            })
        },
    )
    .storage()
}
fn apply(tx: &Transaction<'_>, change: &Change, actor: &str, at: i64) -> Result<()> {
    match change {
        Change::Link {
            snapshot,
            revision,
            targets,
        } => {
            if !tx.query_row("SELECT EXISTS(SELECT 1 FROM weather_history_v1 WHERE snapshot_id=? AND state=0 AND revision=?)",rusqlite::params![snapshot,revision],|r|r.get::<_,bool>(0)).storage()?{return Err(STALE)}
            journal::attach(tx, snapshot, targets, actor, at)?;
        }
        Change::Void { id, revision } => journal::retire(tx, id, false, *revision, actor, at)?,
        Change::Revive { id, revision } => journal::revive(tx, id, *revision, actor, at)?,
        Change::Unlink { id, revision } => journal::retire(tx, id, true, *revision, actor, at)?,
    }
    Ok(())
}
impl Owner {
    pub fn invalidate(&mut self) {
        *self = Self::default()
    }
    fn disarm(&mut self) {
        self.active = None;
        self.grant = None;
        self.slot = Default::default();
    }
    #[cfg(test)]
    fn boundary(&self, n: u8) {
        if let Some((stage, barrier)) = &self.hook {
            if *stage == n {
                barrier.invalidate();
            }
        }
    }
    #[cfg(test)]
    pub(super) fn advance_for_test(&mut self) {
        self.slot.clock.advance(Duration::from_secs(61))
    }
    #[cfg(test)]
    pub(super) fn intercept_commit(&mut self, stage: u8, b: crate::AccessBarrier) {
        self.test_committed = false;
        self.hook = Some((stage, b))
    }
    #[cfg(test)]
    pub(super) fn run_test(
        &mut self,
        a: &mut Accounts,
        t: &str,
        n: u8,
        b: crate::AccessBarrier,
    ) -> Result<Value> {
        self.session = t.into();
        self.hook = Some((n, b));
        self.execute(
            a,
            t,
            Request::Set {
                expected: 0,
                enabled: true,
            },
        )
    }
    fn commit(&mut self, tx: Transaction<'_>, auth: &MemberAuthority) -> Result<()> {
        #[cfg(test)]
        self.boundary(1);
        auth.check()?;
        #[cfg(test)]
        self.boundary(2);
        tx.commit().storage()?;
        #[cfg(test)]
        {
            self.test_committed = true;
            self.boundary(3);
        }
        auth.check()
    }
    pub fn dispatch_view(
        &mut self,
        a: &mut Accounts,
        t: &str,
        view: Option<&str>,
        request: Value,
    ) -> Result<Value> {
        let request: Request = serde_json::from_value(request).map_err(|_| BAD)?;
        if matches!(request, Request::Open) {
            if view.is_some() {
                return Err(BAD);
            }
        } else if self.session != t || self.view.is_empty() || view != Some(self.view.as_str()) {
            return Err(STALE);
        }
        self.execute(a, t, request)
    }
    #[cfg(test)]
    pub fn dispatch(&mut self, a: &mut Accounts, t: &str, request: Value) -> Result<Value> {
        let request: Request = serde_json::from_value(request).map_err(|_| BAD)?;
        self.execute(a, t, request)
    }
    fn execute(&mut self, a: &mut Accounts, t: &str, request: Request) -> Result<Value> {
        let auth = a.capture_member(t)?;
        if self.session != t {
            self.invalidate();
            self.session = t.into();
        }
        if matches!(
            &request,
            Request::Set { enabled: false, .. } | Request::Close | Request::Open
        ) {
            self.disarm()
        }
        if matches!(request, Request::Close) {
            self.invalidate();
            a.revalidate_member(&auth)?;
            return value(true);
        }
        let current = settings(a.current()?.db(t)?)?;
        if self
            .active
            .is_some_and(|rev| rev != current.revision || !current.enabled)
        {
            self.disarm()
        }
        let now = chrono::Utc::now().timestamp_millis();
        let output = match request {
            Request::Open => {
                self.disarm();
                self.pages = Pages::default();
                self.view = crate::id()?;
                value(&self.view)?
            }
            Request::Settings => value(current)?,
            Request::Set { expected, enabled } => {
                if enabled {
                    if !Self::fixture_allowed() {
                        return Err(DENY);
                    }
                    store::require_fixture_access(journal::HistoryAccess::Archive)?;
                }
                if expected != current.revision || current.enabled == enabled {
                    return Err(STALE);
                }
                let tx = a.current()?.db(t)?.transaction().storage()?;
                if expected == 0 {
                    store::enable(&tx, auth.weather_actor(), now)?
                } else {
                    journal::setting(&tx, expected, enabled, false, auth.weather_actor(), now)?
                }
                let after = settings(&tx)?;
                self.commit(tx, &auth)?;
                value(after)?
            }
            Request::Activate { expected } => {
                if !current.enabled || current.revision != expected || !Self::fixture_allowed() {
                    return Err(DENY);
                }
                store::require_fixture_access(journal::HistoryAccess::Archive)?;
                self.disarm();
                if !self.slot.activate(a, t) {
                    return Err(DENY);
                }
                self.active = Some(expected);
                value(true)?
            }
            Request::Receive => {
                if self.active.is_none() || !Self::fixture_allowed() {
                    return Err(DENY);
                }
                self.grant = None;
                let pending = self.slot.prepare(a, t).ok_or(DENY)?;
                let payload = value(pending.fact.payload().ok_or(BAD)?)?;
                let receipt = self.slot.publish(a, t, pending).ok_or(DENY)?;
                value((store::hex(receipt), payload))?
            }
            Request::Prepare { receipt, targets } => {
                if targets.len() > 16 || self.active.is_none() {
                    return Err(BAD);
                }
                let handle = self
                    .slot
                    .receipt
                    .as_ref()
                    .map(|p| p.0)
                    .filter(|h| store::hex(*h) == receipt)
                    .ok_or(STALE)?;
                let day = &self.slot.receipt.as_ref().ok_or(STALE)?.1.fact.city_day;
                journal::validate_targets(a.current()?.db(t)?, day, &targets)?;
                let permit = self.slot.preview(a, t, handle).ok_or(DENY)?;
                let preview = value(
                    self.slot
                        .receipt
                        .as_ref()
                        .ok_or(STALE)?
                        .1
                        .fact
                        .payload()
                        .ok_or(BAD)?,
                )?;
                let expires = self.slot.permit.ok_or(STALE)?.1;
                let token = crate::id()?;
                let response = value((&token, preview, &targets))?;
                self.grant = Some(Grant {
                    token,
                    expires,
                    settings: current.revision,
                    member: a.capture_member(t)?,
                    mutation: Mutation::Save(permit, targets),
                });
                response
            }
            Request::Change(change) => {
                if change.adds()
                    && (!current.enabled || self.active.is_none() || !self.slot.scope_live(a, t))
                {
                    return Err(DENY);
                }
                change.validate(a.current()?.db(t)?)?;
                let token = crate::id()?;
                let response = value((&token, &change))?;
                self.grant = Some(Grant {
                    token,
                    expires: Instant::now() + Duration::from_secs(60),
                    settings: current.revision,
                    member: a.capture_member(t)?,
                    mutation: Mutation::Change(change),
                });
                response
            }
            Request::Cancel(token) => {
                if self.grant.as_ref().is_some_and(|g| g.token == token) {
                    if let Some(Grant {
                        mutation: Mutation::Save(p, _),
                        ..
                    }) = self.grant.take()
                    {
                        self.slot.cancel_preview(a, t, p);
                    }
                }
                value(true)?
            }
            Request::Confirm(token) => {
                if !self.grant.as_ref().is_some_and(|g| g.token == token) {
                    return Err(STALE);
                }
                let g = self.grant.take().ok_or(STALE)?;
                a.revalidate_member(&g.member)?;
                if current.revision != g.settings || Instant::now() >= g.expires {
                    return Err(STALE);
                }
                let requires_activation = match &g.mutation {
                    Mutation::Change(c) => c.adds(),
                    Mutation::Save(..) => true,
                };
                let response = match g.mutation {
                    Mutation::Change(change) => {
                        if change.adds() && (self.active.is_none() || !self.slot.scope_live(a, t)) {
                            return Err(DENY);
                        }
                        let root = a.network_root().to_owned();
                        let tx = a.current()?.db(t)?.transaction().storage()?;
                        apply(&tx, &change, auth.weather_actor(), now)?;
                        if change.adds() && !self.slot.before_commit(&root) {
                            return Err(STALE);
                        }
                        if Instant::now() >= g.expires {
                            return Err(STALE);
                        }
                        g.member.check()?;
                        self.commit(tx, &auth)?;
                        value(true)?
                    }
                    Mutation::Save(permit, targets) => {
                        if self.active.is_none() || !Self::fixture_allowed() {
                            return Err(DENY);
                        }
                        let fact = self.slot.consume(a, t, permit).ok_or(STALE)?;
                        let root = a.network_root().to_owned();
                        let (wall, _) = self.slot.clock.sample().ok_or(STALE)?;
                        let tx = a.current()?.db(t)?.transaction().storage()?;
                        let saved = store::save_with_links(
                            &tx,
                            &fact,
                            auth.weather_actor(),
                            wall,
                            &targets,
                            || auth.check().is_ok(),
                        )?;
                        if !self.slot.before_commit(&root) {
                            return Err(STALE);
                        }
                        let (end, tick) = self.slot.clock.sample().ok_or(STALE)?;
                        let z =
                            tz::TimeZone::from_tz_data(jiff_tzdb::get(&fact.zone).ok_or(BAD)?.1)
                                .map_err(|_| BAD)?;
                        if super::super::model::day_at(&z, end / 1000)
                            .map_err(|_| BAD)?
                            .to_string()
                            != fact.city_day
                        {
                            return Err(STALE);
                        }
                        if end < wall
                            || tick >= g.expires
                            || end >= fact.expires_at.checked_mul(1000).ok_or(BAD)?
                        {
                            return Err(STALE);
                        }
                        g.member.check()?;
                        self.commit(tx, &auth)?;

                        value(saved)?
                    }
                };
                if requires_activation && !self.slot.scope_live(a, t) {
                    return Err(STALE);
                }
                response
            }
            Request::Page {
                query,
                cursor,
                limit,
            } => {
                if !matches!(query, Query::Targets(_)) {
                    if let Err(e) = store::require_fixture_access(journal::HistoryAccess::Read) {
                        self.pages = Pages::default();
                        return Err(e);
                    }
                }
                if current.revision == 0 && !matches!(query, Query::Targets(_)) {
                    value((Vec::<journal::Item>::new(), None::<String>))?
                } else {
                    value(self.pages.page(
                        a.current()?.db(t)?,
                        t,
                        &query,
                        cursor.as_deref(),
                        limit,
                    )?)?
                }
            }
            Request::Detail(id) => {
                store::require_fixture_access(journal::HistoryAccess::Read)?;
                let db = a.current()?.db(t)?;
                let mut statement=db.prepare("SELECT s.*,(SELECT count(*) FROM weather_context_link_v1 WHERE snapshot_id=?1) FROM weather_history_v1 s WHERE snapshot_id=?1").storage()?;
                let mut rows = statement.query([id]).storage()?;
                let row = rows.next().storage()?.ok_or(STALE)?;
                store::validate_projection_for_action(row, 0, journal::HistoryAccess::Read)?;
                let (raw, dead, rev, count): (String, bool, i64, i64) = (
                    row.get(12).storage()?,
                    row.get(13).storage()?,
                    row.get(14).storage()?,
                    row.get(15).storage()?,
                );
                value((
                    serde_json::from_str::<Value>(&raw).map_err(|_| BAD)?,
                    dead,
                    rev,
                    count,
                ))?
            }
            Request::Resolve { id, revision } => {
                if revision != 1 {
                    return Err(STALE);
                }
                value(journal::resolve(a.current()?.db(t)?, &id)?)?
            }
            Request::Close => return Err(STALE),
        };
        a.revalidate_member(&auth)?;
        Ok(output)
    }
    pub fn initialize_isolated(root: &std::path::Path) -> Result<()> {
        if Self::fixture_allowed()
            && !crate::accounts::accounts_root(root)
                .try_exists()
                .storage()?
        {
            crate::network_policy::installation::initialize(root)?;
        }
        Ok(())
    }
    pub fn fixture_allowed() -> bool {
        cfg!(test) || std::env::var("HEALTHDESK_SMOKE_MODE").as_deref() == Ok("w12")
    }
}
