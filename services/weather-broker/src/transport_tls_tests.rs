//! Real loopback TLS/HTTP tests; no external address or provider.
use super::*;
use crate::{City, FixtureObservation, FixturePolicy, Provider};
use ring::signature::KeyPair;
use std::sync::{
    atomic::{AtomicI64, AtomicUsize, Ordering},
    Arc,
};

const NOW: i64 = 1767225600;
const I: &str = "fixture-install-s4b";
const RAW:&[u8]=br#"{"schemaVersion":1,"requestId":"fixture-s4b-a","providerId":"visual-crossing","cityId":"shenzhen","product":"current","purpose":"public-weather-display","policyRevision":"fixture-r1"}"#;
struct ClockAt(AtomicI64);
impl Clock for ClockAt {
    fn now(&self) -> Option<i64> {
        Some(self.0.load(Ordering::SeqCst))
    }
}
struct Setup {
    _dir: tempfile::TempDir,
    clock: Arc<ClockAt>,
    broker: Broker,
    router: TransportFixture,
    signer: Ed25519KeyPair,
    issuer: Ed25519KeyPair,
    tls: LoopbackTls,
}
impl Setup {
    fn new() -> Self {
        let _dir = tempfile::tempdir().unwrap();
        let clock = Arc::new(ClockAt(AtomicI64::new(NOW)));
        let broker = Broker::open(&_dir.path().join("broker.sqlite"), clock.clone()).unwrap();
        broker
            .install_fixture_policy(FixturePolicy::allowed(
                Provider::VisualCrossing,
                "fixture-r1",
                NOW + 3600,
                10,
            ))
            .unwrap();
        let router = TransportFixture::initialize(broker.clone()).unwrap();
        let signer = new_key().unwrap();
        let issuer = new_key().unwrap();
        router.register(I, signer.public_key().as_ref()).unwrap();
        Self {
            _dir,
            clock,
            broker,
            router,
            signer,
            issuer,
            tls: LoopbackTls::new(HOST).unwrap(),
        }
    }
    fn issue(&self, raw: &[u8]) -> Challenge {
        self.router.issue(I, raw).unwrap()
    }
    fn packet(&self, c: &Challenge, raw: &[u8], cancel: bool) -> Vec<u8> {
        query_frame(c, &self.signer, raw, cancel)
    }
    fn request(&self, bytes: &[u8]) -> std::result::Result<WireReply, WireFailure> {
        let received = self.tls.exchange(
            &self.tls.ca,
            HOST,
            bytes,
            || Ok(()),
            |raw| Ok(serve(&self.router, &self.issuer, raw, || {}, observe)),
        )?;
        decode_reply(&received)
    }
    fn usage(&self) -> (i64, i64) {
        let u = self.broker.usage(Provider::VisualCrossing).unwrap();
        (u.daily_reserved, u.daily_consumed)
    }
}
fn observe() -> Result<FixtureObservation> {
    Ok(FixtureObservation {
        provider: Provider::VisualCrossing,
        city: City::Shenzhen,
        source_at: NOW - 300,
        received_at: NOW - 180,
        expires_at: NOW + 720,
        temperature_c: Some(21.),
        relative_humidity_pct: None,
    })
}
fn updated(raw: &[u8], old: &str, new: &str) -> Vec<u8> {
    String::from_utf8_lossy(raw).replace(old, new).into_bytes()
}
fn expect_denied(s: &Setup, packet: &[u8]) {
    let r = s.request(packet);
    assert!(r.is_err() || r.unwrap().status != 200);
}

#[test]
fn real_pinned_tls_capabilities_and_query_deliver_only_exact_signed_wire() {
    let s = Setup::new();
    let ca = s.request(&caps_frame()).unwrap();
    assert_eq!(ca.status, 200);
    let v: serde_json::Value = serde_json::from_slice(&ca.body).unwrap();
    assert_eq!(v["synthetic"], true);
    assert_eq!(v["runtimeAvailable"], false);
    assert_eq!(v["actualAuthorization"], false);
    assert_eq!(s.usage(), (0, 0));
    let c = s.issue(RAW);
    let p = s.packet(&c, RAW, false);
    let r = s.request(&p).unwrap();
    let body = verify_success(&r, &c, RAW, s.issuer.public_key().as_ref(), NOW).unwrap();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(v["requestId"], c.request_id);
    assert_eq!(s.usage(), (0, 1));
    assert!(s.router.delivery_status(&c.nonce).unwrap().published);
    expect_denied(&s, &p);
    assert_eq!(s.usage(), (0, 1));
}

#[test]
fn tls_fake_root_wrong_certificate_name_and_wrong_sni_cannot_dispatch() {
    let s = Setup::new();
    let c = s.issue(RAW);
    let p = s.packet(&c, RAW, false);
    let fake = LoopbackTls::new(HOST).unwrap();
    let wrong = LoopbackTls::new("other.healthdesk.invalid").unwrap();
    let handled = AtomicUsize::new(0);
    for (tls, ca, name) in [
        (&s.tls, &fake.ca, HOST),
        (&wrong, &wrong.ca, HOST),
        (&s.tls, &s.tls.ca, "other.healthdesk.invalid"),
    ] {
        assert!(tls
            .exchange(
                ca,
                name,
                &p,
                || Ok(()),
                |raw| {
                    handled.fetch_add(1, Ordering::SeqCst);
                    Ok(serve(&s.router, &s.issuer, raw, || {}, observe))
                }
            )
            .is_err());
    }
    assert_eq!(handled.load(Ordering::SeqCst), 0);
    assert_eq!(s.usage(), (0, 0));
    // Failed handshake did not consume the same synthetically issued permission.
    assert_eq!(s.request(&p).unwrap().status, 200);
}

#[test]
fn real_http_framing_rejects_host_routes_encoding_smuggling_and_trailing_data() {
    let s = Setup::new();
    let c = s.issue(RAW);
    let p = s.packet(&c, RAW, false);
    let edits = [
        (
            "Host: weather.healthdesk.invalid",
            "Host: evil.healthdesk.invalid",
        ),
        (
            "Host: weather.healthdesk.invalid",
            "Host: weather.healthdesk.invalid\r\nhOsT: weather.healthdesk.invalid",
        ),
        (
            "POST /v1/weather/query",
            "POST https://weather.healthdesk.invalid/v1/weather/query",
        ),
        ("POST /v1/weather/query", "POST /v1/weather/query?url=evil"),
        ("POST /v1/weather/query", "POST /v1/weather/%71uery"),
        ("POST /v1/weather/query", "POST /v1/weather/status"),
        (
            "Connection: close",
            "Connection: close\r\nTransfer-Encoding: chunked",
        ),
        (
            "Connection: close",
            "Connection: close\r\nContent-Encoding: gzip",
        ),
        (
            "Connection: close",
            "Connection: close\r\nX-Forwarded-Host: weather.healthdesk.invalid",
        ),
        (
            "Connection: close",
            "Connection: close\r\nContent-Length: 0",
        ),
        ("Connection: close", "Connection: keep-alive"),
        ("HTTP/1.1", "HTTP/1.0"),
    ];
    for (a, b) in edits {
        expect_denied(&s, &updated(&p, a, b))
    }
    let mut trailing = p.clone();
    trailing.extend_from_slice(&caps_frame());
    expect_denied(&s, &trailing);
    let mut truncated = p.clone();
    truncated.pop();
    expect_denied(&s, &truncated);
    expect_denied(&s, &updated(&p, "\r\n", "\n"));
    expect_denied(
        &s,
        &updated(
            &p,
            "Connection: close",
            &format!("Connection: close\r\nX-Demo: {}", "a".repeat(17000)),
        ),
    );
    assert_eq!(s.usage(), (0, 0));
    assert_eq!(s.request(&p).unwrap().status, 200);
}

#[test]
fn oversized_duplicate_malformed_and_byte_changed_signed_json_fail_before_budget() {
    let s = Setup::new();
    let c = s.issue(RAW);
    let duplicate = updated(
        RAW,
        "\"schemaVersion\":1",
        "\"schemaVersion\":1,\"schemaVersion\":1",
    );
    let malformed = updated(RAW, "\"schemaVersion\":1", "\"schemaVersion\":");
    let mut spaced = RAW.to_vec();
    spaced.push(b' ');
    for raw in [duplicate, malformed, spaced, vec![b'x'; 4097]] {
        expect_denied(&s, &s.packet(&c, &raw, false));
    }
    assert_eq!(s.usage(), (0, 0));
    assert_eq!(s.request(&s.packet(&c, RAW, false)).unwrap().status, 200);
}

#[test]
fn real_http_cancel_rejects_wrong_path_proof_and_then_closes_grant() {
    let s = Setup::new();
    let c = s.issue(RAW);
    let p = s.packet(&c, RAW, false);
    let invalid = updated(&p, QUERY, CANCEL);
    let r = s.request(&invalid).unwrap();
    assert_ne!(r.status, 204);
    let cancel = s.packet(&c, RAW, true);
    let r = s.request(&cancel).unwrap();
    assert_eq!(r.status, 204);
    assert!(r.body.is_empty());
    expect_denied(&s, &p);
    assert_eq!(s.usage(), (0, 0));
}

#[test]
fn response_status_body_signature_challenge_expiry_are_independently_bound() {
    let s = Setup::new();
    let c = s.issue(RAW);
    let r = s.request(&s.packet(&c, RAW, false)).unwrap();
    assert!(verify_success(&r, &c, RAW, s.issuer.public_key().as_ref(), NOW).is_ok());
    let mut bad = r.clone();
    bad.status = 302;
    assert!(verify_success(&bad, &c, RAW, s.issuer.public_key().as_ref(), NOW).is_err());
    let mut bad = r.clone();
    bad.body.push(b' ');
    assert!(verify_success(&bad, &c, RAW, s.issuer.public_key().as_ref(), NOW).is_err());
    let mut bad = r.clone();
    bad.signature = None;
    assert!(verify_success(&bad, &c, RAW, s.issuer.public_key().as_ref(), NOW).is_err());
    let wrong = new_key().unwrap();
    assert!(verify_success(&r, &c, RAW, wrong.public_key().as_ref(), NOW).is_err());
    let c2 = s.issue(&updated(RAW, "fixture-s4b-a", "fixture-s4b-b"));
    assert!(verify_success(&r, &c2, RAW, s.issuer.public_key().as_ref(), NOW).is_err());
    assert!(verify_success(&r, &c, RAW, s.issuer.public_key().as_ref(), NOW + 30).is_err());
    assert!(verify_success(&r, &c, RAW, s.issuer.public_key().as_ref(), NOW - 1).is_err());
    // Actual received response framing also independently rejects redirect or ambiguity.
    for raw in [
 b"HTTP/1.1 302 Found\r\nContent-Length: 0\r\nConnection: close\r\nLocation: https://elsewhere.invalid\r\n\r\n".to_vec(),
 b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
 b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nabc".to_vec(),
 b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\nextra".to_vec(),
 [b"HTTP/1.1 200 OK\r\nContent-Length: 65537\r\nConnection: close\r\nContent-Type: application/json\r\n\r\n".as_slice(),&vec![b'x';65537]].concat()
 ]{
 let actual=s.tls.exchange(&s.tls.ca,HOST,&caps_frame(),||Ok(()),move |_|Ok(raw)).unwrap();
 assert!(decode_reply(&actual).is_err());
 }
}

#[test]
fn expiry_rollback_and_revocation_before_actual_http_publication_deny_old_result() {
    let s = Setup::new();
    let c = s.issue(RAW);
    let p = s.packet(&c, RAW, false);
    let received = s
        .tls
        .exchange(
            &s.tls.ca,
            HOST,
            &p,
            || Ok(()),
            |raw| {
                Ok(serve(
                    &s.router,
                    &s.issuer,
                    raw,
                    || s.clock.0.store(NOW + 30, Ordering::SeqCst),
                    observe,
                ))
            },
        )
        .unwrap();
    assert_ne!(decode_reply(&received).unwrap().status, 200);
    assert!(!s.router.delivery_status(&c.nonce).unwrap().published);
    s.clock.0.store(NOW + 29, Ordering::SeqCst);
    expect_denied(&s, &p);
    assert!(s.broker.usage(Provider::VisualCrossing).is_err());
    let t = Setup::new();
    let c = t.issue(RAW);
    let p = t.packet(&c, RAW, false);
    let received = t
        .tls
        .exchange(
            &t.tls.ca,
            HOST,
            &p,
            || Ok(()),
            |raw| {
                Ok(serve(
                    &t.router,
                    &t.issuer,
                    raw,
                    || t.router.revoke_install(I).unwrap(),
                    observe,
                ))
            },
        )
        .unwrap();
    assert_ne!(decode_reply(&received).unwrap().status, 200);
    assert_eq!(t.usage(), (0, 1));
    assert!(!t.router.delivery_status(&c.nonce).unwrap().published);
}

#[test]
fn unknown_sender_and_committed_but_lost_http_response_never_replay() {
    let s = Setup::new();
    let c = s.issue(RAW);
    let p = s.packet(&c, RAW, false);
    let effects = AtomicUsize::new(0);
    let received = s
        .tls
        .exchange(
            &s.tls.ca,
            HOST,
            &p,
            || Ok(()),
            |raw| {
                Ok(serve(
                    &s.router,
                    &s.issuer,
                    raw,
                    || {},
                    || {
                        effects.fetch_add(1, Ordering::SeqCst);
                        Err(ErrorCode::SourceUnavailable)
                    },
                ))
            },
        )
        .unwrap();
    assert_ne!(decode_reply(&received).unwrap().status, 200);
    assert_eq!(effects.load(Ordering::SeqCst), 1);
    assert_eq!(s.usage(), (0, 1));
    assert_eq!(
        s.router.delivery_status(&c.nonce).unwrap().dispatch_state,
        "unknown"
    );
    expect_denied(&s, &p);
    assert_eq!(s.usage(), (0, 1));
    let t = Setup::new();
    let c = t.issue(RAW);
    let p = t.packet(&c, RAW, false);
    let received = t
        .tls
        .exchange(
            &t.tls.ca,
            HOST,
            &p,
            || Ok(()),
            |raw| {
                let response = serve(&t.router, &t.issuer, raw, || {}, observe);
                assert_eq!(decode_reply(&response).unwrap().status, 200);
                Ok(Vec::new()) // close after durable publish, before any HTTP response bytes
            },
        )
        .unwrap();
    assert!(decode_reply(&received).is_err());
    assert!(t.router.delivery_status(&c.nonce).unwrap().published);
    expect_denied(&t, &p);
    let c2 = t.issue(RAW);
    expect_denied(&t, &t.packet(&c2, RAW, false));
    assert_eq!(t.usage(), (0, 1));
}

#[test]
fn local_last_gate_denies_after_tls_handshake_before_any_request_write() {
    let s = Setup::new();
    let c = s.issue(RAW);
    let p = s.packet(&c, RAW, false);
    let handled = AtomicUsize::new(0);
    assert!(s
        .tls
        .exchange(
            &s.tls.ca,
            HOST,
            &p,
            || Err(WireFailure::Denied),
            |_| {
                handled.fetch_add(1, Ordering::SeqCst);
                Ok(Vec::new())
            }
        )
        .is_err());
    assert_eq!(handled.load(Ordering::SeqCst), 0);
    assert_eq!(s.usage(), (0, 0));
}

// The actual native modules are compiled from their exact workspace paths,
// rather than reimplementing session rules or the wire parser.
use crate::native_fixture::{
    access_context::{live_session, AccessBarrier, SessionLease},
    contract as native_contract,
    runtime::{Dispatch, Policy, Runtime, Scope, Status, Ticket},
};
use std::time::{Duration, Instant};
struct NativeLife {
    barrier: AccessBarrier,
    lease: SessionLease,
}
impl NativeLife {
    fn new() -> Self {
        Self {
            barrier: AccessBarrier::new(),
            lease: live_session(),
        }
    }
    fn install(&self, r: &Runtime, member: u128) {
        r.install_fixture(
            Scope {
                account: 1,
                principal: 2,
                member,
                installation: 3,
                policy_rev: 4,
                device_epoch: 5,
                consent_rev: 6,
            },
            Policy::Allowed,
            self.lease.guard(
                self.barrier.clone(),
                self.barrier.generation(),
                Instant::now() + Duration::from_secs(60),
            ),
        )
        .unwrap();
    }
}
fn native_start(r: &Runtime) -> (Ticket, Dispatch) {
    let t = r.prepare().unwrap();
    r.start(&t, true).unwrap();
    let d = r.take_dispatch(&t).unwrap();
    r.validate_dispatch(&d).unwrap();
    (t, d)
}
fn native_setup() -> (Setup, NativeLife, Runtime) {
    let s = Setup::new();
    let l = NativeLife::new();
    let r = Runtime::fixture(NOW * 1000, 1000);
    l.install(&r, 7);
    (s, l, r)
}
fn native_run(
    s: &Setup,
    r: &Runtime,
    t: &Ticket,
    d: Dispatch,
    c: &Challenge,
    after_tls: impl FnOnce(),
    after_response: impl FnOnce(),
    before_delivery: impl FnOnce(),
) -> WireResult<native_contract::Display> {
    native_query(
        &s.tls,
        &s.tls.ca,
        s.issuer.public_key().as_ref(),
        &s.signer,
        c,
        r,
        t,
        d,
        || s.clock.0.load(Ordering::SeqCst),
        after_tls,
        |bytes| Ok(serve(&s.router, &s.issuer, bytes, || {}, observe)),
        after_response,
        before_delivery,
    )
}

#[test]
fn actual_native_source_consumes_real_tls_miss_then_hit_exact_once() {
    let (s, _l, r) = native_setup();
    let (t, d) = native_start(&r);
    assert_eq!(d.route(), ("POST", QUERY));
    let v: serde_json::Value = serde_json::from_slice(d.body()).unwrap();
    assert_eq!(v.as_object().unwrap().len(), 7);
    for k in [
        "account",
        "member",
        "principal",
        "installation",
        "consentRev",
        "deviceEpoch",
        "token",
        "key",
    ] {
        assert!(v.get(k).is_none())
    }
    let c = s.issue(d.body());
    let a = native_run(&s, &r, &t, d, &c, || {}, || {}, || {}).unwrap();
    assert_eq!(a.temperature_c, Some(21.));
    assert_eq!(a.humidity_pct, None);
    assert_eq!(a.cache_state, native_contract::CacheState::Miss);
    assert_eq!(s.usage(), (0, 1));
    assert!(r.validate_delivery(&t).is_err());
    let (t, d) = native_start(&r);
    let c = s.issue(d.body());
    let b = native_run(&s, &r, &t, d, &c, || {}, || {}, || {}).unwrap();
    assert_eq!(b.cache_state, native_contract::CacheState::Hit);
    assert_eq!(b.content_digest, a.content_digest);
    assert_eq!(b.expires_at_ms, a.expires_at_ms);
    assert!(r.validate_delivery(&t).is_err());
    assert_eq!(s.usage(), (0, 1));
}

#[test]
fn actual_native_gate_rechecks_os_barrier_after_tls_handshake() {
    let (s, l, r) = native_setup();
    let (t, d) = native_start(&r);
    let raw = d.body().to_vec();
    let c = s.issue(&raw);
    assert!(native_run(&s, &r, &t, d, &c, || l.barrier.invalidate(), || {}, || {}).is_err());
    assert_eq!(s.usage(), (0, 0));
    assert!(r.validate_delivery(&t).is_err());
    // Actual fixture service proof was not consumed by the revoked native job.
    assert_eq!(s.request(&s.packet(&c, &raw, false)).unwrap().status, 200);
}

#[test]
fn actual_native_cancel_after_server_commit_withholds_real_tls_payload() {
    let (s, _l, r) = native_setup();
    let (t, d) = native_start(&r);
    let raw = d.body().to_vec();
    let c = s.issue(&raw);
    assert!(native_run(&s, &r, &t, d, &c, || {}, || r.cancel(&t).unwrap(), || {}).is_err());
    assert!(s.router.delivery_status(&c.nonce).unwrap().published);
    assert_eq!(s.usage(), (0, 1));
    assert!(r.validate_delivery(&t).is_err());
    expect_denied(&s, &s.packet(&c, &raw, false));
}
#[test]
fn actual_native_a_b_a_scope_cannot_reacquire_old_real_tls_response() {
    let (s, _a, r) = native_setup();
    let (t, d) = native_start(&r);
    let c = s.issue(d.body());
    let b = NativeLife::new();
    let a2 = NativeLife::new();
    assert!(native_run(
        &s,
        &r,
        &t,
        d,
        &c,
        || {},
        || {
            b.install(&r, 8);
            a2.install(&r, 7)
        },
        || {}
    )
    .is_err());
    assert!(r.validate_delivery(&t).is_err());
    assert!(s.router.delivery_status(&c.nonce).unwrap().published);
    let (t2, d2) = native_start(&r);
    let c2 = s.issue(d2.body());
    assert_eq!(
        native_run(&s, &r, &t2, d2, &c2, || {}, || {}, || {})
            .unwrap()
            .cache_state,
        native_contract::CacheState::Hit
    );
    assert_eq!(s.usage(), (0, 1));
}
#[test]
fn native_final_delivery_rechecks_generation_after_validated_response() {
    let (s, l, r) = native_setup();
    let (t, d) = native_start(&r);
    let c = s.issue(d.body());
    assert!(native_run(
        &s,
        &r,
        &t,
        d,
        &c,
        || {},
        || {},
        || {
            assert_eq!(r.state(), Status::Delivered);
            l.barrier.invalidate()
        }
    )
    .is_err());
    assert!(s.router.delivery_status(&c.nonce).unwrap().published);
    assert!(r.validate_delivery(&t).is_err());
    assert_eq!(s.usage(), (0, 1));
}
#[test]
fn native_response_staleness_checks_server_fixture_clock_and_local_dual_clock() {
    for mode in 0..3 {
        let (s, _l, r) = native_setup();
        let (t, d) = native_start(&r);
        let c = s.issue(d.body());
        assert!(native_run(
            &s,
            &r,
            &t,
            d,
            &c,
            || {},
            || match mode {
                0 => s.clock.0.store(NOW + 30, Ordering::SeqCst),
                1 => r.set_time(NOW * 1000 - 1, 1001),
                _ => r.set_time(NOW * 1000 + 60_000, 61_000),
            },
            || {}
        )
        .is_err());
        assert!(s.router.delivery_status(&c.nonce).unwrap().published);
        assert!(r.validate_delivery(&t).is_err());
        assert_eq!(s.usage(), (0, 1));
    }
}
#[test]
fn native_signed_malformed_duplicate_and_status_mismatch_are_not_delivered() {
    for mode in 0..3 {
        let (s, _l, r) = native_setup();
        let (t, d) = native_start(&r);
        let c = s.issue(d.body());
        let issuer = s.issuer.public_key();
        assert!(native_query(
            &s.tls,
            &s.tls.ca,
            issuer.as_ref(),
            &s.signer,
            &c,
            &r,
            &t,
            d,
            || NOW,
            || {},
            |raw| {
                let valid =
                    decode_reply(&serve(&s.router, &s.issuer, raw, || {}, observe)).unwrap();
                assert_eq!(valid.status, 200);
                let body = match mode {
                    0 => updated(
                        &valid.body,
                        "\"schemaVersion\":1",
                        "\"schemaVersion\":1,\"schemaVersion\":1",
                    ),
                    1 => br#"{"status":"ok","schemaVersion":1,"data":}"#.to_vec(),
                    _ => serde_json::to_vec(&crate::ErrorEnvelope::new(
                        Some(&c.request_id),
                        ErrorCode::PermissionRevoked,
                    ))
                    .unwrap(),
                };
                Ok(response_frame(
                    200,
                    &body,
                    Some(s.issuer.sign(&response_input(&c, 200, &body)).as_ref()),
                ))
            },
            || {},
            || {}
        )
        .is_err());
        assert!(r.validate_delivery(&t).is_err());
        assert_eq!(s.usage(), (0, 1));
        // A malformed or status-inconsistent transport reply is not a trusted
        // native service permission-revocation error and must not be interpreted.
        assert_eq!(r.state(), Status::Idle);
    }
}
#[test]
fn native_unbound_error_wrong_issuer_or_redirect_never_retry_or_deliver() {
    for mode in 0..3 {
        let (s, _l, r) = native_setup();
        let (t, d) = native_start(&r);
        let c = s.issue(d.body());
        let wrong = new_key().unwrap();
        let seen = AtomicUsize::new(0);
        assert!(native_query(&s.tls,&s.tls.ca,s.issuer.public_key().as_ref(),&s.signer,&c,&r,&t,d,||NOW,||{},
   |raw|{
    seen.fetch_add(1,Ordering::SeqCst);
    let valid=decode_reply(&serve(&s.router,&s.issuer,raw,||{},observe)).unwrap();assert_eq!(valid.status,200);
    Ok(match mode{
     0=>response_frame(403,&serde_json::to_vec(&crate::ErrorEnvelope::new(Some(&c.request_id),ErrorCode::PermissionRevoked)).unwrap(),None),
     1=>response_frame(200,&valid.body,Some(wrong.sign(&response_input(&c,200,&valid.body)).as_ref())),
     _=>b"HTTP/1.1 302 Found\r\nLocation: https://external.invalid\r\nConnection: close\r\nContent-Length: 0\r\n\r\n".to_vec()
    })
   },||{},||{}).is_err());
        assert_eq!(seen.load(Ordering::SeqCst), 1);
        assert!(r.validate_delivery(&t).is_err());
        assert_eq!(r.state(), Status::Idle);
        assert_eq!(s.usage(), (0, 1));
    }
}

#[test]
fn final_native_delivery_rechecks_transport_challenge_expiry_and_seen_clock() {
    for expire in [true, false] {
        let (s, _l, r) = native_setup();
        let (t, d) = native_start(&r);
        let c = s.issue(d.body());
        assert!(
            native_run(
                &s,
                &r,
                &t,
                d,
                &c,
                || {},
                || s.clock.0.store(NOW + 1, Ordering::SeqCst),
                || {
                    assert_eq!(r.state(), Status::Delivered);
                    s.clock
                        .0
                        .store(if expire { NOW + 30 } else { NOW }, Ordering::SeqCst)
                }
            )
            .is_err(),
            "a late or regressing authority clock must not leave the native delivery gate"
        );
        assert!(s.router.delivery_status(&c.nonce).unwrap().published);
        assert!(r.validate_delivery(&t).is_err());
        // The already-committed response cannot be recalled, and must not be re-sent.
        assert_eq!(s.usage(), (0, 1));
    }
}
