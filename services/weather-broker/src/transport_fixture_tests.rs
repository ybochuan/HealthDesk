use super::*;
use crate::{City, FixtureObservation, FixturePolicy, Provider};
use ring::{
    rand::SystemRandom,
    signature::{Ed25519KeyPair, KeyPair},
};
use std::sync::{
    atomic::{AtomicI64, Ordering},
    Arc, Barrier,
};

const NOW: i64 = 1767225600;
const IDENT: &str = "fixture-install-s4a";
const RAW:&[u8]=br#"{"schemaVersion":1,"requestId":"fixture-s4a-a","providerId":"visual-crossing","cityId":"shenzhen","product":"current","purpose":"public-weather-display","policyRevision":"fixture-s4a-r1"}"#;
struct TestClock(AtomicI64);
impl Clock for TestClock {
    fn now(&self) -> Option<i64> {
        Some(self.0.load(Ordering::SeqCst))
    }
}
fn key() -> Ed25519KeyPair {
    Ed25519KeyPair::from_pkcs8(
        Ed25519KeyPair::generate_pkcs8(&SystemRandom::new())
            .unwrap()
            .as_ref(),
    )
    .unwrap()
}
fn fixture() -> (
    tempfile::TempDir,
    Arc<TestClock>,
    Broker,
    TransportFixture,
    Ed25519KeyPair,
) {
    let dir = tempfile::tempdir().unwrap();
    let clock = Arc::new(TestClock(AtomicI64::new(NOW)));
    let broker = Broker::open(&dir.path().join("broker.sqlite"), clock.clone()).unwrap();
    broker
        .install_fixture_policy(FixturePolicy::allowed(
            Provider::VisualCrossing,
            "fixture-s4a-r1",
            NOW + 3600,
            10,
        ))
        .unwrap();
    let router = TransportFixture::initialize(broker.clone()).unwrap();
    let signer = key();
    router
        .register(IDENT, signer.public_key().as_ref())
        .unwrap();
    (dir, clock, broker, router, signer)
}
fn headers(c: &Challenge, key: &Ed25519KeyPair, cancel: bool) -> Vec<(String, String)> {
    vec![
        ("content-type".into(), "application/json".into()),
        ("x-hd-fixture-nonce".into(), c.nonce.clone()),
        (
            "x-hd-fixture-proof".into(),
            hex(key.sign(&c.bytes(cancel)).as_ref()),
        ),
    ]
}
fn status(o: Outcome) -> u16 {
    match o {
        Outcome::Reply { status, .. } => status,
        Outcome::Admitted(_) => panic!("internal admission is not HTTP response"),
    }
}
fn flight(o: Outcome) -> Flight {
    match o {
        Outcome::Admitted(Admission::Flight(f)) => f,
        _ => panic!("expected one internal flight"),
    }
}
fn unused(b: &Broker) {
    let u = b.usage(Provider::VisualCrossing).unwrap();
    assert_eq!(
        (
            u.daily_reserved,
            u.daily_consumed,
            u.monthly_reserved,
            u.monthly_consumed
        ),
        (0, 0, 0, 0)
    );
}
#[test]
fn only_fixed_routes_and_bounded_headers_body() {
    let (_d, _c, b, r, k) = fixture();
    let c = r.issue(IDENT, RAW).unwrap();
    let h = headers(&c, &k, false);
    let caps = r.handle("GET", "/v1/weather/capabilities", &[], b"");
    match caps {
        Outcome::Reply { status, body } => {
            assert_eq!(status, 200);
            let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
            assert_eq!(v["synthetic"], true);
            assert_eq!(v["runtimeAvailable"], false);
            assert_eq!(v["actualAuthorization"], false);
        }
        _ => panic!(),
    }
    for path in [
        "https://weather.healthdesk.invalid/v1/weather/query",
        "/v1/weather/query?x=1",
        "/v1/weather/%71uery",
        "/v1/weather/other",
        "/v1/weather/query/",
    ] {
        assert_eq!(status(r.handle("POST", path, &h, RAW)), 404);
    }
    assert_eq!(status(r.handle("GET", "/v1/weather/query", &h, RAW)), 404);
    assert_eq!(
        status(r.handle("POST", "/v1/weather/query", &h, &vec![b' '; 4097])),
        413
    );
    let mut duplicate = h.clone();
    duplicate.push(h[1].clone());
    assert_eq!(
        status(r.handle("POST", "/v1/weather/query", &duplicate, RAW)),
        400
    );
    let mut unknown = h.clone();
    unknown.push(("authorization".into(), "arbitrary".into()));
    assert_eq!(
        status(r.handle("POST", "/v1/weather/query", &unknown, RAW)),
        400
    );
    unused(&b);
}
#[test]
fn exact_proof_grants_once_before_broker_admission_and_budget() {
    let (_d, _c, b, r, k) = fixture();
    assert!(matches!(
        b.admit(IDENT, RAW),
        Err(ErrorCode::PermissionRevoked)
    ));
    let c = r.issue(IDENT, RAW).unwrap();
    let h = headers(&c, &k, false);
    let f = flight(r.handle("POST", "/v1/weather/query", &h, RAW));
    assert_eq!(b.usage(Provider::VisualCrossing).unwrap().daily_reserved, 1);
    assert_eq!(status(r.handle("POST", "/v1/weather/query", &h, RAW)), 403);
    let ticket = b.begin_send(&f).unwrap().unwrap();
    assert!(b.begin_send(&f).unwrap().is_none());
    let out = b
        .complete(
            ticket,
            FixtureObservation {
                provider: Provider::VisualCrossing,
                city: City::Shenzhen,
                source_at: NOW,
                received_at: NOW,
                expires_at: NOW + 800,
                temperature_c: Some(21.),
                relative_humidity_pct: None,
            },
        )
        .unwrap();
    assert!(out.is_some());
    let u = b.usage(Provider::VisualCrossing).unwrap();
    assert_eq!(
        (
            u.daily_reserved,
            u.daily_consumed,
            u.monthly_reserved,
            u.monthly_consumed
        ),
        (0, 1, 0, 1)
    );
}
#[test]
fn real_wrong_key_and_raw_byte_rewrite_are_denied_even_for_same_typed_digest() {
    let (_d, _c, b, r, k) = fixture();
    let c = r.issue(IDENT, RAW).unwrap();
    let wrong = headers(&c, &key(), false);
    assert_eq!(
        status(r.handle("POST", "/v1/weather/query", &wrong, RAW)),
        403
    );
    let h = headers(&c, &k, false);
    let mut changed = RAW.to_vec();
    changed.push(b' ');
    assert_eq!(
        Query::parse(RAW).unwrap().digest().unwrap(),
        Query::parse(&changed).unwrap().digest().unwrap()
    );
    assert_eq!(
        status(r.handle("POST", "/v1/weather/query", &h, &changed)),
        403
    );
    let altered = String::from_utf8(RAW.to_vec())
        .unwrap()
        .replace("shenzhen", "beijing");
    assert_eq!(
        status(r.handle("POST", "/v1/weather/query", &h, altered.as_bytes())),
        403
    );
    unused(&b);
    flight(r.handle("POST", "/v1/weather/query", &h, RAW));
}
#[test]
fn expired_or_revoked_installation_cannot_admit_and_never_refunds_reserved() {
    let (_d, clock, b, r, k) = fixture();
    let c = r.issue(IDENT, RAW).unwrap();
    let h = headers(&c, &k, false);
    clock.0.store(NOW + 30, Ordering::SeqCst);
    assert_eq!(status(r.handle("POST", "/v1/weather/query", &h, RAW)), 410);
    clock.0.store(NOW + 29, Ordering::SeqCst);
    assert_eq!(status(r.handle("POST", "/v1/weather/query", &h, RAW)), 410); // durable rollback
    clock.0.store(NOW + 31, Ordering::SeqCst);
    let c2 = r.issue(IDENT, RAW).unwrap();
    let h2 = headers(&c2, &k, false);
    let f = flight(r.handle("POST", "/v1/weather/query", &h2, RAW));
    r.revoke_install(IDENT).unwrap();
    assert!(matches!(
        b.begin_send(&f),
        Err(ErrorCode::PermissionRevoked)
    ));
    assert_eq!(b.usage(Provider::VisualCrossing).unwrap().daily_reserved, 1);
    assert!(r.issue(IDENT, RAW).is_err());
}
#[test]
fn exact_signed_cancel_is_negative_idempotent_and_does_not_require_live_clock() {
    let (_d, clock, b, r, k) = fixture();
    let c = r.issue(IDENT, RAW).unwrap();
    let query = headers(&c, &k, false);
    assert_eq!(
        status(r.handle("POST", "/v1/weather/cancel", &query, RAW)),
        403
    ); // proof domain route bound
    let cancel = headers(&c, &k, true);
    clock.0.store(NOW - 1, Ordering::SeqCst);
    assert_eq!(
        status(r.handle("POST", "/v1/weather/cancel", &cancel, RAW)),
        204
    );
    assert_eq!(
        status(r.handle("POST", "/v1/weather/cancel", &cancel, RAW)),
        204
    );
    clock.0.store(NOW, Ordering::SeqCst);
    assert_eq!(
        status(r.handle("POST", "/v1/weather/query", &query, RAW)),
        403
    );
    unused(&b);
}
#[test]
fn concurrent_independent_brokers_consume_same_transport_nonce_once() {
    let (dir, clock, b, r, k) = fixture();
    let c = r.issue(IDENT, RAW).unwrap();
    let h = headers(&c, &k, false);
    let other = Broker::open(&dir.path().join("broker.sqlite"), clock).unwrap();
    let r2 = TransportFixture::open(other).unwrap();
    let sync = Arc::new(Barrier::new(2));
    let h2 = h.clone();
    let s2 = sync.clone();
    let peer = std::thread::spawn(move || {
        s2.wait();
        matches!(
            r2.handle("POST", "/v1/weather/query", &h2, RAW),
            Outcome::Admitted(_)
        )
    });
    sync.wait();
    let local = matches!(
        r.handle("POST", "/v1/weather/query", &h, RAW),
        Outcome::Admitted(_)
    );
    assert_ne!(local, peer.join().unwrap());
    assert_eq!(b.usage(Provider::VisualCrossing).unwrap().daily_reserved, 1);
}
#[test]
fn failed_atomic_authorization_never_spends_proof_or_creates_grant() {
    let (dir, _clock, b, r, k) = fixture();
    let c = r.issue(IDENT, RAW).unwrap();
    let h = headers(&c, &k, false);
    let db = Connection::open(dir.path().join("broker.sqlite")).unwrap();
    db.execute_batch("CREATE TRIGGER fixture_fault BEFORE INSERT ON authorized_nonce BEGIN SELECT RAISE(ABORT,'synthetic fault'); END;").unwrap();
    assert_eq!(status(r.handle("POST", "/v1/weather/query", &h, RAW)), 503);
    let spent: i64 = db
        .query_row(
            "SELECT spent FROM fixture_transport_grant WHERE nonce=?1",
            [&c.nonce],
            |x| x.get(0),
        )
        .unwrap();
    assert_eq!(spent, 0);
    assert!(matches!(
        b.admit(IDENT, RAW),
        Err(ErrorCode::PermissionRevoked)
    ));
    unused(&b);
}
#[test]
fn unknown_after_consumption_never_reopens_or_refunds() {
    let (_dir, _clock, b, r, k) = fixture();
    let c = r.issue(IDENT, RAW).unwrap();
    let h = headers(&c, &k, false);
    let f = flight(r.handle("POST", "/v1/weather/query", &h, RAW));
    let ticket = b.begin_send(&f).unwrap().unwrap();
    b.mark_unknown(ticket).unwrap();
    assert!(b.begin_send(&f).unwrap().is_none());
    assert_eq!(status(r.handle("POST", "/v1/weather/query", &h, RAW)), 403);
    let u = b.usage(Provider::VisualCrossing).unwrap();
    assert_eq!((u.daily_reserved, u.daily_consumed), (0, 1));
}
