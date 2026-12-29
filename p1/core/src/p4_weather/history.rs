//! W12 admission boundary. This is not a member archive, export permission, or IPC.
//! A native adapter identifies itself independently of the data it has decoded.
use super::model::{Basis, Data, Freshness, Product, Snapshot};

#[derive(Clone, Copy, Debug)]
enum NativeOrigin {
    OpenMeteo,
    QWeather,
    WeatherApi,
    VisualCrossing,
    MetNorway,
    #[cfg(any(
        test,
        all(windows, debug_assertions, feature = "p4-w12-history-candidate")
    ))]
    OwnedFixture,
}

#[derive(Debug, PartialEq)]
enum Ineligible {
    NoReviewedArchivalRights,
    WrongProductOrProvenance,
    NoVerifiedSourceTime,
    ForecastNotHistory,
    TransientNotArchive,
    NoValueOrStale,
}

/// The native adapter establishes the semantics of its original source clock.
/// Validity, retrieval, provider update and HTTP cache dates do not become either
/// a station observation time or model issuance by assigning them to source_at.
/// Initialization and issuance need distinct labels even when they coincide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SourceClock {
    ObservationAt(i64),
    ModelInitializedAt(i64),
    ModelIssuedAt(i64),
    Undetermined,
}
/// Admission inputs are deliberately disjoint. A live adapter's transient UI
/// projection is not the validated historical Snapshot, even if it has times.
enum ArchiveInput<'a> {
    Snapshot {
        value: &'a Snapshot,
        clock: SourceClock,
    },
    TransientCurrent,
    Forecast,
    Undated,
}

/// Immutable owned *projection*, not a cache reference or an IPC input. No
/// Deserialize: bytes from a renderer or a restored archive cannot mint eligibility.
#[derive(Debug)]
struct FrozenWeather {
    origin: NativeOrigin,
    policy: &'static str,
    provider: &'static str,
    terms_version: &'static str,
    credit: &'static str,
    city: String,
    zone: String,
    city_day: String,
    revision: String,
    basis: Basis,
    /// Observation time for observations; issue/model time for model estimates.
    source_at: i64,
    source_clock: SourceClock,
    valid_from: i64,
    valid_until: i64,
    expires_at: i64,
    fetched_at: i64,
    temperature_c: Option<f64>,
    humidity_pct: Option<f64>,
}

struct Rights {
    policy: &'static str,
    terms: &'static str,
    credit: &'static str,
}
impl NativeOrigin {
    fn provider_id(self) -> &'static str {
        match self {
            Self::OpenMeteo => "open-meteo",
            Self::QWeather => "qweather",
            Self::WeatherApi => "weatherapi",
            Self::VisualCrossing => "visual-crossing",
            Self::MetNorway => "met-norway",
            #[cfg(any(
                test,
                all(windows, debug_assertions, feature = "p4-w12-history-candidate")
            ))]
            Self::OwnedFixture => "healthdesk-owned-fixture",
        }
    }
    fn archival_rights(self) -> Option<Rights> {
        // Only the existing authored producer may mint an archive. Historical
        // evidence is not a grant, even when its exact version is recognized.
        match self {
            Self::OpenMeteo
            | Self::QWeather
            | Self::WeatherApi
            | Self::VisualCrossing
            | Self::MetNorway => None,
            #[cfg(any(
                test,
                all(windows, debug_assertions, feature = "p4-w12-history-candidate")
            ))]
            Self::OwnedFixture => HistoricalSource::OwnedFixtureV1
                .permitted(journal::HistoryAccess::Archive)
                .then_some(FIXTURE_RIGHTS),
        }
    }
}

const FIXTURE_RIGHTS: Rights = Rights {
    policy: "fixture-current-v1",
    terms: "fixture-unrestricted-v1",
    credit: "HealthDesk synthetic fixture; no real weather",
};

// The persisted evidence dictionary can be recognized by a normal release even
// when the producer is not compiled. It does not construct FrozenWeather or
// grant any present-day access. No real supplier has an accepted historical
// version in this application.
#[derive(Clone, Copy)]
enum HistoricalSource {
    OwnedFixtureV1,
}

impl HistoricalSource {
    fn known(p: &WeatherHistoryPayloadV1<'_>) -> Option<Self> {
        (p.provider_id == "healthdesk-owned-fixture"
            && p.product_id == CURRENT_PRODUCT
            && p.policy_id == FIXTURE_RIGHTS.policy
            && p.terms_version == FIXTURE_RIGHTS.terms
            && p.attributions == [FIXTURE_RIGHTS.credit])
            .then_some(Self::OwnedFixtureV1)
    }

    fn permitted(self, access: journal::HistoryAccess) -> bool {
        match self {
            Self::OwnedFixtureV1 => {
                // A fixed, program-owned synthetic grant, never a vendor,
                // service-gateway, restored archive or renderer assertion.
                #[cfg(test)]
                return !closeout_tests::fixture_access_withdrawn(access);
                #[cfg(not(test))]
                {
                    let _ = access;
                    cfg!(all(windows, debug_assertions, feature = "p4-w12-history-candidate"))
                }
            }
        }
    }
}

/// Currently no real producer can succeed. Zero cache TTL, public visibility, account
/// networking permission or a licence string in a provider response aren't archival rights.
fn freeze(
    origin: NativeOrigin,
    input: ArchiveInput<'_>,
    now: i64,
) -> Result<FrozenWeather, Ineligible> {
    let (s, clock) = match input {
        ArchiveInput::Snapshot { value, clock } => (value, clock),
        ArchiveInput::TransientCurrent => return Err(Ineligible::TransientNotArchive),
        ArchiveInput::Forecast => return Err(Ineligible::ForecastNotHistory),
        ArchiveInput::Undated => return Err(Ineligible::NoVerifiedSourceTime),
    };
    let k = s.key();
    if k.provider != origin.provider_id() {
        return Err(Ineligible::WrongProductOrProvenance);
    }
    if matches!(k.product, Product::Hourly | Product::Daily) {
        return Err(Ineligible::ForecastNotHistory);
    }
    let Data::Current(current) = s.data() else {
        return Err(Ineligible::WrongProductOrProvenance);
    };
    if k.product != Product::Current {
        return Err(Ineligible::WrongProductOrProvenance);
    }
    if current.basis == Basis::Forecast {
        return Err(Ineligible::ForecastNotHistory);
    }
    let clock_matches = match (current.basis, clock) {
        (Basis::Observation, SourceClock::ObservationAt(t))
        | (
            Basis::ModelEstimate,
            SourceClock::ModelInitializedAt(t) | SourceClock::ModelIssuedAt(t),
        ) => t == s.source_at(),
        _ => false,
    };
    if !clock_matches {
        return Err(Ineligible::NoVerifiedSourceTime);
    }
    let rights = origin
        .archival_rights()
        .ok_or(Ineligible::NoReviewedArchivalRights)?;
    let values = &current.values;
    // Validity ranges can cross midnight. Never attach a second-day observation
    // to the first day's journal just because the provider used one envelope.
    let zone = jiff_tzdb::get(s.zone()).and_then(|(_, raw)| tz::TimeZone::from_tz_data(raw).ok());
    let local_day_matches =
        zone.is_some_and(|z| super::model::day_at(&z, now).is_ok_and(|d| d.to_string() == k.day));
    if s.freshness(now) != Freshness::Fresh
        || !local_day_matches
        || (values.temperature_c.is_none() && values.humidity_pct.is_none())
    {
        return Err(Ineligible::NoValueOrStale);
    }
    let fact = FrozenWeather {
        origin,
        policy: rights.policy,
        provider: origin.provider_id(),
        terms_version: rights.terms,
        credit: rights.credit,
        city: k.city.clone(),
        zone: s.zone().into(),
        city_day: k.day.clone(),
        revision: s.source_revision().into(),
        basis: current.basis,
        source_at: s.source_at(),
        source_clock: clock,
        valid_from: s.valid_from(),
        valid_until: s.valid_until(),
        expires_at: s.expires_at(),
        fetched_at: s.fetched_at(),
        temperature_c: values.temperature_c,
        humidity_pct: values.humidity_pct,
    };
    fact.admitted()
        .then_some(fact)
        .ok_or(Ineligible::WrongProductOrProvenance)
}

#[derive(Debug, PartialEq)]
struct Keys {
    source: [u8; 32],
    digest: [u8; 32],
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct WeatherHistoryPayloadV1<'a> {
    schema_version: u8,
    provider_id: &'a str,
    product_id: &'a str,
    policy_id: &'a str,
    terms_version: &'a str,
    #[serde(borrow)]
    attributions: [&'a str; 1],
    source_revision: &'a str,
    city_id: &'a str,
    zone: &'a str,
    city_day: &'a str,
    basis: &'a str,
    applicable_at_ms: i64,
    source_clock_kind: &'a str,
    source_at_ms: i64,
    valid_from_ms: i64,
    valid_until_ms: i64,
    fetched_at_ms: i64,
    temperature_c: Option<f64>,
    humidity_pct: Option<f64>,
}
const CURRENT_PRODUCT: &str = "current";
const OBSERVED: (&str, &str) = ("observation", "observationAt");
const ISSUED: (&str, &str) = ("modelEstimate", "modelIssuedAt");
const INITIALIZED: (&str, &str) = ("modelEstimate", "modelInitializedAt");
impl FrozenWeather {
    fn applicable_at(&self) -> i64 {
        match self.basis {
            Basis::Observation => self.source_at,
            _ => self.valid_from,
        }
    }
    fn admitted(&self) -> bool {
        let Some(rights) = self.origin.archival_rights() else {
            return false;
        };
        self.provider == self.origin.provider_id()
            && self.policy == rights.policy
            && self.terms_version == rights.terms
            && self.credit == rights.credit
            && self.keys().is_some()
    }
    fn payload(&self) -> Option<WeatherHistoryPayloadV1<'_>> {
        let (basis, source_clock_kind, t) = match (self.basis, self.source_clock) {
            (Basis::Observation, SourceClock::ObservationAt(t)) => (OBSERVED.0, OBSERVED.1, t),
            (Basis::ModelEstimate, SourceClock::ModelIssuedAt(t)) => (ISSUED.0, ISSUED.1, t),
            (Basis::ModelEstimate, SourceClock::ModelInitializedAt(t)) => {
                (INITIALIZED.0, INITIALIZED.1, t)
            }
            _ => return None,
        };
        let z = tz::TimeZone::from_tz_data(jiff_tzdb::get(&self.zone)?.1).ok()?;
        let at = self.applicable_at();
        if t != self.source_at
            || t > self.fetched_at
            || !(self.valid_from..self.valid_until).contains(&at)
            || super::model::day_at(&z, at).ok()?.to_string() != self.city_day
            || self.temperature_c.is_none() && self.humidity_pct.is_none()
            || self
                .temperature_c
                .is_some_and(|x| !(-150.0..=150.0).contains(&x))
            || self
                .humidity_pct
                .is_some_and(|x| !(0.0..=100.0).contains(&x))
        {
            return None;
        }
        let ms = |v: i64| v.checked_mul(1000).filter(|n| *n > 0);
        let norm = |v: f64| if v == 0.0 { 0.0 } else { v };
        Some(WeatherHistoryPayloadV1 {
            schema_version: 1,
            provider_id: self.provider,
            product_id: CURRENT_PRODUCT,
            policy_id: self.policy,
            terms_version: self.terms_version,
            attributions: [self.credit],
            source_revision: &self.revision,
            city_id: &self.city,
            zone: &self.zone,
            city_day: &self.city_day,
            basis,
            applicable_at_ms: ms(at)?,
            source_clock_kind,
            source_at_ms: ms(t)?,
            valid_from_ms: ms(self.valid_from)?,
            valid_until_ms: ms(self.valid_until)?,
            fetched_at_ms: ms(self.fetched_at)?,
            temperature_c: self.temperature_c.map(norm),
            humidity_pct: self.humidity_pct.map(norm),
        })
    }
    fn keys(&self) -> Option<Keys> {
        self.payload()?.keys()
    }
    fn same_fact(&self, other: &Self) -> Option<bool> {
        if self.keys()?.source != other.keys()?.source {
            return Some(false);
        }
        (self.temperature_c == other.temperature_c && self.humidity_pct == other.humidity_pct)
            .then_some(true)
    }
}

impl WeatherHistoryPayloadV1<'_> {
    fn keys(&self) -> Option<Keys> {
        use sha2::{Digest, Sha256};
        let p = self;
        let bytes = serde_json::to_vec(&p).ok()?;
        if bytes.len() > 8192 {
            return None;
        }
        let identity = serde_json::to_vec(&(
            p.provider_id,
            p.product_id,
            p.city_id,
            p.zone,
            p.basis,
            p.source_revision,
            p.source_clock_kind,
            p.source_at_ms,
            p.applicable_at_ms,
            p.valid_from_ms,
            p.valid_until_ms,
        ))
        .ok()?;
        Some(Keys {
            source: Sha256::digest(identity).into(),
            digest: Sha256::digest(bytes).into(),
        })
    }
}
mod store;
use std::sync::Arc;
use std::time::{Duration, Instant};
pub(crate) use store::journal;

// Keep the native expiry separate from the persisted payload. A clock failure
// permanently closes this ticket, even if the wall clock later catches up.
struct Deadline {
    last_wall: i64,
    last_tick: Instant,
    wall_end: i64,
    end: Instant,
    closed: bool,
}
impl Deadline {
    fn new(f: &FrozenWeather, wall: i64, tick: Instant, slot: Instant) -> Option<Self> {
        let wall_end = f.expires_at.checked_mul(1000)?;
        if wall < f.fetched_at.max(f.valid_from).checked_mul(1000)?
            || wall >= wall_end
            || tick >= slot
        {
            return None;
        }
        let remaining = u64::try_from(wall_end.checked_sub(wall)?).ok()?;
        let end = slot.min(tick.checked_add(Duration::from_millis(remaining))?);
        Some(Self {
            last_wall: wall,
            last_tick: tick,
            wall_end,
            end,
            closed: false,
        })
    }
    fn live(&mut self, wall: i64, tick: Instant) -> bool {
        self.closed |= wall < self.last_wall
            || tick < self.last_tick
            || wall >= self.wall_end
            || tick >= self.end;
        self.last_wall = wall;
        self.last_tick = tick;
        !self.closed
    }
}

// Only the authored native producer exists. No renderer, cache or real adapter
// supplies an installation, a timestamp, a payload, or a delivery verdict.
#[cfg(any(
    test,
    all(windows, debug_assertions, feature = "p4-w12-history-candidate")
))]
mod synthetic_owner {
    use super::*;
    use crate::{network_policy::installation, p4_device_settings::City, Accounts};
    #[derive(PartialEq)]
    struct Scope {
        install: u128,
        device: u64,
        provider: u64,
    }
    impl Scope {
        fn read(a: &mut Accounts, t: &str) -> Option<Self> {
            let (city, device) = a.p4_device_settings(t, None).ok()?.preview_scope()?;
            // The single authored fixture describes only this test city. Provider
            // preferences are a revocation fence, never authority for vendor data.
            if city != City::Shenzhen {
                return None;
            }
            let provider = a.open_meteo_provider_revision(t).ok()?;
            let install = installation::read(a.network_root()).ok()??;
            Some(Self {
                install,
                device,
                provider,
            })
        }
    }
    struct Activation {
        member: crate::MemberAuthority,
        scope: Scope,
    }
    impl Activation {
        fn live(&self, a: &mut Accounts, t: &str) -> bool {
            a.revalidate_member(&self.member).is_ok()
                && Scope::read(a, t).as_ref() == Some(&self.scope)
                && self.member.check().is_ok()
        }
    }
    #[derive(Default)]
    pub(super) struct Clock {
        pub(super) advance_on_delivery: Duration,
        elapsed: Duration,
    }
    impl Clock {
        pub(super) fn advance(&mut self, d: Duration) {
            self.elapsed += d;
        }
        pub(super) fn sample(&self) -> Option<(i64, Instant)> {
            #[cfg(not(test))]
            return Some((chrono::Utc::now().timestamp_millis(), Instant::now()));
            #[cfg(test)]
            Some((
                (tests::T + 10)
                    .checked_mul(1000)?
                    .checked_add(i64::try_from(self.elapsed.as_millis()).ok()?)?,
                Instant::now().checked_add(self.elapsed)?,
            ))
        }
    }
    pub(super) struct Pending {
        activation: Arc<Activation>,
        request: Arc<()>,
        pub(super) fact: FrozenWeather,
        deadline: Deadline,
    }
    impl Pending {
        fn valid(&mut self, a: &mut Accounts, t: &str, clock: &Clock) -> bool {
            if !self.activation.live(a, t) {
                return false;
            }
            let Some((wall, tick)) = clock.sample() else {
                return false;
            };
            self.fact.admitted()
                && self.deadline.live(wall, tick)
                && jiff_tzdb::get(&self.fact.zone)
                    .and_then(|(_, raw)| tz::TimeZone::from_tz_data(raw).ok())
                    .and_then(|z| super::super::model::day_at(&z, wall / 1000).ok())
                    .is_some_and(|d| d.to_string() == self.fact.city_day)
                && self.activation.member.check().is_ok()
        }
    }
    #[derive(Default)]
    pub(super) struct PublishedHistory {
        activation: Option<Arc<Activation>>,
        request: Option<Arc<()>>,
        pub(super) receipt: Option<([u8; 32], Pending)>,
        pub(super) permit: Option<([u8; 32], Instant)>,
        pub(super) clock: Clock,
    }
    impl PublishedHistory {
        pub(super) fn before_commit(&self, root: &std::path::Path) -> bool {
            let Some(auth) = &self.activation else {
                return false;
            };
            let check = || auth.member.check();
            crate::p4_device_settings::commercial_weather_policy(root, check).ok()
                == Some((City::Shenzhen, auth.scope.device))
                && crate::p4_weather_providers::history_revision(root, check).ok()
                    == Some(auth.scope.provider)
                && installation::read(root).ok() == Some(Some(auth.scope.install))
                && check().is_ok()
        }
        pub(super) fn scope_live(&self, a: &mut Accounts, t: &str) -> bool {
            self.activation.as_ref().is_some_and(|s| s.live(a, t))
        }
        pub(super) fn activate(&mut self, a: &mut Accounts, t: &str) -> bool {
            let Ok(member) = a.capture_member(t) else {
                return false;
            };
            let Some(scope) = Scope::read(a, t) else {
                return false;
            };
            if member.check().is_err() {
                return false;
            }
            self.cancel();
            self.activation = Some(Arc::new(Activation { member, scope }));
            true
        }
        pub(super) fn cancel(&mut self) {
            self.permit = None;
            self.receipt = None;
            self.request = None
        }
        pub(super) fn prepare(&mut self, a: &mut Accounts, t: &str) -> Option<Pending> {
            a.validate_member(t).ok()?;
            let activation = self.activation.clone()?;
            self.cancel();
            if !activation.live(a, t) {
                self.activation = None;
                return None;
            }
            let (wall, tick) = self.clock.sample()?;
            #[cfg(test)]
            let fact = tests::fixture_at(wall / 1000)?;
            #[cfg(not(test))]
            let fact = super::runtime::authored(wall / 1000)?;
            if fact.city != "101" || fact.zone != "Asia/Shanghai" {
                return None;
            }
            let deadline = Deadline::new(
                &fact,
                wall,
                tick,
                tick.checked_add(Duration::from_secs(1800))?,
            )?;
            let request = Arc::new(());
            self.request = Some(request.clone());
            Some(Pending {
                activation,
                request,
                fact,
                deadline,
            })
        }
        pub(super) fn publish(
            &mut self,
            a: &mut Accounts,
            t: &str,
            mut p: Pending,
        ) -> Option<[u8; 32]> {
            a.validate_member(t).ok()?;
            if !Arc::ptr_eq(self.request.as_ref()?, &p.request) {
                return None;
            }
            self.request = None;
            if !p.valid(a, t, &self.clock) {
                return None;
            }
            let mut handle = [0; 32];
            getrandom::fill(&mut handle).ok()?;
            // Model time spent between terminal validation and actual delivery.
            self.clock.elapsed = self
                .clock
                .elapsed
                .checked_add(std::mem::take(&mut self.clock.advance_on_delivery))?;
            if !p.valid(a, t, &self.clock) {
                return None;
            }
            self.receipt = Some((handle, p));
            Some(handle)
        }
        pub(super) fn preview(
            &mut self,
            a: &mut Accounts,
            t: &str,
            handle: [u8; 32],
        ) -> Option<[u8; 32]> {
            a.validate_member(t).ok()?;
            let (current, p) = self.receipt.as_mut()?;
            if *current != handle {
                return None;
            }
            self.permit = None;
            if !p.valid(a, t, &self.clock) {
                self.cancel();
                return None;
            }
            let expiry = p
                .deadline
                .end
                .min(p.deadline.last_tick.checked_add(Duration::from_secs(60))?);
            let mut permit = [0; 32];
            getrandom::fill(&mut permit).ok()?;
            self.permit = Some((permit, expiry));
            Some(permit)
        }
        pub(super) fn cancel_preview(&mut self, a: &mut Accounts, t: &str, permit: [u8; 32]) {
            if a.validate_member(t).is_ok() && self.permit.is_some_and(|(id, _)| id == permit) {
                self.permit = None;
            }
        }
        pub(super) fn consume(
            &mut self,
            a: &mut Accounts,
            t: &str,
            permit: [u8; 32],
        ) -> Option<FrozenWeather> {
            a.validate_member(t).ok()?;
            let (id, expiry) = self.permit?;
            if id != permit {
                return None;
            }
            self.permit = None;
            let (_, p) = self.receipt.as_mut()?;
            if !p.valid(a, t, &self.clock) {
                self.cancel();
                return None;
            }
            if p.deadline.last_tick >= expiry {
                return None;
            }
            Some(self.receipt.take()?.1.fact)
        }
    }
}

#[cfg(any(
    test,
    all(windows, debug_assertions, feature = "p4-w12-history-candidate")
))]
pub(crate) mod runtime;
#[cfg(test)]
mod tests {
    use super::*;
    use crate::p4_weather::model::CacheKey;
    use serde_json::{json, Value};
    pub(super) const T: i64 = 1798041600;
    const P: &str = "healthdesk-owned-fixture";

    fn decoded(provider: &str, basis: Basis, values: Value) -> Snapshot {
        let key = CacheKey::for_basis(provider, "101", Product::Current, "2026-12-24", Some(basis))
            .unwrap();
        let bytes = serde_json::to_vec(
            &json!({"provider":provider,"city":"101","zone":"Asia/Shanghai",
            "valid_from":T,"valid_until":T+86400,"source_at":T+5,"source_revision":"r4",
            "data":{"current":{"basis":basis,"values":values}}}),
        )
        .unwrap();
        Snapshot::decode(&key, &bytes, T + 9).unwrap()
    }

    fn freeze_fixture(
        s: &Snapshot,
        clock: SourceClock,
        now: i64,
    ) -> Result<FrozenWeather, Ineligible> {
        freeze(
            NativeOrigin::OwnedFixture,
            ArchiveInput::Snapshot { value: s, clock },
            now,
        )
    }

    const REALS: [(NativeOrigin, &str); 5] = [
        (NativeOrigin::OpenMeteo, "open-meteo"),
        (NativeOrigin::QWeather, "qweather"),
        (NativeOrigin::WeatherApi, "weatherapi"),
        (NativeOrigin::VisualCrossing, "visual-crossing"),
        (NativeOrigin::MetNorway, "met-norway"),
    ];
    #[test]
    fn all_five_real_providers_denied_even_with_valid_normalized_facts() {
        for (origin, provider) in REALS {
            for (basis, clock) in [
                (Basis::Observation, SourceClock::ObservationAt(T + 5)),
                (Basis::ModelEstimate, SourceClock::ModelIssuedAt(T + 5)),
                (Basis::ModelEstimate, SourceClock::ModelInitializedAt(T + 5)),
            ] {
                let s = decoded(provider, basis, json!({"temperature_c":2.0}));
                assert_eq!(
                    freeze(origin, ArchiveInput::Snapshot { value: &s, clock }, T + 10)
                        .unwrap_err(),
                    Ineligible::NoReviewedArchivalRights
                );
                assert_eq!(
                    freeze_fixture(&s, clock, T + 10).unwrap_err(),
                    Ineligible::WrongProductOrProvenance
                );
            }
        }
    }
    #[test]
    fn forecast_transient_and_undated_inputs_are_not_history_for_any_native_source() {
        for origin in REALS
            .iter()
            .map(|(o, _)| *o)
            .chain([NativeOrigin::OwnedFixture])
        {
            for (input, expected) in [
                (ArchiveInput::Forecast, Ineligible::ForecastNotHistory),
                (
                    ArchiveInput::TransientCurrent,
                    Ineligible::TransientNotArchive,
                ),
                (ArchiveInput::Undated, Ineligible::NoVerifiedSourceTime),
            ] {
                assert_eq!(freeze(origin, input, T + 10).unwrap_err(), expected);
            }
        }
    }
    #[test]
    fn normalized_numbers_do_not_supply_missing_native_source_time_provenance() {
        let s = decoded(P, Basis::ModelEstimate, json!({"temperature_c":0.0}));
        for clock in [
            SourceClock::Undetermined,
            SourceClock::ModelIssuedAt(s.fetched_at()),
            SourceClock::ModelInitializedAt(s.valid_from()),
            SourceClock::ObservationAt(s.source_at()),
        ] {
            assert_eq!(
                freeze_fixture(&s, clock, T + 10).unwrap_err(),
                Ineligible::NoVerifiedSourceTime
            );
        }
        let obs = decoded(P, Basis::Observation, json!({"temperature_c":0.0}));
        assert_eq!(
            freeze_fixture(&obs, SourceClock::ModelIssuedAt(obs.source_at()), T + 10).unwrap_err(),
            Ineligible::NoVerifiedSourceTime
        );
        let stamp = SourceClock::ModelInitializedAt(s.source_at());
        let frozen = freeze_fixture(&s, stamp, T + 10).unwrap();
        assert_eq!(frozen.source_clock, stamp);
        assert_eq!(frozen.source_at, s.source_at());
    }
    #[test]
    fn projection_outlives_source_without_relabeling_times_missing_values_or_basis() {
        let frozen = {
            let snapshot = decoded(P, Basis::ModelEstimate, json!({"temperature_c":0.0}));
            freeze_fixture(&snapshot, SourceClock::ModelIssuedAt(T + 5), T + 10).unwrap()
        };
        assert_eq!(
            (frozen.provider, frozen.terms_version, frozen.credit),
            (
                P,
                "fixture-unrestricted-v1",
                "HealthDesk synthetic fixture; no real weather"
            )
        );
        assert_eq!(
            (
                frozen.city.as_str(),
                frozen.zone.as_str(),
                frozen.city_day.as_str(),
                frozen.revision.as_str()
            ),
            ("101", "Asia/Shanghai", "2026-12-24", "r4")
        );
        assert_eq!(
            (frozen.basis, frozen.temperature_c, frozen.humidity_pct),
            (Basis::ModelEstimate, Some(0.), None)
        );
        assert_eq!(
            (
                frozen.source_at,
                frozen.valid_from,
                frozen.valid_until,
                frozen.fetched_at
            ),
            (T + 5, T, T + 86400, T + 9)
        );
    }

    #[test]
    fn a_fresh_multi_day_envelope_must_not_link_a_later_day_to_the_first_day() {
        let k = CacheKey::for_basis(
            P,
            "101",
            Product::Current,
            "2026-12-24",
            Some(Basis::ModelEstimate),
        )
        .unwrap();
        let raw = json!({"provider":P,"city":"101","zone":"Asia/Shanghai","source_revision":"r4",
            "source_at":T,"valid_from":T,"valid_until":T+2*86400,
            "data":{"current":{"basis":"model_estimate","values":{"temperature_c":20.0}}}});
        let s = Snapshot::decode(&k, &serde_json::to_vec(&raw).unwrap(), T + 86400).unwrap();
        assert_eq!(s.freshness(T + 86401), Freshness::Fresh);
        assert_eq!(
            freeze_fixture(&s, SourceClock::ModelInitializedAt(T), T + 86401).unwrap_err(),
            Ineligible::NoValueOrStale
        );
    }

    #[test]
    fn stale_future_forecast_and_empty_projection_are_not_day_history() {
        let s = decoded(P, Basis::Observation, json!({"humidity_pct":0.}));
        for now in [T + 8, s.expires_at()] {
            assert_eq!(
                freeze_fixture(&s, SourceClock::ObservationAt(T + 5), now).unwrap_err(),
                Ineligible::NoValueOrStale
            );
        }
        assert_eq!(
            freeze_fixture(&s, SourceClock::ObservationAt(T + 5), T + 10)
                .unwrap()
                .humidity_pct,
            Some(0.)
        );
        let forecast = decoded(P, Basis::Forecast, json!({"temperature_c":2.}));
        assert_eq!(
            freeze_fixture(&forecast, SourceClock::ModelIssuedAt(T + 5), T + 10).unwrap_err(),
            Ineligible::ForecastNotHistory
        );
        let empty = decoded(P, Basis::ModelEstimate, json!({"uv_index":2.}));
        assert_eq!(
            freeze_fixture(&empty, SourceClock::ModelIssuedAt(T + 5), T + 10).unwrap_err(),
            Ineligible::NoValueOrStale
        );
    }

    fn observation() -> FrozenWeather {
        fixture_at(T + 10).unwrap()
    }
    pub(super) fn fixture_at(now: i64) -> Option<FrozenWeather> {
        let s = decoded(P, Basis::Observation, json!({"temperature_c":0.0}));
        freeze_fixture(&s, SourceClock::ObservationAt(T + 5), now).ok()
    }
    #[test]
    fn w12_true_expiry_earlier_than_permit_and_wall_rollback() {
        let f = observation();
        let start = std::time::Instant::now();
        let end = start + std::time::Duration::from_secs(90);
        let mut clock = Deadline::new(&f, (T + 1804) * 1000, start, end).unwrap();
        assert!(clock.live((T + 1804) * 1000, start));
        assert!(!clock.live((T + 1804) * 1000, start + std::time::Duration::from_secs(1)));
        let mut clock = Deadline::new(&f, (T + 10) * 1000, start, end).unwrap();
        assert!(!clock.live((T + 9) * 1000, start));
        assert!(!clock.live((T + 11) * 1000, start));
    }
    #[test]
    fn w12_published_receipt_only_after_native_final_delivery() {
        use super::synthetic_owner::PublishedHistory;
        let root = std::env::temp_dir().join(format!("w12-{}", crate::id().unwrap()));
        let mut a = crate::Accounts::new(root.clone()).unwrap();
        let menu = a
            .authenticate("Fixture", "Synthetic IA2 account!", true)
            .unwrap();
        use crate::network_policy::installation;
        installation::initialize(&root).unwrap();
        let settings = |rev, paused| {
            serde_json::from_value(json!({"expectedRevision":rev,"weatherEnabled":true,
        "autoLocate":false,"notifyAlerts":false,"networkPaused":paused,"city":"shenzhen",
        "favorites":["shenzhen"],"refresh":"manual"}))
            .unwrap()
        };
        a.p4_device_settings(&menu.token, Some(settings(0, false)))
            .unwrap();
        let mut slot = PublishedHistory::default();
        assert!(!slot.activate(&mut a, &menu.token));
        let session = a.enter(&menu.token, &menu.self_member_id).unwrap();
        let t = &session.token;
        assert!(slot.activate(&mut a, t));
        let pending = slot.prepare(&mut a, t).unwrap();
        assert!(slot.receipt.is_none());
        slot.cancel();
        assert!(slot.publish(&mut a, t, pending).is_none());
        let stale = slot.prepare(&mut a, t).unwrap();
        let pending = slot.prepare(&mut a, t).unwrap();
        assert!(slot.publish(&mut a, t, stale).is_none());
        let handle = slot.publish(&mut a, t, pending).unwrap();
        assert!(!slot.activate(&mut a, &menu.token));
        assert!(
            slot.receipt.is_some(),
            "stale menu must not clear member receipt"
        );
        assert!(slot.consume(&mut a, &menu.token, handle).is_none());
        assert!(slot.consume(&mut a, t, [0; 32]).is_none());
        assert!(slot.consume(&mut a, t, handle).is_none());
        let old = slot.preview(&mut a, t, handle).unwrap();
        let second = slot.preview(&mut a, t, handle).unwrap();
        assert!(slot.consume(&mut a, t, old).is_none());
        slot.cancel_preview(&mut a, t, second);
        assert!(slot.consume(&mut a, t, second).is_none());
        let expired = slot.preview(&mut a, t, handle).unwrap();
        slot.clock.advance(Duration::from_secs(60));
        assert!(slot.consume(&mut a, t, expired).is_none());
        let permit = slot.preview(&mut a, t, handle).unwrap();
        assert!(slot.consume(&mut a, t, permit).is_some());
        assert!(slot.consume(&mut a, t, permit).is_none());
        assert!(slot.consume(&mut a, t, handle).is_none());
        let pending = slot.prepare(&mut a, t).unwrap();
        slot.clock.advance_on_delivery = Duration::from_secs(1800);
        assert!(slot.publish(&mut a, t, pending).is_none());
        slot.clock = Default::default();
        let pending = slot.prepare(&mut a, t).unwrap();
        a.p4_device_settings(t, Some(settings(1, true))).unwrap();
        a.p4_device_settings(t, Some(settings(2, false))).unwrap();
        assert!(slot.publish(&mut a, t, pending).is_none());
        assert!(slot.activate(&mut a, t));
        let pending = slot.prepare(&mut a, t).unwrap();
        let handle = slot.publish(&mut a, t, pending).unwrap();
        let handle = slot.preview(&mut a, t, handle).unwrap();
        a.p4_device_settings(t, Some(settings(3, true))).unwrap();
        assert!(slot.consume(&mut a, t, handle).is_none());
        a.p4_device_settings(t, Some(settings(4, false))).unwrap();
        assert!(slot.activate(&mut a, t));
        let pending = slot.prepare(&mut a, t).unwrap();
        let family = a.leave(t).unwrap();
        let reentered = a.enter(&family.token, &family.self_member_id).unwrap();
        let t = &reentered.token;
        assert!(slot.publish(&mut a, t, pending).is_none());
        assert!(slot.activate(&mut a, t));
        let pending = slot.prepare(&mut a, t).unwrap();
        a.lock_current();
        assert!(slot.publish(&mut a, t, pending).is_none());
        drop(a);
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn history_snapshot_digest_binds_policy_source_clock_and_values() {
        let mut f = observation();
        let first = f.keys().unwrap();
        f.temperature_c = Some(-0.0);
        assert_eq!(first, f.keys().unwrap());
        f.temperature_c = None;
        f.humidity_pct = Some(0.0);
        assert_ne!(first.digest, f.keys().unwrap().digest);
        f.valid_until = i64::MAX;
        assert!(f.keys().is_none());
        let s = decoded(P, Basis::ModelEstimate, json!({"temperature_c":0.0}));
        let a = freeze_fixture(&s, SourceClock::ModelIssuedAt(T + 5), T + 10).unwrap();
        let b = freeze_fixture(&s, SourceClock::ModelInitializedAt(T + 5), T + 10).unwrap();
        assert_ne!(a.keys().unwrap().digest, b.keys().unwrap().digest);
        assert_eq!(a.applicable_at(), T);
    }
    #[test]
    fn history_source_key_retrieval_and_terms_independent_conflicting_values_denied() {
        let a = observation();
        let mut b = observation();
        let initial = a.keys().unwrap();
        for field in 0..4 {
            let mut changed = observation();
            match field {
                0 => changed.fetched_at += 1,
                1 => changed.policy = "fixture-v2",
                2 => changed.credit = "new-credit",
                _ => changed.terms_version = "fixture-v2",
            }
            let keys = changed.keys().unwrap();
            assert_eq!(initial.source, keys.source);
            assert_ne!(initial.digest, keys.digest);
        }
        b.fetched_at += 1;
        b.terms_version = "fixture-v2";
        let k = a.keys().unwrap();
        assert_eq!(k.source, b.keys().unwrap().source);
        assert_ne!(k.digest, b.keys().unwrap().digest);
        assert_eq!(a.same_fact(&b), Some(true));
        b.temperature_c = Some(1.0);
        assert_eq!(a.same_fact(&b), None);
        b.revision.push('2');
        assert_eq!(a.same_fact(&b), Some(false));
    }
    #[test]
    fn history_admission_all_real_sources_still_denied() {
        for (origin, _) in REALS {
            assert!(origin.archival_rights().is_none());
        }
    }
    #[test]
    fn history_rejects_wrong_day_transient_and_policy_mismatch() {
        let mut f = observation();
        assert!(f.admitted());
        f.terms_version = "fixture-v2";
        assert!(!f.admitted());
        f = observation();
        f.city_day = "2026-12-25".into();
        assert!(!f.admitted());
        assert!(freeze(
            NativeOrigin::OwnedFixture,
            ArchiveInput::TransientCurrent,
            T + 10
        )
        .is_err());
    }
    #[test]
    fn w12_prefetch_cannot_roll_back_before_validity() {
        let mut f = observation();
        f.valid_from = T + 15;
        let now = Instant::now();
        assert!(Deadline::new(&f, (T + 10) * 1000, now, now + Duration::from_secs(30)).is_none());
    }
    #[test]
    fn w12_atomic_save_and_duplicate_source_key() {
        let path = std::env::temp_dir().join(format!("w12-save-{}", crate::id().unwrap()));
        let mut db = crate::open(&path, "W12 synthetic only!", true, false).unwrap();
        let actor = crate::id().unwrap();
        let time = (T + 10) * 1000;
        let save = |db: &mut rusqlite::Connection, f: &FrozenWeather, allow: bool| {
            let tx = db.transaction().unwrap();
            let result = store::save(&tx, f, &actor, time, || allow);
            if result.is_ok() {
                tx.commit().unwrap();
            }
            result
        };
        assert!(save(&mut db, &observation(), true).is_err());
        let tx = db.transaction().unwrap();
        store::enable(&tx, &actor, time).unwrap();
        tx.commit().unwrap();
        assert!(save(&mut db, &observation(), false).is_err());
        let counts = |db: &rusqlite::Connection| {
            db.query_row("SELECT (SELECT count(*) FROM weather_history_v1),count(*) FROM weather_history_event_v1",[],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,i64>(1)?))).unwrap()
        };
        assert_eq!(counts(&db), (0, 1));
        let first = save(&mut db, &observation(), true).unwrap();
        assert!(first.1);
        let mut second = observation();
        second.fetched_at += 1;
        assert_eq!(
            save(&mut db, &second, true).unwrap(),
            (first.0.clone(), false)
        );
        second.temperature_c = Some(2.);
        assert!(save(&mut db, &second, true).is_err());
        assert_eq!(counts(&db), (1, 2));
        for sql in [
            "UPDATE weather_history_v1 SET digest=lower(hex(zeroblob(32)))",
            "UPDATE weather_history_v1 SET city_id='102'",
            "UPDATE weather_history_v1 SET payload=json_set(payload,'$.extra',1)",
            "UPDATE weather_history_event_v1 SET op_event_count=2 WHERE seq=2",
            "DELETE FROM weather_history_event_v1 WHERE seq=1",
        ] {
            let tx = db.transaction().unwrap();
            tx.execute_batch(sql).unwrap();
            assert!(store::verify(&tx).is_err(), "{sql}");
            tx.rollback().unwrap();
        }
        drop(db);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn w12_event_audit_replay_and_reservation() {
        use store::journal::*;
        assert!(capacity(4096, 20480, 65533, 1, 1, true));
        assert!(!capacity(4096, 20480, 65534, 1, 1, true));
        assert!(capacity(4096, 20480, 65536, 0, 0, false));
        assert!(!capacity(4097, 0, 1, 0, 0, false));
        assert!(!capacity(0, 20481, 1, 0, 0, false));
        let path = std::env::temp_dir().join(format!("w12-audit-{}", crate::id().unwrap()));
        let mut db = crate::open(&path, "W12 synthetic only!", true, false).unwrap();
        let actor = crate::id().unwrap();
        let id = crate::id().unwrap();
        let time = (T + 10) * 1000;
        let row = json!({"id":id,"kind":"weight","date":"2026-12-24","time":"08:00","zone":"Asia/Shanghai","offset":480,"values":["61.20"],"context":"","note":""});
        db.execute(
            "INSERT INTO measurements(id,payload) VALUES(?,?)",
            rusqlite::params![id, row.to_string()],
        )
        .unwrap();
        let tx = db.transaction().unwrap();
        store::enable(&tx, &actor, time).unwrap();
        let fact = observation();
        let (sid, _) = store::save(&tx, &fact, &actor, time, || true).unwrap();
        let target = Target {
            kind: Kind::Measurement,
            id: id.clone(),
            revision: 1,
            day: fact.city_day.clone(),
        };
        let mut other = observation();
        other.revision.push(char::from(50));
        let (sid2, _) =
            store::save_with_links(&tx, &other, &actor, time, &[target.clone()], || true).unwrap();
        assert_eq!(
            tx.query_row(
                "SELECT count(*) FROM weather_history_event_v1 WHERE op_event_count=2",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
            2
        );
        let links = attach(&tx, &sid, &[target.clone()], &actor, time).unwrap();
        let mut pages = Pages::default();
        let query = Query::History {
            from: fact.city_day.clone(),
            to: fact.city_day.clone(),
            cities: vec![],
            provider: None,
            basis: None,
        };
        let (first, cursor) = pages.page(&tx, &actor, &query, None, 1).unwrap();
        let cursor = cursor.unwrap();
        assert_eq!(first.len(), 1);
        assert!(pages.page(&tx, &id, &query, Some(&cursor), 1).is_err());
        let (second, end) = pages.page(&tx, &actor, &query, Some(&cursor), 1).unwrap();
        assert!(end.is_none());
        assert_ne!(first, second);
        assert_ne!(sid2, sid);
        assert_eq!(
            pages
                .page(&tx, &actor, &Query::Links(sid.clone()), None, 1)
                .unwrap()
                .0
                .len(),
            1
        );
        assert_eq!(
            pages
                .page(&tx, &actor, &Query::Reverse(target.clone()), None, 1)
                .unwrap()
                .0
                .len(),
            1
        );
        assert_eq!(
            pages
                .page(&tx, &actor, &Query::Targets(fact.city_day.clone()), None, 1)
                .unwrap()
                .0
                .len(),
            1
        );
        let cursor = pages.page(&tx, &actor, &query, None, 1).unwrap().1.unwrap();
        assert!(resolve(&tx, &links[0]).unwrap().is_some());
        let edit = json!({"edit":{"operation":crate::id().unwrap(),"expected":1,"action":"voidResult","reason":"fixture","row":row},"at":"2026-12-24T08:00:00+08:00"});
        tx.execute(
            "INSERT INTO daily_changes(entry,payload) VALUES(?,?)",
            rusqlite::params![id, edit.to_string()],
        )
        .unwrap();
        assert!(pages.page(&tx, &actor, &query, Some(&cursor), 1).is_err());
        assert!(resolve(&tx, &links[0]).unwrap().is_none());
        assert!(attach(&tx, &sid, &[target], &actor, time).is_err());
        assert!(retire(&tx, &links[0], true, 2, &actor, time).is_err());
        retire(&tx, &links[0], true, 1, &actor, time).unwrap();
        retire(&tx, &sid, false, 1, &actor, time).unwrap();
        assert_eq!(
            store::save(&tx, &fact, &actor, time, || true).unwrap(),
            (sid.clone(), false)
        );
        revive(&tx, &sid, 2, &actor, time).unwrap();
        assert!(revive(&tx, &sid, 2, &actor, time).is_err());
        assert!(resolve(&tx, &links[0]).unwrap().is_none());
        retire(&tx, &sid, false, 3, &actor, time).unwrap();
        setting(&tx, 2, false, false, &actor, time).unwrap();
        assert!(store::save(&tx, &fact, &actor, time, || true).is_err());
        assert_eq!(store::verify(&tx).unwrap(), 2);
        assert_eq!(crate::read(&tx).unwrap()[0].values[0], "61.20");
        tx.execute(
            "UPDATE weather_context_link_v1 SET expected_source_revision='99'",
            [],
        )
        .unwrap();
        assert!(store::verify(&tx).is_err());
        tx.rollback().unwrap();
        drop(db);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn w12_member_backup_roundtrip_resets_enablement() {
        roundtrip(false);
    }
    #[test]
    fn w12_family_backup_only_selected_members_and_one_cabinet() {
        roundtrip(true);
    }
    fn roundtrip(family: bool) {
        let root = std::env::temp_dir().join(format!("w12-copy-{}", crate::id().unwrap()));
        let mut a = crate::Accounts::new(root.clone()).unwrap();
        let pass = "W12 synthetic only!";
        let menu = a.authenticate("W12 source", pass, true).unwrap();
        let original = menu.self_member_id.clone();
        let s = a.enter(&menu.token, &original).unwrap();
        let v = a.current().unwrap();
        let id = crate::id().unwrap();
        let row = json!({"id":id,"kind":"weight","date":"2026-12-24","time":"08:00","zone":"Asia/Shanghai","offset":480,"values":["61.20"],"context":"","note":""});
        v.add(&s.token, serde_json::from_value(row.clone()).unwrap())
            .unwrap();
        let before = v.export_snapshot(&s.token).unwrap();
        let db = v.db(&s.token).unwrap();
        let actor = crate::id().unwrap();
        let tx = db.transaction().unwrap();
        store::enable(&tx, &actor, (T + 10) * 1000).unwrap();
        let mut fact = observation();
        fact.revision = format!("w12-sentinel-{}", crate::id().unwrap());
        let target = journal::Target {
            kind: journal::Kind::Measurement,
            id: id.clone(),
            revision: 1,
            day: fact.city_day.clone(),
        };
        let (snapshot, _) =
            store::save_with_links(&tx, &fact, &actor, (T + 10) * 1000, &[target], || true)
                .unwrap();
        let link: String = tx
            .query_row("SELECT link_id FROM weather_context_link_v1", [], |r| {
                r.get(0)
            })
            .unwrap();
        tx.commit().unwrap();
        let after = v.export_snapshot(&s.token).unwrap();
        assert_eq!(before.stamp, after.stamp);
        assert!(!serde_json::to_string(&after.session)
            .unwrap()
            .contains(&fact.revision));
        for (expected, action) in [(1, "voidResult"), (2, "reinstate")] {
            v.edit_daily(&s.token,serde_json::from_value(json!({"operation":crate::id().unwrap(),"expected":expected,"action":action,"reason":"synthetic","row":row})).unwrap()).unwrap();
        }
        let db = v.db(&s.token).unwrap();
        assert!(journal::resolve(db, &link).unwrap().is_none());
        let low = root.join("no-context.hdb");
        assert!(crate::copy_verified_guarded(db, &low, pass, false, || Ok(())).is_err());
        assert!(!low.exists());
        let restored = if family {
            let m = a.leave(&s.token).unwrap();
            let m = a
                .add_member(&m.token, "Not included", "child", "", "")
                .unwrap();
            let backup = a
                .backup_family(&m.token, vec![original.clone()], pass)
                .unwrap();
            let preview = a.preview_family_backup(&m.token, &backup, pass).unwrap();
            assert_eq!(preview.members.len(), 1);
            assert!(preview.includes_household_cabinet);
            let receipt = a
                .restore_family(
                    &m.token,
                    &backup,
                    pass,
                    "W12 restored",
                    "New synthetic pass!",
                    &preview.digest,
                )
                .unwrap();
            assert_eq!(receipt.members.len(), 1);
            drop(a);
            a = crate::Accounts::new(root.clone()).unwrap();
            let m = a
                .authenticate("W12 restored", "New synthetic pass!", false)
                .unwrap();
            assert_ne!(m.self_member_id, original);
            a.enter(&m.token, &m.self_member_id).unwrap()
        } else {
            a.refuse_w12_receipt_for_test(true).unwrap();
            assert!(a.backup_member_with_receipt(&s.token,pass).is_err());
            assert!(a.current().unwrap().catalog().unwrap().backups.is_empty());
            assert!(a.settings_last_backup(&s.token).unwrap().is_none());
            a.refuse_w12_receipt_for_test(false).unwrap();
            a.refuse_backup_audit_for_test(true).unwrap();
            let stripped = a.backup_member_with_receipt(&s.token, pass).unwrap();
            assert!(a.settings_last_backup(&s.token).unwrap().is_none());
            a.refuse_backup_audit_for_test(false).unwrap();
            let path = a.current().unwrap().path(&stripped, true).unwrap();
            let altered = crate::open(&path, pass, false, false).unwrap();
            altered.execute_batch("DROP TABLE weather_history_event_v1;DROP TABLE weather_context_link_v1;DROP TABLE weather_history_v1;DROP TABLE weather_history_settings_v1;").unwrap();
            drop(altered);
            let backup = a.backup_member_with_receipt(&s.token, pass).unwrap();
            let m = a.leave(&s.token).unwrap();
            assert!(a
                .add_member(&m.token, "Stripped", "restore", &stripped, pass)
                .is_err());
            let m = a
                .add_member(&m.token, "Restored", "restore", &backup, pass)
                .unwrap();
            let id = &m.members.iter().find(|x| x.id != original).unwrap().id;
            a.enter(&m.token, id).unwrap()
        };
        let db = a.current().unwrap().db(&restored.token).unwrap();
        assert!(journal::resolve(db, &link).unwrap().is_none());
        let mut pages = journal::Pages::default();
        let (items, _) = pages
            .page(
                db,
                &restored.token,
                &journal::Query::Links(snapshot),
                None,
                50,
            )
            .unwrap();
        assert!(matches!(
            items.as_slice(),
            [journal::Item::Link {
                stale: true,
                unlinked: false,
                ..
            }]
        ));
        assert_eq!(store::verify(db).unwrap(), 1);
        assert!(!store::journal::enabled(db).unwrap());
        assert_eq!(
            db.query_row(
                "SELECT count(*) FROM weather_history_event_v1 WHERE action_code='restoreDisable'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
            1
        );
        drop(a);
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn w12_activity_start_sleep_end_and_old_view_close() {
        let root = std::env::temp_dir().join(format!("w12-days-{}", crate::id().unwrap()));
        let mut a = crate::Accounts::new(root.clone()).unwrap();
        let m = a
            .authenticate("W12 days", "W12 synthetic only!", true)
            .unwrap();
        let t = a.enter(&m.token, &m.self_member_id).unwrap().token;
        let start =
            json!({"date":"2026-03-07","time":"23:00","offset":-300,"zone":"America/New_York"});
        let end =
            json!({"date":"2026-03-08","time":"07:00","offset":-240,"zone":"America/New_York"});
        let change = |row: Value| json!({"id":crate::id().unwrap(),"operation":crate::id().unwrap(),"expected":0,"action":"create","reason":"","row":row});
        let v = a.current().unwrap();
        v.save_sleep(
            &t,
            serde_json::from_value(change(
                json!({"kind":"night","start":start,"end":end,"note":""}),
            ))
            .unwrap(),
        )
        .unwrap();
        v.save_activity(&t,serde_json::from_value(change(json!({"kind":"walk","intensity":"light","steps":"6012","distance":"3.040","midnights":[-300],"start":start,"end":end,"note":""}))).unwrap()).unwrap();
        let mut owner = runtime::Owner::default();
        let old = owner
            .dispatch_view(&mut a, &t, None, json!("Open"))
            .unwrap();
        let new = owner
            .dispatch_view(&mut a, &t, None, json!("Open"))
            .unwrap();
        assert!(owner
            .dispatch_view(&mut a, &t, old.as_str(), json!("Close"))
            .is_err());
        for (day, kind) in [("2026-03-07", "Activity"), ("2026-03-08", "Sleep")] {
            let page = owner
                .dispatch_view(
                    &mut a,
                    &t,
                    new.as_str(),
                    json!({"Page":{"query":{"Targets":day},"cursor":null,"limit":20}}),
                )
                .unwrap();
            assert_eq!(page[0].as_array().unwrap().len(), 1);
            assert_eq!(page[0][0]["Target"]["kind"], kind);
        }
        drop(a);
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn w12_expected_domain_missing_rejected() {
        let path = std::env::temp_dir().join(format!("w12-proof-{}", crate::id().unwrap()));
        let pass = "W12 synthetic only!";
        drop(crate::open(&path, pass, true, false).unwrap());
        let member = crate::id().unwrap();
        assert!(crate::w12_copy::proof(
            &path,
            pass,
            &member,
            Some("missing-expected-domain"),
            None,
            &|| Ok(())
        )
        .is_err());
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn w12_authorization_linearization_three_barriers() {
        for boundary in 0..=3 {
            let root = std::env::temp_dir().join(format!("w12-owner-{}", crate::id().unwrap()));
            let barrier = crate::AccessBarrier::new();
            let mut a = crate::Accounts::new_with_barrier(root.clone(), barrier.clone()).unwrap();
            let menu = a
                .authenticate("Synthetic owner", "W12 synthetic only!", true)
                .unwrap();
            let t = a.enter(&menu.token, &menu.self_member_id).unwrap().token;
            let mut owner = runtime::Owner::default();
            let tx = a.current().unwrap().db(&t).unwrap();
            let path = tx.path().unwrap().to_owned();
            let decision = owner.run_test(&mut a, &t, boundary, barrier);
            assert_eq!(decision.is_ok(), boundary == 0);
            let db = a.current().ok().and_then(|v| v.db(&t).ok());
            if let Some(db) = db {
                assert_eq!(
                    crate::p4_weather_history::layout(db).unwrap(),
                    boundary != 1
                );
            }
            assert!(std::path::Path::new(&path).is_file());
            assert_eq!(owner.test_committed, boundary != 1);
            drop(a);
            std::fs::remove_dir_all(root).unwrap();
        }
    }
    #[test]
    fn w12_confirm_three_barriers_reopen_committed_only() {
        for boundary in 1..=3 {
            let root = std::env::temp_dir().join(format!("w12-confirm-{}", crate::id().unwrap()));
            let barrier = crate::AccessBarrier::new();
            let mut a = crate::Accounts::new_with_barrier(root.clone(), barrier.clone()).unwrap();
            crate::network_policy::installation::initialize(&root).unwrap();
            let pass = "W12 synthetic only!";
            let m = a.authenticate("W12 confirm", pass, true).unwrap();
            let t = a.enter(&m.token, &m.self_member_id).unwrap().token;
            a.p4_device_settings(&t,Some(serde_json::from_value(json!({"expectedRevision":0,"weatherEnabled":true,
            "autoLocate":false,"notifyAlerts":false,"networkPaused":false,"city":"shenzhen","favorites":["shenzhen"],"refresh":"manual"})).unwrap())).unwrap();
            let mut owner = runtime::Owner::default();
            let mut call = |r| owner.dispatch(&mut a, &t, r);
            call(json!({"Set":{"expected":0,"enabled":true}})).unwrap();
            call(json!({"Activate":{"expected":2}})).unwrap();
            let receipt = call(json!("Receive")).unwrap()[0].clone();
            let p = call(json!({"Prepare":{"receipt":receipt,"targets":[]}})).unwrap()[0].clone();
            owner.intercept_commit(boundary, barrier);
            assert!(owner.dispatch(&mut a, &t, json!({"Confirm":p})).is_err());
            assert_eq!(owner.test_committed, boundary != 1);
            drop(a);
            let mut a = crate::Accounts::new(root.clone()).unwrap();
            let m = a.authenticate("W12 confirm", pass, false).unwrap();
            let t = a.enter(&m.token, &m.self_member_id).unwrap().token;
            assert!(owner.dispatch(&mut a, &t, json!({"Confirm":p})).is_err());
            assert_eq!(
                store::verify(a.current().unwrap().db(&t).unwrap()).unwrap(),
                i64::from(boundary != 1)
            );
            drop(a);
            std::fs::remove_dir_all(root).unwrap();
        }
    }
    #[test]
    fn w12_prepare_cancel_timeout_zero_writes_and_lost_ack_no_replay() {
        let root = std::env::temp_dir().join(format!("w12-commit-{}", crate::id().unwrap()));
        let mut a = crate::Accounts::new(root.clone()).unwrap();
        crate::network_policy::installation::initialize(&root).unwrap();
        let m = a
            .authenticate("Synthetic confirm", "W12 synthetic only!", true)
            .unwrap();
        let t = a.enter(&m.token, &m.self_member_id).unwrap().token;
        let mut owner = runtime::Owner::default();
        a.p4_device_settings(&t,Some(serde_json::from_value(json!({"expectedRevision":0,"weatherEnabled":true,
          "autoLocate":false,"notifyAlerts":false,"networkPaused":false,"city":"shenzhen","favorites":["shenzhen"],"refresh":"manual"})).unwrap())).unwrap();
        let mut call = |r| owner.dispatch(&mut a, &t, r);
        assert!(call(json!("Receive")).is_err());
        call(json!({"Set":{"expected":0,"enabled":true}})).unwrap();
        call(json!({"Activate":{"expected":2}})).unwrap();
        assert!(call(json!({"Receive":{"temperatureC":2}})).is_err());
        let receipt = call(json!("Receive")).unwrap()[0].clone();
        assert!(call(json!({"Prepare":{"receipt":receipt,"targets":[{"kind":"Measurement","id":crate::id().unwrap(),"revision":2,"day":"2026-12-25"}]}})).is_err());
        let preview = json!({"Prepare":{"receipt":receipt,"targets":[]}});
        let p = call(preview.clone()).unwrap()[0].clone();
        call(json!({"Cancel":p})).unwrap();
        assert!(call(json!({"Confirm":p})).is_err());
        let p = call(preview.clone()).unwrap()[0].clone();
        drop(call);
        owner.advance_for_test();
        let mut call = |r| owner.dispatch(&mut a, &t, r);
        assert!(call(json!({"Confirm":p})).is_err());
        let p = call(preview.clone()).unwrap()[0].clone();
        let saved = call(json!({"Confirm":p})).unwrap();
        assert_eq!(saved[1], true);
        assert!(call(json!({"Confirm":p})).is_err());
        assert!(call(preview).is_err());
        assert!(call(json!({"Change":{"Void":{"id":saved[0],"revision":3}}})).is_err());
        call(json!("Close")).unwrap();
        assert!(
            call(json!({"Change":{"Link":{"snapshot":saved[0],"revision":1,"targets":[]}}}))
                .is_err()
        );
        assert_eq!(
            call(json!({"Detail":saved[0]})).unwrap()[0]["temperatureC"],
            0.0
        );
        assert_eq!(
            store::verify(a.current().unwrap().db(&t).unwrap()).unwrap(),
            1
        );
        drop(a);
        std::fs::remove_dir_all(root).unwrap();
    }
}

#[cfg(test)]
mod pressure_tests;
#[cfg(test)]
mod h40_tests;

#[cfg(test)]
mod closeout_tests;

#[cfg(all(test, feature = "sport-workbench-candidate"))]
pub(crate) fn sport_observation(db: &mut rusqlite::Connection, measurement: &str) -> crate::Result<()> {
    let actor = crate::id()?;
    let now = tests::T + 10;
    let mut fact = tests::fixture_at(now).unwrap();
    fact.revision = format!("sport-fixture-{}", crate::id()?);
    let tx = db.transaction().unwrap();
    store::enable(&tx, &actor, now * 1000)?;
    let target = journal::Target {
        kind: journal::Kind::Measurement,
        id: measurement.to_owned(),
        revision: 1,
        day: fact.city_day.clone(),
    };
    store::save_with_links(&tx, &fact, &actor, now * 1000, &[target], || true)?;
    tx.commit().unwrap();
    Ok(())
}

#[cfg(all(test, feature = "sport-workbench-candidate"))]
pub(crate) use closeout_tests::without_transfer;
