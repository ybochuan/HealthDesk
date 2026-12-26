//! W-S0-B: an intentionally unregistered native wire-v1 contract. No transport,
//! IPC, background jobs, durable state or W12 receipt constructor. Only the
//! isolated test harness supplies a synthetic first-party consent and rule.
use chrono::DateTime;
use serde::{Deserialize, Deserializer, Serialize};
use sha2::{Digest, Sha256};
use std::sync::Arc;

pub(crate) enum FirstPartyRoute {
    Capabilities,
    Query,
}
impl FirstPartyRoute {
    // A typed service identity, not a caller-supplied host. The production
    // origin is deliberately NOT configured. No network clients live here.
    pub(crate) fn method_path(&self) -> (&'static str, &'static str) {
        match self {
            Self::Capabilities => ("GET", "/v1/weather/capabilities"),
            Self::Query => ("POST", "/v1/weather/query"),
        }
    }
}

const REQUEST_LIMIT: usize = 4 * 1024;
const CURRENT_LIMIT: usize = 64 * 1024;
const MAX_PERMIT_MS: u64 = 60_000;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Provider {
    OpenMeteo,
    Qweather,
    VisualCrossing,
    MetNorway,
    Weatherapi,
}
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(super) enum City {
    Shenzhen,
    Beijing,
}
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(super) enum Product {
    Current,
    Hourly24,
    Daily7,
    AirCurrent,
    Forecast3,
}
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
enum Purpose {
    PublicWeatherDisplay,
    PublicWeatherHistoryLookup,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Query {
    schema_version: u8,
    request_id: String,
    provider_id: Provider,
    city_id: City,
    product: Product,
    purpose: Purpose,
    policy_revision: String,
}

fn token(s: &str) -> bool {
    (1..=96).contains(&s.len())
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
}
fn parse<T: serde::de::DeserializeOwned>(raw: &[u8], limit: usize) -> Result<T, Failure> {
    if raw.len() > limit {
        return Err(Failure::Invalid);
    }
    serde_json::from_slice(raw).map_err(|_| Failure::Invalid)
}
fn digest<T: Serialize>(item: &T) -> Result<[u8; 32], Failure> {
    Ok(Sha256::digest(serde_json::to_vec(item).map_err(|_| Failure::Invalid)?).into())
}
impl Query {
    fn decode(raw: &[u8]) -> Result<Self, Failure> {
        let q: Self = parse(raw, REQUEST_LIMIT)?;
        if q.schema_version != 1 || !token(&q.request_id) || !token(&q.policy_revision) {
            return Err(Failure::Invalid);
        }
        if q.product != Product::Current || q.purpose != Purpose::PublicWeatherDisplay {
            return Err(Failure::Denied);
        }
        Ok(q)
    }
}

// Required-but-nullable members must not become missing. Preserve null vs
// numeric zero; serde's default Option would accept a missing field.
fn nullable<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<T>, D::Error> {
    Option::<T>::deserialize(d)
}
// Optional retryAt means absent or a time string; explicit null is not a time.
fn present_string<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    String::deserialize(d).map(Some)
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum OkStatus {
    Ok,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum ErrStatus {
    Error,
}
#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
enum SourceKind {
    Observation,
}
#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum CacheState {
    Miss,
    Hit,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Source {
    kind: SourceKind,
    timezone: String,
    source_at: String,
    received_at: String,
    expires_at: String,
    freshness_rule: String,
    attribution: String,
    license_revision: String,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Values {
    #[serde(deserialize_with = "nullable")]
    temperature_c: Option<f64>,
    #[serde(deserialize_with = "nullable")]
    relative_humidity_pct: Option<f64>,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Success {
    schema_version: u8,
    request_id: String,
    status: OkStatus,
    provider_id: Provider,
    city_id: City,
    product: Product,
    policy_revision: String,
    result_id: String,
    source: Source,
    cache_state: CacheState,
    values: Values,
}
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub(crate) enum ServiceError {
    #[serde(rename = "weather_service_disabled")]
    Disabled,
    #[serde(rename = "weather_service_contract_invalid")]
    ContractInvalid,
    #[serde(rename = "weather_service_permission_revoked")]
    PermissionRevoked,
    #[serde(rename = "weather_service_license_pending")]
    LicensePending,
    #[serde(rename = "weather_service_rate_limited")]
    RateLimited,
    #[serde(rename = "weather_service_quota_exhausted")]
    QuotaExhausted,
    #[serde(rename = "weather_service_source_unavailable")]
    SourceUnavailable,
    #[serde(rename = "weather_service_circuit_open")]
    CircuitOpen,
    #[serde(rename = "weather_service_expired")]
    Expired,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ErrorWire {
    schema_version: u8,
    #[serde(deserialize_with = "nullable")]
    request_id: Option<String>,
    status: ErrStatus,
    code: ServiceError,
    #[serde(default, deserialize_with = "present_string")]
    retry_at: Option<String>,
}
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Failure {
    Invalid,
    Denied,
    Expired,
    Service(ServiceError, Option<i64>),
}

fn instant(s: &str) -> Result<i64, Failure> {
    // Contract timestamps are UTC. Disallow normalized offsets, leap seconds,
    // impossible dates and fractions that lose precision under the ms clock.
    let b = s.as_bytes();
    if !(b.len() == 20 || (22..=24).contains(&b.len()))
        || b.last() != Some(&b'Z')
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
        || b[17] > b'5'
        || (b.len() > 20 && (b[19] != b'.' || !b[20..b.len() - 1].iter().all(u8::is_ascii_digit)))
        || ![0, 1, 2, 3, 5, 6, 8, 9, 11, 12, 14, 15, 17, 18]
            .into_iter()
            .all(|i| b[i].is_ascii_digit())
    {
        return Err(Failure::Invalid);
    }
    DateTime::parse_from_rfc3339(s)
        .map(|v| v.timestamp_millis())
        .map_err(|_| Failure::Invalid)
}

struct Rule {
    policy: &'static str,
    license: &'static str,
    freshness: &'static str,
    attribution: &'static str,
    timezone: &'static str,
    provider: Provider,
    city: City,
    ttl_ms: i64,
    observation_lifetime_ms: i64,
    lease_until: i64,
    cache_allowed: bool,
}
struct Consent {
    rule: Rule,
    query_hash: [u8; 32],
    wall: i64,
    mono: u64,
}
// Rotating a local generation prevents re-entry A→B→A. This type does not
// serialize session information or expose a grant mint to UI or production.
#[derive(Default)]
pub(crate) struct Client {
    generation: Arc<()>,
    pending_grant: Option<Consent>,
}
pub(crate) struct Pending {
    generation: Arc<()>,
    consent: Consent,
    query: Query,
    sent_wall: i64,
    sent_mono: u64,
}
impl Pending {
    pub(crate) fn request_digest(&self) -> [u8; 32] {
        self.consent.query_hash
    }
}
#[derive(Debug)]
pub(crate) struct Display {
    pub(crate) temperature_c: Option<f64>,
    pub(crate) humidity_pct: Option<f64>,
    pub(crate) attribution: String,
    pub(crate) source_at_ms: i64,
    pub(crate) received_at_ms: i64,
    pub(crate) expires_at_ms: i64,
    pub(crate) timezone: String,
    pub(crate) license_revision: String,
    pub(crate) cache_state: CacheState,
    // Digest of verified public facts, not transport IDs/cache-state. It is not
    // a W12 source key, authentication proof or member archive permission.
    pub(crate) content_digest: [u8; 32],
}
impl Consent {
    fn check(&self, now: i64, mono: u64) -> Result<(), Failure> {
        let since = now
            .checked_sub(self.wall)
            .and_then(|ms| u64::try_from(ms).ok());
        let steady = mono.checked_sub(self.mono);
        if !since.is_some_and(|v| v < MAX_PERMIT_MS)
            || !steady.is_some_and(|v| v < MAX_PERMIT_MS)
            || now >= self.rule.lease_until
        {
            return Err(Failure::Expired);
        }
        Ok(())
    }
}
impl Client {
    // Only a native owner may later mint a grant following explicit first-party
    // consent, current session generation and independent reviewed capability
    // checks. No existing direct-provider grant/key imports into this module.
    #[cfg(test)]
    pub(crate) fn fixture(raw: &[u8], wall: i64, mono: u64) -> Result<Self, Failure> {
        let q = Query::decode(raw)?;
        let rule = Rule {
            policy: "fixture-r1",
            license: "fixture-license-r1",
            freshness: "fixture-current-900s",
            attribution: "Fixture provider",
            timezone: "Asia/Shanghai",
            provider: Provider::VisualCrossing,
            city: City::Shenzhen,
            ttl_ms: 900_000,
            observation_lifetime_ms: 1_800_000,
            lease_until: wall.checked_add(3_600_000).ok_or(Failure::Invalid)?,
            cache_allowed: true,
        };
        if rule.policy != q.policy_revision
            || rule.provider != q.provider_id
            || rule.city != q.city_id
        {
            return Err(Failure::Denied);
        }
        Ok(Self {
            generation: Arc::new(()),
            pending_grant: Some(Consent {
                rule,
                query_hash: digest(&q)?,
                wall,
                mono,
            }),
        })
    }
    #[cfg(test)]
    pub(crate) fn valid_unbound_error(raw: &[u8]) -> bool {
        parse::<ErrorWire>(raw, CURRENT_LIMIT)
            .and_then(ErrorWire::checked)
            .is_ok_and(|(id, code, _)| id.is_none() && code == ServiceError::ContractInvalid)
    }
    pub(crate) fn revoke(&mut self) {
        self.generation = Arc::new(());
        self.pending_grant = None;
    }
    pub(crate) fn prepare(&mut self, raw: &[u8], wall: i64, mono: u64) -> Result<Pending, Failure> {
        let q = Query::decode(raw)?;
        let c = self.pending_grant.as_ref().ok_or(Failure::Denied)?;
        c.check(wall, mono)?;
        if digest(&q)? != c.query_hash {
            return Err(Failure::Denied);
        }
        let c = self.pending_grant.take().ok_or(Failure::Denied)?;
        Ok(Pending {
            generation: Arc::clone(&self.generation),
            consent: c,
            query: q,
            sent_wall: wall,
            sent_mono: mono,
        })
    }
    pub(crate) fn complete(
        &self,
        p: Pending,
        raw: &[u8],
        wall: i64,
        mono: u64,
    ) -> Result<Display, Failure> {
        // Consuming the private, non-Clone token prevents a second delivery.
        // The integration owner must run this and publish inside its existing
        // revocation barrier; a Display is not independently replayable authority.
        if !Arc::ptr_eq(&self.generation, &p.generation) {
            return Err(Failure::Denied);
        }
        p.consent.check(wall, mono)?;
        if wall < p.sent_wall || mono < p.sent_mono {
            return Err(Failure::Expired);
        }
        // Prevent a slowly advancing wall clock from extending a near-expired
        // source after the request started. Conservative, never extends a TTL.
        let elapsed = i64::try_from(mono - p.sent_mono).map_err(|_| Failure::Expired)?;
        let effective_now = wall.max(p.sent_wall.checked_add(elapsed).ok_or(Failure::Expired)?);
        if effective_now >= p.consent.rule.lease_until {
            return Err(Failure::Expired);
        }
        if raw.len() > CURRENT_LIMIT {
            return Err(Failure::Invalid);
        }
        // Parse from original bytes into typed serde structs; no Value/flatten
        // intermediate that discards duplicate members (including nested ones).
        if let Ok(ok) = parse::<Success>(raw, CURRENT_LIMIT) {
            return ok.display(&p.query, &p.consent.rule, wall, effective_now);
        }
        let e: ErrorWire = parse(raw, CURRENT_LIMIT)?;
        let (id, code, retry) = e.checked()?;
        if id.as_deref() != Some(&p.query.request_id) {
            return Err(Failure::Invalid);
        }
        Err(Failure::Service(code, retry))
    }
}
impl ErrorWire {
    fn checked(self) -> Result<(Option<String>, ServiceError, Option<i64>), Failure> {
        if self.schema_version != 1
            || self
                .request_id
                .as_deref()
                .map_or(self.code != ServiceError::ContractInvalid, |v| !token(v))
        {
            return Err(Failure::Invalid);
        }
        let _ = self.status;
        Ok((
            self.request_id,
            self.code,
            self.retry_at.as_deref().map(instant).transpose()?,
        ))
    }
}
impl Success {
    fn display(
        self,
        q: &Query,
        r: &Rule,
        wall: i64,
        effective_now: i64,
    ) -> Result<Display, Failure> {
        if self.schema_version != 1
            || self.request_id != q.request_id
            || self.provider_id != q.provider_id
            || self.city_id != q.city_id
            || self.product != q.product
            || self.policy_revision != q.policy_revision
            || !token(&self.result_id)
            || r.policy != self.policy_revision
            || r.provider != self.provider_id
            || r.city != self.city_id
            || self.cache_state == CacheState::Hit && !r.cache_allowed
        {
            return Err(Failure::Invalid);
        }
        let s = &self.source;
        if s.timezone != r.timezone
            || s.freshness_rule != r.freshness
            || s.license_revision != r.license
            || s.attribution != r.attribution
        {
            return Err(Failure::Invalid);
        }
        let at = instant(&s.source_at)?;
        let received = instant(&s.received_at)?;
        let expires = instant(&s.expires_at)?;
        let ttl_limit = received.checked_add(r.ttl_ms).ok_or(Failure::Invalid)?;
        let source_limit = at
            .checked_add(r.observation_lifetime_ms)
            .ok_or(Failure::Invalid)?;
        if at > received
            || received > wall
            || expires <= received
            || expires > ttl_limit.min(source_limit).min(r.lease_until)
        {
            return Err(Failure::Invalid);
        }
        if effective_now >= expires {
            return Err(Failure::Expired);
        }
        let normalized = |v: f64| if v == 0.0 { 0.0 } else { v };
        let t = self.values.temperature_c.map(normalized);
        let h = self.values.relative_humidity_pct.map(normalized);
        if (t.is_none() && h.is_none())
            || t.is_some_and(|x| !(-150.0..=150.0).contains(&x))
            || h.is_some_and(|x| !(0.0..=100.0).contains(&x))
        {
            return Err(Failure::Invalid);
        }
        let content_digest = digest(&(
            "healthdesk.weather.display.v1",
            self.provider_id,
            self.city_id,
            self.product,
            &self.policy_revision,
            (
                s.kind,
                &s.timezone,
                at,
                received,
                expires,
                &s.freshness_rule,
                &s.attribution,
                &s.license_revision,
            ),
            t,
            h,
        ))?;
        Ok(Display {
            temperature_c: t,
            humidity_pct: h,
            source_at_ms: at,
            received_at_ms: received,
            expires_at_ms: expires,
            attribution: self.source.attribution,
            timezone: self.source.timezone,
            license_revision: self.source.license_revision,
            cache_state: self.cache_state,
            content_digest,
        })
    }
}
