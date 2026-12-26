//! Manual public-city forecast, isolated personal/noncommercial development build only.
//! The native UI lease is fixed before preview and does not extend on polling. No caches,
//! precise location, account identifiers, credentials or provider messages reach the wire.
use crate::{
    accounts::AccountNetworkAuthority,
    error_codes as ec,
    network_policy::{
        endpoint::open_meteo::{ForecastPlan, ORIGIN},
        grants::{
            decide, Authority, Binding, PauseGate, PolicySnapshot, Purpose, RequestStamp, Target,
        },
        installation,
        jobs::{Job, JobIssuer},
        transport::CancelHandle,
    },
    p4_device_settings::City,
    p4_weather::{
        open_meteo::{ForecastProduct, PublicCity, TransientForecast},
        preview::project,
    },
    Accounts, Result,
};
use serde_json::{json, Value};
use std::{
    sync::{Arc, Mutex, MutexGuard},
    time::{Duration, Instant},
};

const TTL: Duration = Duration::from_secs(120);
// Process-local candidate throttle: three provider queries at most once per minute.
// Not a deployment quota, persistent accounting or a grant for automatic background refresh.
const MIN_GAP: Duration = Duration::from_secs(60);
const SERVICE: u128 = u128::from_be_bytes(*b"open-meteo-v1   ");
const PRODUCTS: [ForecastProduct; 3] = [
    ForecastProduct::Current,
    ForecastProduct::Hourly24,
    ForecastProduct::Daily7,
];
fn lock<T>(m: &Mutex<T>) -> Result<MutexGuard<'_, T>> {
    m.lock().map_err(|_| ec::STORAGE_FAILED)
}
fn public(city: City) -> PublicCity {
    match city {
        City::Shenzhen => PublicCity::Shenzhen,
        City::Beijing => PublicCity::Beijing,
    }
}
struct Scope {
    ticket: String,
    token: String,
    auth: AccountNetworkAuthority,
    city: City,
    revision: u64,
    provider_revision: u64,
    install: u128,
    expires: Instant,
    cancel: CancelHandle,
}
impl Scope {
    fn check(&self, a: &mut Accounts, token: &str) -> Result<()> {
        if token != self.token {
            return Err(ec::SESSION_LOCKED);
        }
        if Instant::now() >= self.expires {
            return Err(ec::AI_TIMEOUT);
        }
        a.revalidate_account(&self.auth)?;
        if a.p4_device_settings(token, None)?.preview_scope() != Some((self.city, self.revision))
            || a.open_meteo_provider_revision(token).map_err(|e| {
                if e == ec::AI_PERMISSION_DENIED {
                    ec::AI_AUTHORIZATION_CHANGED
                } else {
                    e
                }
            })? != self.provider_revision
            || installation::read(a.network_root())? != Some(self.install)
        {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        Ok(())
    }
    fn binding(&self) -> Binding {
        Binding {
            purpose: Purpose::WeatherQuery,
            actor: Authority::Device,
            installation: self.install,
            device_epoch: self.revision,
            service: SERVICE,
            endpoint_revision: 1,
            secret_revision: 0,
            consent_revision: self.provider_revision,
            target: Target::Service(ORIGIN.into()),
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Prepared,
    Running,
    Delivered,
}
#[derive(Default)]
struct Slots {
    active: Option<(Arc<Scope>, Phase)>,
    last_started: Option<Instant>,
}
impl Slots {
    fn clear(&mut self) {
        if let Some((s, _)) = self.active.take() {
            s.cancel.cancel();
        }
    }
    fn scope(&self, ticket: &str, phase: Phase) -> Result<Arc<Scope>> {
        self.active
            .as_ref()
            .filter(|(s, p)| s.ticket == ticket && *p == phase)
            .map(|(s, _)| Arc::clone(s))
            .ok_or(ec::AI_AUTHORIZATION_CHANGED)
    }
}
#[derive(Default)]
pub struct P4ForecastLive(Mutex<Slots>);
impl P4ForecastLive {
    pub fn invalidate(&self) {
        if let Ok(mut s) = self.0.lock() {
            s.clear();
        }
    }
    pub fn prune_expired(&self) {
        if let Ok(mut slots) = self.0.lock() {
            if slots
                .active
                .as_ref()
                .is_some_and(|(s, _)| Instant::now() >= s.expires)
            {
                slots.clear();
            }
        }
    }
    pub fn prepare(
        &self,
        accounts: &Mutex<Accounts>,
        token: &str,
        expected_revision: u64,
        guard: &dyn Fn() -> Result<()>,
    ) -> Result<Value> {
        crate::require_legacy_weather_access()?;
        guard()?;
        let mut a = lock(accounts)?;
        let auth = a.capture_account(token)?;
        let (city, revision) = a
            .p4_device_settings(token, None)?
            .preview_scope()
            .ok_or(ec::AI_PERMISSION_DENIED)?;
        if revision != expected_revision {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        let provider_revision = a.open_meteo_provider_revision(token)?;
        // Reuse the native install marker's missing/corrupt/bound-metadata safeguards.
        // This lookup never invokes the OS secret store or reads a credential.
        a.with_credential_scope(&auth, SERVICE, true, |_, _, g| g.check())?;
        let install = installation::read(a.network_root())?.ok_or(ec::STORAGE_FAILED)?;
        let (_, deadline) = a.network_account_binding(&auth, revision)?;
        let now = Instant::now();
        let s = Arc::new(Scope {
            ticket: crate::id()?,
            token: token.into(),
            auth,
            city,
            revision,
            provider_revision,
            install,
            expires: now.checked_add(TTL).ok_or(ec::AI_TIMEOUT)?.min(deadline),
            cancel: Default::default(),
        });
        let mut paths = Vec::with_capacity(3);
        for product in PRODUCTS {
            paths.push(
                ForecastPlan::candidate(public(city), product)?
                    .target()
                    .to_owned(),
            );
        }
        let (lat, lon) = public(city).rounded_hundredths();
        let result = json!({"ticket":s.ticket,"city":city,"revision":revision,"recipient":ORIGIN,
            "latitude":f64::from(lat)/100.0,"longitude":f64::from(lon)/100.0,"requests":3,"paths":paths});
        s.check(&mut a, token)?;
        let mut slots = lock(&self.0)?;
        guard()?;
        slots.clear();
        slots.active = Some((s, Phase::Prepared));
        Ok(result)
    }
    pub fn start(
        &self,
        accounts: &Mutex<Accounts>,
        token: &str,
        ticket: &str,
        confirmed: bool,
        guard: &dyn Fn() -> Result<()>,
    ) -> Result<Value> {
        crate::require_legacy_weather_access()?;
        self.run(
            accounts,
            token,
            ticket,
            confirmed,
            guard,
            |_, plan, job, stamp, live, cancel| plan.execute_manual(job, stamp, live, cancel),
        )
    }
    fn run(
        &self,
        accounts: &Mutex<Accounts>,
        token: &str,
        ticket: &str,
        confirmed: bool,
        guard: &dyn Fn() -> Result<()>,
        mut fetch: impl FnMut(
            ForecastProduct,
            &ForecastPlan,
            &mut Job,
            &RequestStamp,
            &dyn Fn() -> Result<PolicySnapshot>,
            &CancelHandle,
        ) -> Result<TransientForecast>,
    ) -> Result<Value> {
        crate::require_legacy_weather_access()?;
        guard()?;
        if !confirmed {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        let s = {
            let mut a = lock(accounts)?;
            let mut slots = lock(&self.0)?;
            let s = slots.scope(ticket, Phase::Prepared)?;
            s.check(&mut a, token)?;
            guard()?;
            let now = Instant::now();
            if slots
                .last_started
                .is_some_and(|last| now.saturating_duration_since(last) < MIN_GAP)
            {
                return Err(ec::AI_RATE_LIMITED);
            }
            slots.last_started = Some(now);
            slots.active = Some((s.clone(), Phase::Running));
            s
        };
        let result = (|| {
            let mut issuer = JobIssuer::new()?;
            let mut products = Vec::with_capacity(3);
            let mut last = ec::AI_NETWORK_UNAVAILABLE;
            for kind in PRODUCTS {
                let plan = ForecastPlan::candidate(public(s.city), kind)?;
                let mut job = issuer.create(Purpose::WeatherQuery, Instant::now())?;
                job.disable_retries();
                let stamp = plan.stamp(&s.binding(), job.id(), s.expires)?;
                let live = || {
                    self.check(accounts, token, ticket, Phase::Running, guard)?;
                    Ok(PolicySnapshot {
                        now: Instant::now(),
                        pause: PauseGate::from_native_revision(false, s.revision),
                        enabled: true,
                        binding: Some(s.binding()),
                        confirmed: Some(stamp.clone()),
                        authority_expires_at: Some(s.expires),
                        os_location_allowed: false,
                    })
                };
                let snapshot = live()?;
                job.authorize(decide(&snapshot, &stamp)?, &snapshot)?;
                let data = fetch(kind, &plan, &mut job, &stamp, &live, &s.cancel);
                live()?; // Revocation, cancellation, lock or session expiry invalidates the whole batch.
                products.push(match data {
                    Ok(data) if data.city == public(s.city) => project(data),
                    Ok(_) => return Err(ec::AI_INCOMPATIBLE_RESPONSE),
                    Err(e)
                        if matches!(
                            e,
                            ec::AI_INCOMPATIBLE_RESPONSE
                                | ec::AI_NETWORK_UNAVAILABLE
                                | ec::AI_TLS_INVALID
                                | ec::AI_REQUEST_REJECTED
                        ) =>
                    {
                        last = e;
                        None
                    }
                    Err(other) => return Err(other),
                });
            }
            if products.iter().all(Option::is_none) {
                return Err(last);
            }
            let packet = json!({"source":"open-meteo","issuedAt":null,"city":s.city,"revision":s.revision,
                "current":products[0],"hourly":products[1],"daily":products[2]});
            let mut a = lock(accounts)?;
            let mut slots = lock(&self.0)?;
            slots.scope(ticket, Phase::Running)?.check(&mut a, token)?;
            guard()?;
            slots.active = Some((s.clone(), Phase::Delivered));
            Ok(packet)
        })();
        if result.is_err() {
            if let Ok(mut slots) = self.0.lock() {
                if slots
                    .active
                    .as_ref()
                    .is_some_and(|(x, _)| x.ticket == ticket)
                {
                    slots.clear();
                }
            }
        }
        result
    }
    fn check(
        &self,
        accounts: &Mutex<Accounts>,
        token: &str,
        ticket: &str,
        phase: Phase,
        guard: &dyn Fn() -> Result<()>,
    ) -> Result<()> {
        guard()?;
        let mut a = lock(accounts)?;
        let slots = lock(&self.0)?;
        slots.scope(ticket, phase)?.check(&mut a, token)?;
        guard()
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
        slots
            .scope(ticket, Phase::Delivered)?
            .check(&mut a, token)?;
        guard()?;
        slots.clear(); // single definitive IPC publication; no replay
        Ok(())
    }
    pub fn cancel(&self, accounts: &Mutex<Accounts>, token: &str, ticket: &str) -> Result<()> {
        let mut a = lock(accounts)?;
        let mut slots = lock(&self.0)?;
        let (s, _) = slots
            .active
            .as_ref()
            .filter(|(s, _)| s.ticket == ticket)
            .ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
        s.check(&mut a, token)?;
        slots.clear();
        Ok(())
    }
}
#[cfg(test)]
mod tests;
