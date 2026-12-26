//! Debug-only explicit commercial public-city request owner. A prepared ticket freezes one
//! product of one selected provider, exact authority, configured credential and device choice.
//! No automatic refresh, fallback, cache, health data, or request retry.
use crate::{
    accounts::AccountNetworkAuthority,
    error_codes as ec,
    network_policy::{
        endpoint::{
            qweather::{CurrentResult, Product, QWeatherPlan},
            weatherapi::WeatherApiPlan,
        },
        grants::{decide, Binding, PauseGate, PolicySnapshot, Purpose, RequestStamp, Target},
        jobs::{Job, JobIssuer, State},
        transport::CancelHandle,
    },
    p4_device_settings::{self, City},
    p4_weather::{
        alternative_forecasts::{ForecastPoint, WeatherApiForecast},
        open_meteo::PublicCity,
        qweather_products::{Payload as QPayload, Projection},
        qweather_v1,
        qweather_wire::DedicatedHost,
    },
    p4_weather_credentials::{SavedWeatherCredential, WeatherCredentialProvider},
    p4_weather_providers::{
        self,
        quota::{self, QuotaActivation, QuotaError, QuotaStatus},
        Provider,
    },
    Accounts, Result,
};
use serde_json::{json, Value};
use std::{
    sync::{Arc, Mutex, MutexGuard},
    time::{Duration, Instant},
};

const TTL: Duration = Duration::from_secs(120);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CommercialProduct {
    Current,
    Hourly24,
    Daily7,
    AirCurrent,
    Forecast3,
}
impl CommercialProduct {
    const ALL: [Self; 5] = [
        Self::Current,
        Self::Hourly24,
        Self::Daily7,
        Self::AirCurrent,
        Self::Forecast3,
    ];
    fn id(self) -> &'static str {
        match self {
            Self::Current => "current",
            Self::Hourly24 => "hourly24",
            Self::Daily7 => "daily7",
            Self::AirCurrent => "airCurrent",
            Self::Forecast3 => "forecast3",
        }
    }
    fn source(self) -> WeatherCredentialProvider {
        match self {
            Self::Forecast3 => WeatherCredentialProvider::Weatherapi,
            _ => WeatherCredentialProvider::Qweather,
        }
    }
    fn compiled(self) -> bool {
        match self {
            Self::Current => cfg!(all(
                windows,
                debug_assertions,
                feature = "p4-weather-commercial-live-candidate"
            )),
            Self::Hourly24 | Self::Daily7 | Self::AirCurrent => cfg!(all(
                windows,
                debug_assertions,
                feature = "p4-weather-qweather-extended-candidate"
            )),
            Self::Forecast3 => cfg!(all(
                windows,
                debug_assertions,
                feature = "p4-weatherapi-live-candidate"
            )),
        }
    }
    fn enabled(self) -> bool {
        self.compiled()
            || (cfg!(test)
                && match self {
                    // Preserve baseline synthetic current-only tests in default test builds;
                    // a feature-specific test build still enforces the exact selected feature set.
                    Self::Current => cfg!(all(
                        debug_assertions,
                        any(
                            feature = "p4-weather-commercial-live-candidate",
                            not(feature = "p4-weatherapi-live-candidate")
                        )
                    )),
                    Self::Hourly24 | Self::Daily7 | Self::AirCurrent => cfg!(all(
                        debug_assertions,
                        feature = "p4-weather-qweather-extended-candidate"
                    )),
                    Self::Forecast3 => cfg!(all(
                        debug_assertions,
                        feature = "p4-weatherapi-live-candidate"
                    )),
                })
    }
    fn select(provider: WeatherCredentialProvider, requested: Option<&str>) -> Result<Self> {
        let product = match requested {
            Some(id) => Self::ALL
                .into_iter()
                .find(|p| p.id() == id)
                .ok_or(ec::INPUT_INVALID)?,
            None if provider == WeatherCredentialProvider::Qweather => Self::Current,
            None => return Err(ec::AI_PERMISSION_DENIED),
        };
        if provider != product.source() || !product.enabled() {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        Ok(product)
    }
    fn qweather_product(self) -> Result<Product> {
        Ok(match self {
            Self::Current => Product::Current,
            Self::Hourly24 => Product::Hourly24,
            Self::Daily7 => Product::Daily7,
            Self::AirCurrent => Product::Air,
            _ => return Err(ec::AI_PERMISSION_DENIED),
        })
    }
    fn extended_product(self) -> Result<qweather_v1::Product> {
        Ok(match self {
            Self::Hourly24 => qweather_v1::Product::Hourly24,
            Self::Daily7 => qweather_v1::Product::Daily7,
            Self::AirCurrent => qweather_v1::Product::AirCurrent,
            _ => return Err(ec::AI_AUTHORIZATION_CHANGED),
        })
    }
}
fn available_for(provider: WeatherCredentialProvider) -> bool {
    CommercialProduct::ALL
        .into_iter()
        .any(|p| p.source() == provider && p.enabled())
}
fn quota_provider(provider: WeatherCredentialProvider) -> Provider {
    match provider {
        WeatherCredentialProvider::Qweather => Provider::Qweather,
        WeatherCredentialProvider::Weatherapi => Provider::Weatherapi,
    }
}
/// One sealed plan, never a batch, URL or renderer-provided credential.
enum Plan {
    Current(QWeatherPlan),
    Extended(QWeatherPlan),
    Forecast3(WeatherApiPlan),
}
impl Plan {
    fn prepare(product: CommercialProduct, c: &SavedWeatherCredential, city: City) -> Result<Self> {
        crate::require_legacy_weather_access()?;
        if product.source() != c.provider || !product.enabled() {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        match product {
            CommercialProduct::Forecast3 => {
                if c.host != "api.weatherapi.com" {
                    return Err(ec::AI_AUTHORIZATION_CHANGED);
                }
                #[cfg(test)]
                let p = WeatherApiPlan::candidate(public(city))?;
                #[cfg(not(test))]
                let p = WeatherApiPlan::prepare(public(city))?;
                Ok(Self::Forecast3(p))
            }
            _ => {
                let host = DedicatedHost::parse(&c.host).map_err(|_| ec::INPUT_INVALID)?;
                let p = product.qweather_product()?;
                if product == CommercialProduct::Current {
                    Ok(Self::Current(QWeatherPlan::prepare(
                        &host,
                        public(city),
                        p,
                    )?))
                } else {
                    Ok(Self::Extended(QWeatherPlan::prepare_extended(
                        &host,
                        public(city),
                        p,
                    )?))
                }
            }
        }
    }
    fn origin(&self) -> &str {
        match self {
            Self::Current(p) | Self::Extended(p) => p.origin(),
            Self::Forecast3(p) => p.origin(),
        }
    }
    fn stamp(&self, b: &Binding, task: u128, expires: Instant) -> Result<RequestStamp> {
        match self {
            Self::Current(p) | Self::Extended(p) => p.stamp(b, task, expires),
            Self::Forecast3(p) => p.stamp(b, task, expires),
        }
    }
}
enum CommercialData {
    Current(CurrentResult),
    Extended(Projection),
    Forecast3(WeatherApiForecast),
}
/// Retain both absolute wall freshness and its independently bounded monotonic lifetime;
/// an OS time rollback or delayed asynchronous invocation must not revive cached output.
struct Freshness {
    observed_ms: i64,
    expires_ms: i64,
    deadline: Instant,
}
impl Freshness {
    fn at(received: i64, expires: i64) -> Result<Self> {
        let observed_ms = chrono::Utc::now().timestamp_millis();
        let expires_ms = expires
            .checked_mul(1000)
            .ok_or(ec::AI_INCOMPATIBLE_RESPONSE)?;
        if !(946684800..4102444800).contains(&received)
            || !(946684800..4102444800).contains(&expires)
            || received.checked_mul(1000).is_none_or(|t| t > observed_ms)
            || expires_ms <= observed_ms
        {
            return Err(ec::AI_INCOMPATIBLE_RESPONSE);
        }
        let remaining = u64::try_from(
            expires_ms
                .checked_sub(observed_ms)
                .ok_or(ec::AI_INCOMPATIBLE_RESPONSE)?,
        )
        .map_err(|_| ec::AI_INCOMPATIBLE_RESPONSE)?;
        let deadline = Instant::now()
            .checked_add(Duration::from_millis(remaining))
            .ok_or(ec::AI_INCOMPATIBLE_RESPONSE)?;
        Ok(Self {
            observed_ms,
            expires_ms,
            deadline,
        })
    }
    fn check(&self) -> Result<()> {
        let now = chrono::Utc::now().timestamp_millis();
        if !(self.observed_ms..self.expires_ms).contains(&now) || Instant::now() >= self.deadline {
            return Err(ec::AI_INCOMPATIBLE_RESPONSE);
        }
        Ok(())
    }
}
fn forecast_point(p: &ForecastPoint, code: Option<u16>) -> Value {
    json!({"temperatureC":p.temp_c,"feelsLikeC":p.feels_like_c,"humidityPct":p.humidity_pct,"windKmh":p.wind_m_s.map(|x|x*3.6),"conditionCode":code})
}
fn lock<T>(m: &Mutex<T>) -> Result<MutexGuard<'_, T>> {
    m.lock().map_err(|_| ec::STORAGE_FAILED)
}
fn public(city: City) -> PublicCity {
    match city {
        City::Shenzhen => PublicCity::Shenzhen,
        City::Beijing => PublicCity::Beijing,
    }
}
fn quota_error(e: QuotaError) -> &'static str {
    match e {
        QuotaError::DayLimit | QuotaError::MonthLimit => ec::AI_RATE_LIMITED,
        QuotaError::Revoked | QuotaError::ClockRollback => ec::AI_AUTHORIZATION_CHANGED,
        QuotaError::Expired => ec::AI_TIMEOUT,
        QuotaError::UnsupportedProvider => ec::AI_PERMISSION_DENIED,
        QuotaError::Unavailable => ec::STORAGE_FAILED,
    }
}
fn quota_json(day: u32, month: u32) -> Value {
    json!({"used24h":day,"limit24h":120,"used31d":month,"limit31d":3600})
}
fn quota_view(s: QuotaStatus) -> Value {
    quota_json(s.used_24h, s.used_31d)
}
fn get_ready(root: &std::path::Path) -> Result<QuotaStatus> {
    let s = quota::status(root).map_err(quota_error)?;
    if s.activation != QuotaActivation::Ready {
        return Err(ec::AI_PERMISSION_DENIED);
    }
    Ok(s)
}
fn selection(
    a: &mut Accounts,
    auth: &AccountNetworkAuthority,
    rev: u64,
    provider_rev: u64,
    guard: &dyn Fn() -> Result<()>,
) -> Result<(City, WeatherCredentialProvider)> {
    guard()?;
    let root = a.network_root().to_owned();
    let ((city, current), (provider, p_rev)) = a.with_network_account(auth, |_, _, g| {
        let fresh = || {
            guard()?;
            g.check()
        };
        Ok((
            p4_device_settings::commercial_weather_policy(&root, fresh)?,
            p4_weather_providers::commercial_policy(&root, fresh)?,
        ))
    })?;
    if !available_for(provider) {
        return Err(ec::AI_PERMISSION_DENIED);
    }
    if current != rev || p_rev != provider_rev {
        return Err(ec::RECORD_REVISION_CONFLICT);
    }
    guard()?;
    Ok((city, provider))
}
fn credential(
    a: &mut Accounts,
    auth: &AccountNetworkAuthority,
    token: &str,
    provider: WeatherCredentialProvider,
    guard: &dyn Fn() -> Result<()>,
) -> Result<SavedWeatherCredential> {
    guard()?;
    // Read the revision from native current metadata, not a renderer-supplied endpoint or Key.
    let profile = a.p4_weather_credential(token, provider)?;
    let data = a.saved_weather_credential(auth, provider, profile.revision())?;
    guard()?;
    Ok(data)
}
struct Scope {
    ticket: String,
    token: String,
    auth: AccountNetworkAuthority,
    city: City,
    stamp: RequestStamp,
    product: CommercialProduct,
    plan: Plan,
    cancel: CancelHandle,
}
impl Scope {
    fn check(
        &self,
        a: &mut Accounts,
        token: &str,
        guard: &dyn Fn() -> Result<()>,
    ) -> Result<Instant> {
        guard()?;
        if token != self.token {
            return Err(ec::SESSION_LOCKED);
        }
        if Instant::now() >= self.stamp.expires_at {
            return Err(ec::AI_TIMEOUT);
        }
        let deadline = a.weather_credential_current(
            &self.auth,
            self.product.source(),
            self.city,
            &self.stamp,
            guard,
        )?;
        guard()?;
        Ok(deadline.min(self.stamp.expires_at))
    }
    fn snapshot(&self, deadline: Instant) -> PolicySnapshot {
        PolicySnapshot {
            now: Instant::now(),
            pause: PauseGate::from_native_revision(false, self.stamp.binding.device_epoch),
            enabled: true,
            binding: Some(self.stamp.binding.clone()),
            confirmed: Some(self.stamp.clone()),
            authority_expires_at: Some(deadline),
            os_location_allowed: false,
        }
    }
    fn preview(&self, s: QuotaStatus) -> Result<Value> {
        let (lat, lon) = public(self.city).rounded_hundredths();
        let b = &self.stamp.binding;
        let seconds = self
            .stamp
            .expires_at
            .saturating_duration_since(Instant::now())
            .as_secs()
            .min(120);
        if seconds == 0 {
            return Err(ec::AI_TIMEOUT);
        }
        Ok(
            json!({"ticket":self.ticket,"provider":self.product.source().id(),"city":self.city,"revision":b.device_epoch,
            "providerRevision":b.consent_revision,"credentialRevision":b.endpoint_revision,"keyRevision":b.secret_revision,
            "recipient":self.plan.origin(),"latitude":f64::from(lat)/100.0,"longitude":f64::from(lon)/100.0,
            "products":[self.product.id()],"requests":1,"quotaState":"ready","quota":quota_view(s),"expiresInSeconds":seconds}),
        )
    }
    fn project(&self, data: CommercialData, s: QuotaStatus) -> Result<(Value, Freshness)> {
        let now = chrono::Utc::now().timestamp();
        let (received, expires, fields) = match (self.product, data) {
            (CommercialProduct::Current, CommercialData::Current(data)) => {
                data.display_at(now).ok_or(ec::AI_INCOMPATIBLE_RESPONSE)?;
                let expires = data.expires_at();
                let v = data.estimate.values;
                (
                    data.received_at,
                    expires,
                    json!({"validAt":data.valid_at,"temperatureC":v.temperature_c,"feelsLikeC":v.feels_like_c,"humidityPct":v.humidity_pct,"windKmh":v.wind_m_s.map(|x|x*3.6),"condition":v.condition}),
                )
            }
            (product, CommercialData::Extended(data)) => {
                if data.city() != public(self.city)
                    || data.product() != product.extended_product()?
                {
                    return Err(ec::AI_AUTHORIZATION_CHANGED);
                }
                let payload = data.display_at(now).ok_or(ec::AI_INCOMPATIBLE_RESPONSE)?;
                let fields = match (product, payload) {
                    (CommercialProduct::Hourly24, QPayload::Hourly24 { rows }) => {
                        json!({"issuedAt":null,"requested":24,"returned":rows.len(),"rows":rows.iter().map(|r|json!({"at":r.at,"temperatureC":r.values.temperature_c,"feelsLikeC":r.values.feels_like_c,"humidityPct":r.values.humidity_pct,"windKmh":r.values.wind_m_s.map(|x|x*3.6),"precipitationMm":r.values.precipitation_mm,"uvIndex":r.values.uv_index,"condition":r.values.condition})).collect::<Vec<_>>() })
                    }
                    (CommercialProduct::Daily7, QPayload::Daily7 { rows }) => {
                        json!({"issuedAt":null,"requested":7,"returned":rows.len(),"rows":rows.iter().map(|r|json!({"localDay":r.local_day.to_string(),"startAt":r.start_at,"endExclusive":r.end_exclusive,"minC":r.min_c,"maxC":r.max_c,"precipitationMm":r.precipitation_mm})).collect::<Vec<_>>() })
                    }
                    (CommercialProduct::AirCurrent, QPayload::AirUndated(v)) => {
                        json!({"validAt":null,"issuedAt":null,"cnMeeAqi":v.cn_mee_aqi,"cnMee1hAqi":v.cn_mee_1h_aqi,"pm25UgM3":v.pm25_ug_m3,"pm10UgM3":v.pm10_ug_m3})
                    }
                    _ => return Err(ec::AI_AUTHORIZATION_CHANGED),
                };
                (data.received_at(), data.expires_at(), fields)
            }
            (CommercialProduct::Forecast3, CommercialData::Forecast3(data)) => {
                if data.city != public(self.city) {
                    return Err(ec::AI_AUTHORIZATION_CHANGED);
                }
                let value = data.display_at(now).ok_or(ec::AI_INCOMPATIBLE_RESPONSE)?;
                let current = value
                    .current_display_at(now)
                    .map(|p| forecast_point(p, value.current_code));
                let days=value.days.iter().map(|d|json!({"localDay":d.local_date,"dateEpoch":d.date_epoch,"minC":d.min_c,"maxC":d.max_c,"precipitationMm":d.precip_mm,"hours":d.hours.iter().map(|h|{
                    let mut fields=forecast_point(&h.instant,h.condition_code);
                    fields["at"]=json!(h.instant.at); fields["precipitationMm"]=json!(h.precip_mm);fields
                }).collect::<Vec<_>>() })).collect::<Vec<_>>();
                (
                    value.received_at,
                    value.expires_at(),
                    json!({"issuedAt":null,"requested":3,"returned":days.len(),"currentUpdatedAt":value.current_updated_at,"current":current,"days":days}),
                )
            }
            _ => return Err(ec::AI_AUTHORIZATION_CHANGED),
        };
        let fresh = Freshness::at(received, expires)?;
        let b = &self.stamp.binding;
        let mut receipt = json!({"ticket":self.ticket,"provider":self.product.source().id(),"city":self.city,"revision":b.device_epoch,"providerRevision":b.consent_revision,
          "credentialRevision":b.endpoint_revision,"keyRevision":b.secret_revision,"product":self.product.id(),"receivedAt":received,"expiresAt":expires,"attempted":1,"quota":quota_view(s)});
        let payload = fields.as_object().ok_or(ec::AI_INCOMPATIBLE_RESPONSE)?;
        let obj = receipt
            .as_object_mut()
            .ok_or(ec::AI_INCOMPATIBLE_RESPONSE)?;
        for (k, v) in payload {
            if obj.insert(k.clone(), v.clone()).is_some() {
                return Err(ec::AI_INCOMPATIBLE_RESPONSE);
            }
        }
        fresh.check()?;
        Ok((receipt, fresh))
    }
}
enum Phase {
    Prepared(Job),
    Running,
    Delivered(Freshness),
}
#[derive(Default)]
struct Slots {
    active: Option<(Arc<Scope>, Phase)>,
}
impl Slots {
    fn clear(&mut self) {
        if let Some((s, _)) = self.active.take() {
            s.cancel.cancel();
        }
    }
    fn prepared(&self, ticket: &str) -> Result<Arc<Scope>> {
        self.active
            .as_ref()
            .filter(|(s, p)| s.ticket == ticket && matches!(p, Phase::Prepared(_)))
            .map(|(s, _)| s.clone())
            .ok_or(ec::AI_AUTHORIZATION_CHANGED)
    }
    fn running(&self, ticket: &str) -> Result<Arc<Scope>> {
        self.active
            .as_ref()
            .filter(|(s, p)| s.ticket == ticket && matches!(p, Phase::Running))
            .map(|(s, _)| s.clone())
            .ok_or(ec::AI_AUTHORIZATION_CHANGED)
    }
}
#[derive(Default)]
pub struct P4CommercialWeather(Mutex<Slots>);
impl P4CommercialWeather {
    /// Capability describes only compiled candidate code. Native authorization,
    /// explicit activation, configured active Key and each individual preview are separate.
    pub fn products() -> Value {
        if !crate::legacy_weather_access_available() {
            return serde_json::json!({"qweather":[],"weatherapi":[]});
        }
        let products = |provider| {
            CommercialProduct::ALL
                .into_iter()
                .filter(|p| p.source() == provider && p.compiled())
                .map(CommercialProduct::id)
                .collect::<Vec<_>>()
        };
        json!({"qweather":products(WeatherCredentialProvider::Qweather),"weatherapi":products(WeatherCredentialProvider::Weatherapi)})
    }
    pub fn invalidate(&self) {
        if let Ok(mut s) = self.0.lock() {
            s.clear()
        }
    }
    pub fn prune_expired(&self) {
        if let Ok(mut s) = self.0.lock() {
            if s.active.as_ref().is_some_and(|(x, phase)| {
                Instant::now() >= x.stamp.expires_at
                    || matches!(phase,Phase::Delivered(fresh) if fresh.check().is_err())
            }) {
                s.clear()
            }
        }
    }
    pub fn quota_status(
        &self,
        accounts: &Mutex<Accounts>,
        token: &str,
        guard: &dyn Fn() -> Result<()>,
    ) -> Result<Value> {
        crate::require_legacy_weather_access()?;
        guard()?;
        let mut a = lock(accounts)?;
        let auth = a.capture_account(token)?;
        let status = quota::status(a.network_root());
        a.revalidate_account(&auth)?;
        guard()?;
        Ok(match status {
            Ok(s) if s.activation == QuotaActivation::Ready => {
                json!({"state":"ready","quota":quota_view(s)})
            }
            Ok(_) => json!({"state":"notActivated","quota":null}),
            Err(_) => json!({"state":"blocked","quota":null}),
        })
    }
    pub fn activate(
        &self,
        accounts: &Mutex<Accounts>,
        token: &str,
        rev: u64,
        provider_rev: u64,
        confirmed: bool,
        guard: &dyn Fn() -> Result<()>,
    ) -> Result<Value> {
        crate::require_legacy_weather_access()?;
        if !confirmed {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        guard()?;
        let mut a = lock(accounts)?;
        let auth = a.capture_account(token)?;
        let (_, provider) = selection(&mut a, &auth, rev, provider_rev, guard)?;
        credential(&mut a, &auth, token, provider, guard)?;
        let root = a.network_root().to_owned();
        let s = a.with_network_account(&auth, |_, _, g| {
            quota::activate_once(&root, || {
                guard()?;
                g.check()
            })
            .map_err(quota_error)
        })?;
        guard()?;
        Ok(quota_view(s))
    }
    pub fn prepare(
        &self,
        accounts: &Mutex<Accounts>,
        token: &str,
        rev: u64,
        provider_rev: u64,
        requested: Option<&str>,
        guard: &dyn Fn() -> Result<()>,
    ) -> Result<Value> {
        crate::require_legacy_weather_access()?;
        guard()?;
        let mut a = lock(accounts)?;
        let auth = a.capture_account(token)?;
        let (city, provider) = selection(&mut a, &auth, rev, provider_rev, guard)?;
        // Unknown or incompatible products fail before native credential metadata
        // and quota checks. No rejected request clears a valid existing ticket.
        let product = CommercialProduct::select(provider, requested)?;
        let c = credential(&mut a, &auth, token, provider, guard)?;
        let status = get_ready(a.network_root())?;
        if status.used_24h >= 120 || status.used_31d >= 3600 {
            return Err(ec::AI_RATE_LIMITED);
        }
        let (actor, deadline) = a.network_account_binding(&auth, provider_rev)?;
        let plan = Plan::prepare(product, &c, city)?;
        if plan.origin() != c.origin {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        let now = Instant::now();
        let mut job = JobIssuer::new()?.create(Purpose::WeatherCredentialedQuery, now)?;
        job.disable_retries();
        let expires = now
            .checked_add(TTL)
            .ok_or(ec::AI_TIMEOUT)?
            .min(deadline)
            .min(job.deadline());
        let bind = Binding {
            purpose: Purpose::WeatherCredentialedQuery,
            actor,
            installation: c.installation,
            device_epoch: rev,
            service: c.service,
            endpoint_revision: c.revision,
            secret_revision: c.key.revision,
            consent_revision: provider_rev,
            target: Target::Service(c.origin),
        };
        let stamp = plan.stamp(&bind, job.id(), expires)?;
        let s = Arc::new(Scope {
            ticket: crate::id()?,
            token: token.into(),
            auth,
            city,
            stamp,
            product,
            plan,
            cancel: Default::default(),
        });
        s.check(&mut a, token, guard)?;
        let mut slots = lock(&self.0)?;
        guard()?;
        if matches!(slots.active.as_ref(), Some((_, Phase::Running))) {
            return Err(ec::OPERATION_CONFLICT);
        }
        let packet = s.preview(status)?;
        slots.clear();
        slots.active = Some((s, Phase::Prepared(job)));
        Ok(packet)
    }
    #[cfg(all(
        debug_assertions,
        any(
            feature = "p4-weather-commercial-live-candidate",
            feature = "p4-weatherapi-live-candidate"
        ),
        any(windows, test)
    ))]
    pub fn start(
        &self,
        accounts: &Mutex<Accounts>,
        token: &str,
        ticket: &str,
        confirmed: bool,
        guard: &dyn Fn() -> Result<()>,
    ) -> Result<Value> {
        crate::require_legacy_weather_access()?;
        self.run(accounts, token, ticket, confirmed, guard, |s, job, live| {
            let root = lock(accounts)?.network_root().to_owned();
            let source = s.product.source();
            if !s.product.enabled() {
                return Err(ec::AI_PERMISSION_DENIED);
            }
            let resolver = |permit: crate::network_policy::jobs::WeatherKeyPermit,
                            actual: &RequestStamp,
                            origin: &str,
                            local: &dyn Fn() -> Result<()>| {
                local()?;
                live()?;
                if origin != s.plan.origin() || actual != &s.stamp {
                    return Err(ec::AI_AUTHORIZATION_CHANGED);
                }
                // Confirmed exact product after actual HTTPS peer/TLS; one persistent debit.
                let receipt = quota::prepare_reservation(&root, quota_provider(source), || {
                    local()?;
                    live().map(|_| ())
                })
                .map_err(quota_error)?;
                local()?;
                live()?;
                let mut a = lock(accounts)?;
                let key =
                    a.resolve_weather_credential(&s.auth, source, s.city, actual, permit, &|| {
                        guard()?;
                        local()
                    })?;
                drop(a);
                local()?;
                live()?;
                Ok((key, receipt))
            };
            match &s.plan {
                Plan::Current(p) => {
                    #[cfg(feature = "p4-weather-commercial-live-candidate")]
                    {
                        p.execute(job, &s.stamp, live, &s.cancel, resolver)
                            .map(CommercialData::Current)
                    }
                    #[cfg(not(feature = "p4-weather-commercial-live-candidate"))]
                    {
                        let _ = (p, resolver);
                        Err(ec::AI_PERMISSION_DENIED)
                    }
                }
                Plan::Extended(p) => {
                    #[cfg(feature = "p4-weather-qweather-extended-candidate")]
                    {
                        p.execute_extended(job, &s.stamp, live, &s.cancel, resolver)
                            .map(CommercialData::Extended)
                    }
                    #[cfg(not(feature = "p4-weather-qweather-extended-candidate"))]
                    {
                        let _ = (p, resolver);
                        Err(ec::AI_PERMISSION_DENIED)
                    }
                }
                Plan::Forecast3(p) => {
                    #[cfg(feature = "p4-weatherapi-live-candidate")]
                    {
                        p.execute(job, &s.stamp, live, &s.cancel, resolver)
                            .map(CommercialData::Forecast3)
                    }
                    #[cfg(not(feature = "p4-weatherapi-live-candidate"))]
                    {
                        let _ = (p, resolver);
                        Err(ec::AI_PERMISSION_DENIED)
                    }
                }
            }
        })
    }
    fn run(
        &self,
        accounts: &Mutex<Accounts>,
        token: &str,
        ticket: &str,
        confirmed: bool,
        guard: &dyn Fn() -> Result<()>,
        send: impl FnOnce(
            &Scope,
            &mut Job,
            &dyn Fn() -> Result<PolicySnapshot>,
        ) -> Result<CommercialData>,
    ) -> Result<Value> {
        crate::require_legacy_weather_access()?;
        guard()?;
        if !confirmed {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        let (s, mut job) = {
            let mut a = lock(accounts)?;
            let mut slots = lock(&self.0)?;
            let s = slots.prepared(ticket)?;
            s.check(&mut a, token, guard)?;
            let (_, Phase::Prepared(job)) =
                slots.active.take().ok_or(ec::AI_AUTHORIZATION_CHANGED)?
            else {
                return Err(ec::AI_AUTHORIZATION_CHANGED);
            };
            slots.active = Some((s.clone(), Phase::Running));
            (s, job)
        };
        let result = (|| {
            let live = || {
                let mut a = lock(accounts)?;
                let slots = lock(&self.0)?;
                let deadline = slots.running(ticket)?.check(&mut a, token, guard)?;
                Ok(s.snapshot(deadline))
            };
            let snapshot = live()?;
            job.authorize(decide(&snapshot, &s.stamp)?, &snapshot)?;
            let data = send(&s, &mut job, &live)?;
            if job.state() != State::Completed {
                return Err(ec::AI_AUTHORIZATION_CHANGED);
            }
            let mut a = lock(accounts)?;
            let mut slots = lock(&self.0)?;
            slots.running(ticket)?.check(&mut a, token, guard)?;
            let status = get_ready(a.network_root())?;
            guard()?;
            let (packet, fresh) = s.project(data, status)?;
            slots.running(ticket)?.check(&mut a, token, guard)?;
            fresh.check()?;
            slots.active = Some((s.clone(), Phase::Delivered(fresh)));
            Ok(packet)
        })();
        if result.is_err() {
            if let Ok(mut slots) = self.0.lock() {
                if slots
                    .active
                    .as_ref()
                    .is_some_and(|(s, _)| s.ticket == ticket)
                {
                    slots.clear()
                }
            }
        }
        result
    }
    pub fn validate_delivery(
        &self,
        accounts: &Mutex<Accounts>,
        token: &str,
        ticket: &str,
        guard: &dyn Fn() -> Result<()>,
    ) -> Result<()> {
        crate::require_legacy_weather_access()?;
        guard()?;
        let mut a = lock(accounts)?;
        let mut slots = lock(&self.0)?;
        let (s, phase) = slots
            .active
            .as_ref()
            .filter(|(s, _)| s.ticket == ticket)
            .ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
        let Phase::Delivered(fresh) = phase else {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        };
        s.check(&mut a, token, guard)?;
        guard()?;
        fresh.check()?;
        slots.clear();
        Ok(())
    }
    pub fn cancel(
        &self,
        accounts: &Mutex<Accounts>,
        token: &str,
        ticket: &str,
        guard: &dyn Fn() -> Result<()>,
    ) -> Result<()> {
        guard()?;
        let mut a = lock(accounts)?;
        let mut slots = lock(&self.0)?;
        let (s, _) = slots
            .active
            .as_ref()
            .filter(|(s, _)| s.ticket == ticket)
            .ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
        s.check(&mut a, token, guard)?;
        slots.clear();
        Ok(())
    }
}
#[cfg(test)]
mod tests;
