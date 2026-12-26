//! E1c/E3a-2 native-only restricted transport. User data, general HTTP proxy,
//! and Tauri commands are not exposed. Authenticated probes are fixed synthetic tasks.
//! The caller's live callback must capture current native authority under a short lock,
//! returning immediately. No Accounts lock may be held while network I/O waits.
use super::{
    dial::{self, BoundedStream},
    endpoint::{EndpointPolicy, FrozenRequest, ProbeStage},
    grants::{decide, Authority, PolicySnapshot, RequestStamp, Scope},
    jobs::{Attempt, AttemptFailure, Dispatch, Job, State},
    wire::{self, BoundedResponse, HeaderAuth, WireError},
};
use crate::{
    accounts::AccountNetworkAuthority,
    error_codes as ec,
    p4_ai_registry::{AuthKind, ServiceTarget},
    Accounts, Result,
};
use std::{
    cell::Cell,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::Instant,
};

/// Cancellation only narrows permission. It is never reset or reused for another task.
#[derive(Default, Clone)]
pub(crate) struct CancelHandle(Arc<AtomicBool>);
impl CancelHandle {
    pub(crate) fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }
    fn check(&self) -> Result<()> {
        if self.0.load(Ordering::SeqCst) {
            Err(ec::AI_CANCELLED)
        } else {
            Ok(())
        }
    }
}

type LivePolicy<'a> = dyn Fn() -> Result<PolicySnapshot> + 'a;
fn fresh(live: &LivePolicy<'_>, cancel: &CancelHandle) -> Result<PolicySnapshot> {
    cancel.check()?;
    let mut policy = live().map_err(|code| {
        if code == ec::SESSION_LOCKED {
            ec::AI_AUTHORIZATION_CHANGED
        } else {
            code
        }
    })?;
    // Native monotonic time is sampled after the fresh authority lookup; a caller-supplied
    // old clock cannot extend the transport budget.
    policy.now = Instant::now();
    cancel.check()?;
    Ok(policy)
}
fn bounded_fresh(
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
    stamp: &RequestStamp,
    cap: &Cell<Instant>,
) -> Result<PolicySnapshot> {
    if !stamp.binding.purpose.legacy_weather_allowed() { return Err(ec::AI_AUTHORIZATION_CHANGED); }
    let mut current = fresh(live, cancel)?;
    let mut limit = cap.get().min(stamp.expires_at);
    if stamp.binding.purpose.scope() != Scope::Device {
        limit = limit.min(
            current
                .authority_expires_at
                .ok_or(ec::AI_AUTHORIZATION_CHANGED)?,
        );
        current.authority_expires_at = Some(limit);
    }
    cap.set(limit);
    if current.now >= limit {
        return Err(ec::AI_TIMEOUT);
    }
    Ok(current)
}
fn actual_gate(
    stamp: &RequestStamp,
    attempt: Attempt,
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
    cap: &Cell<Instant>,
) -> Result<()> {
    if !stamp.binding.purpose.legacy_weather_allowed() { return Err(ec::AI_AUTHORIZATION_CHANGED); }
    cap.set(cap.get().min(attempt.total_deadline()));
    let current = bounded_fresh(live, cancel, stamp, cap)?;
    decide(&current, stamp).map(|_| ()).map_err(|code| {
        if code == ec::AI_PERMISSION_DENIED {
            ec::AI_AUTHORIZATION_CHANGED
        } else {
            code
        }
    })
}
struct Failure {
    code: &'static str,
    disposition: AttemptFailure,
}
fn failure(code: &'static str, may_have_sent: bool) -> Failure {
    let disposition = if may_have_sent {
        AttemptFailure::DeliveryUnknown
    } else if code == ec::AI_NETWORK_UNAVAILABLE {
        AttemptFailure::TransientBeforeSend
    } else {
        AttemptFailure::Permanent
    };
    Failure { code, disposition }
}
fn wire_failure(err: WireError, code: Option<&'static str>, may_have_sent: bool) -> Failure {
    let code = code.unwrap_or(match err {
        WireError::Io(_) => ec::AI_NETWORK_UNAVAILABLE,
        WireError::Incompatible | WireError::Redirect => ec::AI_INCOMPATIBLE_RESPONSE,
    });
    failure(code, may_have_sent)
}
type AttemptResult = std::result::Result<BoundedResponse, Failure>;
type AuthResolver<'a> =
    dyn FnMut(&RequestStamp, &FrozenRequest, &dyn Fn() -> Result<()>) -> Result<HeaderAuth> + 'a;
type Connector<'a> = dyn for<'g> Fn(
        &EndpointPolicy,
        Instant,
        Instant,
        &'g dyn Fn() -> Result<()>,
    ) -> Result<BoundedStream<'g>>
    + 'a;

fn once(
    dispatch: Dispatch,
    request: &FrozenRequest,
    actual: &RequestStamp,
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
    cap: &Cell<Instant>,
    connect: &Connector<'_>,
    resolve: Option<&mut AuthResolver<'_>>,
) -> Result<(Attempt, AttemptResult)> {
    // The permit is consumed once, and must match the stamp recomputed from exact bytes.
    let attempt = dispatch.consume_for(actual)?;
    let guard = || actual_gate(actual, attempt, live, cancel, cap);
    if let Err(code) = guard() {
        return Ok((attempt, Err(failure(code, false))));
    }
    let mut stream = match connect(
        request.endpoint(),
        attempt.connect_deadline(),
        attempt.total_deadline(),
        &guard,
    ) {
        Ok(stream) => stream,
        Err(code) => return Ok((attempt, Err(failure(code, false)))),
    };
    // TLS handshake completed. This is the final explicit pre-write authorization point;
    // BoundedStream also checks each operation. In-flight data cannot be recalled.
    if let Err(code) = stream.check() {
        return Ok((attempt, Err(failure(code, stream.may_have_sent()))));
    }
    // Credential resolution begins only after successful connect/TLS and fresh policy.
    // The local gate cannot recurse into the Accounts mutex. The actual gate is repeated
    // before and after resolution and by BoundedStream on every write/read.
    let headers = if let Some(resolve) = resolve {
        let local_gate = || {
            cancel.check()?;
            if Instant::now() >= cap.get().min(attempt.total_deadline()) {
                return Err(ec::AI_TIMEOUT);
            }
            Ok(())
        };
        let auth = match resolve(actual, request, &local_gate) {
            Ok(auth) => auth,
            Err(code) => return Ok((attempt, Err(failure(code, false)))),
        };
        if let Err(code) = stream.check() {
            return Ok((attempt, Err(failure(code, stream.may_have_sent()))));
        }
        Some(auth)
    } else {
        None
    };
    let sent = match headers {
        Some(auth) => wire::write_authorized_request(&mut stream, request, &auth),
        None => wire::write_request(&mut stream, request),
    }; // header zeroized here before waiting for response
    if let Err(error) = sent {
        return Ok((
            attempt,
            Err(wire_failure(
                error,
                stream.io_code(),
                stream.may_have_sent(),
            )),
        ));
    }
    let response = match wire::read_response_for_request(&mut stream, request) {
        Ok(response) => response,
        Err(error) => {
            return Ok((
                attempt,
                Err(wire_failure(
                    error,
                    stream.io_code(),
                    stream.may_have_sent(),
                )),
            ))
        }
    };
    if let Err(code) = stream.check() {
        return Ok((attempt, Err(failure(code, true))));
    }
    Ok((attempt, Ok(response)))
}
fn stop(job: &mut Job, code: &'static str) {
    if code == ec::AI_CANCELLED {
        let _ = job.cancel();
        if job.state() == State::Cancelling {
            let _ = job.finish_cancel();
        }
    } else if matches!(
        code,
        ec::AI_AUTHORIZATION_CHANGED
            | ec::AI_PERMISSION_DENIED
            | ec::AI_TIMEOUT
            | ec::SESSION_LOCKED
    ) {
        let _ = job.revoke();
    } else {
        let _ = job.fail();
    }
}

/// A trusted native adapter validates the response; no raw upstream text or result is exposed by IPC.
/// E2/E3 adapters supply typed response validation before publication.
/// No credential/auth header is read or constructed here.
pub(crate) fn execute<T>(
    job: &mut Job,
    request: &FrozenRequest,
    approved: &RequestStamp,
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
    validate: impl FnOnce(BoundedResponse) -> Result<T>,
) -> Result<T> {
    execute_with(
        job,
        request,
        approved,
        live,
        cancel,
        validate,
        &dial::connect,
    )
}

/// Test seam: freeze/authorize the real public request; substitute only localhost dialing.
/// No proxy/host override is compiled into the application.
#[cfg(test)]
pub(crate) fn forecast_loopback<T>(
    addr: std::net::SocketAddr,
    job: &mut Job,
    request: &FrozenRequest,
    approved: &RequestStamp,
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
    validate: impl FnOnce(BoundedResponse) -> Result<T>,
) -> Result<T> {
    use super::endpoint::NetworkClass;
    if !addr.ip().is_loopback() || request.purpose() != super::grants::Purpose::WeatherQuery {
        return Err(ec::AI_PERMISSION_DENIED);
    }
    let ep = EndpointPolicy::new(&format!("http://{addr}"), "/v1", NetworkClass::LoopbackHttp)?;
    execute_with(
        job,
        request,
        approved,
        live,
        cancel,
        validate,
        &|_, c, t, g| dial::connect(&ep, c, t, g),
    )
}

// Independently scoped commercial weather path. Reuse the restricted connector and every E1c
// lifecycle gate, but omit the generic retry machine altogether. Native owner/callback alone
// supplies durable reservation + exact one-use credential after actual peer and TLS checks.
#[cfg(any(
    test,
    all(
        windows,
        debug_assertions,
        feature = "p4-weather-commercial-live-candidate"
    )
))]
type QWeatherResolveResult = (
    super::credentials::WeatherSendSecret,
    crate::p4_weather_providers::quota::Reservation,
);
#[cfg(any(
    test,
    all(
        windows,
        debug_assertions,
        any(
            feature = "p4-weather-commercial-live-candidate",
            feature = "p4-weatherapi-live-candidate"
        )
    )
))]
fn quota_error(e: crate::p4_weather_providers::quota::QuotaError) -> &'static str {
    use crate::p4_weather_providers::quota::QuotaError;
    match e {
        QuotaError::DayLimit | QuotaError::MonthLimit => ec::AI_RATE_LIMITED,
        QuotaError::Revoked | QuotaError::UnsupportedProvider => ec::AI_AUTHORIZATION_CHANGED,
        QuotaError::Expired => ec::AI_TIMEOUT,
        _ => ec::STORAGE_FAILED,
    }
}
#[cfg(all(
    any(windows, test),
    debug_assertions,
    feature = "p4-weather-commercial-live-candidate"
))]
pub(crate) fn execute_qweather<T>(
    job: &mut Job,
    request: &FrozenRequest,
    approved: &RequestStamp,
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
    resolve: impl FnOnce(
        super::jobs::WeatherKeyPermit,
        &RequestStamp,
        &str,
        &dyn Fn() -> Result<()>,
    ) -> Result<QWeatherResolveResult>,
    validate: impl FnOnce(BoundedResponse) -> Result<T>,
    final_check: impl FnOnce(&T) -> Result<()>,
) -> Result<T> {
    execute_qweather_with(
        job,
        request,
        approved,
        live,
        cancel,
        resolve,
        validate,
        final_check,
        &dial::connect,
    )
}
#[cfg(any(
    test,
    all(
        windows,
        debug_assertions,
        feature = "p4-weather-commercial-live-candidate"
    )
))]
fn execute_qweather_with<T>(
    job: &mut Job,
    request: &FrozenRequest,
    approved: &RequestStamp,
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
    resolve: impl FnOnce(
        super::jobs::WeatherKeyPermit,
        &RequestStamp,
        &str,
        &dyn Fn() -> Result<()>,
    ) -> Result<QWeatherResolveResult>,
    validate: impl FnOnce(BoundedResponse) -> Result<T>,
    final_check: impl FnOnce(&T) -> Result<()>,
    connect: &Connector<'_>,
) -> Result<T> {
    crate::require_legacy_weather_access()?;
    use super::grants::Purpose;
    use crate::p4_weather_providers::Provider;
    if approved.task_id != job.id() {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    job.disable_retries();
    let result = (|| {
        if request.qweather_instance().is_none()
            || request.purpose() != Purpose::WeatherCredentialedQuery
            || !request.requires_authorized_writer()
            || !matches!(approved.binding.actor, Authority::Account { .. })
            || !request.endpoint().tls()
        {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        let actual = request.stamp(&approved.binding, approved.task_id, approved.expires_at)?;
        if actual != *approved {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        let strict_live = || {
            let snap = live()?;
            if snap.confirmed.as_ref() != Some(approved)
                || snap
                    .authority_expires_at
                    .is_none_or(|d| d <= Instant::now())
            {
                return Err(ec::AI_AUTHORIZATION_CHANGED);
            }
            Ok(snap)
        };
        let cap = Cell::new(job.deadline().min(actual.expires_at));
        let current = bounded_fresh(&strict_live, cancel, &actual, &cap)?;
        let dispatch = job.dispatch(&current, &actual)?;
        let (attempt, pending) = dispatch.consume_weather_for(&actual)?;
        // A Key receipt has a tighter start deadline than the full response job.
        // Apply it to every actual socket write gate, including after the live
        // authority lookup, not merely to the wrapper before the first I/O.
        let write_until = Cell::new(None::<Instant>);
        let guard = || {
            let timely = || {
                if write_until.get().is_some_and(|t| Instant::now() >= t) {
                    Err(ec::AI_TIMEOUT)
                } else { Ok(()) }
            };
            timely()?;
            actual_gate(&actual, attempt, &strict_live, cancel, &cap)?;
            timely()
        };
        guard()?;
        let mut stream = connect(
            request.endpoint(),
            attempt.connect_deadline(),
            attempt.total_deadline(),
            &guard,
        )?;
        // Dialer already checked DNS/actual peer/TLS. Never issue permit before this point.
        stream.check()?;
        let permit = pending.after_connect(&actual)?;
        let local_guard = || {
            cancel.check()?;
            if Instant::now() >= cap.get().min(attempt.total_deadline()) {
                Err(ec::AI_TIMEOUT)
            } else {
                Ok(())
            }
        };
        // Single FnOnce: caller must predebit durable quota then consume the native Key permit.
        // It must not reacquire Accounts via local_guard while holding it.
        let (secret, receipt) =
            resolve(permit, &actual, request.endpoint().origin(), &local_guard)?;
        local_guard()?;
        let auth = HeaderAuth::qweather_from_secret(request, &actual, secret)?;
        write_until.set(Some(receipt.write_deadline()));
        stream.check()?;
        // No HTTP bytes until this one-use provider-specific receipt is consumed. The
        // operation rechecks real current authority; any expiry/rollback/wrong provider
        // fails before write. A charged failed attempt is never refunded.
        let sent = receipt
            .start_one_bound(Provider::Qweather, actual.binding.installation, &guard, || {
                wire::write_authorized_request(&mut stream, request, &auth)
            })
            .map_err(quota_error)?;
        sent.map_err(|e| wire_failure(e, stream.io_code(), stream.may_have_sent()).code)?;
        write_until.set(None);
        let mut response = wire::read_qweather_response(&mut stream, request, &auth)
            .map_err(|e| wire_failure(e, stream.io_code(), stream.may_have_sent()).code)?;
        stream.check()?;
        // Retain Weather Key in zeroizing native HeaderAuth only through bounded response
        // validation; reject raw/decompressed/JSON-escaped echo before any product decoder.
        auth.reject_qweather_echo(&mut response)
            .map_err(|_| ec::AI_INCOMPATIBLE_RESPONSE)?;
        drop(auth);
        let current = bounded_fresh(&strict_live, cancel, &actual, &cap)?;
        job.begin_validation(attempt, &current)?;
        let validated = validate(response);
        let mut current = bounded_fresh(&strict_live, cancel, &actual, &cap)?;
        // A product's pure native display/validity check must run after the last
        // authoritative lookup, which itself may have crossed a time boundary.
        // Fold rejection into publish so a withheld result never completes the job.
        let validated = validated.and_then(|value| {
            final_check(&value)?;
            Ok(value)
        });
        local_guard()?;
        current.now = Instant::now();
        job.publish(attempt, validated, &current)
    })();
    if let Err(code) = result {
        stop(job, code)
    }
    result
}
// WeatherAPI is an independent credentialed identity-response sender. Its
// native writer never creates a query URL/String or general HeaderAuth. The
// only actual dispatch is Windows debug with its dedicated feature.
#[cfg(any(
    all(test, feature = "p4-weatherapi-live-candidate"),
    all(windows, debug_assertions, feature = "p4-weatherapi-live-candidate")
))]
pub(crate) type WeatherApiResolveResult = (
    super::credentials::WeatherSendSecret,
    crate::p4_weather_providers::quota::Reservation,
);

#[cfg(all(
    any(windows, test),
    debug_assertions,
    feature = "p4-weatherapi-live-candidate"
))]
pub(crate) fn execute_weatherapi(
    job: &mut Job,
    plan: &super::endpoint::weatherapi::WeatherApiPlan,
    approved: &RequestStamp,
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
    resolve: impl FnOnce(
        super::jobs::WeatherKeyPermit,
        &RequestStamp,
        &str,
        &dyn Fn() -> Result<()>,
    ) -> Result<WeatherApiResolveResult>,
) -> Result<crate::p4_weather::alternative_forecasts::WeatherApiForecast> {
    execute_weatherapi_with(
        job,
        plan,
        approved,
        live,
        cancel,
        resolve,
        &dial::connect,
        || chrono::Utc::now().timestamp(),
    )
}

#[cfg(any(
    all(test, feature = "p4-weatherapi-live-candidate"),
    all(windows, debug_assertions, feature = "p4-weatherapi-live-candidate")
))]
fn execute_weatherapi_with(
    job: &mut Job,
    plan: &super::endpoint::weatherapi::WeatherApiPlan,
    approved: &RequestStamp,
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
    resolve: impl FnOnce(
        super::jobs::WeatherKeyPermit,
        &RequestStamp,
        &str,
        &dyn Fn() -> Result<()>,
    ) -> Result<WeatherApiResolveResult>,
    connect: &Connector<'_>,
    clock: impl Fn() -> i64,
) -> Result<crate::p4_weather::alternative_forecasts::WeatherApiForecast> {
    crate::require_legacy_weather_access()?;
    use super::{endpoint::weatherapi::SecretQuery, grants::Purpose};
    use crate::p4_weather_providers::Provider;
    if approved.task_id != job.id() {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    let result = (|| {
        let request = plan.request();
        if approved.binding.purpose != Purpose::WeatherCredentialedQuery
            || request.weatherapi_instance().is_none()
            || request.qweather_instance().is_some()
            || request.endpoint().origin() != "https://api.weatherapi.com"
            || !request.endpoint().tls()
        {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        plan.check_stamp(approved)?;
        let actual = request.stamp(&approved.binding, approved.task_id, approved.expires_at)?;
        if actual != *approved {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        let strict_live = || {
            let snap = live()?;
            if snap.confirmed.as_ref() != Some(approved)
                || snap
                    .authority_expires_at
                    .is_none_or(|d| d <= Instant::now())
            {
                return Err(ec::AI_AUTHORIZATION_CHANGED);
            }
            Ok(snap)
        };
        let cap = Cell::new(job.deadline().min(actual.expires_at));
        let current = bounded_fresh(&strict_live, cancel, &actual, &cap)?;
        job.disable_retries();
        let dispatch = job.dispatch(&current, &actual)?;
        let (attempt, pending) = dispatch.consume_weather_for(&actual)?;
        let write_until = Cell::new(None::<Instant>);
        let guard = || {
            let timely = || {
                if write_until.get().is_some_and(|t| Instant::now() >= t) {
                    Err(ec::AI_TIMEOUT)
                } else {
                    Ok(())
                }
            };
            timely()?;
            actual_gate(&actual, attempt, &strict_live, cancel, &cap)?;
            timely()
        };
        guard()?;
        let mut stream = connect(
            request.endpoint(),
            attempt.connect_deadline(),
            attempt.total_deadline(),
            &guard,
        )?;
        stream.check()?;
        // A verified HTTPS peer for this exact DNS identity is mandatory even
        // when a test connector returns plaintext or TLS to another origin.
        if !stream.exact_tls_origin("https://api.weatherapi.com") {
            return Err(ec::AI_TLS_INVALID);
        }
        let permit = pending.after_connect(&actual)?;
        let local_guard = || {
            cancel.check()?;
            if Instant::now() >= cap.get().min(attempt.total_deadline()) {
                Err(ec::AI_TIMEOUT)
            } else {
                Ok(())
            }
        };
        // Resolution runs once, outside transport's account locks. The caller
        // must durably predebit, consume exact slot permit and revalidate authority.
        let (secret, receipt) =
            resolve(permit, &actual, request.endpoint().origin(), &local_guard)?;
        local_guard()?;
        let sealed = SecretQuery::seal(plan, &actual, secret)?;
        write_until.set(Some(receipt.write_deadline()));
        stream.check()?;
        // The receipt is consumed exactly once and checked against current
        // durable ledger plus provider and the authorized installation. Deadlines
        // also surround every fragmented actual Key write and flush, not merely
        // the start operation.
        let mut response_guard = receipt
            .start_one_bound(
                Provider::Weatherapi,
                actual.binding.installation,
                &guard,
                || sealed.write(plan, &actual, &mut stream),
            )
            .map_err(quota_error)??;
        write_until.set(None);
        // Wire invokes the mandatory complete-header echo check BEFORE HTTP
        // interpretation; gzip or >256 KiB is refused here, not by the decoder alone.
        let response = wire::read_weatherapi_response(&mut stream, request, &mut response_guard)
            .map_err(|e| wire_failure(e, stream.io_code(), stream.may_have_sent()).code)?;
        stream.check()?;
        let current = bounded_fresh(&strict_live, cancel, &actual, &cap)?;
        job.begin_validation(attempt, &current)?;
        let validated = response_guard.decode(plan, &actual, response, clock());
        let mut current = bounded_fresh(&strict_live, cancel, &actual, &cap)?;
        // Just as for the separate QWeather products, wall-clock expiry or rollback
        // during the last native lookup must not yield a Completed job and stale payload.
        let validated = validated.and_then(|value| {
            if value.display_at(clock()).is_none() {
                return Err(ec::AI_INCOMPATIBLE_RESPONSE);
            }
            Ok(value)
        });
        local_guard()?;
        current.now = Instant::now();
        job.publish(attempt, validated, &current)
    })();
    if let Err(code) = result {
        stop(job, code);
    }
    result
}

/// Synthetic connection selection is test-only. Even here the actual writer
/// refuses plaintext and a TLS identity different from fixed WeatherAPI.
#[cfg(all(test, feature = "p4-weatherapi-live-candidate"))]
pub(in crate::network_policy) enum WeatherApiFixtureConnection {
    Exact {
        addr: std::net::SocketAddr,
        ca: Option<rustls::pki_types::CertificateDer<'static>>,
    },
    Plain(std::net::SocketAddr),
    OtherTls {
        addr: std::net::SocketAddr,
        ca: rustls::pki_types::CertificateDer<'static>,
    },
}
#[cfg(all(test, feature = "p4-weatherapi-live-candidate"))]
pub(in crate::network_policy) fn weatherapi_fixture(
    job: &mut Job,
    plan: &super::endpoint::weatherapi::WeatherApiPlan,
    approved: &RequestStamp,
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
    resolve: impl FnOnce(
        super::jobs::WeatherKeyPermit,
        &RequestStamp,
        &str,
        &dyn Fn() -> Result<()>,
    ) -> Result<WeatherApiResolveResult>,
    connection: WeatherApiFixtureConnection,
    received_at: i64,
) -> Result<crate::p4_weather::alternative_forecasts::WeatherApiForecast> {
    weatherapi_fixture_clock(
        job,
        plan,
        approved,
        live,
        cancel,
        resolve,
        connection,
        || received_at,
    )
}

#[cfg(all(test, feature = "p4-weatherapi-live-candidate"))]
pub(in crate::network_policy) fn weatherapi_fixture_clock(
    job: &mut Job,
    plan: &super::endpoint::weatherapi::WeatherApiPlan,
    approved: &RequestStamp,
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
    resolve: impl FnOnce(
        super::jobs::WeatherKeyPermit,
        &RequestStamp,
        &str,
        &dyn Fn() -> Result<()>,
    ) -> Result<WeatherApiResolveResult>,
    connection: WeatherApiFixtureConnection,
    clock: impl Fn() -> i64,
) -> Result<crate::p4_weather::alternative_forecasts::WeatherApiForecast> {
    use super::endpoint::NetworkClass;
    fn connect_fixture<'g>(
        connection: &WeatherApiFixtureConnection,
        c: Instant,
        t: Instant,
        g: &'g dyn Fn() -> Result<()>,
    ) -> Result<BoundedStream<'g>> {
        match connection {
            WeatherApiFixtureConnection::Exact { addr, ca } => {
                dial::connect_weatherapi_fixture(*addr, c, t, g, ca.clone())
            }
            WeatherApiFixtureConnection::Plain(addr) => {
                if !addr.ip().is_loopback() {
                    return Err(ec::AI_PERMISSION_DENIED);
                }
                let ep = EndpointPolicy::new(
                    &format!("http://{addr}"),
                    "/v1",
                    NetworkClass::LoopbackHttp,
                )?;
                dial::connect(&ep, c, t, g)
            }
            WeatherApiFixtureConnection::OtherTls { addr, ca } => {
                if !addr.ip().is_loopback() {
                    return Err(ec::AI_PERMISSION_DENIED);
                }
                let ep = EndpointPolicy::new(
                    &format!("https://{addr}"),
                    "/v1",
                    NetworkClass::LoopbackHttps,
                )?;
                dial::connect_with_test_ca(&ep, c, t, g, ca.clone())
            }
        }
    }
    execute_weatherapi_with(
        job,
        plan,
        approved,
        live,
        cancel,
        resolve,
        &|_, c, t, g| connect_fixture(&connection, c, t, g),
        clock,
    )
}

#[cfg(test)]
pub(crate) fn qweather_loopback<T>(
    addr: std::net::SocketAddr,
    job: &mut Job,
    request: &FrozenRequest,
    approved: &RequestStamp,
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
    secret: zeroize::Zeroizing<Vec<u8>>,
    validate: impl FnOnce(BoundedResponse) -> Result<T>,
) -> Result<T> {
    qweather_loopback_final_check(
        addr,
        job,
        request,
        approved,
        live,
        cancel,
        secret,
        validate,
        |_| Ok(()),
    )
}

#[cfg(test)]
pub(crate) fn qweather_test_installation(root: &std::path::Path, installation: u128) -> Result<()> {
    // Only a fresh synthetic temporary root may get a fixture-selected identity.
    // The actual application identity/activation paths are never changed by this helper.
    if installation == 0 {
        return Err(ec::STORAGE_FAILED);
    }
    let mut marker = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(root.join("network-installation-v1"))
        .map_err(|_| ec::STORAGE_FAILED)?;
    use std::io::Write;
    marker
        .write_all(format!("{installation:032x}").as_bytes())
        .map_err(|_| ec::STORAGE_FAILED)?;
    marker.sync_all().map_err(|_| ec::STORAGE_FAILED)?;
    drop(marker);
    if super::installation::read(root)? != Some(installation) {
        return Err(ec::STORAGE_FAILED);
    }
    Ok(())
}

#[cfg(test)]
pub(crate) fn qweather_loopback_final_check<T>(
    addr: std::net::SocketAddr,
    job: &mut Job,
    request: &FrozenRequest,
    approved: &RequestStamp,
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
    secret: zeroize::Zeroizing<Vec<u8>>,
    validate: impl FnOnce(BoundedResponse) -> Result<T>,
    final_check: impl FnOnce(&T) -> Result<()>,
) -> Result<T> {
    use super::endpoint::NetworkClass;
    use crate::{
        p4_weather_credentials::WeatherCredentialProvider,
        p4_weather_providers::{quota, Provider},
    };
    if !addr.ip().is_loopback() {
        return Err(ec::AI_PERMISSION_DENIED);
    }
    // Test-only temporary attested first activation: never production auto-enrolment.
    struct Tmp(std::path::PathBuf);
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let tmp = Tmp(std::env::temp_dir().join(format!("hd-qw-send-{}", crate::id()?)));
    std::fs::create_dir(&tmp.0).map_err(|_| ec::STORAGE_FAILED)?;
    qweather_test_installation(&tmp.0, approved.binding.installation)?;
    quota::activate_once(&tmp.0, || Ok(())).map_err(quota_error)?;
    let resolve = |permit, stamp: &RequestStamp, _origin: &str, guard: &dyn Fn() -> Result<()>| {
        let receipt =
            quota::prepare_reservation(&tmp.0, Provider::Qweather, guard).map_err(quota_error)?;
        let key = super::credentials::WeatherSendSecret::synthetic_for_test(
            permit,
            stamp,
            WeatherCredentialProvider::Qweather,
            request.endpoint().host(),
            secret,
        )?;
        Ok((key, receipt))
    };
    let ep = EndpointPolicy::new(&format!("http://{addr}"), "/v1", NetworkClass::LoopbackHttp)?;
    execute_qweather_with(
        job,
        request,
        approved,
        live,
        cancel,
        resolve,
        validate,
        final_check,
        &|_, c, t, g| dial::connect(&ep, c, t, g),
    )
}

#[cfg(test)]
pub(crate) fn qweather_loopback_resolver<T>(
    addr: std::net::SocketAddr,
    job: &mut Job,
    request: &FrozenRequest,
    approved: &RequestStamp,
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
    resolve: impl FnOnce(
        super::jobs::WeatherKeyPermit,
        &RequestStamp,
        &str,
        &dyn Fn() -> Result<()>,
    ) -> Result<QWeatherResolveResult>,
    validate: impl FnOnce(BoundedResponse) -> Result<T>,
) -> Result<T> {
    use super::endpoint::NetworkClass;
    if !addr.ip().is_loopback() {
        return Err(ec::AI_PERMISSION_DENIED);
    }
    let ep = EndpointPolicy::new(&format!("http://{addr}"), "/v1", NetworkClass::LoopbackHttp)?;
    execute_qweather_with(
        job,
        request,
        approved,
        live,
        cancel,
        resolve,
        validate,
        |_| Ok(()),
        &|_, c, t, g| dial::connect(&ep, c, t, g),
    )
}

fn execute_with<T>(
    job: &mut Job,
    request: &FrozenRequest,
    approved: &RequestStamp,
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
    validate: impl FnOnce(BoundedResponse) -> Result<T>,
    connect: &Connector<'_>,
) -> Result<T> {
    execute_with_auth(
        job, request, approved, live, cancel, validate, connect, None,
    )
}

#[cfg(test)]
fn execute_authenticated<T>(
    job: &mut Job,
    request: &FrozenRequest,
    approved: &RequestStamp,
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
    resolve: impl FnOnce(&RequestStamp, &FrozenRequest) -> Result<HeaderAuth>,
    validate: impl FnOnce(BoundedResponse) -> Result<T>,
) -> Result<T> {
    let mut resolver = Some(resolve);
    let mut once = |stamp: &RequestStamp, request: &FrozenRequest, _: &dyn Fn() -> Result<()>| {
        resolver.take().ok_or(ec::AI_AUTHORIZATION_CHANGED)?(stamp, request)
    };
    execute_with_auth(
        job,
        request,
        approved,
        live,
        cancel,
        validate,
        &dial::connect,
        Some(&mut once),
    )
}

fn execute_with_auth<T>(
    job: &mut Job,
    request: &FrozenRequest,
    approved: &RequestStamp,
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
    validate: impl FnOnce(BoundedResponse) -> Result<T>,
    connect: &Connector<'_>,
    mut resolve: Option<&mut AuthResolver<'_>>,
) -> Result<T> {
    if !approved.binding.purpose.legacy_weather_allowed() || !request.purpose().legacy_weather_allowed() { stop(job, ec::AI_PERMISSION_DENIED); return Err(ec::AI_PERMISSION_DENIED); }
    // An unrelated ticket cannot mutate this job. For the current job a changed
    // purpose, origin, or digest invalidates the old preview and its dispatch.
    if approved.task_id != job.id() {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    if request.probe_stage() == Some(ProbeStage::Reachability)
        || request.requires_authorized_writer() != resolve.is_some()
    {
        stop(job, ec::AI_PERMISSION_DENIED);
        return Err(ec::AI_PERMISSION_DENIED);
    }
    let actual = match request.stamp(&approved.binding, approved.task_id, approved.expires_at) {
        Ok(stamp) => stamp,
        Err(code) => {
            stop(job, code);
            return Err(code);
        }
    };
    if actual != *approved {
        stop(job, ec::AI_AUTHORIZATION_CHANGED);
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    let cap = Cell::new(job.deadline().min(actual.expires_at));
    let current = match bounded_fresh(live, cancel, &actual, &cap) {
        Ok(p) => p,
        Err(code) => {
            stop(job, code);
            return Err(code);
        }
    };
    let mut dispatch = job.dispatch(&current, &actual)?;
    loop {
        let (attempt, result) = match once(
            dispatch,
            request,
            &actual,
            live,
            cancel,
            &cap,
            connect,
            resolve.take(),
        ) {
            Ok(v) => v,
            Err(code) => {
                stop(job, code);
                return Err(code);
            }
        };
        match result {
            Ok(response) => {
                let current = match bounded_fresh(live, cancel, &actual, &cap) {
                    Ok(p) => p,
                    Err(code) => {
                        stop(job, code);
                        return Err(code);
                    }
                };
                job.begin_validation(attempt, &current)?;
                // Adapter decoding/validation cannot publish a result until after this gate.
                let validated = validate(response);
                let current = match bounded_fresh(live, cancel, &actual, &cap) {
                    Ok(p) => p,
                    Err(code) => {
                        stop(job, code);
                        return Err(code);
                    }
                };
                return job.publish(attempt, validated, &current);
            }
            Err(err) => {
                if matches!(
                    err.code,
                    ec::AI_CANCELLED
                        | ec::AI_AUTHORIZATION_CHANGED
                        | ec::AI_PERMISSION_DENIED
                        | ec::AI_TIMEOUT
                        | ec::SESSION_LOCKED
                ) {
                    stop(job, err.code);
                    return Err(err.code);
                }
                let current = match bounded_fresh(live, cancel, &actual, &cap) {
                    Ok(p) => p,
                    Err(code) => {
                        stop(job, code);
                        return Err(code);
                    }
                };
                match job.after_failure(attempt, err.disposition, &current, &actual)? {
                    Some(next) => {
                        if request.requires_authorized_writer() {
                            stop(job, ec::AI_AUTHORIZATION_CHANGED);
                            return Err(ec::AI_AUTHORIZATION_CHANGED);
                        }
                        dispatch = next;
                    }
                    None => return Err(err.code),
                }
            }
        }
    }
}

/// E3a-2 concrete native send bridge. No external credential resolver is accepted.
/// Each actual network gate rechecks the captured account and, for keyed requests,
/// the exact local credential metadata. This does not retain Accounts while I/O waits.
pub(crate) fn execute_service_probe<T>(
    job: &mut Job,
    request: &FrozenRequest,
    approved: &RequestStamp,
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
    accounts: &Mutex<Accounts>,
    authority: &AccountNetworkAuthority,
    recipient: &ServiceTarget,
    validate: impl FnOnce(BoundedResponse) -> Result<T>,
) -> Result<T> {
    if approved.task_id != job.id() {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    if !request.matches_service(recipient)
        || !request.requires_authorized_writer()
        || !matches!(
            request.probe_stage(),
            Some(ProbeStage::ListModels | ProbeStage::SyntheticInference)
        )
        || request.probe_auth_kind() != Some(recipient.auth_kind())
    {
        stop(job, ec::AI_AUTHORIZATION_CHANGED);
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    let revision = match &approved.binding.actor {
        Authority::Account {
            policy_revision, ..
        } => *policy_revision,
        _ => {
            stop(job, ec::AI_AUTHORIZATION_CHANGED);
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
    };
    let native_live = || {
        let mut p = live()?;
        let mut a = accounts.lock().map_err(|_| ec::INTERNAL_UNAVAILABLE)?;
        let (actor, deadline) = a.network_account_binding(authority, revision)?;
        if actor != approved.binding.actor
            || super::installation::read(a.network_root())? != Some(approved.binding.installation)
        {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        if recipient.auth_kind() == AuthKind::NoKey {
            if approved.binding.secret_revision != 0 {
                return Err(ec::AI_AUTHORIZATION_CHANGED);
            }
        } else {
            a.network_credential_probe_still_current(authority, recipient, approved)?;
        }
        p.authority_expires_at = Some(
            p.authority_expires_at
                .ok_or(ec::AI_AUTHORIZATION_CHANGED)?
                .min(deadline),
        );
        Ok(p)
    };
    let mut resolve = |stamp: &RequestStamp, req: &FrozenRequest, gate: &dyn Fn() -> Result<()>| {
        gate()?;
        let header = if recipient.auth_kind() == AuthKind::NoKey {
            HeaderAuth::no_key(req).map_err(|_| ec::AI_INCOMPATIBLE_RESPONSE)?
        } else {
            let secret = {
                let mut a = accounts.lock().map_err(|_| ec::INTERNAL_UNAVAILABLE)?;
                a.network_credential_for_probe(authority, recipient, stamp, || gate())?
            };
            gate()?;
            HeaderAuth::from_secret(req, stamp, recipient, secret)?
        };
        gate()?;
        Ok(header)
    };
    execute_with_auth(
        job,
        request,
        approved,
        &native_live,
        cancel,
        validate,
        &dial::connect,
        Some(&mut resolve),
    )
}

/// Only the restricted connector's post-connect resolver can construct this read capability.
/// It is neither a confirmed preview nor a public way to read credential bytes.
pub(super) struct ConnectedAnalysisKey<'a> {
    stamp: &'a RequestStamp,
    recipient: &'a ServiceTarget,
}
impl ConnectedAnalysisKey<'_> {
    pub(super) fn stamp(&self) -> &RequestStamp {
        self.stamp
    }
    pub(super) fn recipient(&self) -> &ServiceTarget {
        self.recipient
    }
}

/// A separate, member-authorized send operation. A model-test authorization cannot enter
/// this path, even if origin, model, slot and exact timestamps otherwise match.
pub(crate) fn execute_service_analysis<T>(
    job: &mut Job,
    request: &FrozenRequest,
    approved: &RequestStamp,
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
    accounts: &Mutex<Accounts>,
    account: &AccountNetworkAuthority,
    member: &crate::MemberAuthority,
    recipient: &ServiceTarget,
    slot_revision: u64,
    validate: impl FnOnce(BoundedResponse) -> Result<T>,
) -> Result<T> {
    use super::grants::{Payload, Purpose};
    if approved.task_id != job.id() {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    if !request.is_analysis_for(recipient)
        || !request.requires_authorized_writer()
        || approved.binding.purpose != Purpose::AiAnalysis
        || approved.payload != Payload::ConfirmedFacts
        || !matches!(approved.binding.actor, Authority::Member { .. })
    {
        stop(job, ec::AI_AUTHORIZATION_CHANGED);
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    // The owner (settings, evidence, consent, job, reference) and the captured native session
    // must both still be current. Each owner internally drops its lock; never call live or
    // block on network I/O from inside the Accounts lock. No web-supplied credential resolver.
    let native_live = || {
        let mut policy = live()?;
        let native = accounts
            .lock()
            .map_err(|_| ec::INTERNAL_UNAVAILABLE)?
            .analysis_send_current(account, member, recipient, approved, slot_revision)?;
        policy.authority_expires_at = Some(
            policy
                .authority_expires_at
                .ok_or(ec::AI_AUTHORIZATION_CHANGED)?
                .min(native),
        );
        Ok(policy)
    };
    let mut resolve = |stamp: &RequestStamp, req: &FrozenRequest, gate: &dyn Fn() -> Result<()>| {
        gate()?;
        let header = if recipient.auth_kind() == AuthKind::NoKey {
            HeaderAuth::analysis_no_key(req, stamp, recipient)?
        } else {
            let key = accounts
                .lock()
                .map_err(|_| ec::INTERNAL_UNAVAILABLE)?
                .network_credential_for_analysis(
                    account,
                    member,
                    ConnectedAnalysisKey { stamp, recipient },
                    gate,
                )?;
            gate()?;
            HeaderAuth::analysis_from_secret(req, stamp, recipient, key)?
        };
        gate()?;
        Ok(header)
    };
    execute_with_auth(
        job,
        request,
        approved,
        &native_live,
        cancel,
        validate,
        &dial::connect,
        Some(&mut resolve),
    )
}

/// Explicit separate handshake job. No application request or credential read; success
/// describes only the accepted TCP/TLS connection for the frozen recipient, not authentication.
pub(crate) fn probe_reachability(
    job: &mut Job,
    request: &FrozenRequest,
    approved: &RequestStamp,
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
) -> Result<()> {
    if approved.task_id != job.id() {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    let run = (|| {
        if request.probe_stage() != Some(ProbeStage::Reachability) {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        let actual = request.stamp(&approved.binding, approved.task_id, approved.expires_at)?;
        if actual != *approved {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        let cap = Cell::new(job.deadline().min(actual.expires_at));
        let current = bounded_fresh(live, cancel, &actual, &cap)?;
        let attempt = job.dispatch(&current, &actual)?.consume_for(&actual)?;
        let guard = || actual_gate(&actual, attempt, live, cancel, &cap);
        guard()?;
        let mut stream = dial::connect(
            request.endpoint(),
            attempt.connect_deadline(),
            attempt.total_deadline(),
            &guard,
        )?;
        stream.check()?;
        drop(stream); // no write_request, no HeaderAuth
        let current = bounded_fresh(live, cancel, &actual, &cap)?;
        job.begin_validation(attempt, &current)?;
        let current = bounded_fresh(live, cancel, &actual, &cap)?;
        job.publish(attempt, Ok(()), &current)
    })();
    if let Err(code) = run {
        stop(job, code);
    }
    run
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network_policy::{
        endpoint::{NetworkClass, ProbeProtocol, WeatherProduct},
        grants::{test_request_for, Target},
        jobs::JobIssuer,
    };
    use std::{
        cell::RefCell,
        io::{Read, Write},
        net::{TcpListener, TcpStream},
        thread,
        time::Duration,
    };

    fn local(listener: &TcpListener, tls: bool) -> EndpointPolicy {
        EndpointPolicy::new(
            &format!(
                "{}://{}",
                if tls { "https" } else { "http" },
                listener.local_addr().unwrap()
            ),
            "/v1",
            if tls {
                NetworkClass::LoopbackHttps
            } else {
                NetworkClass::LoopbackHttp
            },
        )
        .unwrap()
    }
    fn prepared(req: &FrozenRequest) -> (Job, PolicySnapshot, RequestStamp) {
        let mut job = JobIssuer::new()
            .unwrap()
            .create(req.purpose(), Instant::now())
            .unwrap();
        let (mut p, mut raw) = test_request_for(req.purpose(), job.id());
        raw.binding.target = Target::Service(req.endpoint().origin().to_owned());
        let stamp = req
            .stamp(
                &raw.binding,
                job.id(),
                Instant::now() + Duration::from_secs(8),
            )
            .unwrap();
        p.now = Instant::now();
        p.binding = Some(stamp.binding.clone());
        p.confirmed = Some(stamp.clone());
        p.authority_expires_at = Some(stamp.expires_at);
        job.authorize(decide(&p, &stamp).unwrap(), &p).unwrap();
        (job, p, stamp)
    }
    fn bytes(req: &FrozenRequest) -> Vec<u8> {
        let mut expected = Vec::new();
        wire::write_request(&mut expected, req).unwrap();
        expected
    }
    fn read_expected<S: Read>(socket: &mut S, expected: &[u8]) {
        let mut got = vec![0; expected.len()];
        socket.read_exact(&mut got).unwrap();
        assert_eq!(got, expected);
    }
    fn reply<S: Write>(socket: &mut S) {
        socket
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nOK")
            .unwrap();
        socket.flush().unwrap();
    }
    fn checked(reply: BoundedResponse) -> Result<bool> {
        if reply.status == 200 && reply.body.as_slice() == b"OK" {
            Ok(true)
        } else {
            Err(ec::AI_INCOMPATIBLE_RESPONSE)
        }
    }
    fn accept_bounded(listener: &TcpListener) -> TcpStream {
        listener.set_nonblocking(true).unwrap();
        let until = Instant::now() + Duration::from_secs(4);
        loop {
            match listener.accept() {
                Ok((socket, _)) => {
                    socket.set_nonblocking(false).unwrap();
                    return socket;
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < until => {
                    thread::sleep(Duration::from_millis(5))
                }
                Err(e) => panic!("synthetic accept failed: {:?}", e.kind()),
            }
        }
    }
    fn configure(socket: &TcpStream) {
        socket
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        socket
            .set_write_timeout(Some(Duration::from_secs(3)))
            .unwrap();
    }

    // E3a-2: test a real isolated loopback lifecycle, not a mocked successful connection.
    fn service(listener: &TcpListener) -> crate::p4_ai_registry::ServiceTarget {
        use crate::p4_ai_registry::{configure_target, AuthKind, EndpointInput, CATALOG_VERSION};
        configure_target(
            CATALOG_VERSION,
            "custom",
            ProbeProtocol::ChatCompletions,
            AuthKind::NoKey,
            EndpointInput::Custom {
                origin: &format!("http://{}", listener.local_addr().unwrap()),
                prefix: "/v1",
                class: NetworkClass::LoopbackHttp,
            },
        )
        .unwrap()
    }
    #[test]
    fn e3_reachability_does_not_send_http_or_authorize_inference() {
        use crate::network_policy::endpoint::ProbeStage;
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let target = service(&listener);
        let req =
            FrozenRequest::service_probe(&target, ProbeStage::Reachability, "fixture").unwrap();
        let (mut job, p, stamp) = prepared(&req);
        let server = thread::spawn(move || {
            let mut s = accept_bounded(&listener);
            configure(&s);
            let mut got = Vec::new();
            s.read_to_end(&mut got).unwrap();
            assert!(got.is_empty());
        });
        assert_eq!(
            probe_reachability(
                &mut job,
                &req,
                &stamp,
                &|| Ok(p.clone()),
                &CancelHandle::default()
            ),
            Ok(())
        );
        assert_eq!(job.state(), State::Completed);
        server.join().unwrap();
    }
    #[test]
    fn e3_authorized_probe_resolver_occurs_after_connect_and_old_path_refuses() {
        use crate::network_policy::endpoint::ProbeStage;
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let target = service(&listener);
        let req = FrozenRequest::service_probe(&target, ProbeStage::SyntheticInference, "fixture")
            .unwrap();
        let (mut old, p, oldstamp) = prepared(&req);
        listener.set_nonblocking(true).unwrap();
        assert!(execute(
            &mut old,
            &req,
            &oldstamp,
            &|| Ok(p.clone()),
            &CancelHandle::default(),
            checked
        )
        .is_err());
        assert!(matches!(listener.accept(),Err(e) if e.kind()==std::io::ErrorKind::WouldBlock));
        let (accepted_tx, accepted_rx) = std::sync::mpsc::channel();
        let (mut job, p, stamp) = prepared(&req);
        let expected = {
            let mut bytes = Vec::new();
            let a = wire::HeaderAuth::no_key(&req).unwrap();
            wire::write_authorized_request(&mut bytes, &req, &a).unwrap();
            bytes
        };
        let server = thread::spawn(move || {
            let mut s = accept_bounded(&listener);
            configure(&s);
            accepted_tx.send(()).unwrap();
            read_expected(&mut s, &expected);
            reply(&mut s);
        });
        assert_eq!(
            execute_authenticated(
                &mut job,
                &req,
                &stamp,
                &|| Ok(p.clone()),
                &CancelHandle::default(),
                |actual, request| {
                    assert!(actual == &stamp);
                    accepted_rx.recv_timeout(Duration::from_secs(2)).unwrap();
                    wire::HeaderAuth::no_key(request).map_err(|_| ec::AI_INCOMPATIBLE_RESPONSE)
                },
                checked
            ),
            Ok(true)
        );
        assert_eq!(job.state(), State::Completed);
        server.join().unwrap();
    }
    #[test]
    fn e3_revocation_after_resolver_suppresses_all_application_bytes() {
        use crate::network_policy::endpoint::ProbeStage;
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let target = service(&listener);
        let req = FrozenRequest::service_probe(&target, ProbeStage::SyntheticInference, "fixture")
            .unwrap();
        let (mut job, p, stamp) = prepared(&req);
        let p = RefCell::new(p);
        let server = thread::spawn(move || {
            let mut s = accept_bounded(&listener);
            configure(&s);
            let mut bytes = Vec::new();
            s.read_to_end(&mut bytes).unwrap();
            assert!(bytes.is_empty());
        });
        assert_eq!(
            execute_authenticated(
                &mut job,
                &req,
                &stamp,
                &|| Ok(p.borrow().clone()),
                &CancelHandle::default(),
                |_, request| {
                    let a = wire::HeaderAuth::no_key(request)
                        .map_err(|_| ec::AI_INCOMPATIBLE_RESPONSE)?;
                    p.borrow_mut().enabled = false;
                    Ok(a)
                },
                checked
            ),
            Err(ec::AI_AUTHORIZATION_CHANGED)
        );
        server.join().unwrap();
    }

    // Exercise the concrete path, including the real Accounts/SQLCipher gates before every
    // network operation and again after local decoding. No real account, vendor or report.
    fn analysis_loopback(kind: AuthKind, invalidate_before_publish: bool) -> Result<()> {
        use crate::{
            network_policy::installation,
            p4_ai_registry::{configure_target, EndpointInput, CATALOG_VERSION},
            p4_evidence::*,
        };
        struct Temp(std::path::PathBuf);
        impl Drop for Temp {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        eprintln!("CI member-analysis stage: temp-root");
        let root = Temp(std::env::temp_dir().join(format!("hd-member-analysis-{}", crate::id()?)));
        eprintln!("CI member-analysis stage: accounts-new");
        let mut a = Accounts::new(root.0.clone())?;
        eprintln!("CI member-analysis stage: account-authenticate");
        let family = a.authenticate(
            "Synthetic member transport",
            "Synthetic-only account credential!",
            true,
        )?;
        eprintln!("CI member-analysis stage: member-enter");
        let session = a.enter(&family.token, &family.self_member_id)?;
        eprintln!("CI member-analysis stage: member-authority");
        let member = a.capture_member(&session.token)?;
        eprintln!("CI member-analysis stage: account-authority");
        let account = a.capture_account(&session.token)?;
        eprintln!("CI member-analysis stage: loopback-bind");
        let listener =
            TcpListener::bind(("127.0.0.1", 0)).map_err(|_| ec::AI_NETWORK_UNAVAILABLE)?;
        eprintln!("CI member-analysis stage: recipient");
        let recipient = configure_target(
            CATALOG_VERSION,
            "custom",
            ProbeProtocol::ChatCompletions,
            kind,
            EndpointInput::Custom {
                origin: &format!("http://{}", listener.local_addr().unwrap()),
                prefix: "/v1",
                class: NetworkClass::LoopbackHttp,
            },
        )?;
        eprintln!("CI member-analysis stage: installation");
        let installation = installation::initialize(a.network_root())?;
        eprintln!("CI member-analysis stage: member-binding");
        let (actor, deadline) = a.network_member_binding(&member, 8)?;
        struct Owner<'a> {
            a: Mutex<Accounts>,
            account: &'a AccountNetworkAuthority,
            key_revision: u64,
        }
        impl Drop for Owner<'_> {
            fn drop(&mut self) {
                if self.key_revision != 0 {
                    if let Ok(a) = self.a.get_mut() {
                        let _ = a.network_credential_revoke(self.account, 31, self.key_revision);
                    }
                }
            }
        }
        eprintln!("CI member-analysis stage: credential-save");
        let key_revision = match kind {
            AuthKind::NoKey => 0,
            #[cfg(windows)]
            AuthKind::Bearer => {
                a.network_credential_save(
                    &account,
                    31,
                    &crate::network_policy::credentials::CredentialTarget::for_service(
                        &recipient, 32,
                    )?,
                    0,
                    zeroize::Zeroizing::new(b"synthetic-member-bridge-key".to_vec()),
                )?
                .revision
            }
            _ => return Err(ec::INPUT_INVALID),
        };
        eprintln!("CI member-analysis stage: credential-save-complete");
        let owner = Owner {
            a: Mutex::new(a),
            account: &account,
            key_revision,
        };
        let source = "a".repeat(32);
        let facts = FactBundleV1 {
            schema: 1,
            scope: EvidenceScope::SingleReport,
            sources: vec![EvidenceSource {
                source_alias: source.clone(),
            }],
            facts: vec![EvidenceFact {
                evidence_id: "b".repeat(32),
                source_alias: source,
                metric_code: "ldl-c".into(),
                date: "2026-01-01".into(),
                value: "2.30".into(),
                unit: "mmol/L".into(),
            }],
            comparisons: vec![],
        };
        eprintln!("CI member-analysis stage: freeze-request");
        let request = FrozenRequest::service_analysis(&recipient, "test-model", &facts)?;
        eprintln!("CI member-analysis stage: job-create");
        let mut job = JobIssuer::new()?.create(request.purpose(), Instant::now())?;
        let (mut policy, mut raw) = test_request_for(request.purpose(), job.id());
        raw.binding.actor = actor;
        raw.binding.installation = installation;
        raw.binding.secret_revision = key_revision;
        raw.binding.target = Target::Service(recipient.origin().into());
        eprintln!("CI member-analysis stage: stamp");
        let stamp = request.stamp(
            &raw.binding,
            job.id(),
            Instant::now() + Duration::from_secs(12),
        )?;
        policy.binding = Some(stamp.binding.clone());
        policy.confirmed = Some(stamp.clone());
        policy.authority_expires_at = Some(deadline);
        eprintln!("CI member-analysis stage: authorize");
        job.authorize(decide(&policy, &stamp)?, &policy)?;
        let key_header = if kind == AuthKind::Bearer {
            "Authorization: Bearer synthetic-member-bridge-key\r\n"
        } else {
            ""
        };
        let mut expected=format!("POST {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\nAccept-Encoding: identity\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{}\r\n", request.request_target(), request.host_header(),request.body().len(),key_header).into_bytes();
        expected.extend_from_slice(request.body());
        let server = thread::spawn(move || {
            let mut stream = accept_bounded(&listener);
            configure(&stream);
            read_expected(&mut stream, &expected);
            reply(&mut stream);
        });
        eprintln!("CI member-analysis stage: dispatch");
        let delivered = execute_service_analysis(
            &mut job,
            &request,
            &stamp,
            &|| Ok(policy.clone()),
            &CancelHandle::default(),
            &owner.a,
            &account,
            &member,
            &recipient,
            key_revision,
            |response| {
                if invalidate_before_publish {
                    owner
                        .a
                        .lock()
                        .map_err(|_| ec::INTERNAL_UNAVAILABLE)?
                        .leave(&session.token)?;
                }
                checked(response)
            },
        );
        eprintln!("CI member-analysis stage: join");
        server.join().unwrap();
        if invalidate_before_publish {
            assert_eq!(delivered, Err(ec::AI_AUTHORIZATION_CHANGED));
            assert_ne!(job.state(), State::Completed);
        } else {
            assert_eq!(delivered, Ok(true));
            assert_eq!(job.state(), State::Completed);
        }
        Ok(())
    }

    #[test]
    fn member_analysis_no_key_actual_loopback_and_withhold_after_member_exit() -> Result<()> {
        analysis_loopback(AuthKind::NoKey, false)?;
        analysis_loopback(AuthKind::NoKey, true)
    }
    #[cfg(windows)]
    #[test]
    fn member_analysis_actual_windows_test_credential_on_loopback() -> Result<()> {
        analysis_loopback(AuthKind::Bearer, false)
    }
    #[cfg(windows)]
    #[test]
    fn e3_native_windows_keyed_synthetic_loopback_does_not_reenter_accounts() -> Result<()> {
        use crate::network_policy::{credentials::CredentialTarget, endpoint::ProbeStage};
        use crate::p4_ai_registry::{configure_target, AuthKind, EndpointInput, CATALOG_VERSION};
        use zeroize::Zeroizing;
        let root = std::env::temp_dir().join(format!("hd-e3-native-probe-{}", crate::id()?));
        struct Temp(std::path::PathBuf);
        impl Drop for Temp {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let tmp = Temp(root);
        let mut accounts = Accounts::new(tmp.0.clone())?;
        let family = accounts.authenticate(
            "Synthetic keyed loopback",
            "Synthetic P4 owner password!",
            true,
        )?;
        let authority = accounts.capture_account(&family.token)?;
        let listener =
            TcpListener::bind(("127.0.0.1", 0)).map_err(|_| ec::AI_NETWORK_UNAVAILABLE)?;
        let target = configure_target(
            CATALOG_VERSION,
            "custom",
            ProbeProtocol::ChatCompletions,
            AuthKind::Bearer,
            EndpointInput::Custom {
                origin: &format!("http://{}", listener.local_addr().unwrap()),
                prefix: "/v1",
                class: NetworkClass::LoopbackHttp,
            },
        )?;
        let credential_target = CredentialTarget::for_service(&target, 32)?;
        let status = accounts.network_credential_save(
            &authority,
            31,
            &credential_target,
            0,
            Zeroizing::new(b"synthetic-loopback-key".to_vec()),
        )?;
        // The test namespace is compile-time isolated. Revoke even if the probe fails/panics.
        struct Cleanup<'a> {
            accounts: Mutex<Accounts>,
            authority: &'a AccountNetworkAuthority,
            revision: u64,
        }
        impl Drop for Cleanup<'_> {
            fn drop(&mut self) {
                if let Ok(mut a) = self.accounts.lock() {
                    let _ = a.network_credential_revoke(self.authority, 31, self.revision);
                }
            }
        }
        let owner = Cleanup {
            accounts: Mutex::new(accounts),
            authority: &authority,
            revision: status.revision,
        };
        let req = FrozenRequest::service_probe(&target, ProbeStage::SyntheticInference, "fixture")?;
        let mut job = JobIssuer::new()?.create(req.purpose(), Instant::now())?;
        let (mut p, mut raw) = test_request_for(req.purpose(), job.id());
        let (actor, deadline, installation) = {
            let mut a = owner
                .accounts
                .lock()
                .map_err(|_| ec::INTERNAL_UNAVAILABLE)?;
            let (actor, deadline) = a.network_account_binding(&authority, 14)?;
            let installation = super::super::installation::read(a.network_root())?
                .ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
            (actor, deadline, installation)
        };
        raw.binding.actor = actor;
        raw.binding.installation = installation;
        raw.binding.service = 31;
        raw.binding.endpoint_revision = 32;
        raw.binding.secret_revision = status.revision;
        raw.binding.target = Target::Service(target.origin().into());
        let stamp = req.stamp(
            &raw.binding,
            job.id(),
            Instant::now() + Duration::from_secs(12),
        )?;
        p.now = Instant::now();
        p.binding = Some(stamp.binding.clone());
        p.confirmed = Some(stamp.clone());
        p.authority_expires_at = Some(deadline);
        job.authorize(decide(&p, &stamp)?, &p)?;
        let target_header=format!("POST {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\nAccept-Encoding: identity\r\nContent-Type: application/json\r\nContent-Length: {}\r\nAuthorization: Bearer synthetic-loopback-key\r\n\r\n",req.request_target(),req.host_header(),req.body().len());
        let mut expected = target_header.into_bytes();
        expected.extend_from_slice(req.body());
        let server = thread::spawn(move || {
            let mut s = accept_bounded(&listener);
            configure(&s);
            read_expected(&mut s, &expected);
            reply(&mut s);
        });
        let result = execute_service_probe(
            &mut job,
            &req,
            &stamp,
            &|| Ok(p.clone()),
            &CancelHandle::default(),
            &owner.accounts,
            &authority,
            &target,
            checked,
        );
        // No actual provider involved; only a one-use synthetic Key in the test vault.
        server.join().unwrap();
        assert_eq!(result, Ok(true));
        assert_eq!(job.state(), State::Completed);
        let revoked = owner
            .accounts
            .lock()
            .map_err(|_| ec::INTERNAL_UNAVAILABLE)?
            .network_credential_revoke(&authority, 31, status.revision)?;
        assert!(!revoked.has_key);
        Ok(())
    }

    #[test]
    fn exact_frozen_request_sent_once_to_synthetic_loopback_and_validated() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let req = FrozenRequest::model_probe(
            &local(&listener, false),
            ProbeProtocol::ChatCompletions,
            "test-model",
        )
        .unwrap();
        let expected = bytes(&req);
        let server = thread::spawn(move || {
            let mut s = accept_bounded(&listener);
            configure(&s);
            read_expected(&mut s, &expected);
            reply(&mut s);
        });
        let (mut job, p, stamp) = prepared(&req);
        assert_eq!(
            execute(
                &mut job,
                &req,
                &stamp,
                &|| Ok(p.clone()),
                &CancelHandle::default(),
                checked
            ),
            Ok(true)
        );
        assert_eq!(job.state(), State::Completed);
        assert!(execute(
            &mut job,
            &req,
            &stamp,
            &|| Ok(p.clone()),
            &CancelHandle::default(),
            checked
        )
        .is_err());
        server.join().unwrap();
    }
    #[test]
    fn frozen_model_change_and_revoked_permission_make_no_http_connection() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        listener.set_nonblocking(true).unwrap();
        let e = local(&listener, false);
        let original =
            FrozenRequest::model_probe(&e, ProbeProtocol::ChatCompletions, "model-one").unwrap();
        let alternate =
            FrozenRequest::model_probe(&e, ProbeProtocol::ChatCompletions, "model-two").unwrap();
        let (mut job, p, stamp) = prepared(&original);
        assert_eq!(
            execute(
                &mut job,
                &alternate,
                &stamp,
                &|| Ok(p.clone()),
                &CancelHandle::default(),
                checked
            ),
            Err(ec::AI_AUTHORIZATION_CHANGED)
        );
        assert_eq!(job.state(), State::Revoked);
        assert_eq!(
            listener.accept().err().unwrap().kind(),
            std::io::ErrorKind::WouldBlock
        );
        let (mut other, mut current, other_stamp) = prepared(&original);
        current.invalidate_device().unwrap();
        assert!(execute(
            &mut other,
            &original,
            &other_stamp,
            &|| Ok(current.clone()),
            &CancelHandle::default(),
            checked
        )
        .is_err());
        assert_eq!(
            listener.accept().err().unwrap().kind(),
            std::io::ErrorKind::WouldBlock
        );
    }
    #[test]
    fn another_tasks_ticket_rejected_without_mutating_correct_task() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        listener.set_nonblocking(true).unwrap();
        let req = FrozenRequest::model_probe(
            &local(&listener, false),
            ProbeProtocol::ChatCompletions,
            "test-model",
        )
        .unwrap();
        let (mut job, p, _) = prepared(&req);
        let (_, _, other_stamp) = prepared(&req);
        assert_eq!(
            execute(
                &mut job,
                &req,
                &other_stamp,
                &|| Ok(p.clone()),
                &CancelHandle::default(),
                checked
            ),
            Err(ec::AI_AUTHORIZATION_CHANGED)
        );
        assert_eq!(job.state(), State::Authorized);
        assert_eq!(
            listener.accept().err().unwrap().kind(),
            std::io::ErrorKind::WouldBlock
        );
    }
    #[test]
    fn shortened_native_authority_deadline_never_reextends() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let req = FrozenRequest::model_probe(
            &local(&listener, false),
            ProbeProtocol::ChatCompletions,
            "test-model",
        )
        .unwrap();
        let (_, mut p, stamp) = prepared(&req);
        let cap = Cell::new(stamp.expires_at);
        let shorter = Instant::now() + Duration::from_secs(2);
        p.authority_expires_at = Some(shorter);
        assert_eq!(
            bounded_fresh(&|| Ok(p.clone()), &CancelHandle::default(), &stamp, &cap)
                .unwrap()
                .authority_expires_at,
            Some(shorter)
        );
        p.authority_expires_at = Some(stamp.expires_at);
        assert_eq!(
            bounded_fresh(&|| Ok(p.clone()), &CancelHandle::default(), &stamp, &cap)
                .unwrap()
                .authority_expires_at,
            Some(shorter)
        );
        assert_eq!(cap.get(), shorter);
    }
    #[test]
    fn revocation_after_connect_before_first_http_write_sends_zero_business_bytes() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let req = FrozenRequest::model_probe(
            &local(&listener, false),
            ProbeProtocol::ChatCompletions,
            "test-model",
        )
        .unwrap();
        let server = thread::spawn(move || {
            let mut s = accept_bounded(&listener);
            configure(&s);
            let mut one = [0u8; 1];
            assert_eq!(s.read(&mut one).unwrap(), 0);
        });
        let (mut job, p, stamp) = prepared(&req);
        let live = RefCell::new(p);
        let result = execute_with(
            &mut job,
            &req,
            &stamp,
            &|| Ok(live.borrow().clone()),
            &CancelHandle::default(),
            checked,
            &|ep, cd, td, guard| {
                let stream = dial::connect(ep, cd, td, guard)?;
                live.borrow_mut().invalidate_device()?;
                Ok(stream)
            },
        );
        assert_eq!(result, Err(ec::AI_AUTHORIZATION_CHANGED));
        assert_eq!(job.state(), State::Revoked);
        server.join().unwrap();
    }
    #[test]
    fn cancellation_during_response_withholds_result() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let req = FrozenRequest::model_probe(
            &local(&listener, false),
            ProbeProtocol::Responses,
            "test-model",
        )
        .unwrap();
        let expected = bytes(&req);
        let cancel = CancelHandle::default();
        let c = cancel.clone();
        let server = thread::spawn(move || {
            let mut s = accept_bounded(&listener);
            configure(&s);
            read_expected(&mut s, &expected);
            c.cancel();
            let _ = s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nOK");
        });
        let (mut job, p, stamp) = prepared(&req);
        let called = Cell::new(false);
        let result = execute(&mut job, &req, &stamp, &|| Ok(p.clone()), &cancel, |_| {
            called.set(true);
            Ok(true)
        });
        assert_eq!(result, Err(ec::AI_CANCELLED));
        assert_eq!(job.state(), State::Cancelled);
        assert!(!called.get());
        server.join().unwrap();
    }
    #[test]
    fn revocation_during_native_validation_withholds_valid_late_value() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let req = FrozenRequest::model_probe(
            &local(&listener, false),
            ProbeProtocol::Responses,
            "test-model",
        )
        .unwrap();
        let expected = bytes(&req);
        let server = thread::spawn(move || {
            let mut s = accept_bounded(&listener);
            configure(&s);
            read_expected(&mut s, &expected);
            reply(&mut s);
        });
        let (mut job, p, stamp) = prepared(&req);
        let current = RefCell::new(p);
        let result = execute(
            &mut job,
            &req,
            &stamp,
            &|| Ok(current.borrow().clone()),
            &CancelHandle::default(),
            |response| {
                checked(response)?;
                current.borrow_mut().invalidate_device()?;
                Ok(true)
            },
        );
        assert_eq!(result, Err(ec::AI_AUTHORIZATION_CHANGED));
        assert_eq!(job.state(), State::Revoked);
        server.join().unwrap();
    }
    #[test]
    fn unknown_delivery_never_retries_weather_after_a_real_request() {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let second = listener.try_clone().unwrap();
        let req = FrozenRequest::weather(
            &local(&listener, false),
            "101280601",
            &[WeatherProduct::Current],
        )
        .unwrap();
        let expected = bytes(&req);
        let server = thread::spawn(move || {
            let mut s = accept_bounded(&listener);
            configure(&s);
            read_expected(&mut s, &expected); /* close without response */
        });
        let (mut job, p, stamp) = prepared(&req);
        assert!(execute(
            &mut job,
            &req,
            &stamp,
            &|| Ok(p.clone()),
            &CancelHandle::default(),
            checked
        )
        .is_err());
        server.join().unwrap();
        second.set_nonblocking(true).unwrap();
        assert_eq!(
            second.accept().err().unwrap().kind(),
            std::io::ErrorKind::WouldBlock
        );
        assert_eq!(job.state(), State::Failed);
    }
    #[test]
    fn public_weather_before_send_retries_at_most_twice_and_ai_never_retries() {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let ep = local(&listener, false);
        use std::sync::atomic::AtomicUsize;
        static CALLS: AtomicUsize = AtomicUsize::new(0);
        fn unavailable<'g>(
            _: &EndpointPolicy,
            _: Instant,
            _: Instant,
            _: &'g dyn Fn() -> Result<()>,
        ) -> Result<BoundedStream<'g>> {
            CALLS.fetch_add(1, Ordering::Relaxed);
            Err(ec::AI_NETWORK_UNAVAILABLE)
        }
        for (req, want) in [
            (
                FrozenRequest::weather(&ep, "101280601", &[WeatherProduct::Current]).unwrap(),
                3,
            ),
            (
                FrozenRequest::model_probe(&ep, ProbeProtocol::ChatCompletions, "test-model")
                    .unwrap(),
                1,
            ),
            (FrozenRequest::analysis_fixture(&ep), 1),
        ] {
            let (mut job, p, stamp) = prepared(&req);
            CALLS.store(0, Ordering::Relaxed);
            let r = execute_with(
                &mut job,
                &req,
                &stamp,
                &|| Ok(p.clone()),
                &CancelHandle::default(),
                checked,
                &unavailable,
            );
            assert_eq!(r, Err(ec::AI_NETWORK_UNAVAILABLE));
            assert_eq!(CALLS.load(Ordering::Relaxed), want);
            assert_eq!(job.state(), State::Failed);
        }
    }
    #[test]
    fn trusted_synthetic_tls_end_to_end_keeps_frozen_payload_and_validation() {
        use rustls::{pki_types::PrivatePkcs8KeyDer, ServerConfig, ServerConnection, StreamOwned};
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let req = FrozenRequest::model_probe(
            &local(&listener, true),
            ProbeProtocol::ChatCompletions,
            "test-model",
        )
        .unwrap();
        let expected = bytes(&req);
        let synthetic = rcgen::generate_simple_self_signed(vec!["127.0.0.1".into()]).unwrap();
        let certificate = synthetic.cert.der().clone();
        let trust = certificate.clone();
        let key = PrivatePkcs8KeyDer::from(synthetic.key_pair.serialize_der());
        let server_config =
            ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
                .with_safe_default_protocol_versions()
                .unwrap()
                .with_no_client_auth()
                .with_single_cert(vec![certificate], key.into())
                .unwrap();
        let server = thread::spawn(move || {
            let socket = accept_bounded(&listener);
            configure(&socket);
            let conn = ServerConnection::new(Arc::new(server_config)).unwrap();
            let mut s = StreamOwned::new(conn, socket);
            read_expected(&mut s, &expected);
            reply(&mut s);
            s.conn.send_close_notify();
            let _ = s.flush();
        });
        let (mut job, p, stamp) = prepared(&req);
        let result = execute_with(
            &mut job,
            &req,
            &stamp,
            &|| Ok(p.clone()),
            &CancelHandle::default(),
            checked,
            &|ep, cd, td, g| dial::connect_with_test_ca(ep, cd, td, g, trust.clone()),
        );
        assert_eq!(result, Ok(true));
        assert_eq!(job.state(), State::Completed);
        server.join().unwrap();
    }
}
