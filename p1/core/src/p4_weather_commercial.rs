//! Debug-only explicit commercial public-city request owner. A prepared ticket freezes one
//! current QWeather request, exact local authority, configured credential and device choice.
//! No automatic refresh, fallback, cache, health data, or request retry.
use crate::{
    accounts::AccountNetworkAuthority,
    error_codes as ec,
    network_policy::{
        endpoint::qweather::{CurrentResult, Product, QWeatherPlan},
        grants::{decide, Binding, PauseGate, PolicySnapshot, Purpose, RequestStamp, Target},
        jobs::{Job, JobIssuer, State},
        transport::CancelHandle,
    },
    p4_device_settings::{self, City},
    p4_weather::{open_meteo::PublicCity, qweather_wire::DedicatedHost},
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
const SOURCE: WeatherCredentialProvider = WeatherCredentialProvider::Qweather;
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
fn selected(
    a: &mut Accounts,
    auth: &AccountNetworkAuthority,
    token: &str,
    rev: u64,
    provider_rev: u64,
    guard: &dyn Fn() -> Result<()>,
) -> Result<(City, SavedWeatherCredential)> {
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
    if provider != SOURCE {
        return Err(ec::AI_PERMISSION_DENIED);
    }
    if current != rev || p_rev != provider_rev {
        return Err(ec::RECORD_REVISION_CONFLICT);
    }
    // Read the revision from native current metadata, not a renderer-supplied endpoint or Key.
    let profile = a.p4_weather_credential(token, SOURCE)?;
    let data = a.saved_weather_credential(auth, SOURCE, profile.revision())?;
    guard()?;
    Ok((city, data))
}
struct Scope {
    ticket: String,
    token: String,
    auth: AccountNetworkAuthority,
    city: City,
    stamp: RequestStamp,
    plan: QWeatherPlan,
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
        let deadline =
            a.weather_credential_current(&self.auth, SOURCE, self.city, &self.stamp, guard)?;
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
    fn preview(&self, s: QuotaStatus) -> Value {
        let (lat, lon) = public(self.city).rounded_hundredths();
        let b = &self.stamp.binding;
        let seconds = self
            .stamp
            .expires_at
            .saturating_duration_since(Instant::now())
            .as_secs()
            .clamp(1, 120);
        json!({"ticket":self.ticket,"provider":"qweather","city":self.city,"revision":b.device_epoch,
            "providerRevision":b.consent_revision,"credentialRevision":b.endpoint_revision,"keyRevision":b.secret_revision,
            "recipient":self.plan.origin(),"latitude":f64::from(lat)/100.0,"longitude":f64::from(lon)/100.0,
            "products":["current"],"requests":1,"quotaState":"ready","quota":quota_view(s),"expiresInSeconds":seconds})
    }
    fn project(&self, data: CurrentResult, s: QuotaStatus) -> Value {
        let v = data.estimate.values;
        let b = &self.stamp.binding;
        json!({"provider":"qweather","city":self.city,"revision":b.device_epoch,"providerRevision":b.consent_revision,
          "credentialRevision":b.endpoint_revision,"keyRevision":b.secret_revision,"product":"current",
          "receivedAt":data.received_at,"validAt":data.valid_at,"temperatureC":v.temperature_c,"feelsLikeC":v.feels_like_c,
          "humidityPct":v.humidity_pct,"windKmh":v.wind_m_s.map(|x|x*3.6),"condition":v.condition,
          "attempted":1,"quota":quota_view(s)})
    }
}
enum Phase {
    Prepared(Job),
    Running,
    Delivered,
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
    pub fn invalidate(&self) {
        if let Ok(mut s) = self.0.lock() {
            s.clear()
        }
    }
    pub fn prune_expired(&self) {
        if let Ok(mut s) = self.0.lock() {
            if s.active
                .as_ref()
                .is_some_and(|(x, _)| Instant::now() >= x.stamp.expires_at)
            {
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
        if !confirmed {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        guard()?;
        let mut a = lock(accounts)?;
        let auth = a.capture_account(token)?;
        selected(&mut a, &auth, token, rev, provider_rev, guard)?;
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
        guard: &dyn Fn() -> Result<()>,
    ) -> Result<Value> {
        guard()?;
        let mut a = lock(accounts)?;
        let auth = a.capture_account(token)?;
        let (city, c) = selected(&mut a, &auth, token, rev, provider_rev, guard)?;
        let status = get_ready(a.network_root())?;
        if status.used_24h >= 120 || status.used_31d >= 3600 {
            return Err(ec::AI_RATE_LIMITED);
        }
        let (actor, deadline) = a.network_account_binding(&auth, provider_rev)?;
        let host = DedicatedHost::parse(&c.host).map_err(|_| ec::INPUT_INVALID)?;
        let plan = QWeatherPlan::prepare(&host, public(city), Product::Current)?;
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
            plan,
            cancel: Default::default(),
        });
        s.check(&mut a, token, guard)?;
        let packet = s.preview(status);
        let mut slots = lock(&self.0)?;
        guard()?;
        slots.clear();
        slots.active = Some((s, Phase::Prepared(job)));
        Ok(packet)
    }
    #[cfg(all(
        debug_assertions,
        feature = "p4-weather-commercial-live-candidate",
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
        self.run(accounts, token, ticket, confirmed, guard, |s, job, live| {
            let root = lock(accounts)?.network_root().to_owned();
            s.plan.execute(
                job,
                &s.stamp,
                live,
                &s.cancel,
                |permit, actual, origin, local| {
                    local()?;
                    live()?;
                    if origin != s.plan.origin() || actual != &s.stamp {
                        return Err(ec::AI_AUTHORIZATION_CHANGED);
                    }
                    // Only after actual HTTPS peer/TLS gate; one persistent charge, never refunded.
                    let receipt = quota::prepare_reservation(&root, Provider::Qweather, || {
                        local()?;
                        live().map(|_| ())
                    })
                    .map_err(quota_error)?;
                    local()?;
                    live()?;
                    let mut a = lock(accounts)?;
                    let key = a.resolve_weather_credential(
                        &s.auth,
                        SOURCE,
                        s.city,
                        actual,
                        permit,
                        &|| {
                            guard()?;
                            local()
                        },
                    )?;
                    drop(a);
                    local()?;
                    live()?;
                    Ok((key, receipt))
                },
            )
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
        ) -> Result<CurrentResult>,
    ) -> Result<Value> {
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
            let packet = s.project(data, status);
            slots.active = Some((s.clone(), Phase::Delivered));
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
        guard()?;
        let mut a = lock(accounts)?;
        let mut slots = lock(&self.0)?;
        let (s, phase) = slots
            .active
            .as_ref()
            .filter(|(s, _)| s.ticket == ticket)
            .ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
        if !matches!(phase, Phase::Delivered) {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        s.check(&mut a, token, guard)?;
        guard()?;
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
