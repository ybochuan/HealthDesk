//! Manual current CAMS public-city air quality, separately authorized debug-only candidate.
//! The native UI lease is fixed before preview and does not extend on polling. No caches,
//! precise location, account identifiers, credentials or provider messages reach the wire.
use crate::{
    accounts::AccountNetworkAuthority,
    error_codes as ec,
    network_policy::{
        endpoint::open_meteo_air::AirPlan,
        grants::{
            decide, Authority, Binding, PauseGate, PolicySnapshot, Purpose, RequestStamp, Target,
        },
        installation,
        jobs::{Job, JobIssuer},
        transport::CancelHandle,
    },
    p4_device_settings::City,
    p4_weather::{
        open_meteo::PublicCity,
        open_meteo_air::{TransientAir, ATTRIBUTION, ORIGIN, PROVIDER_TERMS, SOURCE_DOCS, US_AQI},
    },
    Accounts, Result,
};
use serde_json::{json, Value};
use std::{
    sync::{Arc, Mutex, MutexGuard},
    time::{Duration, Instant},
};

const TTL: Duration = Duration::from_secs(120);
// Process-local candidate throttle: one public Air GET per minute, no retry.
// Not a deployment quota, persistent accounting or a grant for automatic background refresh.
const MIN_GAP: Duration = Duration::from_secs(60);
const SERVICE: u128 = u128::from_be_bytes(*b"open-meteo-air01");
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
    Delivered { valid_from: i64, valid_until: i64 },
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
pub struct P4AirLive(Mutex<Slots>);
impl P4AirLive {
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
        let plan = AirPlan::candidate(public(city))?;
        let (lat, lon) = public(city).rounded_hundredths();
        let result = json!({"ticket":s.ticket,"city":city,"revision":revision,"recipient":ORIGIN,
            "latitude":f64::from(lat)/100.0,"longitude":f64::from(lon)/100.0,"requests":1,
            "paths":[plan.target()],"basis":"model_estimate","scale":US_AQI,
            "attribution":ATTRIBUTION,"sourceDocs":SOURCE_DOCS,"termsUrl":PROVIDER_TERMS,
            "pollenCoverage":"unsupported_region"});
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
            |plan, job, stamp, live, cancel| plan.execute(job, stamp, live, cancel),
        )
    }
    fn run(
        &self,
        accounts: &Mutex<Accounts>,
        token: &str,
        ticket: &str,
        confirmed: bool,
        guard: &dyn Fn() -> Result<()>,
        fetch: impl FnOnce(
            &AirPlan,
            &mut Job,
            &RequestStamp,
            &dyn Fn() -> Result<PolicySnapshot>,
            &CancelHandle,
        ) -> Result<TransientAir>,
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
            let plan = AirPlan::candidate(public(s.city))?;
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
            let response = fetch(&plan, &mut job, &stamp, &live, &s.cancel);
            live()?; // revocation outranks supplier success or failure
            let data = response?;
            if data.city != public(s.city)
                || data.estimate.basis != crate::p4_weather::model::Basis::ModelEstimate
            {
                return Err(ec::AI_INCOMPATIBLE_RESPONSE);
            }
            let until = data
                .valid_at
                .checked_add(3600)
                .ok_or(ec::AI_INCOMPATIBLE_RESPONSE)?;
            let now = chrono::Utc::now().timestamp();
            if now < data.valid_at || now >= until {
                return Err(ec::AI_INCOMPATIBLE_RESPONSE);
            }
            let packet = json!({"source":"open-meteo-air","issuedAt":null,"city":s.city,"revision":s.revision,
                "receivedAt":data.received_at,"expiresAt":until,"air":{"validAt":data.valid_at,
                    "basis":"model_estimate","scale":US_AQI,"usAqi":data.estimate.index,
                    "pm25UgM3":data.estimate.pm25_ug_m3,"pm10UgM3":data.estimate.pm10_ug_m3,
                    "grassPollenGrainsM3":null,"pollenCoverage":"unsupported_region"},
                "attribution":ATTRIBUTION,"sourceDocs":SOURCE_DOCS,"termsUrl":PROVIDER_TERMS});
            let mut a = lock(accounts)?;
            let mut slots = lock(&self.0)?;
            slots.scope(ticket, Phase::Running)?.check(&mut a, token)?;
            guard()?;
            slots.active = Some((
                s.clone(),
                Phase::Delivered {
                    valid_from: data.valid_at,
                    valid_until: until,
                },
            ));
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
        let (scope, from, until) = match slots.active.as_ref() {
            Some((
                s,
                Phase::Delivered {
                    valid_from,
                    valid_until,
                },
            )) if s.ticket == ticket => (s.clone(), *valid_from, *valid_until),
            _ => return Err(ec::AI_AUTHORIZATION_CHANGED),
        };
        let allowed = (|| {
            scope.check(&mut a, token)?;
            guard()?;
            if !(from..until).contains(&chrono::Utc::now().timestamp()) {
                return Err(ec::AI_INCOMPATIBLE_RESPONSE);
            }
            Ok(())
        })();
        slots.clear(); // burn the only publication even on failure
        allowed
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
