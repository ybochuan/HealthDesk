//! Closed native MET Norway Locationforecast/2.0 candidate, not a sender.
//! https://docs.api.met.no/doc/TermsOfService.html (2026-11-05 revision)
//! https://docs.api.met.no/doc/FAQ.html
//! https://docs.api.met.no/doc/License.html
//! https://api.met.no/weatherapi/locationforecast/2.0/documentation
//! No actual contact is inferred, read from an account or fabricated. Candidate
//! review flags are not evidence of authorization. A future native owner must
//! verify a human personally accepted the terms and authorized a reachable
//! public developer contact, and enforce durable per-install/request and global
//! application traffic limits before enabling it. Current shared transport's
//! redirect refusal and identity encoding conflict with MET's requirements;
//! do not bypass them. No socket, key, member data, storage or IPC here.
use crate::{
    error_codes as ec,
    p4_weather::{
        alternative_forecasts::{decode_met, met_public_path, MetForecast, MAX_BODY},
        open_meteo::PublicCity,
    },
    Result,
};
use chrono::{DateTime, Utc};
use std::sync::Arc;

pub(crate) const TERMS_REVISION: &str = "2026-11-05";
const GLOBAL_MIN_INTERVAL: i64 = 3 * 3600; // China, not the Nordic product interval
const MODEL_MAX_AGE: i64 = 6 * 3600; // conservative display, not guaranteed refresh
const DISPLAY_CAP: i64 = 3600; // bundled forecast view only (not current observation/daily)
const RETAIN_CAP: i64 = 86400; // ephemeral typed conditional cache, no history/backup
const MAX_META_AGE: i64 = 86400;
const MAX_ATTEMPT_DURATION: i64 = 120;

/// Narrow candidate contact form: explicitly approved public GitHub Issues
/// URL, as allowed in MET FAQ. No general URLs, email addresses, arbitrary
/// User-Agent, host overrides or user-account contact. Syntax alone cannot
/// prove that the repository is public or accepts issues.
fn public_issue_contact(s: &str) -> bool {
    let Some(tail) = s.strip_prefix("https://github.com/") else {
        return false;
    };
    let mut parts = tail.split('/');
    let (Some(owner), Some(repo), Some("issues"), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    (1..=39).contains(&owner.len())
        && !owner.starts_with('-')
        && !owner.ends_with('-')
        && !owner.contains("--")
        && owner
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        && (1..=100).contains(&repo.len())
        && !matches!(repo, "." | "..")
        && !repo.contains("..")
        && repo
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}
fn supported(t: i64) -> bool {
    (946684800..4102444800).contains(&t)
}

/// Exact reviewed public request descriptor. Not serializable/Debug/Clone,
/// and not a generic header map or transport request. The issue URL is an
/// identification value only, never resolved or contacted by this module.
pub(crate) struct MetPlan {
    owner: Arc<()>,
    serial: u64,
    city: PublicCity,
    requested_at: i64,
    target: String,
    user_agent: String,
    conditional: Option<String>,
}
impl MetPlan {
    /// No runtime approval just because a syntactically valid candidate exists.
    pub(crate) fn prepare(_city: PublicCity) -> Result<Self> {
        crate::require_legacy_weather_access()?;
        Err(ec::AI_PERMISSION_DENIED)
    }
    pub(crate) fn origin(&self) -> &'static str {
        MetForecast::ORIGIN
    }
    pub(crate) fn method(&self) -> &'static str {
        "GET"
    }
    pub(crate) fn target(&self) -> &str {
        &self.target
    }
    pub(crate) fn user_agent(&self) -> &str {
        &self.user_agent
    }
    pub(crate) fn if_modified_since(&self) -> Option<&str> {
        self.conditional.as_deref()
    }
    pub(crate) fn accept(&self) -> &'static str {
        "application/json"
    }
    /// The real MET transport must satisfy both encodings and the redirect
    /// requirement without silently broadening E1c destination authorization.
    pub(crate) fn accept_encoding(&self) -> &'static str {
        "gzip, deflate"
    }
    pub(crate) fn city(&self) -> PublicCity {
        self.city
    }
    pub(crate) const ATTRIBUTION:&'static str =
        "Weather forecast: MET Norway. Public city coordinates: GeoNames (rounded). Displayed original forecast steps without interpolation.";
    pub(crate) const SOURCE_URL: &'static str = "https://www.met.no/";
    pub(crate) const LICENCE_URL: &'static str = MetForecast::LICENCE_URL;
    pub(crate) const GEONAMES_URL: &'static str = "https://www.geonames.org/";
}

/// Future dedicated bounded HTTP parser must validate duplicates, status,
/// framing, header names/CRLF, encoding, peer/TLS and response size BEFORE
/// populating this native metadata. No arbitrary WebView-supplied header map.
pub(crate) struct ResponseMeta<'a> {
    pub(crate) date: Option<&'a str>,
    pub(crate) expires: Option<&'a str>,
    pub(crate) last_modified: Option<&'a str>,
    pub(crate) cache_control: Option<&'a str>,
    pub(crate) vary: Option<&'a str>,
    pub(crate) age: Option<&'a str>,
}
struct Meta {
    date: i64,
    expires: i64,
    policy: CacheDirectives,
    last_modified: Option<(String, i64)>,
}
fn http_date(raw: &str) -> Result<i64> {
    // IMF-fixdate only; keep Last-Modified bytes as supplied after validating
    // exact canonical Gregorian date/day-of-week and GMT, never regenerate.
    if raw.len() != 29 || !raw.is_ascii() {
        return Err(ec::AI_INCOMPATIBLE_RESPONSE);
    }
    let t = DateTime::parse_from_rfc2822(raw).map_err(|_| ec::AI_INCOMPATIBLE_RESPONSE)?;
    if !supported(t.timestamp())
        || t.with_timezone(&Utc)
            .format("%a, %d %b %Y %H:%M:%S GMT")
            .to_string()
            != raw
    {
        return Err(ec::AI_INCOMPATIBLE_RESPONSE);
    }
    Ok(t.timestamp())
}
fn numeric(raw: &str) -> Result<i64> {
    if raw.is_empty() || raw.len() > 6 || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ec::AI_INCOMPATIBLE_RESPONSE);
    }
    let n = raw
        .parse::<i64>()
        .map_err(|_| ec::AI_INCOMPATIBLE_RESPONSE)?;
    if n > MAX_META_AGE {
        return Err(ec::AI_INCOMPATIBLE_RESPONSE);
    }
    Ok(n)
}
#[derive(Default)]
struct CacheDirectives {
    max_age: Option<i64>,
    must_revalidate: bool,
}
impl CacheDirectives {
    fn inherit_stricter(&mut self, old: &Self) {
        self.must_revalidate |= old.must_revalidate;
        self.max_age = match (self.max_age, old.max_age) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
    }
}
fn cache_control(raw: Option<&str>) -> Result<CacheDirectives> {
    let Some(raw) = raw else {
        return Ok(CacheDirectives::default());
    };
    if raw.is_empty() || raw.len() > 256 || !raw.bytes().all(|b| b.is_ascii_graphic() || b == b' ')
    {
        return Err(ec::AI_INCOMPATIBLE_RESPONSE);
    }
    let (mut public, mut revalidate, mut age) = (false, false, None);
    for t in raw.split(',').map(str::trim) {
        if t.eq_ignore_ascii_case("public") && !public {
            public = true;
        } else if t.eq_ignore_ascii_case("must-revalidate") && !revalidate {
            revalidate = true;
        } else if let Some((k, v)) = t.split_once('=') {
            if !k.eq_ignore_ascii_case("max-age") || age.is_some() {
                return Err(ec::AI_INCOMPATIBLE_RESPONSE);
            }
            age = Some(numeric(v)?);
        } else {
            // no-store/no-cache/private/unknown directives cannot be safely
            // retained by this candidate. No retry before the provider allows.
            return Err(ec::AI_INCOMPATIBLE_RESPONSE);
        }
    }
    Ok(CacheDirectives {
        max_age: age,
        must_revalidate: revalidate,
    })
}
fn vary_ok(raw: Option<&str>) -> bool {
    let Some(raw) = raw else {
        return true;
    };
    if raw.is_empty() || raw.len() > 128 || !raw.bytes().all(|b| b.is_ascii_graphic() || b == b' ')
    {
        return false;
    }
    let mut seen = 0u8;
    for t in raw.split(',').map(str::trim) {
        let bit = if t.eq_ignore_ascii_case("accept") {
            1
        } else if t.eq_ignore_ascii_case("accept-encoding") {
            2
        } else if t.eq_ignore_ascii_case("user-agent") {
            4
        } else {
            return false;
        };
        if seen & bit != 0 {
            return false;
        }
        seen |= bit;
    }
    true
}
impl Meta {
    fn http_fresh_until(&self) -> i64 {
        self.policy
            .max_age
            .map_or(self.expires, |age| self.expires.min(self.date + age))
    }
    fn validate(h: ResponseMeta<'_>, received_at: i64) -> Result<Self> {
        let date = http_date(h.date.ok_or(ec::AI_INCOMPATIBLE_RESPONSE)?)?;
        let expires = http_date(h.expires.ok_or(ec::AI_INCOMPATIBLE_RESPONSE)?)?;
        if date > received_at
            || date < received_at - MAX_META_AGE
            || expires <= received_at
            || expires <= date
            || expires > date + MAX_META_AGE
            || !vary_ok(h.vary)
        {
            return Err(ec::AI_INCOMPATIBLE_RESPONSE);
        }
        if let Some(age) = h.age {
            if date + numeric(age)? > received_at {
                return Err(ec::AI_INCOMPATIBLE_RESPONSE);
            }
        }
        let last_modified = if let Some(raw) = h.last_modified {
            let t = http_date(raw)?;
            if t > date {
                return Err(ec::AI_INCOMPATIBLE_RESPONSE);
            }
            Some((raw.to_owned(), t))
        } else {
            None
        };
        let policy = cache_control(h.cache_control)?;
        Ok(Self {
            date,
            expires,
            policy,
            last_modified,
        })
    }
}
struct Cached {
    forecast: MetForecast, // only typed public data, not raw JSON
    meta: Meta,
    checked_at: i64,
}
impl Cached {
    fn retained(&self, now: i64) -> bool {
        (self.forecast.received_at..self.forecast.received_at + RETAIN_CAP).contains(&now)
    }
    fn fresh(&self, now: i64) -> bool {
        self.retained(now)
            && now < self.meta.http_fresh_until()
            && now < self.forecast.received_at + DISPLAY_CAP
            && now < self.forecast.updated_at + MODEL_MAX_AGE
    }
}
pub(crate) struct View<'a> {
    pub(crate) forecast: &'a MetForecast,
    /// Last HTTP check (can be 304). Never displayed as a model issuance.
    pub(crate) last_checked_at: i64,
    pub(crate) fresh: bool,
}
struct Pending {
    serial: u64,
    requested_at: i64,
}
/// Single city, one reviewed identity, one process-local candidate cache.
/// Not durable, not shared, not proof of rate-limit compliance across restart,
/// multiple clients or app installations. Do not enable actual outbound owner
/// until durable cooldown/attempt high-water, global-rate policy and transport
/// ToS conflict are addressed. A new object is NOT permission to fetch again.
pub(crate) struct MetState {
    owner: Arc<()>,
    city: PublicCity,
    user_agent: String,
    serial: u64,
    high_water: Option<i64>,
    pending: Option<Pending>,
    cached: Option<Cached>,
    next_request_at: Option<i64>,
    blocked: bool,
}
impl MetState {
    /// Draft only. Native human terms/contact review receipt is a separate
    /// requirement, never a WebView assertion or automated acceptance.
    pub(crate) fn reviewed(
        city: PublicCity,
        terms_revision: &str,
        human_accepted: bool,
        reachable_public_contact: bool,
        contact: Option<&str>,
    ) -> Result<Self> {
        if terms_revision != TERMS_REVISION || !human_accepted || !reachable_public_contact {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        let contact = contact
            .filter(|s| public_issue_contact(s))
            .ok_or(ec::AI_PERMISSION_DENIED)?;
        Ok(Self {
            owner: Arc::new(()),
            city,
            user_agent: format!("HealthDesk/{} {contact}", env!("CARGO_PKG_VERSION")),
            serial: 0,
            high_water: None,
            pending: None,
            cached: None,
            next_request_at: None,
            blocked: false,
        })
    }
    fn clock(&mut self, now: i64) -> Result<()> {
        if !supported(now) || self.high_water.is_some_and(|h| now < h) {
            self.blocked = true;
            self.pending = None;
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        self.high_water = Some(now);
        Ok(())
    }
    fn exact(&self, p: &MetPlan) -> Result<()> {
        if !Arc::ptr_eq(&self.owner, &p.owner)
            || p.city != self.city
            || p.user_agent != self.user_agent
            || p.target != met_public_path(self.city)
            || !self
                .pending
                .as_ref()
                .is_some_and(|x| x.serial == p.serial && x.requested_at == p.requested_at)
        {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        Ok(())
    }
    /// Move-only candidate ticket. Blocks repeated preparation while pending,
    /// before provider expiry/min interval, and indefinitely on unclassified
    /// response/failure. Native durable permission remains absent.
    pub(crate) fn begin_candidate(&mut self, now: i64) -> Result<MetPlan> {
        self.clock(now)?;
        if self.blocked || self.pending.is_some() || self.next_request_at.is_some_and(|t| now < t) {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        if self.cached.as_ref().is_some_and(|c| !c.retained(now)) {
            self.cached = None;
        }
        let conditional = self
            .cached
            .as_ref()
            .and_then(|c| c.meta.last_modified.as_ref().map(|(s, _)| s.clone()));
        let Some(serial) = self.serial.checked_add(1) else {
            self.blocked = true;
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        };
        self.serial = serial;
        self.pending = Some(Pending {
            serial,
            requested_at: now,
        });
        Ok(MetPlan {
            owner: Arc::clone(&self.owner),
            serial,
            city: self.city,
            requested_at: now,
            target: met_public_path(self.city),
            user_agent: self.user_agent.clone(),
            conditional,
        })
    }
    pub(crate) fn next_request_at(&self) -> Option<i64> {
        if self.blocked || self.pending.is_some() {
            None
        } else {
            self.next_request_at
        }
    }
    pub(crate) fn accept(
        &mut self,
        plan: MetPlan,
        status: u16,
        headers: ResponseMeta<'_>,
        body: &[u8],
        received_at: i64,
    ) -> Result<()> {
        // Foreign ticket cannot consume or poison the current one.
        self.exact(&plan)?;
        self.pending = None;
        // Pessimistic until all checks finish. Unknown response never grants a retry.
        self.blocked = true;
        self.clock(received_at)?;
        if !(plan.requested_at..=plan.requested_at + MAX_ATTEMPT_DURATION).contains(&received_at) {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        match status {
            200 | 304 => {}
            429 => return Err(ec::AI_RATE_LIMITED),
            _ => return Err(ec::AI_REQUEST_REJECTED),
        }
        let mut meta = Meta::validate(headers, received_at)?;
        let next = (received_at + GLOBAL_MIN_INTERVAL).max(meta.expires);
        if status == 200 {
            if body.is_empty() || body.len() > MAX_BODY {
                return Err(ec::AI_INCOMPATIBLE_RESPONSE);
            }
            let forecast = decode_met(self.city, body, received_at)
                .map_err(|_| ec::AI_INCOMPATIBLE_RESPONSE)?;
            if forecast.updated_at > meta.date
                || meta
                    .last_modified
                    .as_ref()
                    .is_some_and(|(_, t)| forecast.updated_at > *t)
            {
                return Err(ec::AI_INCOMPATIBLE_RESPONSE);
            }
            self.cached = Some(Cached {
                forecast,
                meta,
                checked_at: received_at,
            });
        } else {
            // 304 only for the exact cached representation/validator and no
            // body. Never replace forecast updated_at/received_at or reset
            // original display/retention TTL using this new HTTP check time.
            let cache = self.cached.as_mut().ok_or(ec::AI_INCOMPATIBLE_RESPONSE)?;
            let validator = cache
                .meta
                .last_modified
                .as_ref()
                .ok_or(ec::AI_INCOMPATIBLE_RESPONSE)?;
            if !body.is_empty()
                || !cache.retained(received_at)
                || plan.conditional.as_deref() != Some(validator.0.as_str())
                || meta.last_modified.as_ref().is_some_and(|v| v != validator)
                || meta.date < cache.meta.date
                || meta.date < validator.1
            {
                return Err(ec::AI_INCOMPATIBLE_RESPONSE);
            }
            if meta.last_modified.is_none() {
                meta.last_modified = Some(validator.clone());
            }
            // A 304 without Cache-Control does not discard the previous
            // policy; conservatively carry the stricter known restrictions.
            meta.policy.inherit_stricter(&cache.meta.policy);
            cache.meta = meta;
            cache.checked_at = received_at;
        }
        self.next_request_at = Some(next);
        self.blocked = false;
        Ok(())
    }
    pub(crate) fn view(&mut self, now: i64) -> Result<Option<View<'_>>> {
        self.clock(now)?;
        if self.cached.as_ref().is_some_and(|c| !c.retained(now)) {
            self.cached = None;
        }
        if self.blocked {
            return Ok(None);
        }
        Ok(self
            .cached
            .as_ref()
            .filter(|c| !c.meta.policy.must_revalidate || now < c.meta.http_fresh_until())
            .map(|c| View {
                forecast: &c.forecast,
                last_checked_at: c.checked_at,
                fresh: c.fresh(now),
            }))
    }
    pub(crate) fn cancel(&mut self, plan: MetPlan) -> Result<()> {
        self.exact(&plan)?;
        self.pending = None;
        self.blocked = true;
        Ok(())
    }
    /// Losing the typed body does not erase cooldown/unknown attempted state.
    pub(crate) fn discard_cached(&mut self) {
        self.cached = None;
        if self.pending.take().is_some() {
            self.blocked = true;
        }
    }
}

#[cfg(test)]
#[path = "met_norway/tests.rs"]
mod tests;
