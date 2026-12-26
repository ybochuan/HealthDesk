//! Unregistered W-S1 synthetic native owner; no HTTP or renderer entrypoints.
//! Future owner wiring must refresh account/policy snapshots under Accounts'
//! native lock, invalidate this owner on every lifecycle transition, and join
//! the real OS revocation/publication fence. This mutex serializes the local
//! candidate's transitions; it does not make external AccessBarrier events
//! atomic with later IPC serialization or WebView paint.
use super::contract::{
    Client, Display, Failure as WireFailure, FirstPartyRoute, Pending, ServiceError,
};
use crate::access_context::OperationGuard;
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, MutexGuard,
    },
    time::{Instant, SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) struct Scope {
    pub(crate) account: u128,
    pub(crate) principal: u128,
    pub(crate) member: u128,
    pub(crate) installation: u128,
    pub(crate) policy_rev: u64,
    pub(crate) device_epoch: u64,
    pub(crate) consent_rev: u64,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Policy {
    Allowed,
    Paused,
    WeatherOff,
    LegacyOnly,
    Unreviewed,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Status {
    Unavailable,
    Idle,
    Prepared,
    Ready,
    Running,
    Delivered,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Failure {
    Disabled,
    Invalid,
    Revoked,
    Expired,
    Service(ServiceError, Option<i64>),
}
impl Failure {
    // Proposed names only; the integrator must register them with the project's
    // one error table before mounting any command. No raw upstream input.
    pub(crate) fn code(&self) -> &'static str {
        match self {
            Self::Disabled | Self::Service(ServiceError::Disabled, _) => "weather_service_disabled",
            Self::Invalid | Self::Service(ServiceError::ContractInvalid, _) => {
                "weather_service_contract_invalid"
            }
            Self::Revoked | Self::Service(ServiceError::PermissionRevoked, _) => {
                "weather_service_permission_revoked"
            }
            Self::Expired | Self::Service(ServiceError::Expired, _) => "weather_service_expired",
            Self::Service(ServiceError::LicensePending, _) => "weather_service_license_pending",
            Self::Service(ServiceError::RateLimited, _) => "weather_service_rate_limited",
            Self::Service(ServiceError::QuotaExhausted, _) => "weather_service_quota_exhausted",
            Self::Service(ServiceError::SourceUnavailable, _) => {
                "weather_service_source_unavailable"
            }
            Self::Service(ServiceError::CircuitOpen, _) => "weather_service_circuit_open",
        }
    }
}
impl From<WireFailure> for Failure {
    fn from(e: WireFailure) -> Self {
        match e {
            WireFailure::Invalid => Self::Invalid,
            WireFailure::Denied => Self::Revoked,
            WireFailure::Expired => Self::Expired,
            WireFailure::Service(c, t) => Self::Service(c, t),
        }
    }
}
struct Context {
    scope: Scope,
    policy: Policy,
    guard: OperationGuard,
    generation: u64,
}
impl Context {
    fn check(&self) -> Result<(), Failure> {
        if self.policy != Policy::Allowed {
            return Err(Failure::Disabled);
        }
        let (generation, _) = self.guard.network_stamp().map_err(|_| Failure::Revoked)?;
        if self.generation != generation
            || self.scope.account == 0
            || self.scope.principal == 0
            || self.scope.member == 0
            || self.scope.installation == 0
            || self.scope.policy_rev == 0
            || self.scope.consent_rev == 0
        {
            return Err(Failure::Revoked);
        }
        Ok(())
    }
}
#[derive(Clone, Copy)]
struct Tick {
    wall: i64,
    mono: u64,
}
impl Tick {
    fn elapsed(self, from: Self) -> Result<u64, Failure> {
        let w = self
            .wall
            .checked_sub(from.wall)
            .and_then(|n| u64::try_from(n).ok())
            .ok_or(Failure::Expired)?;
        let m = self.mono.checked_sub(from.mono).ok_or(Failure::Expired)?;
        Ok(w.max(m))
    }
    fn effective_since(self, from: Self) -> Result<i64, Failure> {
        let e = i64::try_from(self.elapsed(from)?).map_err(|_| Failure::Expired)?;
        from.wall.checked_add(e).ok_or(Failure::Expired)
    }
}
enum Clock {
    Real {
        started: Instant,
    },
    #[cfg(test)]
    Synthetic(Tick),
    #[cfg(test)]
    Missing,
}
impl Default for Clock {
    fn default() -> Self {
        Self::Real {
            started: Instant::now(),
        }
    }
}
impl Clock {
    fn now(&self) -> Result<Tick, Failure> {
        match self {
            Self::Real { started } => Ok(Tick {
                wall: i64::try_from(
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map_err(|_| Failure::Expired)?
                        .as_millis(),
                )
                .map_err(|_| Failure::Expired)?,
                mono: u64::try_from(started.elapsed().as_millis()).map_err(|_| Failure::Expired)?,
            }),
            #[cfg(test)]
            Self::Synthetic(t) => Ok(*t),
            #[cfg(test)]
            Self::Missing => Err(Failure::Expired),
        }
    }
}
const PERMIT_MS: u64 = 60_000;
pub(crate) struct Ticket(Arc<()>);
pub(crate) struct Dispatch {
    key: Arc<()>,
    body: Vec<u8>,
    request_id: String,
    cancelled: Arc<AtomicBool>,
    completed: bool,
}
impl Drop for Dispatch {
    fn drop(&mut self) {
        if !self.completed {
            self.cancelled.store(true, Ordering::SeqCst);
        }
    }
}
impl Dispatch {
    pub(crate) fn route(&self) -> (&'static str, &'static str) {
        FirstPartyRoute::Query.method_path()
    }
    // Only the seven reviewed public fields, no account/member/device/session or credential.
    // Consumed once by the future native fixed adapter, never via renderer.
    pub(crate) fn body(&self) -> &[u8] {
        &self.body
    }
    pub(crate) fn request_id(&self) -> &str {
        &self.request_id
    }
    pub(crate) fn cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }
}
enum Phase {
    Prepared,
    Ready(Pending),
    Running(Pending),
    Delivered(Display),
}
impl Phase {
    fn status(&self) -> Status {
        match self {
            Self::Prepared => Status::Prepared,
            Self::Ready(_) => Status::Ready,
            Self::Running(_) => Status::Running,
            Self::Delivered(_) => Status::Delivered,
        }
    }
}
struct Slot {
    key: Arc<()>,
    scope: Scope,
    generation: u64,
    anchor: Tick,
    client: Client,
    body: Vec<u8>,
    request_id: String,
    cancelled: Arc<AtomicBool>,
    phase: Phase,
}
impl Drop for Slot {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::SeqCst);
        self.client.revoke();
    }
}
#[cfg(test)]
#[derive(Clone, Copy)]
struct AuthorityFloor {
    scope: Scope,
    generation: u64,
    policy_blocked: bool,
}
#[cfg(test)]
impl AuthorityFloor {
    fn monotonic(&self, n: Scope) -> bool {
        self.scope.installation == n.installation
            && n.policy_rev >= self.scope.policy_rev
            && n.device_epoch >= self.scope.device_epoch
            && n.consent_rev >= self.scope.consent_rev
    }
    fn advanced(&self, n: Scope) -> bool {
        n.policy_rev > self.scope.policy_rev
            || n.device_epoch > self.scope.device_epoch
            || n.consent_rev > self.scope.consent_rev
    }
    fn same_actor(&self, n: Scope) -> bool {
        n.account == self.scope.account
            && n.principal == self.scope.principal
            && n.member == self.scope.member
    }
}
#[derive(Default)]
struct Inner {
    context: Option<Context>,
    slot: Option<Slot>,
    clock: Clock,
    last: Option<Tick>,
    #[cfg(test)]
    floor: Option<AuthorityFloor>,
}
impl Inner {
    fn clear(&mut self) {
        self.slot = None;
    }
    fn retire(&mut self) {
        self.clear();
        self.context = None;
    }
    fn block_policy(&mut self) {
        self.retire();
        #[cfg(test)]
        if let Some(f) = &mut self.floor {
            f.policy_blocked = true;
        }
    }
    fn tick(&mut self) -> Result<Tick, Failure> {
        let n = self.clock.now()?;
        if let Some(prev) = self.last {
            n.elapsed(prev)?;
        }
        self.last = Some(n);
        Ok(n)
    }
    fn current(&mut self) -> Result<Tick, Failure> {
        let result = (|| {
            let n = self.tick()?;
            self.context.as_ref().ok_or(Failure::Disabled)?.check()?;
            Ok(n)
        })();
        if result.is_err() {
            self.retire();
        }
        result
    }
    fn check(&mut self) -> Result<Tick, Failure> {
        let n = self.current()?;
        if let Some(s) = &self.slot {
            let c = self.context.as_ref().ok_or(Failure::Disabled)?;
            if s.cancelled.load(Ordering::SeqCst)
                || s.scope != c.scope
                || s.generation != c.generation
            {
                self.clear();
                return Err(Failure::Revoked);
            }
            let freshness = n.elapsed(s.anchor).and_then(|elapsed| {
                if elapsed >= PERMIT_MS {
                    return Err(Failure::Expired);
                }
                if let Phase::Delivered(d) = &s.phase {
                    if n.effective_since(s.anchor)? >= d.expires_at_ms {
                        return Err(Failure::Expired);
                    }
                }
                Ok(())
            });
            if let Err(e) = freshness {
                self.clear();
                return Err(e);
            }
        }
        Ok(n)
    }
    fn require_ticket(&mut self, t: &Ticket) -> Result<Tick, Failure> {
        self.require_key(&t.0)
    }
    fn require_key(&mut self, key: &Arc<()>) -> Result<Tick, Failure> {
        let n = self.check()?;
        if !self.slot.as_ref().is_some_and(|s| Arc::ptr_eq(&s.key, key)) {
            return Err(Failure::Revoked);
        }
        Ok(n)
    }
}
#[derive(Default)]
pub(crate) struct Runtime(Mutex<Inner>);
impl Runtime {
    fn lock(&self) -> Result<MutexGuard<'_, Inner>, Failure> {
        self.0.lock().map_err(|_| Failure::Disabled)
    }
    #[cfg(test)]
    pub(crate) fn fixture(wall: i64, mono: u64) -> Self {
        Self(Mutex::new(Inner {
            clock: Clock::Synthetic(Tick { wall, mono }),
            ..Inner::default()
        }))
    }
    #[cfg(test)]
    pub(crate) fn set_time(&self, wall: i64, mono: u64) {
        self.0.lock().unwrap().clock = Clock::Synthetic(Tick { wall, mono });
    }
    #[cfg(test)]
    pub(crate) fn set_time_missing(&self) {
        self.0.lock().unwrap().clock = Clock::Missing;
    }
    // The test owner stands in for an authenticated, independently confirmed,
    // new first-party/native consent. No legacy policy, credential, or serializer
    // can call this. It is not available in a production compilation.
    #[cfg(test)]
    pub(crate) fn install_fixture(
        &self,
        scope: Scope,
        policy: Policy,
        guard: OperationGuard,
    ) -> Result<(), Failure> {
        let mut i = self.lock()?;
        let was_live = i.context.as_ref().is_some_and(|c| c.check().is_ok());
        i.retire();
        // Negative policy is fail-closed even if the previous session guard
        // expired or wall/steady time cannot be obtained. No read/send privilege.
        if policy != Policy::Allowed {
            i.block_policy();
            if let Some(f) = &mut i.floor {
                if scope.installation == f.scope.installation {
                    f.scope.policy_rev = f.scope.policy_rev.max(scope.policy_rev);
                    f.scope.device_epoch = f.scope.device_epoch.max(scope.device_epoch);
                    f.scope.consent_rev = f.scope.consent_rev.max(scope.consent_rev);
                }
            } else if scope.installation != 0 {
                i.floor = Some(AuthorityFloor {
                    scope,
                    generation: 0,
                    policy_blocked: true,
                });
            }
            return Ok(());
        }
        // Positive installation/reopening uses live native session and a
        // nondecreasing clock, and never clears a remembered denial watermark.
        let (generation, _) = guard.network_stamp().map_err(|_| Failure::Revoked)?;
        if let Some(f) = i.floor {
            if !f.monotonic(scope)
                || generation < f.generation
                || (!f.same_actor(scope) && generation <= f.generation)
                || (f.policy_blocked && !f.advanced(scope))
                || (!was_live && generation <= f.generation && !f.advanced(scope))
            {
                return Err(Failure::Revoked);
            }
        }
        i.tick()?;
        let next = Context {
            scope,
            policy,
            guard,
            generation,
        };
        next.check()?;
        i.floor = Some(AuthorityFloor {
            scope,
            generation,
            policy_blocked: false,
        });
        i.context = Some(next);
        Ok(())
    }
    pub(crate) fn state(&self) -> Status {
        let Ok(mut i) = self.lock() else {
            return Status::Unavailable;
        };
        match i.check() {
            Ok(_) => i.slot.as_ref().map_or(Status::Idle, |s| s.phase.status()),
            Err(_) if i.context.is_none() => Status::Unavailable,
            Err(_) => Status::Idle,
        }
    }
    pub(crate) fn invalidate(&self) -> Result<(), Failure> {
        self.lock()?.retire();
        Ok(())
    }
    pub(crate) fn prepare(&self) -> Result<Ticket, Failure> {
        let mut i = self.lock()?;
        let _n = i.check()?;
        if i.slot.is_some() {
            return Err(Failure::Revoked);
        }
        // No production mint: a synthetic reviewed current product is the
        // only implemented positive path, deliberately excluded from release.
        #[cfg(not(test))]
        {
            Err(Failure::Disabled)
        }
        #[cfg(test)]
        {
            use std::sync::atomic::AtomicU64;
            static NEXT: AtomicU64 = AtomicU64::new(1);
            #[allow(deprecated)]
            let seq = NEXT
                .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |v| v.checked_add(1))
                .map_err(|_| Failure::Disabled)?;
            let request_id = format!("fixture-s1-{seq}");
            let body=serde_json::to_vec(&serde_json::json!({"schemaVersion":1,"requestId":request_id,"providerId":"visual-crossing","cityId":"shenzhen","product":"current","purpose":"public-weather-display","policyRevision":"fixture-r1"})).map_err(|_|Failure::Invalid)?;
            let client = Client::fixture(&body, _n.wall, _n.mono)?;
            let c = i.context.as_ref().ok_or(Failure::Disabled)?;
            let key = Arc::new(());
            let slot = Slot {
                scope: c.scope,
                generation: c.generation,
                key: Arc::clone(&key),
                anchor: _n,
                client,
                body,
                request_id,
                cancelled: Arc::new(AtomicBool::new(false)),
                phase: Phase::Prepared,
            };
            c.check()?;
            i.slot = Some(slot);
            Ok(Ticket(key))
        }
    }
    pub(crate) fn start(&self, t: &Ticket, confirmed: bool) -> Result<(), Failure> {
        let mut i = self.lock()?;
        let n = i.require_ticket(t)?;
        if !matches!(i.slot.as_ref().map(|s| &s.phase), Some(Phase::Prepared)) {
            return Err(Failure::Revoked);
        }
        if !confirmed {
            i.clear();
            return Err(Failure::Revoked);
        }
        let s = i.slot.as_mut().ok_or(Failure::Revoked)?;
        match s.client.prepare(&s.body, n.wall, n.mono) {
            Ok(p) => s.phase = Phase::Ready(p),
            Err(e) => {
                i.clear();
                return Err(e.into());
            }
        }
        i.check()?;
        Ok(())
    }
    pub(crate) fn take_dispatch(&self, t: &Ticket) -> Result<Dispatch, Failure> {
        let mut i = self.lock()?;
        i.require_ticket(t)?;
        let s = i.slot.as_mut().ok_or(Failure::Revoked)?;
        if !matches!(s.phase, Phase::Ready(_)) {
            return Err(Failure::Revoked);
        }
        let Phase::Ready(p) = std::mem::replace(&mut s.phase, Phase::Prepared) else {
            return Err(Failure::Revoked);
        };
        s.phase = Phase::Running(p);
        let d = Dispatch {
            key: Arc::clone(&s.key),
            body: s.body.clone(),
            request_id: s.request_id.clone(),
            cancelled: Arc::clone(&s.cancelled),
            completed: false,
        };
        i.check()?;
        Ok(d)
    }
    // Future adapter checks the parcel immediately before physical transmission.
    // This only verifies the current native slot; it is not a retry or a second permit.
    pub(crate) fn validate_dispatch(&self, d: &Dispatch) -> Result<(), Failure> {
        let mut i = self.lock()?;
        i.require_key(&d.key)?;
        if d.cancelled()
            || !i
                .slot
                .as_ref()
                .is_some_and(|s| matches!(s.phase, Phase::Running(_)))
        {
            return Err(Failure::Revoked);
        }
        Ok(())
    }
    pub(crate) fn finish(&self, mut d: Dispatch, raw: &[u8]) -> Result<(), Failure> {
        let mut i = self.lock()?;
        let n = i.require_key(&d.key)?;
        let s = i.slot.as_mut().ok_or(Failure::Revoked)?;
        if !matches!(s.phase, Phase::Running(_)) || d.cancelled() {
            return Err(Failure::Revoked);
        }
        let Phase::Running(p) = std::mem::replace(&mut s.phase, Phase::Prepared) else {
            return Err(Failure::Revoked);
        };
        let parsed = s.client.complete(p, raw, n.wall, n.mono);
        // Even a safe service error from a now-revoked scope is withheld.
        i.check()?;
        match parsed {
            Ok(data) => i.slot.as_mut().ok_or(Failure::Revoked)?.phase = Phase::Delivered(data),
            Err(e) => {
                if matches!(
                    e,
                    WireFailure::Service(
                        ServiceError::Disabled
                            | ServiceError::PermissionRevoked
                            | ServiceError::LicensePending,
                        _
                    )
                ) {
                    i.block_policy();
                } else {
                    i.clear();
                }
                return Err(e.into());
            }
        }
        i.check()?;
        d.completed = true;
        Ok(())
    }
    pub(crate) fn validate_delivery(&self, t: &Ticket) -> Result<Display, Failure> {
        let mut i = self.lock()?;
        i.require_ticket(t)?;
        let s = i.slot.as_mut().ok_or(Failure::Revoked)?;
        if !matches!(s.phase, Phase::Delivered(_)) {
            return Err(Failure::Revoked);
        }
        let anchor = s.anchor;
        let Phase::Delivered(data) = std::mem::replace(&mut s.phase, Phase::Prepared) else {
            return Err(Failure::Revoked);
        };
        // Last check at consumption, including the clock sample after extraction.
        // Caller must still bind the result to current renderer/IPC generation.
        let checked = i.require_ticket(t)?.effective_since(anchor);
        i.clear();
        if checked? >= data.expires_at_ms {
            return Err(Failure::Expired);
        }
        Ok(data)
    }
    pub(crate) fn cancel(&self, t: &Ticket) -> Result<(), Failure> {
        let mut i = self.lock()?;
        // An exact, process-local unforgeable handle only cancels its own
        // work. Discard it before any clock/guard check: negative authority
        // cannot depend on a live positive permit. Observe faults only to
        // retire the context; they do not make successful cancellation fail.
        if !i.slot.as_ref().is_some_and(|s| Arc::ptr_eq(&s.key, &t.0)) {
            return Err(Failure::Revoked);
        }
        i.clear();
        let _ = i.current();
        Ok(())
    }
}
