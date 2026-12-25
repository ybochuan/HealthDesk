//! Native-only automatic location kernel. No OS calls, IPC, persistence or transport.
//! The future adapter owns the transient fix and supplies fresh native context.
use super::open_meteo::PublicCity;
use crate::{
    network_policy::grants::{
        self, Authority, Binding, Grant, PauseGate, Payload, PolicySnapshot, Purpose, RequestStamp,
        Target,
    },
    p4_device_settings::City,
};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct LocationScope {
    pub(crate) installation: u128,
    pub(crate) device_epoch: u64,
    pub(crate) settings_revision: u64,
    pub(crate) session_generation: u64,
}
#[derive(Clone, Copy)]
pub(crate) struct LocationContext {
    pub(crate) scope: LocationScope,
    pub(crate) weather_enabled: bool,
    pub(crate) auto_locate: bool,
    pub(crate) network_paused: bool,
    pub(crate) session_deadline: Instant,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum OsAccess {
    Allowed,
    Denied,
    Unavailable,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum FixSource {
    Satellite,
    Wifi,
    Cellular,
    Unsupported,
}
pub(crate) struct PositionFix {
    pub(crate) latitude: f64,
    pub(crate) longitude: f64,
    pub(crate) accuracy_m: f64,
    pub(crate) observed_at: SystemTime,
    pub(crate) source: FixSource,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum LocationIssue {
    Disabled,
    NotForeground,
    Busy,
    Revoked,
    Expired,
    PermissionDenied,
    PermissionUnavailable,
    InvalidFix,
    StaleFix,
    UnsupportedVicinity,
    OutOfSequence,
}
type Result<T> = std::result::Result<T, LocationIssue>;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct LocationTicket(u64);
// The native owner constructs this from the captured account lease, durable
// device revision and OS barrier on every transition. None of the inputs are
// suitable IPC types; frontend preferences alone never prove OS authorization.
const PROMPT_LIMIT: Duration = Duration::from_secs(60);
const FIX_LIMIT: Duration = Duration::from_secs(15);
const MAX_FIX_AGE: Duration = Duration::from_secs(30);
const MAX_ACCURACY_M: f64 = 1000.;
const VICINITY_M: f64 = 2000.;
const DISTANCE_MARGIN_M: f64 = 50.;
const OS_SERVICE: u128 = u128::from_be_bytes(*b"hd.location.osv1");
const LOCAL_ACTION: [u8; 32] = *b"healthdesk-location-fix-local-v1";

impl LocationContext {
    fn check(self, now: Instant) -> Result<()> {
        if self.scope.installation == 0 || self.scope.session_generation == 0 {
            return Err(LocationIssue::Revoked);
        }
        if !self.weather_enabled || !self.auto_locate || self.network_paused {
            return Err(LocationIssue::Disabled);
        }
        if now >= self.session_deadline {
            return Err(LocationIssue::Expired);
        }
        Ok(())
    }

    fn binding(self) -> Binding {
        Binding {
            purpose: Purpose::WeatherLocation,
            actor: Authority::Device,
            installation: self.scope.installation,
            device_epoch: self.scope.device_epoch,
            service: OS_SERVICE,
            endpoint_revision: 1,
            secret_revision: 0,
            consent_revision: self.scope.settings_revision,
            target: Target::LocalAction,
        }
    }

    fn snapshot(self, now: Instant, access: OsAccess) -> PolicySnapshot {
        let mut s = PolicySnapshot::unconfigured(now);
        s.pause = PauseGate::from_native_revision(self.network_paused, self.scope.device_epoch);
        s.enabled = self.weather_enabled && self.auto_locate;
        s.binding = Some(self.binding());
        s.os_location_allowed = access == OsAccess::Allowed;
        s
    }
}

impl OsAccess {
    fn check(self) -> Result<()> {
        match self {
            Self::Allowed => Ok(()),
            Self::Denied => Err(LocationIssue::PermissionDenied),
            Self::Unavailable => Err(LocationIssue::PermissionUnavailable),
        }
    }
}

enum Stage {
    AccessPrompt,
    Position(Grant),
}

struct Pending {
    ticket: LocationTicket,
    scope: LocationScope,
    started: Instant,
    deadline: Instant,
    stage: Stage,
}

impl Pending {
    fn check(&self, current: LocationContext, now: Instant) -> Result<()> {
        current.check(now)?;
        if current.scope != self.scope || now < self.started {
            return Err(LocationIssue::Revoked);
        }
        if now >= self.deadline {
            return Err(LocationIssue::Expired);
        }
        Ok(())
    }
}

/// One bounded native action. The OS wrapper must cancel its asynchronous
/// operation on timeout/revoke and discard late callbacks, even if the OS
/// prompt itself cannot be dismissed. All transitions and final publication
/// must run under the native owner gate with a freshly revalidated session.
/// It must never hold the Accounts mutex during the OS request.
#[derive(Default)]
pub(crate) struct LocationFlow {
    pending: Option<Pending>,
}
impl LocationFlow {
    /// Only an explicit foreground user gesture may call this. The pending
    /// ticket permits requesting OS access, not reading any position.
    pub(crate) fn begin(
        &mut self,
        current: LocationContext,
        now: Instant,
        foreground: bool,
    ) -> Result<LocationTicket> {
        current.check(now)?;
        if !foreground {
            return Err(LocationIssue::NotForeground);
        }
        if self.pending.is_some() {
            return Err(LocationIssue::Busy);
        }
        // Global process-local serial prevents an old callback from matching
        // a different owner instance in the same process; never wrap/reuse.
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let mut serial = NEXT.load(Ordering::Relaxed);
        let ticket = loop {
            let next = serial.checked_add(1).ok_or(LocationIssue::Revoked)?;
            match NEXT.compare_exchange_weak(serial, next, Ordering::Relaxed, Ordering::Relaxed) {
                Ok(_) => break LocationTicket(serial),
                Err(current) => serial = current,
            }
        };
        let deadline = now
            .checked_add(PROMPT_LIMIT)
            .ok_or(LocationIssue::Expired)?
            .min(current.session_deadline);
        self.pending = Some(Pending {
            ticket,
            scope: current.scope,
            started: now,
            deadline,
            stage: Stage::AccessPrompt,
        });
        Ok(ticket)
    }

    /// Preflight on the foreground native UI thread immediately before
    /// requesting OS permission. The returned deadline also bounds waiting.
    /// The caller must recheck actual foreground state before the OS prompt.
    pub(crate) fn access_prompt_deadline(
        &mut self,
        ticket: LocationTicket,
        current: LocationContext,
        now: Instant,
    ) -> Result<Instant> {
        let mut p = self.take_matching(ticket)?;
        p.check(current, now)?;
        if !matches!(&p.stage, Stage::AccessPrompt) {
            return Err(LocationIssue::OutOfSequence);
        }
        p.deadline = p.deadline.min(current.session_deadline);
        let deadline = p.deadline;
        self.pending = Some(p);
        Ok(deadline)
    }

    /// Preflight immediately before the OS position operation and optionally
    /// while it executes. Permission revocation and shorter live deadlines
    /// are terminal constraints; no preflight can extend an issued grant.
    pub(crate) fn position_deadline(
        &mut self,
        ticket: LocationTicket,
        current: LocationContext,
        now: Instant,
        access: OsAccess,
    ) -> Result<Instant> {
        let mut p = self.take_matching(ticket)?;
        p.check(current, now)?;
        let Stage::Position(ref grant) = p.stage else {
            return Err(LocationIssue::OutOfSequence);
        };
        access.check()?;
        grants::check_stamp(grant, &current.snapshot(now, access))
            .map_err(|_| LocationIssue::Revoked)?;
        p.deadline = p.deadline.min(current.session_deadline);
        let deadline = p.deadline;
        self.pending = Some(p);
        Ok(deadline)
    }

    fn take_matching(&mut self, ticket: LocationTicket) -> Result<Pending> {
        if self.pending.as_ref().map(|p| p.ticket) != Some(ticket) {
            return Err(LocationIssue::Revoked);
        }
        self.pending.take().ok_or(LocationIssue::Revoked)
    }

    /// Only the real native OS permission callback can supply Allowed. A
    /// first-time request does not require an already-issued location grant.
    pub(crate) fn access_result(
        &mut self,
        ticket: LocationTicket,
        current: LocationContext,
        now: Instant,
        access: OsAccess,
    ) -> Result<()> {
        let mut p = self.take_matching(ticket)?;
        p.check(current, now)?;
        if !matches!(&p.stage, Stage::AccessPrompt) {
            return Err(LocationIssue::OutOfSequence);
        }
        access.check()?;
        p.deadline = p
            .deadline
            .min(current.session_deadline)
            .min(now.checked_add(FIX_LIMIT).ok_or(LocationIssue::Expired)?);
        let stamp = RequestStamp {
            binding: current.binding(),
            task_id: ticket.0.into(),
            // Fixed marker for this local action; not a network request.
            request_digest: LOCAL_ACTION,
            payload: Payload::LocalAction,
            expires_at: p.deadline,
        };
        let grant = grants::decide(&current.snapshot(now, access), &stamp)
            .map_err(|_| LocationIssue::Revoked)?;
        p.stage = Stage::Position(grant);
        self.pending = Some(p);
        Ok(())
    }

    /// Consumes the pending action irrespective of success or failure.
    /// Only a city enum leaves the mapping step. This returns a suggestion,
    /// never replaces the manual preference, persists a location, or starts
    /// a weather request. The native caller still owns the publication/CAS
    /// checks against settings revision, current session and OS permission.
    pub(crate) fn position_result(
        &mut self,
        ticket: LocationTicket,
        current: LocationContext,
        now: Instant,
        wall_now: SystemTime,
        access: OsAccess,
        fix: PositionFix,
    ) -> Result<City> {
        let p = self.take_matching(ticket)?;
        p.check(current, now)?;
        let Stage::Position(grant) = p.stage else {
            return Err(LocationIssue::OutOfSequence);
        };
        access.check()?;
        grants::check_stamp(&grant, &current.snapshot(now, access))
            .map_err(|_| LocationIssue::Revoked)?;
        map_position(fix, wall_now)
    }

    /// Cancel only this action. A stale callback cannot cancel another task.
    pub(crate) fn cancel(&mut self, ticket: LocationTicket) {
        let _ = self.take_matching(ticket);
    }

    /// Native lifecycle/authorization event; never expose as an arbitrary
    /// WebView instruction that could race a different session.
    pub(crate) fn invalidate(&mut self) {
        self.pending = None;
    }
}

/// A narrow *supported reference-point vicinity* around each already
/// reviewed public point in open_meteo. These circles are not administrative
/// boundaries or evidence of city-wide coverage. Inaccuracy, unsupported/
/// overlapping areas or absent fixes all require manual selection. The OS
/// accuracy estimate is not a guarantee; its entire reported radius plus a
/// conservative margin must fit within the selected circle.
fn map_position(fix: PositionFix, now: SystemTime) -> Result<City> {
    if !fix.latitude.is_finite()
        || !(-90. ..=90.).contains(&fix.latitude)
        || !fix.longitude.is_finite()
        || !(-180. ..=180.).contains(&fix.longitude)
        || !fix.accuracy_m.is_finite()
        || fix.accuracy_m <= 0.
        || fix.accuracy_m > MAX_ACCURACY_M
        || fix.source == FixSource::Unsupported
    {
        return Err(LocationIssue::InvalidFix);
    }
    if now
        .duration_since(fix.observed_at)
        .map_or(true, |age| age >= MAX_FIX_AGE)
    {
        return Err(LocationIssue::StaleFix);
    }
    let mut choice = None;
    for (public, city) in [
        (PublicCity::Shenzhen, City::Shenzhen),
        (PublicCity::Beijing, City::Beijing),
    ] {
        let (lat, lon) = public.rounded_hundredths();
        let latitude = (f64::from(lat) / 100.).to_radians();
        let device_lat = fix.latitude.to_radians();
        let dlat = device_lat - latitude;
        let dlon = (fix.longitude - f64::from(lon) / 100.).to_radians();
        let a = (dlat / 2.).sin().powi(2)
            + latitude.cos() * device_lat.cos() * (dlon / 2.).sin().powi(2);
        let distance_m = 2. * 6_371_000. * a.clamp(0., 1.).sqrt().asin();
        if distance_m + fix.accuracy_m + DISTANCE_MARGIN_M < VICINITY_M {
            if choice.replace(city).is_some() {
                return Err(LocationIssue::UnsupportedVicinity);
            }
        }
    }
    choice.ok_or(LocationIssue::UnsupportedVicinity)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn context(now: Instant) -> LocationContext {
        LocationContext {
            scope: LocationScope {
                installation: 1,
                device_epoch: 9,
                settings_revision: 3,
                session_generation: 8,
            },
            weather_enabled: true,
            auto_locate: true,
            network_paused: false,
            session_deadline: now + Duration::from_secs(120),
        }
    }
    fn wall() -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000)
    }
    fn sample(lat: f64, lon: f64) -> PositionFix {
        PositionFix {
            latitude: lat,
            longitude: lon,
            accuracy_m: 100.,
            observed_at: wall(),
            source: FixSource::Wifi,
        }
    }
    fn permitted(flow: &mut LocationFlow, ctx: LocationContext, now: Instant) -> LocationTicket {
        let ticket = flow.begin(ctx, now, true).unwrap();
        flow.access_result(ticket, ctx, now, OsAccess::Allowed)
            .unwrap();
        ticket
    }
    #[test]
    fn only_supported_public_point_vicinities_are_matched() {
        // Synthetic exact public reference points, not user/device samples.
        assert_eq!(
            map_position(sample(22.55, 114.07), wall()),
            Ok(City::Shenzhen)
        );
        assert_eq!(
            map_position(sample(39.91, 116.40), wall()),
            Ok(City::Beijing)
        );
        assert_eq!(
            map_position(sample(31.23, 121.47), wall()),
            Err(LocationIssue::UnsupportedVicinity)
        );
        assert_eq!(
            map_position(sample(0., 0.), wall()),
            Err(LocationIssue::UnsupportedVicinity)
        );
    }
    #[test]
    fn reported_uncertainty_must_fit_inside_vicinity() {
        // Roughly 1.67 km north. 100m fits, 500m crosses a 2km candidate boundary.
        assert_eq!(
            map_position(sample(22.565, 114.07), wall()),
            Ok(City::Shenzhen)
        );
        let mut fix = sample(22.565, 114.07);
        fix.accuracy_m = 500.;
        assert_eq!(
            map_position(fix, wall()),
            Err(LocationIssue::UnsupportedVicinity)
        );
        let mut fix = sample(22.55, 114.07);
        fix.accuracy_m = 1_001.;
        assert_eq!(map_position(fix, wall()), Err(LocationIssue::InvalidFix));
    }
    #[test]
    fn malformed_or_unknown_fixes_are_rejected() {
        for bad in [f64::NAN, f64::INFINITY, -91., 91.] {
            assert_eq!(
                map_position(sample(bad, 114.07), wall()),
                Err(LocationIssue::InvalidFix)
            );
        }
        for bad in [f64::NAN, f64::INFINITY, -181., 181.] {
            assert_eq!(
                map_position(sample(22.55, bad), wall()),
                Err(LocationIssue::InvalidFix)
            );
        }
        for bad in [f64::NAN, f64::INFINITY, -1., 0.] {
            let mut fix = sample(22.55, 114.07);
            fix.accuracy_m = bad;
            assert_eq!(map_position(fix, wall()), Err(LocationIssue::InvalidFix));
        }
        let mut fix = sample(22.55, 114.07);
        fix.source = FixSource::Unsupported;
        assert_eq!(map_position(fix, wall()), Err(LocationIssue::InvalidFix));
    }
    #[test]
    fn stale_and_future_samples_are_never_used() {
        let mut fix = sample(22.55, 114.07);
        fix.observed_at = wall() - Duration::from_secs(30);
        assert_eq!(map_position(fix, wall()), Err(LocationIssue::StaleFix));
        let mut fix = sample(22.55, 114.07);
        fix.observed_at = wall() + Duration::from_secs(1);
        assert_eq!(map_position(fix, wall()), Err(LocationIssue::StaleFix));
    }
    #[test]
    fn default_closed_requires_foreground_and_separate_auto_location_intent() {
        let now = Instant::now();
        let mut flow = LocationFlow::default();
        let c = context(now);
        assert_eq!(flow.begin(c, now, false), Err(LocationIssue::NotForeground));
        assert_eq!(
            flow.begin(
                LocationContext {
                    auto_locate: false,
                    ..c
                },
                now,
                true
            ),
            Err(LocationIssue::Disabled)
        );
        assert_eq!(
            flow.begin(
                LocationContext {
                    weather_enabled: false,
                    ..c
                },
                now,
                true
            ),
            Err(LocationIssue::Disabled)
        );
        assert_eq!(
            flow.begin(
                LocationContext {
                    network_paused: true,
                    ..c
                },
                now,
                true
            ),
            Err(LocationIssue::Disabled)
        );
        assert_eq!(
            flow.begin(
                LocationContext {
                    scope: LocationScope {
                        session_generation: 0,
                        ..c.scope
                    },
                    ..c
                },
                now,
                true
            ),
            Err(LocationIssue::Revoked)
        );
        assert_eq!(
            flow.begin(
                LocationContext {
                    session_deadline: now,
                    ..c
                },
                now,
                true
            ),
            Err(LocationIssue::Expired)
        );
    }
    #[test]
    fn denied_or_unavailable_os_access_terminates_request() {
        let now = Instant::now();
        let c = context(now);
        let mut flow = LocationFlow::default();
        for (status, error) in [
            (OsAccess::Denied, LocationIssue::PermissionDenied),
            (OsAccess::Unavailable, LocationIssue::PermissionUnavailable),
        ] {
            let t = flow.begin(c, now, true).unwrap();
            assert_eq!(flow.access_result(t, c, now, status), Err(error));
            assert_eq!(
                flow.access_result(t, c, now, OsAccess::Allowed),
                Err(LocationIssue::Revoked)
            );
        }
    }
    #[test]
    fn coordinates_cannot_be_used_before_allowed_and_only_once_after() {
        let now = Instant::now();
        let c = context(now);
        let mut flow = LocationFlow::default();
        let t = flow.begin(c, now, true).unwrap();
        assert_eq!(
            flow.position_result(t, c, now, wall(), OsAccess::Allowed, sample(22.55, 114.07)),
            Err(LocationIssue::OutOfSequence)
        );
        let t = permitted(&mut flow, c, now);
        assert_eq!(
            flow.position_result(t, c, now, wall(), OsAccess::Allowed, sample(22.55, 114.07)),
            Ok(City::Shenzhen)
        );
        assert_eq!(
            flow.position_result(t, c, now, wall(), OsAccess::Allowed, sample(39.91, 116.40)),
            Err(LocationIssue::Revoked)
        );
    }
    #[test]
    fn access_revocation_at_completion_blocks_city_suggestion() {
        let now = Instant::now();
        let c = context(now);
        let mut flow = LocationFlow::default();
        let t = permitted(&mut flow, c, now);
        assert_eq!(
            flow.position_result(t, c, now, wall(), OsAccess::Denied, sample(22.55, 114.07)),
            Err(LocationIssue::PermissionDenied)
        );
        assert_eq!(
            flow.position_result(t, c, now, wall(), OsAccess::Allowed, sample(22.55, 114.07)),
            Err(LocationIssue::Revoked)
        );
    }
    #[test]
    fn fresh_revision_epoch_session_and_installation_are_required() {
        let now = Instant::now();
        let c = context(now);
        let mut flow = LocationFlow::default();
        for scope in [
            LocationScope {
                settings_revision: c.scope.settings_revision + 1,
                ..c.scope
            },
            LocationScope {
                device_epoch: c.scope.device_epoch + 1,
                ..c.scope
            },
            LocationScope {
                session_generation: c.scope.session_generation + 1,
                ..c.scope
            },
            LocationScope {
                installation: c.scope.installation + 1,
                ..c.scope
            },
        ] {
            let t = permitted(&mut flow, c, now);
            assert_eq!(
                flow.position_result(
                    t,
                    LocationContext { scope, ..c },
                    now,
                    wall(),
                    OsAccess::Allowed,
                    sample(22.55, 114.07)
                ),
                Err(LocationIssue::Revoked)
            );
            assert_eq!(
                flow.position_result(t, c, now, wall(), OsAccess::Allowed, sample(22.55, 114.07)),
                Err(LocationIssue::Revoked)
            );
        }
    }
    #[test]
    fn policy_turnoff_and_change_during_prompt_are_terminal() {
        let now = Instant::now();
        let c = context(now);
        let mut flow = LocationFlow::default();
        for altered in [
            LocationContext {
                auto_locate: false,
                ..c
            },
            LocationContext {
                weather_enabled: false,
                ..c
            },
            LocationContext {
                network_paused: true,
                ..c
            },
            LocationContext {
                scope: LocationScope {
                    settings_revision: c.scope.settings_revision + 1,
                    ..c.scope
                },
                ..c
            },
        ] {
            let t = flow.begin(c, now, true).unwrap();
            assert!(flow
                .access_result(t, altered, now, OsAccess::Allowed)
                .is_err());
            assert_eq!(
                flow.access_result(t, c, now, OsAccess::Allowed),
                Err(LocationIssue::Revoked)
            );
        }
    }
    #[test]
    fn prompt_and_fix_have_exclusive_non_extendable_deadlines() {
        let now = Instant::now();
        let c = context(now);
        let mut flow = LocationFlow::default();
        let t = flow.begin(c, now, true).unwrap();
        assert_eq!(
            flow.access_result(t, c, now + Duration::from_secs(60), OsAccess::Allowed),
            Err(LocationIssue::Expired)
        );
        let t = permitted(&mut flow, c, now);
        assert_eq!(
            flow.position_result(
                t,
                c,
                now + Duration::from_secs(15),
                wall(),
                OsAccess::Allowed,
                sample(22.55, 114.07)
            ),
            Err(LocationIssue::Expired)
        );
        let short = LocationContext {
            session_deadline: now + Duration::from_secs(10),
            ..c
        };
        let t = permitted(&mut flow, short, now);
        assert_eq!(
            flow.position_result(
                t,
                c,
                now + Duration::from_secs(10),
                wall(),
                OsAccess::Allowed,
                sample(22.55, 114.07)
            ),
            Err(LocationIssue::Expired)
        );
        let t = flow.begin(c, now, true).unwrap();
        flow.access_result(t, c, now + Duration::from_secs(59), OsAccess::Allowed)
            .unwrap();
        assert_eq!(
            flow.position_result(
                t,
                c,
                now + Duration::from_secs(60),
                wall(),
                OsAccess::Allowed,
                sample(22.55, 114.07)
            ),
            Err(LocationIssue::Expired)
        );
    }
    #[test]
    fn cancellation_invalidation_and_old_callbacks_never_cancel_new_request() {
        let now = Instant::now();
        let c = context(now);
        let mut flow = LocationFlow::default();
        let old = flow.begin(c, now, true).unwrap();
        assert_eq!(flow.begin(c, now, true), Err(LocationIssue::Busy));
        flow.cancel(old);
        let new = permitted(&mut flow, c, now);
        assert_ne!(old, new);
        flow.cancel(old);
        assert_eq!(
            flow.access_result(old, c, now, OsAccess::Allowed),
            Err(LocationIssue::Revoked)
        );
        assert_eq!(
            flow.position_result(
                new,
                c,
                now,
                wall(),
                OsAccess::Allowed,
                sample(22.55, 114.07)
            ),
            Ok(City::Shenzhen)
        );
        let old = permitted(&mut flow, c, now);
        flow.invalidate();
        assert_eq!(
            flow.position_result(
                old,
                c,
                now,
                wall(),
                OsAccess::Allowed,
                sample(22.55, 114.07)
            ),
            Err(LocationIssue::Revoked)
        );
        let fresh = LocationFlow::default().begin(c, now, true).unwrap();
        assert_ne!(old, fresh);
    }
    #[test]
    fn duplicate_access_callback_must_not_renew_position_deadline() {
        let now = Instant::now();
        let c = context(now);
        let mut flow = LocationFlow::default();
        let t = permitted(&mut flow, c, now);
        assert_eq!(
            flow.access_result(t, c, now + Duration::from_secs(10), OsAccess::Allowed),
            Err(LocationIssue::OutOfSequence)
        );
        assert_eq!(
            flow.position_result(
                t,
                c,
                now + Duration::from_secs(15),
                wall(),
                OsAccess::Allowed,
                sample(22.55, 114.07)
            ),
            Err(LocationIssue::Revoked)
        );
    }
    #[test]
    fn native_preflight_before_prompt_and_position_detects_revocation() {
        let now = Instant::now();
        let c = context(now);
        let mut flow = LocationFlow::default();
        let t = flow.begin(c, now, true).unwrap();
        assert_eq!(
            flow.access_prompt_deadline(t, c, now),
            Ok(now + Duration::from_secs(60))
        );
        let changed = LocationContext {
            scope: LocationScope {
                settings_revision: c.scope.settings_revision + 1,
                ..c.scope
            },
            ..c
        };
        assert_eq!(
            flow.access_prompt_deadline(t, changed, now),
            Err(LocationIssue::Revoked)
        );
        assert_eq!(
            flow.access_result(t, c, now, OsAccess::Allowed),
            Err(LocationIssue::Revoked)
        );
        let t = permitted(&mut flow, c, now);
        assert_eq!(
            flow.position_deadline(t, c, now, OsAccess::Allowed),
            Ok(now + Duration::from_secs(15))
        );
        assert_eq!(
            flow.position_deadline(t, c, now, OsAccess::Denied),
            Err(LocationIssue::PermissionDenied)
        );
        assert_eq!(
            flow.position_result(t, c, now, wall(), OsAccess::Allowed, sample(22.55, 114.07)),
            Err(LocationIssue::Revoked)
        );
    }
    #[test]
    fn native_preflight_never_extends_a_shortened_session_deadline() {
        let now = Instant::now();
        let c = context(now);
        let mut flow = LocationFlow::default();
        let t = permitted(&mut flow, c, now);
        let shorter = LocationContext {
            session_deadline: now + Duration::from_secs(5),
            ..c
        };
        assert_eq!(
            flow.position_deadline(t, shorter, now, OsAccess::Allowed),
            Ok(shorter.session_deadline)
        );
        assert_eq!(
            flow.position_deadline(t, c, now, OsAccess::Allowed),
            Ok(shorter.session_deadline)
        );
        assert_eq!(
            flow.position_result(
                t,
                c,
                now + Duration::from_secs(5),
                wall(),
                OsAccess::Allowed,
                sample(22.55, 114.07)
            ),
            Err(LocationIssue::Expired)
        );
    }
}
