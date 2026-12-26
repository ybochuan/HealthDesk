use super::*;
use crate::network_policy::grants::Target;
use std::time::Duration;
const TEST_KEY: &[u8] = b"DemoKey9876543";
const NOW: i64 = 1798164000;
fn binding(plan: &WeatherApiPlan) -> Binding {
    Binding {
        purpose: plan.request().purpose(),
        actor: Authority::Account {
            account: 2,
            principal: 3,
            generation: 4,
            policy_revision: 11,
        },
        installation: 6,
        device_epoch: 7,
        service: crate::p4_weather_credentials::WeatherCredentialProvider::Weatherapi.service(),
        endpoint_revision: 9,
        secret_revision: 10,
        consent_revision: 11,
        target: Target::Service(ORIGIN.into()),
    }
}
fn stamp(plan: &WeatherApiPlan) -> RequestStamp {
    plan.stamp(&binding(plan), 12, Instant::now() + Duration::from_secs(60))
        .unwrap()
}
fn sealed(plan: &WeatherApiPlan, stamp: &RequestStamp) -> Result<SecretQuery> {
    SecretQuery::seal_test(plan, stamp, Zeroizing::new(TEST_KEY.to_vec()))
}
#[derive(Default)]
struct FakeSink(usize);
impl CheckedSink for FakeSink {
    fn check(&mut self) -> Result<()> {
        Ok(())
    }
    fn write(&mut self, bytes: &[u8]) -> Result<usize> {
        self.0 += bytes.len();
        Ok(bytes.len())
    }
    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}
fn sent(plan: &WeatherApiPlan, s: &RequestStamp) -> ResponseGuard {
    let mut fake = FakeSink::default();
    sealed(plan, s)
        .unwrap()
        .simulate_checked_sink(plan, s, &mut fake)
        .unwrap()
}
fn body(status: u16, raw: &[u8]) -> BoundedResponse {
    BoundedResponse {
        status,
        body: Zeroizing::new(raw.to_vec()),
        gzip: false,
    }
}
fn good_json() -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({
        "location":{"name":"synthetic","lat":22.55,"lon":114.07,"tz_id":"Asia/Shanghai",
            "localtime_epoch":NOW,"localtime":"2026-12-25 10:00"},
        "current":{"last_updated_epoch":NOW,"last_updated":"2026-12-25 10:00","temp_c":0},
        "forecast":{"forecastday":[{"date":"2026-12-25","date_epoch":NOW-7200,"day":{"mintemp_c":0,"maxtemp_c":8}}]}
    })).unwrap()
}
#[test]
fn closed_prepare_distinct_frozen_public_digest_and_generic_writer_no_bytes() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    if cfg!(all(
        windows,
        debug_assertions,
        feature = "p4-weatherapi-live-candidate"
    )) {
        assert!(WeatherApiPlan::prepare(PublicCity::Shenzhen).is_ok());
    } else {
        assert!(matches!(
            WeatherApiPlan::prepare(PublicCity::Shenzhen),
            Err(ec::AI_PERMISSION_DENIED)
        ));
    }
    let a = WeatherApiPlan::candidate(PublicCity::Shenzhen).unwrap();
    let b = WeatherApiPlan::candidate(PublicCity::Shenzhen).unwrap();
    assert_ne!(a.request().digest(), b.request().digest());
    assert_eq!(a.origin(), ORIGIN);
    assert_eq!(
        a.target(),
        "/v1/forecast.json?q=22.55,114.07&days=3&aqi=no&alerts=no"
    );
    assert!(!a.target().contains("key"));
    let mut raw = Zeroizing::new(Vec::<u8>::new());
    assert!(crate::network_policy::wire::write_request(&mut *raw, a.request()).is_err());
    assert!(raw.is_empty());
}
#[test]
fn seal_rejects_changed_instance_scope_revision_digest_expiry_and_wrong_recipient() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let a = WeatherApiPlan::candidate(PublicCity::Shenzhen).unwrap();
    let b = WeatherApiPlan::candidate(PublicCity::Shenzhen).unwrap();
    let c = WeatherApiPlan::candidate(PublicCity::Beijing).unwrap();
    let s = stamp(&a);
    assert!(sealed(&a, &s).is_ok());
    assert!(sealed(&b, &s).is_err());
    assert!(sealed(&c, &s).is_err());
    let mut invalid = s.clone();
    invalid.request_digest[0] ^= 1;
    assert!(sealed(&a, &invalid).is_err());
    let mut invalid = s.clone();
    invalid.binding.actor = Authority::Device;
    assert!(sealed(&a, &invalid).is_err());
    let mut invalid = s.clone();
    invalid.binding.secret_revision = 0;
    assert!(sealed(&a, &invalid).is_err());
    let mut invalid = s.clone();
    invalid.expires_at = Instant::now();
    assert!(sealed(&a, &invalid).is_err());
    let mut invalid = s.clone();
    invalid.binding.target = Target::Service("https://example.invalid".into());
    assert!(sealed(&a, &invalid).is_err());
    for altered in [
        {
            let mut z = s.clone();
            z.binding.secret_revision += 1;
            z
        },
        {
            let mut z = s.clone();
            z.binding.endpoint_revision += 1;
            z
        },
        {
            let mut z = s.clone();
            z.binding.device_epoch += 1;
            z
        },
        {
            let mut z = s.clone();
            z.task_id += 1;
            z
        },
    ] {
        let mut sink = FakeSink::default();
        assert!(sealed(&a, &s)
            .unwrap()
            .simulate_checked_sink(&a, &altered, &mut sink)
            .is_err());
        assert_eq!(sink.0, 0);
    }
}
#[test]
fn response_requires_actual_header_check_and_failed_or_duplicate_check_poison() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let p = WeatherApiPlan::candidate(PublicCity::Shenzhen).unwrap();
    let s = stamp(&p);
    let good = good_json();
    let h = b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n";
    assert!(sent(&p, &s).decode(&p, &s, body(200, &good), NOW).is_err());
    let mut guard = sent(&p, &s);
    let mut echo = Zeroizing::new(b"X-Synthetic: ".to_vec());
    echo.extend_from_slice(TEST_KEY);
    assert!(guard.reject_header_echo(&echo).is_err());
    assert!(guard.reject_header_echo(h).is_err());
    assert!(guard.decode(&p, &s, body(200, &good), NOW).is_err());
    let mut guard = sent(&p, &s);
    guard.reject_header_echo(h).unwrap();
    assert!(guard.reject_header_echo(h).is_err());
    assert!(guard.decode(&p, &s, body(200, &good), NOW).is_err());
}
#[test]
fn only_typed_bounded_response_and_generic_error_no_key_echo() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let p = WeatherApiPlan::candidate(PublicCity::Shenzhen).unwrap();
    let s = stamp(&p);
    let checked = || {
        let mut guard = sent(&p, &s);
        guard
            .reject_header_echo(b"HTTP/1.1 200 OK\r\n\r\n")
            .unwrap();
        guard
    };
    let good = good_json();
    let v = checked().decode(&p, &s, body(200, &good), NOW).unwrap();
    assert_eq!(v.current.temp_c, Some(0.));
    assert_eq!(v.days.len(), 1);
    let mut echoed: serde_json::Value = serde_json::from_slice(&good).unwrap();
    echoed["location"]["name"] = serde_json::json!("DemoKey9876543");
    let raw = Zeroizing::new(serde_json::to_vec(&echoed).unwrap());
    assert!(matches!(
        checked().decode(&p, &s, body(200, &raw), NOW),
        Err(ec::AI_INCOMPATIBLE_RESPONSE)
    ));
    assert!(matches!(
        checked().decode(&p, &s, body(429, b""), NOW),
        Err(ec::AI_RATE_LIMITED)
    ));
    assert!(matches!(
        checked().decode(&p, &s, body(401, br#"{"error":"synthetic reason"}"#), NOW),
        Err(ec::AI_REQUEST_REJECTED)
    ));
    assert!(checked()
        .decode(&p, &s, body(200, &vec![b'x'; MAX_BODY + 1]), NOW)
        .is_err());
    let mut gzip = body(200, &good);
    gzip.gzip = true;
    assert!(checked().decode(&p, &s, gzip, NOW).is_err());
    let mut changed = s.clone();
    changed.binding.secret_revision += 1;
    assert!(checked()
        .decode(&p, &changed, body(200, &good), NOW)
        .is_err());
}

#[cfg(all(test, feature = "p4-weatherapi-live-candidate"))]
mod sender {
    use super::*;
    use crate::network_policy::{
        credentials::WeatherSendSecret,
        grants::{decide, PauseGate, PolicySnapshot},
        jobs::{Job, JobIssuer, State, WeatherKeyPermit},
        transport::{weatherapi_fixture, CancelHandle, WeatherApiFixtureConnection},
    };
    use crate::p4_weather_credentials::WeatherCredentialProvider;
    use crate::p4_weather_providers::{quota, Provider};
    use rustls::{
        pki_types::{CertificateDer, PrivatePkcs8KeyDer},
        ServerConfig, ServerConnection, StreamOwned,
    };
    use std::{
        cell::Cell,
        io::{Read, Write},
        net::{SocketAddr, TcpListener},
        path::PathBuf,
        sync::Arc,
        thread,
    };
    struct Temp(PathBuf, u128);
    impl Temp {
        fn make() -> Self {
            let d = std::env::temp_dir().join(format!("hd-wapi-loopback-{}", crate::id().unwrap()));
            std::fs::create_dir(&d).unwrap();
            let installation = crate::network_policy::installation::initialize(&d).unwrap();
            quota::activate_once(&d, || Ok(())).unwrap();
            Self(d, installation)
        }
        fn used(&self) -> u32 {
            quota::status(&self.0).unwrap().used_24h
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn prepared(p: &WeatherApiPlan, installation: u128) -> (Job, PolicySnapshot, RequestStamp) {
        let now = Instant::now();
        let mut job = JobIssuer::new()
            .unwrap()
            .create(Purpose::WeatherCredentialedQuery, now)
            .unwrap();
        let mut binding = binding(p);
        binding.installation = installation;
        let stamp = p
            .stamp(&binding, job.id(), now + Duration::from_secs(45))
            .unwrap();
        let live = PolicySnapshot {
            now,
            pause: PauseGate::from_native_revision(false, stamp.binding.device_epoch),
            enabled: true,
            binding: Some(stamp.binding.clone()),
            confirmed: Some(stamp.clone()),
            authority_expires_at: Some(stamp.expires_at),
            os_location_allowed: false,
        };
        job.authorize(decide(&live, &stamp).unwrap(), &live)
            .unwrap();
        (job, live, stamp)
    }
    fn receive(mut stream: impl Read + Write, response: &[u8]) -> Vec<u8> {
        let mut raw = vec![];
        while !raw.ends_with(b"\r\n\r\n") && raw.len() < 8192 {
            let mut c = [0];
            match stream.read_exact(&mut c) {
                Ok(()) => raw.push(c[0]),
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) =>
                {
                    panic!("synthetic peer timed out rather than closing: {e}")
                }
                Err(_) => return raw,
            }
        }
        if !response.is_empty() {
            let _ = stream.write_all(response);
            let _ = stream.flush();
        }
        raw
    }
    fn listener() -> TcpListener {
        let l = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        l.set_nonblocking(true).unwrap();
        l
    }
    fn accept(l: &TcpListener) -> std::net::TcpStream {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            match l.accept() {
                Ok((s, _)) => {
                    // Listener is nonblocking; accepted sockets may inherit that
                    // state on Windows. Test transport must actually wait for TLS.
                    s.set_nonblocking(false).unwrap();
                    s.set_read_timeout(Some(Duration::from_secs(9))).unwrap();
                    s.set_write_timeout(Some(Duration::from_secs(9))).unwrap();
                    return s;
                }
                Err(e)
                    if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline =>
                {
                    thread::sleep(Duration::from_millis(5))
                }
                Err(e) => panic!("missing synthetic local connection: {e}"),
            }
        }
    }
    fn tls_server(
        identity: &str,
        response: Vec<u8>,
    ) -> (
        SocketAddr,
        CertificateDer<'static>,
        thread::JoinHandle<Vec<u8>>,
    ) {
        let cert = rcgen::generate_simple_self_signed(vec![identity.into()]).unwrap();
        let ca = cert.cert.der().clone();
        let key = PrivatePkcs8KeyDer::from(cert.key_pair.serialize_der());
        let cfg =
            ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
                .with_safe_default_protocol_versions()
                .unwrap()
                .with_no_client_auth()
                .with_single_cert(vec![ca.clone()], key.into())
                .unwrap();
        let l = listener();
        let addr = l.local_addr().unwrap();
        let h = thread::spawn(move || {
            let socket = accept(&l);
            let tls = StreamOwned::new(ServerConnection::new(Arc::new(cfg)).unwrap(), socket);
            receive(tls, &response)
        });
        (addr, ca, h)
    }
    fn response(status: u16, extra_header: &str, body: &[u8]) -> Vec<u8> {
        let mut bytes=format!("HTTP/1.1 {status} TEST\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n{extra_header}\r\n",body.len()).into_bytes();
        bytes.extend_from_slice(body);
        bytes
    }
    fn assert_request(bytes: Vec<u8>) {
        let expected=b"GET /v1/forecast.json?q=22.55,114.07&days=3&aqi=no&alerts=no&key=DemoKey9876543 HTTP/1.1\r\nHost: api.weatherapi.com\r\nConnection: close\r\nAccept-Encoding: identity\r\n\r\n";
        assert_eq!(bytes.as_slice(), expected);
    }
    fn issue(
        root: &Temp,
        calls: &Cell<usize>,
        provider: Provider,
        permit: WeatherKeyPermit,
        stamp: &RequestStamp,
        origin: &str,
        guard: &dyn Fn() -> Result<()>,
    ) -> Result<crate::network_policy::transport::WeatherApiResolveResult> {
        guard()?;
        calls.set(calls.get() + 1);
        assert_eq!(origin, ORIGIN);
        let receipt =
            quota::prepare_reservation(&root.0, provider, guard).map_err(|_| ec::STORAGE_FAILED)?;
        let secret = WeatherSendSecret::synthetic_for_test(
            permit,
            stamp,
            WeatherCredentialProvider::Weatherapi,
            HOST,
            Zeroizing::new(TEST_KEY.to_vec()),
        )?;
        Ok((secret, receipt))
    }
    #[test]
    fn exact_verified_fixed_san_tls_single_query_typed_result_and_single_charge() -> Result<()> {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let root = Temp::make();
        let calls = Cell::new(0);
        let plan = WeatherApiPlan::candidate(PublicCity::Shenzhen)?;
        let (mut job, p, s) = prepared(&plan, root.1);
        let (addr, ca, server) = tls_server(HOST, response(200, "", &good_json()));
        let r = weatherapi_fixture(
            &mut job,
            &plan,
            &s,
            &|| Ok(p.clone()),
            &CancelHandle::default(),
            |permit, actual, origin, guard| {
                issue(
                    &root,
                    &calls,
                    Provider::Weatherapi,
                    permit,
                    actual,
                    origin,
                    guard,
                )
            },
            WeatherApiFixtureConnection::Exact { addr, ca: Some(ca) },
            NOW,
        );
        assert_request(server.join().unwrap());
        let forecast = r?;
        assert_eq!(forecast.current.temp_c, Some(0.));
        assert_eq!(forecast.days.len(), 1);
        assert_eq!(job.state(), State::Completed);
        assert_eq!(root.used(), 1);
        assert_eq!(calls.get(), 1);
        assert!(weatherapi_fixture(
            &mut job,
            &plan,
            &s,
            &|| Ok(p.clone()),
            &CancelHandle::default(),
            |_, _, _, _| panic!("replayed key read"),
            WeatherApiFixtureConnection::Plain(addr),
            NOW
        )
        .is_err());
        Ok(())
    }
    #[test]
    fn final_native_live_lookup_expiry_or_rollback_never_completes_weatherapi_job() -> Result<()> {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        for after in [NOW + 900, NOW - 1, NOW] {
            let root = Temp::make();
            let calls = Cell::new(0);
            let plan = WeatherApiPlan::candidate(PublicCity::Shenzhen)?;
            let (mut job, p, s) = prepared(&plan, root.1);
            let (addr, ca, server) = tls_server(HOST, response(200, "", &good_json()));
            let wall = Cell::new(NOW);
            let sampled = Cell::new(false);
            let live = || {
                if sampled.get() {
                    wall.set(after);
                }
                Ok(p.clone())
            };
            let clock = || {
                sampled.set(true);
                wall.get()
            };
            let result = crate::network_policy::transport::weatherapi_fixture_clock(
                &mut job,
                &plan,
                &s,
                &live,
                &CancelHandle::default(),
                |permit, actual, origin, guard| {
                    issue(
                        &root,
                        &calls,
                        Provider::Weatherapi,
                        permit,
                        actual,
                        origin,
                        guard,
                    )
                },
                WeatherApiFixtureConnection::Exact { addr, ca: Some(ca) },
                clock,
            );
            assert_request(server.join().unwrap());
            assert_eq!(root.used(), 1);
            assert_eq!(calls.get(), 1);
            if after == NOW {
                assert!(result.is_ok());
                assert_eq!(job.state(), State::Completed);
            } else {
                assert!(matches!(result, Err(ec::AI_INCOMPATIBLE_RESPONSE)));
                assert_eq!(job.state(), State::Failed);
            }
        }
        Ok(())
    }
    #[test]
    fn wrong_certificate_untrusted_and_other_tls_origin_never_get_permit_or_key() -> Result<()> {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let root = Temp::make();
        for (identity, trusted, other) in [
            (HOST, false, false),
            ("wrong.example", true, false),
            ("127.0.0.1", true, true),
        ] {
            let plan = WeatherApiPlan::candidate(PublicCity::Shenzhen)?;
            let (mut job, p, s) = prepared(&plan, root.1);
            let (addr, ca, server) = tls_server(identity, vec![]);
            let conn = if other {
                WeatherApiFixtureConnection::OtherTls { addr, ca }
            } else {
                WeatherApiFixtureConnection::Exact {
                    addr,
                    ca: trusted.then_some(ca),
                }
            };
            assert!(matches!(
                weatherapi_fixture(
                    &mut job,
                    &plan,
                    &s,
                    &|| Ok(p.clone()),
                    &CancelHandle::default(),
                    |_, _, _, _| panic!("TLS negative must never resolve"),
                    conn,
                    NOW
                ),
                Err(ec::AI_TLS_INVALID)
            ));
            assert!(server.join().unwrap().is_empty());
        }
        let plan = WeatherApiPlan::candidate(PublicCity::Shenzhen)?;
        let (mut job, p, s) = prepared(&plan, root.1);
        let l = listener();
        let addr = l.local_addr().unwrap();
        let server = thread::spawn(move || receive(accept(&l), &[]));
        assert!(matches!(
            weatherapi_fixture(
                &mut job,
                &plan,
                &s,
                &|| Ok(p.clone()),
                &CancelHandle::default(),
                |_, _, _, _| panic!("plaintext must never resolve"),
                WeatherApiFixtureConnection::Plain(addr),
                NOW
            ),
            Err(ec::AI_TLS_INVALID)
        ));
        assert!(server.join().unwrap().is_empty());
        assert_eq!(root.used(), 0);
        Ok(())
    }
    #[test]
    fn actual_header_and_escaped_body_echo_invalid_encoding_cap_malformed_and_429() -> Result<()> {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let root = Temp::make();
        let calls = Cell::new(0);
        let mut raw = serde_json::to_value(
            serde_json::from_slice::<serde_json::Value>(&good_json()).unwrap(),
        )
        .unwrap();
        raw["location"]["name"] = serde_json::json!("PLACEHOLDER");
        let escaped = String::from_utf8(serde_json::to_vec(&raw).unwrap())
            .unwrap()
            .replace("PLACEHOLDER", "\\u0044emoKey9876543")
            .into_bytes();
        let mut percent = raw.clone();
        percent["location"]["name"] = serde_json::json!("%44emoKey9876543");
        let cap_header = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            MAX_BODY + 1
        )
        .into_bytes();
        let cases = [
            (
                response(200, "X-Ignored: DemoKey9876543\r\n", &good_json()),
                ec::AI_INCOMPATIBLE_RESPONSE,
            ),
            (response(200, "", &escaped), ec::AI_INCOMPATIBLE_RESPONSE),
            (
                response(200, "", &serde_json::to_vec(&percent).unwrap()),
                ec::AI_INCOMPATIBLE_RESPONSE,
            ),
            (
                response(200, "Content-Encoding: gzip\r\n", &good_json()),
                ec::AI_INCOMPATIBLE_RESPONSE,
            ),
            (cap_header, ec::AI_INCOMPATIBLE_RESPONSE),
            (response(200, "", b"{bad"), ec::AI_INCOMPATIBLE_RESPONSE),
            (
                response(302, "Location: https://other.invalid/\r\n", b""),
                ec::AI_INCOMPATIBLE_RESPONSE,
            ),
            (response(429, "", b""), ec::AI_RATE_LIMITED),
        ];
        for (wire, error) in cases {
            let plan = WeatherApiPlan::candidate(PublicCity::Shenzhen)?;
            let (mut job, p, s) = prepared(&plan, root.1);
            let (addr, ca, server) = tls_server(HOST, wire);
            let got = weatherapi_fixture(
                &mut job,
                &plan,
                &s,
                &|| Ok(p.clone()),
                &CancelHandle::default(),
                |permit, actual, origin, guard| {
                    issue(
                        &root,
                        &calls,
                        Provider::Weatherapi,
                        permit,
                        actual,
                        origin,
                        guard,
                    )
                },
                WeatherApiFixtureConnection::Exact { addr, ca: Some(ca) },
                NOW,
            );
            assert_request(server.join().unwrap());
            assert!(
                matches!(got,Err(e) if e==error),
                "response must report safe expected code"
            );
            assert_ne!(job.state(), State::Completed);
        }
        assert_eq!(root.used(), 8);
        assert_eq!(calls.get(), 8);
        Ok(())
    }
    #[test]
    fn wrong_provider_receipt_expired_or_cancelled_charged_attempt_seals_no_bytes() -> Result<()> {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let root = Temp::make();
        let calls = Cell::new(0);
        for mode in 0..3 {
            let plan = WeatherApiPlan::candidate(PublicCity::Shenzhen)?;
            let (mut job, p, s) = prepared(&plan, root.1);
            let cancel = CancelHandle::default();
            let (addr, ca, server) = tls_server(HOST, vec![]);
            let result = weatherapi_fixture(
                &mut job,
                &plan,
                &s,
                &|| Ok(p.clone()),
                &cancel,
                |permit, actual, origin, guard| {
                    let out = issue(
                        &root,
                        &calls,
                        if mode == 0 {
                            Provider::Qweather
                        } else {
                            Provider::Weatherapi
                        },
                        permit,
                        actual,
                        origin,
                        guard,
                    )?;
                    if mode == 1 {
                        thread::sleep(Duration::from_millis(5200));
                    }
                    if mode == 2 {
                        cancel.cancel();
                    }
                    Ok(out)
                },
                WeatherApiFixtureConnection::Exact { addr, ca: Some(ca) },
                NOW,
            );
            assert!(server.join().unwrap().is_empty());
            let wanted = match mode {
                0 => ec::AI_AUTHORIZATION_CHANGED,
                1 => ec::AI_TIMEOUT,
                _ => ec::AI_CANCELLED,
            };
            assert!(matches!(result,Err(e) if e==wanted));
        }
        assert_eq!(root.used(), 3);
        assert_eq!(calls.get(), 3);
        Ok(())
    }
    #[test]
    fn same_provider_foreign_installation_receipt_preserves_charge_but_never_writes() -> Result<()>
    {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let authorized = Temp::make();
        let foreign = Temp::make();
        assert_ne!(authorized.1, foreign.1);
        let calls = Cell::new(0);
        let plan = WeatherApiPlan::candidate(PublicCity::Shenzhen)?;
        let (mut job, p, s) = prepared(&plan, authorized.1);
        let (addr, ca, server) = tls_server(HOST, response(200, "", &good_json()));
        let result = weatherapi_fixture(
            &mut job,
            &plan,
            &s,
            &|| Ok(p.clone()),
            &CancelHandle::default(),
            |permit, actual, origin, guard| {
                issue(
                    &foreign,
                    &calls,
                    Provider::Weatherapi,
                    permit,
                    actual,
                    origin,
                    guard,
                )
            },
            WeatherApiFixtureConnection::Exact { addr, ca: Some(ca) },
            NOW,
        );
        let sent = server.join().unwrap();
        assert!(
            sent.is_empty(),
            "foreign installation receipt sent HTTP bytes"
        );
        assert!(matches!(result, Err(ec::AI_AUTHORIZATION_CHANGED)));
        assert_ne!(job.state(), State::Completed);
        assert_eq!(foreign.used(), 1);
        assert_eq!(authorized.used(), 0);
        assert_eq!(calls.get(), 1);
        Ok(())
    }
    #[test]
    fn expired_stamp_and_pre_cancelled_never_resolve() -> Result<()> {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let root = Temp::make();
        let plan = WeatherApiPlan::candidate(PublicCity::Shenzhen)?;
        let (mut job, p, mut s) = prepared(&plan, root.1);
        s.expires_at = Instant::now();
        let addr: SocketAddr = "127.0.0.1:9".parse().unwrap();
        assert!(weatherapi_fixture(
            &mut job,
            &plan,
            &s,
            &|| Ok(p.clone()),
            &CancelHandle::default(),
            |_, _, _, _| panic!("expired"),
            WeatherApiFixtureConnection::Plain(addr),
            NOW
        )
        .is_err());
        let (mut job, p, s) = prepared(&plan, root.1);
        let cancel = CancelHandle::default();
        cancel.cancel();
        assert!(matches!(
            weatherapi_fixture(
                &mut job,
                &plan,
                &s,
                &|| Ok(p.clone()),
                &cancel,
                |_, _, _, _| panic!("cancelled"),
                WeatherApiFixtureConnection::Plain(addr),
                NOW
            ),
            Err(ec::AI_CANCELLED)
        ));
        Ok(())
    }
}
