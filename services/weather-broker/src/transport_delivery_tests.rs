use super::*;
use crate::{City, FixtureObservation, FixturePolicy, Provider};
use ring::{
    rand::SystemRandom,
    signature::{Ed25519KeyPair, KeyPair},
};
use std::{
    io::Write,
    process::Command,
    sync::{
        atomic::{AtomicI64, AtomicUsize, Ordering},
        Arc,
    },
};
const NOW: i64 = 1767225600;
const I: &str = "fixture-install-delivery";
const RAW:&[u8]=br#"{"schemaVersion":1,"requestId":"fixture-delivery-a","providerId":"visual-crossing","cityId":"shenzhen","product":"current","purpose":"public-weather-display","policyRevision":"fixture-delivery-r1"}"#;
fn raw_b() -> Vec<u8> {
    String::from_utf8(RAW.to_vec())
        .unwrap()
        .replace("fixture-delivery-a", "fixture-delivery-b")
        .into_bytes()
}
struct ClockAt(AtomicI64);
impl Clock for ClockAt {
    fn now(&self) -> Option<i64> {
        Some(self.0.load(Ordering::SeqCst))
    }
}
fn signer() -> Ed25519KeyPair {
    Ed25519KeyPair::from_pkcs8(
        Ed25519KeyPair::generate_pkcs8(&SystemRandom::new())
            .unwrap()
            .as_ref(),
    )
    .unwrap()
}
fn headers_for(c: &Challenge, k: &Ed25519KeyPair, cancel: bool) -> Vec<(String, String)> {
    vec![
        ("content-type".into(), "application/json".into()),
        ("x-hd-fixture-nonce".into(), c.nonce.clone()),
        (
            "x-hd-fixture-proof".into(),
            hex(k.sign(&c.bytes(cancel)).as_ref()),
        ),
    ]
}
fn setup() -> (
    tempfile::TempDir,
    Arc<ClockAt>,
    Broker,
    TransportFixture,
    Ed25519KeyPair,
) {
    let d = tempfile::tempdir().unwrap();
    let clock = Arc::new(ClockAt(AtomicI64::new(NOW)));
    let b = Broker::open(&d.path().join("broker.sqlite"), clock.clone()).unwrap();
    b.install_fixture_policy(FixturePolicy::allowed(
        Provider::VisualCrossing,
        "fixture-delivery-r1",
        NOW + 3600,
        10,
    ))
    .unwrap();
    let r = TransportFixture::initialize(b.clone()).unwrap();
    let k = signer();
    r.register(I, k.public_key().as_ref()).unwrap();
    (d, clock, b, r, k)
}
fn admit(r: &TransportFixture, k: &Ed25519KeyPair, raw: &[u8]) -> (Challenge, Flight) {
    let c = r.issue(I, raw).unwrap();
    let h = headers_for(&c, k, false);
    match r.handle("POST", QUERY, &h, raw) {
        Outcome::Admitted(Admission::Flight(f)) => (c, f),
        _ => panic!("expected flight"),
    }
}
fn observe() -> Result<FixtureObservation> {
    Ok(FixtureObservation {
        provider: Provider::VisualCrossing,
        city: City::Shenzhen,
        source_at: NOW,
        received_at: NOW,
        expires_at: NOW + 800,
        temperature_c: Some(21.),
        relative_humidity_pct: None,
    })
}
fn consumed(b: &Broker) {
    let u = b.usage(Provider::VisualCrossing).unwrap();
    assert_eq!(
        (
            u.daily_reserved,
            u.daily_consumed,
            u.monthly_reserved,
            u.monthly_consumed
        ),
        (0, 1, 0, 1)
    )
}
#[test]
fn another_city_becoming_unknown_between_consumption_and_final_send_blocks_fake_egress() {
    let d = tempfile::tempdir().unwrap();
    let clock = Arc::new(ClockAt(AtomicI64::new(NOW)));
    let b = Broker::open(&d.path().join("broker.sqlite"), clock).unwrap();
    crate::broker::operator::tests::install_managed_delivery_fixture(&b, "fixture-delivery-r1");
    let r = TransportFixture::initialize(b.clone()).unwrap();
    let k = signer();
    r.register(I, k.public_key().as_ref()).unwrap();
    let (_, a) = admit(&r, &k, RAW);
    let other = String::from_utf8(raw_b())
        .unwrap()
        .replace("shenzhen", "beijing");
    let (c, f) = admit(&r, &k, other.as_bytes());
    let t = b.begin_send(&a).unwrap().unwrap();
    let effects = AtomicUsize::new(0);
    assert!(r
        .send_fake(
            &c.nonce,
            f,
            || b.mark_unknown(t).unwrap(),
            || (),
            || {
                effects.fetch_add(1, Ordering::SeqCst);
                observe()
            }
        )
        .is_err());
    assert_eq!(effects.load(Ordering::SeqCst), 0);
    let u = b.usage(Provider::VisualCrossing).unwrap();
    assert_eq!(
        (
            u.daily_reserved,
            u.daily_consumed,
            u.monthly_reserved,
            u.monthly_consumed
        ),
        (0, 6, 0, 6)
    );
}

#[test]
fn revocation_before_final_send_permits_zero_fake_effects_and_keeps_consumption() {
    let (_d, _clock, b, r, k) = setup();
    let (c, f) = admit(&r, &k, RAW);
    let effects = AtomicUsize::new(0);
    assert!(r
        .send_fake(
            &c.nonce,
            f,
            || r.revoke_install(I).unwrap(),
            || {},
            || {
                effects.fetch_add(1, Ordering::SeqCst);
                observe()
            }
        )
        .is_err());
    assert_eq!(effects.load(Ordering::SeqCst), 0);
    consumed(&b);
    let state = r.delivery_status(&c.nonce).unwrap();
    assert_eq!(state.dispatch_state, "unknown");
    assert!(!state.published);
    assert!(state.send_state.is_none());
}
#[test]
fn last_gate_before_revocation_may_have_effect_but_cannot_publish() {
    let (_d, _clock, b, r, k) = setup();
    let (c, f) = admit(&r, &k, RAW);
    let effects = AtomicUsize::new(0);
    assert!(r
        .send_fake(
            &c.nonce,
            f,
            || {},
            || r.revoke_install(I).unwrap(),
            || {
                effects.fetch_add(1, Ordering::SeqCst);
                observe()
            }
        )
        .is_err());
    assert_eq!(effects.load(Ordering::SeqCst), 1);
    consumed(&b);
    let state = r.delivery_status(&c.nonce).unwrap();
    assert_eq!(state.dispatch_state, "unknown");
    assert_eq!(state.send_state.as_deref(), Some("unknown"));
    assert!(!state.published);
}
#[test]
fn publication_is_once_and_proof_cannot_reattach_completed_sender() {
    let (_d, _clock, b, r, k) = setup();
    let (c, f) = admit(&r, &k, RAW);
    let p = r
        .send_fake(&c.nonce, f, || {}, || {}, observe)
        .unwrap()
        .unwrap();
    let body = r.publish(p).unwrap();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(v["requestId"], "fixture-delivery-a");
    let state = r.delivery_status(&c.nonce).unwrap();
    assert_eq!(state.send_state.as_deref(), Some("completed"));
    assert!(state.published);
    let ready = match b.admit(I, RAW).unwrap() {
        Admission::Ready(v) => v,
        _ => panic!(),
    };
    assert!(r.prepare_cached(&c.nonce, RAW, ready).is_err());
    consumed(&b);
}
#[test]
fn exact_expiry_at_delivery_persists_clock_floor_and_blocks_older_authority() {
    let (_d, clock, b, r, k) = setup();
    let (c, f) = admit(&r, &k, RAW);
    let p = r
        .send_fake(&c.nonce, f, || {}, || {}, observe)
        .unwrap()
        .unwrap();
    clock.0.store(NOW + 30, Ordering::SeqCst);
    assert!(matches!(r.publish(p), Err(ErrorCode::Expired)));
    clock.0.store(NOW + 29, Ordering::SeqCst);
    assert!(matches!(b.admit(I, RAW), Err(ErrorCode::Expired)));
    assert!(!r.delivery_status(&c.nonce).unwrap().published);
}
#[test]
fn exact_cancel_after_normalization_before_delivery_blocks_response() {
    let (_d, _clock, b, r, k) = setup();
    let (c, f) = admit(&r, &k, RAW);
    let p = r
        .send_fake(&c.nonce, f, || {}, || {}, observe)
        .unwrap()
        .unwrap();
    let h = headers_for(&c, &k, true);
    assert!(matches!(
        r.handle("POST", CANCEL, &h, RAW),
        Outcome::Reply { status: 204, .. }
    ));
    assert!(r.publish(p).is_err());
    assert!(!r.delivery_status(&c.nonce).unwrap().published);
    consumed(&b);
}
#[test]
fn cancelled_sender_does_not_remove_other_valid_waiter_and_cache_delivers_once() {
    let (_d, _clock, b, r, k) = setup();
    let (c, f) = admit(&r, &k, RAW);
    let rb = raw_b();
    let (c2, f2) = admit(&r, &k, &rb);
    assert_eq!(f.id(), f2.id());
    let h = headers_for(&c, &k, true);
    assert!(r
        .send_fake(
            &c.nonce,
            f,
            || {},
            || assert!(matches!(
                r.handle("POST", CANCEL, &h, RAW),
                Outcome::Reply { status: 204, .. }
            )),
            observe
        )
        .unwrap()
        .is_none());
    let ready = match b.admit(I, &rb).unwrap() {
        Admission::Ready(v) => v,
        _ => panic!(),
    };
    let prepared = r.prepare_cached(&c2.nonce, &rb, ready).unwrap();
    let result = r.publish(prepared).unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&result).unwrap()["requestId"],
        "fixture-delivery-b"
    );
    let ready = match b.admit(I, &rb).unwrap() {
        Admission::Ready(v) => v,
        _ => panic!(),
    };
    assert!(r.prepare_cached(&c2.nonce, &rb, ready).is_err());
    assert!(r.delivery_status(&c2.nonce).unwrap().published);
    consumed(&b);
}
#[test]
fn unknown_fake_effect_is_never_resumed_or_refunded() {
    let (_d, _clock, b, r, k) = setup();
    let (c, f) = admit(&r, &k, RAW);
    let effects = AtomicUsize::new(0);
    assert!(r
        .send_fake(
            &c.nonce,
            f,
            || {},
            || {},
            || {
                effects.fetch_add(1, Ordering::SeqCst);
                Err(ErrorCode::SourceUnavailable)
            }
        )
        .is_err());
    assert_eq!(effects.load(Ordering::SeqCst), 1);
    let s = r.delivery_status(&c.nonce).unwrap();
    assert_eq!(
        (
            s.dispatch_state.as_str(),
            s.send_state.as_deref(),
            s.published
        ),
        ("unknown", Some("unknown"), false)
    );
    assert!(b.admit(I, RAW).is_err());
    consumed(&b);
}
#[test]
fn fault_inside_completed_control_write_prevents_cache_publish_and_keeps_unknown() {
    let (d, _clock, b, r, k) = setup();
    let (c, f) = admit(&r, &k, RAW);
    let sql = Connection::open(d.path().join("broker.sqlite")).unwrap();
    sql.execute_batch("CREATE TRIGGER fixture_s4a3_fault BEFORE UPDATE ON fixture_send_control WHEN NEW.state='completed' BEGIN SELECT RAISE(ABORT,'fixture completion fault');END;").unwrap();
    assert!(r.send_fake(&c.nonce, f, || {}, || {}, observe).is_err());
    let state = r.delivery_status(&c.nonce).unwrap();
    assert_eq!(state.dispatch_state, "unknown");
    assert_eq!(state.send_state.as_deref(), Some("unknown"));
    assert!(!state.published);
    let caches: i64 = sql
        .query_row("SELECT count(*) FROM normalized_result", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(caches, 0);
    consumed(&b);
}
#[test]
fn process_delivery_peer() {
    let Ok(path) = std::env::var("HD_S4A3_FIXTURE_DIR") else {
        return;
    };
    let nonce = std::env::var("HD_S4A3_FIXTURE_NONCE").unwrap();
    let mode = std::env::var("HD_S4A3_FIXTURE_MODE").unwrap();
    let dir = std::path::PathBuf::from(path);
    let b = Broker::open(
        &dir.join("broker.sqlite"),
        Arc::new(ClockAt(AtomicI64::new(NOW))),
    )
    .unwrap();
    let r = TransportFixture::open(b.clone()).unwrap();
    if mode == "send" || mode == "crash" {
        let Outcome::Admitted(Admission::Flight(f)) =
            r.admit_bound(I, RAW, &nonce, &Query::parse(RAW).unwrap())
        else {
            println!("S4A3_LOST");
            return;
        };
        let result = r.send_fake(
            &nonce,
            f,
            || {},
            || {
                if mode == "crash" {
                    std::process::exit(86)
                }
            },
            || {
                let mut file = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(dir.join("fake-effects"))
                    .unwrap();
                writeln!(file, "fake").unwrap();
                observe()
            },
        );
        match result {
            Ok(Some(p)) => {
                r.publish(p).unwrap();
                println!("S4A3_PUBLISHED");
            }
            _ => println!("S4A3_LOST"),
        }
    } else {
        let rb = raw_b();
        let Ok(Admission::Ready(ready)) = b.admit(I, &rb) else {
            println!("S4A3_LOST");
            return;
        };
        match r
            .prepare_cached(&nonce, &rb, ready)
            .and_then(|p| r.publish(p))
        {
            Ok(_) => {
                if mode == "publish-crash" {
                    std::process::exit(87)
                }
                println!("S4A3_PUBLISHED")
            }
            Err(_) => println!("S4A3_LOST"),
        }
    }
}
fn peer(d: &tempfile::TempDir, c: &Challenge, mode: &str) -> std::process::Child {
    Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "broker::transport_fixture::delivery_tests::process_delivery_peer",
            "--nocapture",
        ])
        .env("HD_S4A3_FIXTURE_DIR", d.path())
        .env("HD_S4A3_FIXTURE_NONCE", &c.nonce)
        .env("HD_S4A3_FIXTURE_MODE", mode)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap()
}
#[test]
fn four_independent_processes_one_fake_send_and_one_delivery() {
    let (d, _clock, b, r, k) = setup();
    let (c, _) = admit(&r, &k, RAW);
    let peers = (0..4).map(|_| peer(&d, &c, "send")).collect::<Vec<_>>();
    let mut won = 0;
    for p in peers {
        let out = p.wait_with_output().unwrap();
        assert!(out.status.success(), "{:?}", out);
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(text.contains("S4A3_PUBLISHED") || text.contains("S4A3_LOST"));
        won += usize::from(text.contains("S4A3_PUBLISHED"));
    }
    assert_eq!(won, 1);
    assert_eq!(
        std::fs::read_to_string(d.path().join("fake-effects"))
            .unwrap()
            .lines()
            .count(),
        1
    );
    assert!(r.delivery_status(&c.nonce).unwrap().published);
    consumed(&b);
}
#[test]
fn crash_after_send_gate_commit_is_unknown_on_reopen_without_retry() {
    let (d, _clock, b, r, k) = setup();
    let (c, _) = admit(&r, &k, RAW);
    let out = peer(&d, &c, "crash").wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(86));
    let s = r.delivery_status(&c.nonce).unwrap();
    assert_eq!(s.send_state.as_deref(), Some("authorized"));
    assert!(!s.published);
    r.recover_unknown(&c.nonce).unwrap();
    assert!(b.admit(I, RAW).is_err());
    assert!(!d.path().join("fake-effects").exists());
    consumed(&b);
}
#[test]
fn crash_after_delivery_commit_has_status_only_no_second_publication() {
    let (d, _clock, b, r, k) = setup();
    let (c, f) = admit(&r, &k, RAW);
    let _ = r
        .send_fake(&c.nonce, f, || {}, || {}, observe)
        .unwrap()
        .unwrap();
    let rb = raw_b();
    let c2 = r.issue(I, &rb).unwrap();
    let h = headers_for(&c2, &k, false);
    assert!(matches!(
        r.handle("POST", QUERY, &h, &rb),
        Outcome::Admitted(Admission::Ready(_))
    ));
    let out = peer(&d, &c2, "publish-crash").wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(87));
    assert!(r.delivery_status(&c2.nonce).unwrap().published);
    let ready = match b.admit(I, &rb).unwrap() {
        Admission::Ready(v) => v,
        _ => panic!(),
    };
    assert!(r.prepare_cached(&c2.nonce, &rb, ready).is_err());
    consumed(&b);
}

#[test]
fn cached_delivery_preparation_is_single_and_abandoned_attempt_not_recreated() {
    let (_d, _clock, b, r, k) = setup();
    let (c, f) = admit(&r, &k, RAW);
    let _ = r
        .send_fake(&c.nonce, f, || {}, || {}, observe)
        .unwrap()
        .unwrap();
    let rb = raw_b();
    let c2 = r.issue(I, &rb).unwrap();
    let h = headers_for(&c2, &k, false);
    let ready = match r.handle("POST", QUERY, &h, &rb) {
        Outcome::Admitted(Admission::Ready(v)) => v,
        _ => panic!(),
    };
    let prepared = r.prepare_cached(&c2.nonce, &rb, ready).unwrap();
    drop(prepared); // abandoned response preparation is not a new delivery right
    let ready = match b.admit(I, &rb).unwrap() {
        Admission::Ready(v) => v,
        _ => panic!(),
    };
    assert!(r.prepare_cached(&c2.nonce, &rb, ready).is_err());
    assert_eq!(
        r.delivery_status(&c2.nonce)
            .unwrap()
            .delivery_state
            .as_deref(),
        Some("prepared")
    );
    assert!(!r.delivery_status(&c2.nonce).unwrap().published);
    consumed(&b);
}
#[test]
fn final_delivery_sql_fault_does_not_reopen_cache_preparation() {
    let (d, _clock, b, r, k) = setup();
    let (c, f) = admit(&r, &k, RAW);
    let _ = r
        .send_fake(&c.nonce, f, || {}, || {}, observe)
        .unwrap()
        .unwrap();
    let rb = raw_b();
    let c2 = r.issue(I, &rb).unwrap();
    let h = headers_for(&c2, &k, false);
    let ready = match r.handle("POST", QUERY, &h, &rb) {
        Outcome::Admitted(Admission::Ready(v)) => v,
        _ => panic!(),
    };
    let p = r.prepare_cached(&c2.nonce, &rb, ready).unwrap();
    let sql = Connection::open(d.path().join("broker.sqlite")).unwrap();
    sql.execute_batch("CREATE TRIGGER fixture_publish_insert_fail BEFORE INSERT ON fixture_delivery_control WHEN NEW.published_at IS NOT NULL BEGIN SELECT RAISE(ABORT,'fixture delivery failure'); END;
 CREATE TRIGGER fixture_publish_update_fail BEFORE UPDATE ON fixture_delivery_control WHEN NEW.published_at IS NOT NULL BEGIN SELECT RAISE(ABORT,'fixture delivery failure'); END;").unwrap();
    assert!(r.publish(p).is_err());
    assert_eq!(
        r.delivery_status(&c2.nonce)
            .unwrap()
            .delivery_state
            .as_deref(),
        Some("unknown")
    );
    assert!(!r.delivery_status(&c2.nonce).unwrap().published);
    let ready = match b.admit(I, &rb).unwrap() {
        Admission::Ready(v) => v,
        _ => panic!(),
    };
    assert!(r.prepare_cached(&c2.nonce, &rb, ready).is_err());
    consumed(&b);
}
#[test]
fn four_independent_processes_race_same_cached_delivery_only_one_returns_body() {
    let (d, _clock, b, r, k) = setup();
    let (c, f) = admit(&r, &k, RAW);
    let _ = r
        .send_fake(&c.nonce, f, || {}, || {}, observe)
        .unwrap()
        .unwrap();
    let rb = raw_b();
    let c2 = r.issue(I, &rb).unwrap();
    let h = headers_for(&c2, &k, false);
    assert!(matches!(
        r.handle("POST", QUERY, &h, &rb),
        Outcome::Admitted(Admission::Ready(_))
    ));
    let peers = (0..4).map(|_| peer(&d, &c2, "publish")).collect::<Vec<_>>();
    let mut won = 0;
    for p in peers {
        let out = p.wait_with_output().unwrap();
        assert!(out.status.success(), "{:?}", out);
        let s = String::from_utf8_lossy(&out.stdout);
        assert!(s.contains("S4A3_PUBLISHED") || s.contains("S4A3_LOST"));
        won += usize::from(s.contains("S4A3_PUBLISHED"));
    }
    assert_eq!(won, 1);
    assert!(r.delivery_status(&c2.nonce).unwrap().published);
    consumed(&b);
}

#[test]
fn status_is_exact_transport_nonce_not_any_business_request_alias() {
    let (_d, _clock, b, r, k) = setup();
    let (c, f) = admit(&r, &k, RAW);
    let (alias, _) = admit(&r, &k, RAW);
    assert_ne!(c.nonce, alias.nonce);
    let p = r
        .send_fake(&c.nonce, f, || {}, || {}, observe)
        .unwrap()
        .unwrap();
    r.publish(p).unwrap();
    assert!(r.delivery_status(&c.nonce).unwrap().published);
    let s = r.delivery_status(&alias.nonce).unwrap();
    assert_eq!(s.dispatch_state, "done");
    assert!(!s.published);
    assert!(s.delivery_state.is_none());
    consumed(&b);
}
#[test]
fn wrong_transport_scope_never_consumes_a_send_for_another_flight() {
    let (_d, _clock, b, r, k) = setup();
    let (_a, f) = admit(&r, &k, RAW);
    let rb = raw_b();
    let (c2, _) = admit(&r, &k, &rb);
    let effects = AtomicUsize::new(0);
    assert!(r
        .send_fake(
            &c2.nonce,
            f,
            || {},
            || {},
            || {
                effects.fetch_add(1, Ordering::SeqCst);
                observe()
            }
        )
        .is_err());
    assert_eq!(effects.load(Ordering::SeqCst), 0);
    let u = b.usage(Provider::VisualCrossing).unwrap();
    assert_eq!((u.daily_reserved, u.daily_consumed), (1, 0));
}

#[test]
fn unspent_sibling_challenge_cannot_cancel_authorized_flight() {
    let (_dir, _clock, b, r, k) = setup();
    let sibling = r.issue(I, RAW).unwrap();
    let (_c, f) = admit(&r, &k, RAW);
    r.handle("POST", CANCEL, &headers_for(&sibling, &k, true), RAW);
    assert!(b.begin_send(&f).unwrap().is_some());
}

#[test]
fn spent_alias_cannot_use_another_ticket() {
    let (_dir, _clock, b, r, k) = setup();
    let (c, f) = admit(&r, &k, RAW);
    let (alias, _) = admit(&r, &k, RAW);
    assert!(r.send_fake(&alias.nonce, f, || {}, || {}, observe).is_err());
    assert_eq!(b.usage(Provider::VisualCrossing).unwrap().daily_consumed, 0);
    let _ = c;
}
