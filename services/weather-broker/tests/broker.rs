//! Public API verification against a real, fresh, temporary shared SQLite file.
//! All identities, observations and policies are synthetic.
use chrono::DateTime;
use healthdesk_weather_broker::*;
use std::sync::{
    atomic::{AtomicI64, AtomicUsize, Ordering},
    Arc, Barrier,
};
use tempfile::{tempdir, TempDir};

const NOW: i64 = 1767225900; // 2026-01-01T00:05:00Z
#[derive(Clone)]
struct TestClock(Arc<AtomicI64>);
impl Clock for TestClock {
    fn now(&self) -> Option<i64> {
        let v = self.0.load(Ordering::SeqCst);
        (v != i64::MIN).then_some(v)
    }
}
struct Rig {
    _dir: TempDir,
    path: std::path::PathBuf,
    clock: TestClock,
    broker: Broker,
}
fn rig() -> Rig {
    let dir = tempdir().unwrap();
    let path = dir.path().join("broker.sqlite");
    let clock = TestClock(Arc::new(AtomicI64::new(NOW)));
    let broker = Broker::open(&path, Arc::new(clock.clone())).unwrap();
    Rig {
        _dir: dir,
        path,
        clock,
        broker,
    }
}
impl Rig {
    fn other(&self) -> Broker {
        Broker::open(&self.path, Arc::new(self.clock.clone())).unwrap()
    }
    fn time(&self, t: i64) {
        self.clock.0.store(t, Ordering::SeqCst);
    }
}
fn query(nonce: &str, provider: &str, city: &str, product: &str, revision: &str) -> String {
    format!(
        r#"{{"schemaVersion":1,"requestId":"{nonce}","providerId":"{provider}","cityId":"{city}","product":"{product}","purpose":"public-weather-display","policyRevision":"{revision}"}}"#
    )
}
fn req(nonce: &str) -> String {
    query(
        nonce,
        "visual-crossing",
        "shenzhen",
        "current",
        "fixture-r1",
    )
}
fn q(nonce: &str) -> Query {
    Query::parse(req(nonce).as_bytes()).unwrap()
}
fn policy(cap: i64) -> FixturePolicy {
    FixturePolicy::allowed(Provider::VisualCrossing, "fixture-r1", NOW + 7200, cap)
}
fn auth(b: &Broker, who: &str, req: &str) {
    b.authorize_fixture(who, req.as_bytes(), NOW + 120).unwrap();
}
fn flight(a: Admission) -> Flight {
    match a {
        Admission::Flight(f) => f,
        other => panic!("expected flight: {other:?}"),
    }
}
fn ready(a: Admission) -> Success {
    match a {
        Admission::Ready(r) => r,
        other => panic!("expected ready: {other:?}"),
    }
}
fn obs() -> FixtureObservation {
    FixtureObservation {
        provider: Provider::VisualCrossing,
        city: City::Shenzhen,
        source_at: NOW - 300,
        received_at: NOW - 180,
        expires_at: NOW + 720,
        temperature_c: Some(21.0),
        relative_humidity_pct: None,
    }
}
fn dispatch(b: &Broker, who: &str, raw: &str) -> SendTicket {
    auth(b, who, raw);
    let f = flight(b.admit(who, raw.as_bytes()).unwrap());
    b.begin_send(&f).unwrap().unwrap()
}
fn usage(b: &Broker) -> Usage {
    b.usage(Provider::VisualCrossing).unwrap()
}

#[test]
fn wa01_strict_wire_duplicate_sensitive_unknown_and_bounds() {
    let raw = req("fixture-nonce-a");
    assert_eq!(q("fixture-nonce-a").provider(), Provider::VisualCrossing);
    for invalid in [
        raw.replace("\"schemaVersion\":1", "\"schemaVersion\":2"),
        raw.replace(
            "\"requestId\":",
            "\"requestId\":\"duplicate\",\"requestId\":",
        ),
        raw.replace("visual-crossing", "https://example.invalid"),
        raw.replace("shenzhen", "23.123,114.122"),
        raw.replace("current", "custom"),
        raw.replace("public-weather-display", "public-weather-history-lookup"),
        raw.replace("fixture-nonce-a", "../../file"),
        raw.replace("fixture-nonce-a", "name with space"),
        raw.replace("fixture-r1", ""),
        raw.replace("\"schemaVersion\":1", "\"schemaVersion\":\"1\""),
        raw.replace("\"requestId\":\"fixture-nonce-a\"", "\"requestId\":null"),
        raw.replace("}", ",\"memberId\":\"synthetic-person\"}"),
        raw.replace("}", ",\"healthValue\":99}"),
        raw.replace("}", ",\"date\":\"2026-01-01\"}"),
        raw.replace("}", ",\"dateRange\":[\"2026-01-01\",\"2026-01-03\"]}"),
        format!("{raw}{}", " ".repeat(4096)),
        format!("{raw}{{}}"),
    ] {
        assert_eq!(
            Query::parse(invalid.as_bytes()).unwrap_err(),
            ErrorCode::ContractInvalid,
            "{invalid}"
        );
    }
    let rig = rig();
    rig.broker.install_fixture_policy(policy(10)).unwrap();
    assert_eq!(
        rig.broker
            .admit(
                "fixture-install-a",
                raw.replace("}", ",\"location\":{}}").as_bytes()
            )
            .unwrap_err(),
        ErrorCode::ContractInvalid
    );
    assert_eq!(usage(&rig.broker), Usage::default());
    let err = ErrorEnvelope::new(None, ErrorCode::ContractInvalid);
    assert_eq!(
        serde_json::to_value(err).unwrap(),
        serde_json::json!({"schemaVersion":1,"requestId":null,"status":"error","code":"weather_service_contract_invalid"})
    );
}

#[test]
fn wa03_no_policy_and_five_real_sources_default_deny() {
    let rig = rig();
    for (n, provider) in [
        "visual-crossing",
        "qweather",
        "weatherapi",
        "met-norway",
        "open-meteo",
    ]
    .into_iter()
    .enumerate()
    {
        let raw = query(
            &format!("fixture-nonce-{n}"),
            provider,
            "shenzhen",
            "current",
            "fixture-r1",
        );
        auth(&rig.broker, "fixture-install-a", &raw);
        assert_eq!(
            rig.broker
                .admit("fixture-install-a", raw.as_bytes())
                .unwrap_err(),
            ErrorCode::LicensePending
        );
    }
    assert_eq!(usage(&rig.broker), Usage::default());
}

#[test]
fn wa03_hard_stop_unknown_cost_pending_territory_and_capability_are_independent() {
    let rig = rig();
    let raw = req("fixture-nonce-a");
    auth(&rig.broker, "fixture-install-a", &raw);
    let mut p = policy(5);
    p.display = Capability::Pending;
    rig.broker.install_fixture_policy(p.clone()).unwrap();
    assert_eq!(
        rig.broker
            .admit("fixture-install-a", raw.as_bytes())
            .unwrap_err(),
        ErrorCode::LicensePending
    );
    p.revision = "fixture-r2".into();
    p.display = Capability::Allow;
    p.hard_stop_verified = false;
    rig.broker.install_fixture_policy(p.clone()).unwrap();
    let raw = query(
        "fixture-nonce-b",
        "visual-crossing",
        "shenzhen",
        "current",
        "fixture-r2",
    );
    auth(&rig.broker, "fixture-install-a", &raw);
    assert_eq!(
        rig.broker
            .admit("fixture-install-a", raw.as_bytes())
            .unwrap_err(),
        ErrorCode::LicensePending
    );
    p.revision = "fixture-r3".into();
    p.hard_stop_verified = true;
    p.cost_unit = CostUnit::Unknown;
    rig.broker.install_fixture_policy(p.clone()).unwrap();
    let raw = query(
        "fixture-nonce-c",
        "visual-crossing",
        "shenzhen",
        "current",
        "fixture-r3",
    );
    auth(&rig.broker, "fixture-install-a", &raw);
    assert_eq!(
        rig.broker
            .admit("fixture-install-a", raw.as_bytes())
            .unwrap_err(),
        ErrorCode::LicensePending
    );
    p.revision = "fixture-r4".into();
    p.cost_unit = CostUnit::Request;
    p.territory_confirmed = false;
    rig.broker.install_fixture_policy(p.clone()).unwrap();
    let raw = query(
        "fixture-nonce-d",
        "visual-crossing",
        "shenzhen",
        "current",
        "fixture-r4",
    );
    auth(&rig.broker, "fixture-install-a", &raw);
    assert_eq!(
        rig.broker
            .admit("fixture-install-a", raw.as_bytes())
            .unwrap_err(),
        ErrorCode::LicensePending
    );
    p.revision = "fixture-r5".into();
    p.territory_confirmed = true;
    p.cities = vec![City::Beijing];
    rig.broker.install_fixture_policy(p.clone()).unwrap();
    let raw = query(
        "fixture-nonce-e",
        "visual-crossing",
        "shenzhen",
        "current",
        "fixture-r5",
    );
    auth(&rig.broker, "fixture-install-a", &raw);
    assert_eq!(
        rig.broker
            .admit("fixture-install-a", raw.as_bytes())
            .unwrap_err(),
        ErrorCode::LicensePending
    );
    assert_eq!(usage(&rig.broker), Usage::default());
}

#[test]
fn wa04_hundred_concurrent_installations_two_instances_one_dispatch_one_cost() {
    let rig = rig();
    rig.broker.install_fixture_policy(policy(5)).unwrap();
    let second = rig.other();
    let barrier = Arc::new(Barrier::new(100));
    let sent = Arc::new(AtomicUsize::new(0));
    let ids = std::thread::scope(|s| {
        let mut threads = vec![];
        for i in 0..100 {
            let b = if i % 2 == 0 {
                rig.broker.clone()
            } else {
                second.clone()
            };
            let start = barrier.clone();
            let sent = sent.clone();
            threads.push(s.spawn(move || {
                let who = format!("fixture-install-{i}");
                let raw = req(&format!("fixture-nonce-{i}"));
                auth(&b, &who, &raw);
                start.wait();
                let mut status = b.admit(&who, raw.as_bytes()).unwrap();
                for _ in 0..1000 {
                    match status {
                        Admission::Ready(result) => return result.result_id().to_owned(),
                        Admission::Flight(f) => {
                            if let Some(ticket) = b.begin_send(&f).unwrap() {
                                sent.fetch_add(1, Ordering::SeqCst);
                                b.complete(ticket, obs()).unwrap();
                            }
                        }
                    }
                    std::thread::sleep(std::time::Duration::from_millis(3));
                    status = b.admit(&who, raw.as_bytes()).unwrap();
                }
                panic!("no bounded join result");
            }));
        }
        threads
            .into_iter()
            .map(|t| t.join().unwrap())
            .collect::<Vec<_>>()
    });
    assert_eq!(sent.load(Ordering::SeqCst), 1);
    assert!(ids.iter().all(|id| id == &ids[0]));
    assert_eq!(
        usage(&rig.broker),
        Usage {
            daily_reserved: 0,
            daily_consumed: 1,
            monthly_reserved: 0,
            monthly_consumed: 1
        }
    );
}

#[test]
fn wa05_cache_hit_preserves_source_times_different_city_and_source_do_not_join() {
    let rig = rig();
    rig.broker.install_fixture_policy(policy(5)).unwrap();
    let a = req("fixture-nonce-a");
    let t = dispatch(&rig.broker, "fixture-install-a", &a);
    let first = rig.broker.complete(t, obs()).unwrap().unwrap();
    let b = req("fixture-nonce-b");
    auth(&rig.broker, "fixture-install-b", &b);
    let second = ready(rig.broker.admit("fixture-install-b", b.as_bytes()).unwrap());
    assert_eq!(first.result_id(), second.result_id());
    let one = serde_json::to_value(first).unwrap();
    let two = serde_json::to_value(second).unwrap();
    assert_eq!(one["source"], two["source"]);
    assert_eq!(one["cacheState"], "miss");
    assert_eq!(two["cacheState"], "hit");
    assert_eq!(two["requestId"], "fixture-nonce-b");
    assert_eq!(
        two["values"]["relativeHumidityPct"],
        serde_json::Value::Null
    );
    assert_eq!(two["source"]["receivedAt"], "2026-01-01T00:02:00Z");
    let other = query(
        "fixture-nonce-c",
        "visual-crossing",
        "beijing",
        "current",
        "fixture-r1",
    );
    let _different = dispatch(&rig.broker, "fixture-install-c", &other);
    let mut p = policy(5);
    p.provider = Provider::Qweather;
    rig.broker.install_fixture_policy(p).unwrap();
    let source = query(
        "fixture-nonce-d",
        "qweather",
        "shenzhen",
        "current",
        "fixture-r1",
    );
    let _different = dispatch(&rig.broker, "fixture-install-d", &source);
    assert_eq!(usage(&rig.broker).daily_consumed, 2);
    assert_eq!(
        rig.broker.usage(Provider::Qweather).unwrap().daily_consumed,
        1
    );
    let product = query(
        "fixture-nonce-e",
        "visual-crossing",
        "shenzhen",
        "hourly24",
        "fixture-r1",
    );
    // Independently frozen W-S0 wire explicitly excludes alternate current shapes.
    assert_eq!(
        rig.broker
            .authorize_fixture("fixture-install-e", product.as_bytes(), NOW + 120)
            .unwrap_err(),
        ErrorCode::ContractInvalid
    );
    assert_eq!(
        rig.broker
            .admit("fixture-install-e", product.as_bytes())
            .unwrap_err(),
        ErrorCode::ContractInvalid
    );
}

#[test]
fn wa06_budget_hard_stop_survives_restart_policy_rotation_and_clock_rollback() {
    let rig = rig();
    rig.broker.install_fixture_policy(policy(1)).unwrap();
    let a = req("fixture-nonce-a");
    let t = dispatch(&rig.broker, "fixture-install-a", &a);
    rig.broker.mark_unknown(t).unwrap();
    let other = rig.other();
    let b = query(
        "fixture-nonce-b",
        "visual-crossing",
        "beijing",
        "current",
        "fixture-r1",
    );
    auth(&other, "fixture-install-b", &b);
    assert_eq!(
        other.admit("fixture-install-b", b.as_bytes()).unwrap_err(),
        ErrorCode::QuotaExhausted
    );
    let mut p = policy(1);
    p.revision = "fixture-r2".into();
    other.install_fixture_policy(p).unwrap();
    let b = query(
        "fixture-nonce-c",
        "visual-crossing",
        "shenzhen",
        "current",
        "fixture-r2",
    );
    auth(&other, "fixture-install-c", &b);
    assert_eq!(
        other.admit("fixture-install-c", b.as_bytes()).unwrap_err(),
        ErrorCode::QuotaExhausted
    );
    rig.time(NOW - 86400);
    assert_eq!(
        other.usage(Provider::VisualCrossing).unwrap_err(),
        ErrorCode::Expired
    );
    rig.time(NOW);
    assert_eq!(usage(&other).daily_consumed, 1);
}

#[test]
fn wa06_daily_windows_change_only_authoritative_time_monthly_still_caps() {
    let rig = rig();
    let mut p = policy(1);
    p.expires_at = NOW + 3 * 86400;
    p.monthly_cap = 2;
    rig.broker.install_fixture_policy(p).unwrap();
    let t = dispatch(&rig.broker, "fixture-install-a", &req("fixture-nonce-a"));
    rig.broker.mark_unknown(t).unwrap();
    rig.time(NOW + 86400);
    let raw = query(
        "fixture-nonce-b",
        "visual-crossing",
        "beijing",
        "current",
        "fixture-r1",
    );
    rig.broker
        .authorize_fixture("fixture-install-b", raw.as_bytes(), NOW + 86400 + 120)
        .unwrap();
    let t = rig
        .broker
        .begin_send(&flight(
            rig.broker
                .admit("fixture-install-b", raw.as_bytes())
                .unwrap(),
        ))
        .unwrap()
        .unwrap();
    rig.broker.mark_unknown(t).unwrap();
    let snapshot = usage(&rig.broker);
    assert_eq!((snapshot.daily_consumed, snapshot.monthly_consumed), (1, 2));
    rig.time(NOW + 2 * 86400);
    let raw = req("fixture-nonce-c");
    rig.broker
        .authorize_fixture("fixture-install-c", raw.as_bytes(), NOW + 2 * 86400 + 120)
        .unwrap();
    // A distinct request/flight window may be considered, but cannot exceed the month.
    assert_eq!(
        rig.broker
            .admit("fixture-install-c", raw.as_bytes())
            .unwrap_err(),
        ErrorCode::QuotaExhausted
    );
}

#[test]
fn wa07_reserved_and_consumed_failures_never_refund_or_duplicate() {
    let rig = rig();
    rig.broker.install_fixture_policy(policy(2)).unwrap();
    let a = req("fixture-nonce-a");
    auth(&rig.broker, "fixture-install-a", &a);
    let f = flight(rig.broker.admit("fixture-install-a", a.as_bytes()).unwrap());
    assert_eq!(usage(&rig.broker).daily_reserved, 1);
    let other = rig.other();
    let again = flight(other.admit("fixture-install-a", a.as_bytes()).unwrap());
    assert_eq!(f.id(), again.id());
    let once = other.begin_send(&again).unwrap().unwrap(); // crash after mark, before an observed provider return
    assert!(rig.broker.begin_send(&f).unwrap().is_none());
    assert_eq!(usage(&other).daily_consumed, 1);
    drop(once); // simulate a lost owner result; no retry/refund
    assert_eq!(usage(&rig.broker).daily_reserved, 0);
    let newer = req("fixture-nonce-b");
    auth(&other, "fixture-install-b", &newer);
    assert!(other
        .begin_send(&flight(
            other.admit("fixture-install-b", newer.as_bytes()).unwrap()
        ))
        .unwrap()
        .is_none());
    assert_eq!(usage(&rig.broker).monthly_consumed, 1);
}

#[test]
fn wa07_explicit_unknown_no_second_send_and_invalid_result_never_publishes() {
    let rig = rig();
    rig.broker.install_fixture_policy(policy(4)).unwrap();
    let a = req("fixture-nonce-a");
    let t = dispatch(&rig.broker, "fixture-install-a", &a);
    let mut bad = obs();
    bad.city = City::Beijing;
    assert_eq!(
        rig.broker.complete(t, bad).unwrap_err(),
        ErrorCode::ContractInvalid
    );
    assert_eq!(
        rig.broker
            .admit("fixture-install-a", a.as_bytes())
            .unwrap_err(),
        ErrorCode::SourceUnavailable
    );
    assert_eq!(usage(&rig.broker).daily_consumed, 1);
    let b = req("fixture-nonce-b");
    auth(&rig.broker, "fixture-install-b", &b);
    assert_eq!(
        rig.broker
            .admit("fixture-install-b", b.as_bytes())
            .unwrap_err(),
        ErrorCode::SourceUnavailable
    );
}

#[test]
fn wa08_nonce_content_and_identity_bound_replay_expiry_revocation() {
    let rig = rig();
    rig.broker.install_fixture_policy(policy(4)).unwrap();
    let a = req("fixture-nonce-a");
    let t = dispatch(&rig.broker, "fixture-install-a", &a);
    let first = rig.broker.complete(t, obs()).unwrap().unwrap();
    let same = ready(rig.broker.admit("fixture-install-a", a.as_bytes()).unwrap());
    assert_eq!(
        serde_json::to_value(&first).unwrap(),
        serde_json::to_value(&same).unwrap()
    );
    let changed = a.replace("shenzhen", "beijing");
    assert_eq!(
        rig.broker
            .authorize_fixture("fixture-install-a", changed.as_bytes(), NOW + 120)
            .unwrap_err(),
        ErrorCode::PermissionRevoked
    );
    assert_eq!(
        rig.broker
            .admit("fixture-install-a", changed.as_bytes())
            .unwrap_err(),
        ErrorCode::PermissionRevoked
    );
    assert_eq!(
        rig.broker
            .admit("fixture-install-b", a.as_bytes())
            .unwrap_err(),
        ErrorCode::PermissionRevoked
    );
    rig.broker
        .cancel("fixture-install-a", "fixture-nonce-a")
        .unwrap();
    assert_eq!(
        rig.broker
            .admit("fixture-install-a", a.as_bytes())
            .unwrap_err(),
        ErrorCode::PermissionRevoked
    );
    assert_eq!(
        rig.broker
            .authorize_fixture("fixture-install-a", a.as_bytes(), NOW + 120)
            .unwrap_err(),
        ErrorCode::PermissionRevoked
    );
    assert_eq!(usage(&rig.broker).monthly_consumed, 1);
}

#[test]
fn wa08_policy_generation_blocks_pending_and_late_publication() {
    let rig = rig();
    rig.broker.install_fixture_policy(policy(5)).unwrap();
    let a = req("fixture-nonce-a");
    let t = dispatch(&rig.broker, "fixture-install-a", &a);
    let b = query(
        "fixture-nonce-b",
        "visual-crossing",
        "beijing",
        "current",
        "fixture-r1",
    );
    auth(&rig.broker, "fixture-install-b", &b);
    let pending = flight(rig.broker.admit("fixture-install-b", b.as_bytes()).unwrap());
    let mut p = policy(5);
    p.revision = "fixture-r2".into();
    rig.broker.install_fixture_policy(p).unwrap();
    assert_eq!(
        rig.broker.begin_send(&pending).unwrap_err(),
        ErrorCode::PermissionRevoked
    );
    assert_eq!(
        rig.broker.complete(t, obs()).unwrap_err(),
        ErrorCode::PermissionRevoked
    );
    assert_eq!(
        rig.broker
            .admit("fixture-install-a", a.as_bytes())
            .unwrap_err(),
        ErrorCode::PermissionRevoked
    );
    let u = usage(&rig.broker);
    assert_eq!((u.daily_reserved, u.daily_consumed), (1, 1));
}

#[test]
fn wa09_cancellation_only_revokes_that_waiter_late_result_not_returned() {
    let rig = rig();
    rig.broker.install_fixture_policy(policy(5)).unwrap();
    let a = req("fixture-nonce-a");
    let t = dispatch(&rig.broker, "fixture-install-a", &a);
    let b = req("fixture-nonce-b");
    auth(&rig.broker, "fixture-install-b", &b);
    let other = flight(rig.broker.admit("fixture-install-b", b.as_bytes()).unwrap());
    assert!(rig.broker.begin_send(&other).unwrap().is_none());
    rig.broker
        .cancel("fixture-install-a", "fixture-nonce-a")
        .unwrap();
    assert_eq!(rig.broker.complete(t, obs()).unwrap(), None);
    assert_eq!(
        rig.broker
            .admit("fixture-install-a", a.as_bytes())
            .unwrap_err(),
        ErrorCode::PermissionRevoked
    );
    let _ = ready(rig.broker.admit("fixture-install-b", b.as_bytes()).unwrap());
    assert_eq!(usage(&rig.broker).daily_consumed, 1);
}

#[test]
fn wa11_expiration_policy_and_source_bound_cache_no_refresh_on_read() {
    let rig = rig();
    let mut p = policy(3);
    p.ttl_seconds = 240;
    p.expires_at = NOW + 90;
    rig.broker.install_fixture_policy(p).unwrap();
    let a = req("fixture-nonce-a");
    let t = dispatch(&rig.broker, "fixture-install-a", &a);
    let first = rig.broker.complete(t, obs()).unwrap().unwrap();
    let wire = serde_json::to_value(first).unwrap();
    let deadline = DateTime::parse_from_rfc3339(wire["source"]["expiresAt"].as_str().unwrap())
        .unwrap()
        .timestamp();
    assert_eq!(deadline, NOW + 60); // receipt + reviewed max TTL, more restrictive than policy or provider end
    rig.time(NOW + 61);
    assert_eq!(
        rig.broker
            .admit("fixture-install-a", a.as_bytes())
            .unwrap_err(),
        ErrorCode::Expired
    );
    rig.time(i64::MIN);
    assert_eq!(
        rig.broker.usage(Provider::VisualCrossing).unwrap_err(),
        ErrorCode::Expired
    );
    rig.time(NOW + 91);
    let b = req("fixture-nonce-b");
    rig.broker
        .authorize_fixture("fixture-install-b", b.as_bytes(), NOW + 200)
        .unwrap();
    assert_eq!(
        rig.broker
            .admit("fixture-install-b", b.as_bytes())
            .unwrap_err(),
        ErrorCode::LicensePending
    );
}

#[test]
fn wa03_display_allowed_cache_denied_is_one_shot_and_no_persistent_values() {
    let rig = rig();
    let mut p = policy(4);
    p.operational_cache = Capability::Deny;
    rig.broker.install_fixture_policy(p).unwrap();
    let a = req("fixture-nonce-a");
    let t = dispatch(&rig.broker, "fixture-install-a", &a);
    assert!(rig.broker.complete(t, obs()).unwrap().is_some());
    assert_eq!(
        rig.broker
            .admit("fixture-install-a", a.as_bytes())
            .unwrap_err(),
        ErrorCode::SourceUnavailable
    );
    let db = rusqlite::Connection::open(&rig.path).unwrap();
    let n: i64 = db
        .query_row("SELECT count(*) FROM normalized_result", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(n, 0);
}

#[test]
fn shared_c_wire_fixture_exact_bytes_all_requests_and_current_success() {
    // Copy of W-S0-C's independently frozen wire-v1.json (not hand-recreated).
    use sha2::{Digest, Sha256};
    let bytes = include_bytes!("fixtures/wire-v1.json");
    let hash = Sha256::digest(bytes)
        .iter()
        .map(|v| format!("{v:02x}"))
        .collect::<String>();
    assert_eq!(
        hash,
        "7873334dc3782949e54d82f1f22d9c11345f31f3b91d109bee4e54f9f1bcfe94"
    );
    let wire: serde_json::Value = serde_json::from_slice(bytes).unwrap();
    for case in wire["requests"].as_array().unwrap() {
        let raw = case["rawJson"]
            .as_str()
            .map(|x| x.as_bytes().to_vec())
            .unwrap_or_else(|| serde_json::to_vec(&case["message"]).unwrap());
        assert_eq!(
            Query::parse(&raw).is_ok(),
            case["expected"] == "accept",
            "{}",
            case["id"]
        );
    }
    let raw = serde_json::to_vec(&wire["requests"][0]["message"]).unwrap();
    let rig = rig();
    rig.broker.install_fixture_policy(policy(4)).unwrap();
    rig.broker
        .authorize_fixture("fixture-install-a", &raw, NOW + 120)
        .unwrap();
    let d = flight(rig.broker.admit("fixture-install-a", &raw).unwrap());
    let t = rig.broker.begin_send(&d).unwrap().unwrap();
    let got = serde_json::to_value(rig.broker.complete(t, obs()).unwrap().unwrap()).unwrap();
    let mut expected = wire["responses"][0]["message"].clone();
    // JSON number 21 and 21.0 are the same wire numeric value; retain exact
    // structural comparison for every field and check the actual number.
    assert_eq!(
        got["values"]["temperatureC"].as_f64(),
        expected["values"]["temperatureC"].as_f64()
    );
    expected["values"]["temperatureC"] = got["values"]["temperatureC"].clone();
    assert_eq!(got, expected);
    for (id, code, nonce) in [
        (
            "quota-exhausted",
            ErrorCode::QuotaExhausted,
            Some("fixture-nonce-a"),
        ),
        (
            "license-pending",
            ErrorCode::LicensePending,
            Some("fixture-nonce-a"),
        ),
        (
            "contract-invalid-no-bound-nonce",
            ErrorCode::ContractInvalid,
            None,
        ),
    ] {
        let expected = wire["errors"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["id"] == id)
            .unwrap();
        assert_eq!(
            serde_json::to_value(ErrorEnvelope::new(nonce, code)).unwrap(),
            expected["message"]
        );
    }
}

#[test]
fn wa06_product_subcap_and_account_total_each_hard_stop_with_concurrent_cities() {
    for (account_cap, product_cap) in [(1, 7), (7, 1)] {
        let r = rig();
        let mut p = policy(account_cap);
        p.product_daily_cap = product_cap;
        r.broker.install_fixture_policy(p).unwrap();
        let a = req("fixture-nonce-x");
        let b = query(
            "fixture-nonce-y",
            "visual-crossing",
            "beijing",
            "current",
            "fixture-r1",
        );
        auth(&r.broker, "fixture-install-x", &a);
        auth(&r.broker, "fixture-install-y", &b);
        let b1 = r.broker.clone();
        let b2 = r.other();
        let barrier = Barrier::new(2);
        let (x, y) = std::thread::scope(|s| {
            let x = s.spawn(|| {
                barrier.wait();
                b1.admit("fixture-install-x", a.as_bytes())
            });
            let y = s.spawn(|| {
                barrier.wait();
                b2.admit("fixture-install-y", b.as_bytes())
            });
            (x.join().unwrap(), y.join().unwrap())
        });
        let permit = match (x, y) {
            (Ok(a), Err(ErrorCode::QuotaExhausted)) | (Err(ErrorCode::QuotaExhausted), Ok(a)) => {
                flight(a)
            }
            _ => panic!("must admit exactly one city"),
        };
        assert!(r.broker.begin_send(&permit).unwrap().is_some());
        let u = usage(&r.broker);
        assert_eq!((u.daily_reserved, u.daily_consumed), (0, 1));
    }
}

#[test]
fn wa06_known_record_cost_exact_worst_case_and_unit_rotation_no_new_window() {
    let r = rig();
    let mut p = policy(3);
    p.worst_cost = 2;
    p.cost_unit = CostUnit::Record;
    r.broker.install_fixture_policy(p.clone()).unwrap();
    let a = req("fixture-nonce-a");
    let t = dispatch(&r.broker, "fixture-install-a", &a);
    r.broker.mark_unknown(t).unwrap();
    assert_eq!(usage(&r.broker).daily_consumed, 2);
    let b = query(
        "fixture-nonce-b",
        "visual-crossing",
        "beijing",
        "current",
        "fixture-r1",
    );
    auth(&r.broker, "fixture-install-b", &b);
    assert_eq!(
        r.broker
            .admit("fixture-install-b", b.as_bytes())
            .unwrap_err(),
        ErrorCode::QuotaExhausted
    );
    p.revision = "fixture-r2".into();
    p.cost_unit = CostUnit::Request;
    r.broker.install_fixture_policy(p).unwrap();
    let b = query(
        "fixture-nonce-c",
        "visual-crossing",
        "beijing",
        "current",
        "fixture-r2",
    );
    auth(&r.broker, "fixture-install-c", &b);
    assert_eq!(
        r.broker
            .admit("fixture-install-c", b.as_bytes())
            .unwrap_err(),
        ErrorCode::LicensePending
    );
    assert_eq!(usage(&r.broker).daily_consumed, 2);
}

#[test]
fn wa08_old_policy_revision_cannot_revive_or_extend_grant() {
    let r = rig();
    let p = policy(5);
    r.broker.install_fixture_policy(p.clone()).unwrap();
    let raw = req("fixture-nonce-a");
    auth(&r.broker, "fixture-install-a", &raw);
    r.broker.install_fixture_policy(p.clone()).unwrap();
    assert!(matches!(
        r.broker.admit("fixture-install-a", raw.as_bytes()).unwrap(),
        Admission::Flight(_)
    ));
    let mut altered = p.clone();
    altered.daily_cap = 9;
    assert_eq!(
        r.broker.install_fixture_policy(altered).unwrap_err(),
        ErrorCode::ContractInvalid
    );
    let mut next = p.clone();
    next.revision = "fixture-r2".into();
    r.broker.install_fixture_policy(next).unwrap();
    assert_eq!(
        r.broker.install_fixture_policy(p).unwrap_err(),
        ErrorCode::PermissionRevoked
    );
    assert_eq!(
        r.broker
            .authorize_fixture("fixture-install-a", raw.as_bytes(), NOW + 120)
            .unwrap_err(),
        ErrorCode::PermissionRevoked
    );
}

#[test]
fn wa08_expired_nonce_never_reissued_and_denied_request_clock_does_not_roll_back() {
    let r = rig();
    r.broker.install_fixture_policy(policy(3)).unwrap();
    let raw = req("fixture-nonce-a");
    auth(&r.broker, "fixture-install-a", &raw);
    r.time(NOW + 121);
    assert_eq!(
        r.broker
            .admit("fixture-install-a", raw.as_bytes())
            .unwrap_err(),
        ErrorCode::Expired
    );
    assert_eq!(
        r.broker
            .authorize_fixture("fixture-install-a", raw.as_bytes(), NOW + 200)
            .unwrap_err(),
        ErrorCode::PermissionRevoked
    );
    r.time(NOW);
    assert_eq!(
        r.other().usage(Provider::VisualCrossing).unwrap_err(),
        ErrorCode::Expired
    );
}

#[test]
fn wa09_waiter_can_claim_pending_after_reserver_cancels_without_extra_budget() {
    let r = rig();
    r.broker.install_fixture_policy(policy(3)).unwrap();
    let a = req("fixture-nonce-a");
    auth(&r.broker, "fixture-install-a", &a);
    let first = flight(r.broker.admit("fixture-install-a", a.as_bytes()).unwrap());
    let b = req("fixture-nonce-b");
    auth(&r.broker, "fixture-install-b", &b);
    let second = flight(r.broker.admit("fixture-install-b", b.as_bytes()).unwrap());
    assert_eq!(first.id(), second.id());
    r.broker
        .cancel("fixture-install-a", "fixture-nonce-a")
        .unwrap();
    assert_eq!(
        r.broker.begin_send(&first).unwrap_err(),
        ErrorCode::PermissionRevoked
    );
    let t = r.broker.begin_send(&second).unwrap().unwrap();
    assert_eq!(
        r.broker.complete(t, obs()).unwrap().unwrap().result_id(),
        "fixture-content-001"
    );
    assert_eq!(usage(&r.broker).monthly_consumed, 1);
}

#[test]
fn wa09_rate_limit_stops_unique_grants_and_not_other_installations() {
    let r = rig();
    r.broker.install_fixture_policy(policy(3)).unwrap();
    for n in 0..32 {
        auth(
            &r.broker,
            "fixture-install-a",
            &req(&format!("fixture-nonce-{n}")),
        );
    }
    assert_eq!(
        r.broker
            .authorize_fixture(
                "fixture-install-a",
                req("fixture-nonce-over").as_bytes(),
                NOW + 120
            )
            .unwrap_err(),
        ErrorCode::RateLimited
    );
    auth(&r.broker, "fixture-install-b", &req("fixture-nonce-b"));
    assert_eq!(usage(&r.broker), Usage::default());
}

#[test]
fn wa07_deadline_after_mark_is_not_refunded_or_published() {
    let r = rig();
    r.broker.install_fixture_policy(policy(3)).unwrap();
    let a = req("fixture-nonce-a");
    let t = dispatch(&r.broker, "fixture-install-a", &a);
    r.time(NOW + 61);
    assert_eq!(r.broker.complete(t, obs()).unwrap_err(), ErrorCode::Expired);
    assert_eq!(
        r.broker
            .admit("fixture-install-a", a.as_bytes())
            .unwrap_err(),
        ErrorCode::SourceUnavailable
    );
    assert_eq!(usage(&r.broker).daily_consumed, 1);
}

#[test]
fn wa11_old_observation_is_not_relabelled_as_current() {
    let r = rig();
    r.broker.install_fixture_policy(policy(3)).unwrap();
    let a = req("fixture-nonce-a");
    let t = dispatch(&r.broker, "fixture-install-a", &a);
    let mut old = obs();
    old.source_at = NOW - 86400;
    assert_eq!(r.broker.complete(t, old).unwrap_err(), ErrorCode::Expired);
    assert_eq!(usage(&r.broker).daily_consumed, 1);
}

// This worker is only invoked by the process-crash test. An isolated test
// binary exits abruptly after real SQLite consumption, no graceful cleanup.
#[test]
fn subprocess_fixture_worker() {
    let Some(path) = std::env::var_os("HD_S0A_FIXTURE_CRASH_LEDGER") else {
        return;
    };
    let clock = TestClock(Arc::new(AtomicI64::new(NOW)));
    let b = Broker::open(std::path::Path::new(&path), Arc::new(clock)).unwrap();
    let raw = req("fixture-nonce-a");
    let f = flight(b.admit("fixture-install-a", raw.as_bytes()).unwrap());
    let _ticket = b.begin_send(&f).unwrap().unwrap();
    std::process::exit(73);
}
#[test]
fn wa07_real_child_exit_after_consumed_durable_no_second_send() {
    let r = rig();
    r.broker.install_fixture_policy(policy(3)).unwrap();
    let raw = req("fixture-nonce-a");
    auth(&r.broker, "fixture-install-a", &raw);
    let _ = flight(r.broker.admit("fixture-install-a", raw.as_bytes()).unwrap());
    let child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "subprocess_fixture_worker", "--nocapture"])
        .env("HD_S0A_FIXTURE_CRASH_LEDGER", &r.path)
        .output()
        .unwrap();
    assert_eq!(child.status.code(), Some(73), "{:?}", child);
    let b = r.other();
    let f = flight(b.admit("fixture-install-a", raw.as_bytes()).unwrap());
    assert!(b.begin_send(&f).unwrap().is_none());
    assert_eq!(usage(&b).daily_consumed, 1);
}

#[test]
fn wa12_unrelated_sqlite_schema_is_never_taken_over() {
    let d = tempdir().unwrap();
    let path = d.path().join("other.sqlite");
    let db = rusqlite::Connection::open(&path).unwrap();
    db.execute("CREATE TABLE unrelated(x)", []).unwrap();
    drop(db);
    let clock = TestClock(Arc::new(AtomicI64::new(NOW)));
    assert_eq!(
        Broker::open(&path, Arc::new(clock)).err(),
        Some(ErrorCode::SourceUnavailable)
    );
    let db = rusqlite::Connection::open(&path).unwrap();
    assert_eq!(
        db.query_row(
            "SELECT count(*) FROM sqlite_schema WHERE name='unrelated'",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        1
    );
}
