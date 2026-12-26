//! Clock fault negative-authority regression. All ledgers and identities are synthetic.
use healthdesk_weather_broker::*;
use std::sync::{
    atomic::{AtomicI64, Ordering},
    Arc,
};

const NOW: i64 = 1767225900;
#[derive(Clone)]
struct TestClock(Arc<AtomicI64>);
impl Clock for TestClock {
    fn now(&self) -> Option<i64> {
        let t = self.0.load(Ordering::SeqCst);
        (t != i64::MIN).then_some(t)
    }
}
struct Rig {
    _dir: tempfile::TempDir,
    path: std::path::PathBuf,
    clock: TestClock,
    broker: Broker,
}
impl Rig {
    fn open() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("clock-review.sqlite");
        let clock = TestClock(Arc::new(AtomicI64::new(NOW)));
        let broker = Broker::open(&path, Arc::new(clock.clone())).unwrap();
        broker.install_fixture_policy(policy("fixture-r1")).unwrap();
        Self {
            _dir: dir,
            path,
            clock,
            broker,
        }
    }
    fn time(&self, t: i64) {
        self.clock.0.store(t, Ordering::SeqCst)
    }
    fn other(&self) -> Broker {
        Broker::open(&self.path, Arc::new(self.clock.clone())).unwrap()
    }
    fn db(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(&self.path).unwrap()
    }
    fn highwater(&self) -> i64 {
        self.db()
            .query_row(
                "SELECT high_water FROM broker_clock WHERE singleton=1",
                [],
                |r| r.get(0),
            )
            .unwrap()
    }
    fn payload_count(&self) -> i64 {
        self.db()
            .query_row("SELECT count(*) FROM normalized_result", [], |r| r.get(0))
            .unwrap()
    }
    fn generation(&self) -> i64 {
        self.db()
            .query_row(
                "SELECT generation FROM fixture_policy WHERE provider='visual-crossing'",
                [],
                |r| r.get(0),
            )
            .unwrap()
    }
}
fn policy(rev: &str) -> FixturePolicy {
    FixturePolicy::allowed(Provider::VisualCrossing, rev, NOW + 3600, 10)
}
fn query(nonce: &str, city: &str, revision: &str) -> Vec<u8> {
    format!(r#"{{"schemaVersion":1,"requestId":"{nonce}","providerId":"visual-crossing","cityId":"{city}","product":"current","purpose":"public-weather-display","policyRevision":"{revision}"}}"#).into_bytes()
}
fn req(nonce: &str) -> Vec<u8> {
    query(nonce, "shenzhen", "fixture-r1")
}
fn prepare(b: &Broker, id: &str, raw: &[u8]) -> Flight {
    b.authorize_fixture(id, raw, NOW + 120).unwrap();
    match b.admit(id, raw).unwrap() {
        Admission::Flight(f) => f,
        _ => panic!("expected pending"),
    }
}
fn obs(city: City) -> FixtureObservation {
    FixtureObservation {
        provider: Provider::VisualCrossing,
        city,
        source_at: NOW - 300,
        received_at: NOW - 180,
        expires_at: NOW + 720,
        temperature_c: Some(21.0),
        relative_humidity_pct: None,
    }
}
fn usage(b: &Broker) -> Usage {
    b.usage(Provider::VisualCrossing).unwrap()
}
const OWNER: &str = "fixture-install-owner";
const WAITER: &str = "fixture-install-waiter";
const NONCE: &str = "fixture-nonce-owner";

#[test]
fn clock_rollback_cancel_persists_and_old_pending_cannot_send_after_recovery() {
    for clock in [NOW - 1, i64::MIN] {
        let r = Rig::open();
        let raw = req(NONCE);
        let pending = prepare(&r.broker, OWNER, &raw);
        let before = r.highwater();
        r.time(clock);
        // Revocation must succeed despite the unusable clock; it cannot
        // touch the high-water mark or count a new provider send.
        assert_eq!(r.broker.cancel(OWNER, NONCE), Ok(()), "clock={clock}");
        assert_eq!(r.highwater(), before);
        assert_eq!(
            r.broker.begin_send(&pending).unwrap_err(),
            ErrorCode::Expired
        );
        r.time(NOW);
        let other = r.other();
        assert_eq!(
            other.begin_send(&pending).unwrap_err(),
            ErrorCode::PermissionRevoked
        );
        assert_eq!(
            other.admit(OWNER, &raw).unwrap_err(),
            ErrorCode::PermissionRevoked
        );
        assert_eq!(
            other.authorize_fixture(OWNER, &raw, NOW + 120).unwrap_err(),
            ErrorCode::PermissionRevoked
        );
        let u = usage(&other);
        assert_eq!(
            (
                u.daily_reserved,
                u.daily_consumed,
                u.monthly_reserved,
                u.monthly_consumed
            ),
            (1, 0, 1, 0)
        );
    }
}

#[test]
fn cached_nonce_cancel_during_clock_fault_never_recovers_old_access_but_other_waiter_can_read() {
    for clock in [NOW - 1, i64::MIN] {
        let r = Rig::open();
        let raw = req(NONCE);
        let f = prepare(&r.broker, OWNER, &raw);
        let t = r.broker.begin_send(&f).unwrap().unwrap();
        let original = r.broker.complete(t, obs(City::Shenzhen)).unwrap().unwrap();
        let before = r.highwater();
        r.time(clock);
        assert_eq!(r.broker.cancel(OWNER, NONCE), Ok(()), "clock={clock}");
        assert_eq!(r.highwater(), before);
        assert_eq!(r.broker.admit(OWNER, &raw).unwrap_err(), ErrorCode::Expired);
        r.time(NOW);
        let other = r.other();
        assert_eq!(
            other.admit(OWNER, &raw).unwrap_err(),
            ErrorCode::PermissionRevoked
        );
        let wait = req("fixture-nonce-other");
        other.authorize_fixture(WAITER, &wait, NOW + 120).unwrap();
        let result = match other.admit(WAITER, &wait).unwrap() {
            Admission::Ready(v) => v,
            _ => panic!("legitimate independent waiter should still read cache"),
        };
        assert_eq!(original.result_id(), result.result_id());
        assert_eq!(usage(&other).daily_consumed, 1);
    }
}

#[test]
fn revoked_reserver_during_clock_fault_cannot_claim_but_other_valid_waiter_can() {
    for clock in [NOW - 1, i64::MIN] {
        let r = Rig::open();
        let own = req(NONCE);
        let wait = req("fixture-nonce-waiter");
        let a = prepare(&r.broker, OWNER, &own);
        let b = prepare(&r.broker, WAITER, &wait);
        assert_eq!(a.id(), b.id());
        r.time(clock);
        assert_eq!(r.broker.cancel(OWNER, NONCE), Ok(()), "clock={clock}");
        r.time(NOW);
        let other = r.other();
        assert_eq!(
            other.begin_send(&a).unwrap_err(),
            ErrorCode::PermissionRevoked
        );
        let ticket = other.begin_send(&b).unwrap().unwrap();
        assert!(other
            .complete(ticket, obs(City::Shenzhen))
            .unwrap()
            .is_some());
        assert_eq!(
            other.admit(OWNER, &own).unwrap_err(),
            ErrorCode::PermissionRevoked
        );
        assert_eq!(usage(&other).daily_consumed, 1);
    }
}

#[test]
fn operator_provider_revoke_is_persistent_despite_clock_fault_and_only_new_revision_nonce_can_restore(
) {
    for clock in [NOW - 1, i64::MIN] {
        let r = Rig::open();
        let raw = req(NONCE);
        let pending = prepare(&r.broker, OWNER, &raw);
        let prior = r.generation();
        let highwater = r.highwater();
        r.time(clock);
        let mut deny = policy("fixture-r2");
        deny.display = Capability::Deny;
        // The usual policy installation path MUST NOT stop checking clock.
        assert_eq!(
            r.broker.install_fixture_policy(deny).unwrap_err(),
            ErrorCode::Expired
        );
        assert_eq!(
            r.broker.revoke_provider(Provider::VisualCrossing),
            Ok(()),
            "clock={clock}"
        );
        assert_eq!(r.highwater(), highwater);
        assert!(r.generation() > prior);
        assert_eq!(
            r.broker.begin_send(&pending).unwrap_err(),
            ErrorCode::Expired
        );
        assert_eq!(
            r.broker
                .install_fixture_policy(policy("fixture-r2"))
                .unwrap_err(),
            ErrorCode::Expired
        );
        r.time(NOW);
        let other = r.other();
        let revoked_generation = r.generation();
        assert_eq!(
            other.begin_send(&pending).unwrap_err(),
            ErrorCode::PermissionRevoked
        );
        assert_eq!(
            other.admit(OWNER, &raw).unwrap_err(),
            ErrorCode::PermissionRevoked
        );
        assert!(
            other.install_fixture_policy(policy("fixture-r1")).is_err(),
            "revoked revision revived"
        );
        let before = usage(&other);
        assert_eq!((before.daily_reserved, before.daily_consumed), (1, 0));
        // An idempotent repeat doesn't turn off the denial or alter the ledger.
        other.revoke_provider(Provider::VisualCrossing).unwrap();
        assert_eq!(r.highwater(), highwater);
        assert!(r.generation() >= revoked_generation);
        let next = policy("fixture-r2");
        other.install_fixture_policy(next).unwrap();
        let reused = query(NONCE, "shenzhen", "fixture-r2");
        assert_eq!(
            other
                .authorize_fixture(OWNER, &reused, NOW + 120)
                .unwrap_err(),
            ErrorCode::PermissionRevoked
        );
        let fresh = query("fixture-nonce-fresh-reviewed", "shenzhen", "fixture-r2");
        let flight = prepare(&other, OWNER, &fresh);
        let ticket = other.begin_send(&flight).unwrap().unwrap();
        assert!(other
            .complete(ticket, obs(City::Shenzhen))
            .unwrap()
            .is_some());
        let u = usage(&other);
        assert_eq!((u.daily_reserved, u.daily_consumed), (1, 1));
        assert_eq!(
            other.begin_send(&pending).unwrap_err(),
            ErrorCode::PermissionRevoked
        );
    }
}

#[test]
fn provider_revocation_during_fault_invalidates_cache_and_consumed_late_result_without_refund() {
    for clock in [NOW - 1, i64::MIN] {
        let r = Rig::open();
        let cached = req(NONCE);
        let f = prepare(&r.broker, OWNER, &cached);
        let t = r.broker.begin_send(&f).unwrap().unwrap();
        r.broker.complete(t, obs(City::Shenzhen)).unwrap();
        assert_eq!(r.payload_count(), 1);
        let live = query("fixture-nonce-in-flight", "beijing", "fixture-r1");
        let f = prepare(&r.broker, WAITER, &live);
        let consumed = r.broker.begin_send(&f).unwrap().unwrap();
        let before = r.highwater();
        r.time(clock);
        assert_eq!(
            r.broker.revoke_provider(Provider::VisualCrossing),
            Ok(()),
            "clock={clock}"
        );
        assert_eq!(r.highwater(), before);
        assert_eq!(r.payload_count(), 0);
        r.time(NOW);
        let other = r.other();
        assert_eq!(
            other.admit(OWNER, &cached).unwrap_err(),
            ErrorCode::PermissionRevoked
        );
        assert_eq!(
            other.complete(consumed, obs(City::Beijing)).unwrap_err(),
            ErrorCode::PermissionRevoked
        );
        assert_eq!(r.payload_count(), 0);
        assert_eq!(usage(&other).daily_consumed, 2);
        let fresh_old = req("fixture-nonce-still-denied");
        other
            .authorize_fixture("fixture-install-new", &fresh_old, NOW + 120)
            .unwrap();
        assert_eq!(
            other.admit("fixture-install-new", &fresh_old).unwrap_err(),
            ErrorCode::LicensePending
        );
        assert_eq!(usage(&other).daily_consumed, 2);
    }
}

#[test]
fn unknown_completion_is_clock_independent_and_never_refunds_or_reissues() {
    for clock in [NOW - 1, i64::MIN] {
        let r = Rig::open();
        let raw = req(NONCE);
        let pending = prepare(&r.broker, OWNER, &raw);
        let t = r.broker.begin_send(&pending).unwrap().unwrap();
        let before = r.highwater();
        r.time(clock);
        assert_eq!(r.broker.mark_unknown(t), Ok(()), "clock={clock}");
        assert_eq!(r.highwater(), before);
        r.time(NOW);
        let other = r.other();
        assert_eq!(
            other.admit(OWNER, &raw).unwrap_err(),
            ErrorCode::SourceUnavailable
        );
        assert_eq!(usage(&other).daily_consumed, 1);
    }
}

#[test]
fn uncertain_cancel_write_is_not_acknowledged_and_closes_local_instance_and_its_clones() {
    let r = Rig::open();
    let raw = req(NONCE);
    let pending = prepare(&r.broker, OWNER, &raw);
    let cloned = r.broker.clone();
    // Synthetic SQLite abort at the negative-write boundary, not a real DB.
    r.db().execute_batch("CREATE TRIGGER fixture_fail_cancel BEFORE UPDATE OF cancelled ON authorized_nonce BEGIN SELECT RAISE(ABORT,'fixture failure'); END;").unwrap();
    assert_eq!(
        r.broker.cancel(OWNER, NONCE).unwrap_err(),
        ErrorCode::SourceUnavailable
    );
    r.db()
        .execute_batch("DROP TRIGGER fixture_fail_cancel")
        .unwrap();
    // Recovery of the DB must not silently reopen a process instance that
    // could not establish its negative authority. No synthetic send occurs.
    assert_eq!(
        r.broker.begin_send(&pending).unwrap_err(),
        ErrorCode::SourceUnavailable
    );
    assert_eq!(
        cloned.admit(OWNER, &raw).unwrap_err(),
        ErrorCode::SourceUnavailable
    );
    let new = req("fixture-nonce-unrelated");
    assert_eq!(
        cloned
            .authorize_fixture(WAITER, &new, NOW + 120)
            .unwrap_err(),
        ErrorCode::SourceUnavailable
    );
    // An explicit retry of the NEGATIVE operation is safe, not a retry of
    // sending. Latch stays closed in this instance after durable confirmation.
    r.broker.cancel(OWNER, NONCE).unwrap();
    assert_eq!(
        cloned.begin_send(&pending).unwrap_err(),
        ErrorCode::SourceUnavailable
    );
    let rechecked = r.other();
    assert_eq!(
        rechecked.begin_send(&pending).unwrap_err(),
        ErrorCode::PermissionRevoked
    );
    assert_eq!(usage(&rechecked).daily_consumed, 0);
}

#[test]
fn uncertain_provider_revocation_commit_does_not_claim_revocation_and_closes_instance() {
    let r = Rig::open();
    let raw = req(NONCE);
    let pending = prepare(&r.broker, OWNER, &raw);
    r.db().execute_batch("CREATE TRIGGER fixture_fail_policy BEFORE UPDATE ON fixture_policy BEGIN SELECT RAISE(ABORT,'fixture failure'); END;").unwrap();
    assert_eq!(
        r.broker
            .revoke_provider(Provider::VisualCrossing)
            .unwrap_err(),
        ErrorCode::SourceUnavailable
    );
    r.db()
        .execute_batch("DROP TRIGGER fixture_fail_policy")
        .unwrap();
    assert_eq!(
        r.broker.begin_send(&pending).unwrap_err(),
        ErrorCode::SourceUnavailable
    );
    r.broker.revoke_provider(Provider::VisualCrossing).unwrap();
    let rechecked = r.other();
    assert_eq!(
        rechecked.begin_send(&pending).unwrap_err(),
        ErrorCode::PermissionRevoked
    );
    assert_eq!(usage(&rechecked).daily_consumed, 0);
}

#[test]
fn cache_corrupt_body_values_time_source_or_row_expiry_fails_closed_without_new_dispatch() {
    // The actual SQLite row is modified, never a real weather or health DB.
    for kind in [
        "missing-nullable",
        "all-null",
        "temperature",
        "humidity",
        "attribution",
        "timezone",
        "rule",
        "license",
        "kind",
        "foreign-result",
        "source-future",
        "expiry-body",
        "expiry-row",
    ] {
        let r = Rig::open();
        let raw = req(NONCE);
        let p = prepare(&r.broker, OWNER, &raw);
        let t = r.broker.begin_send(&p).unwrap().unwrap();
        let _ = r.broker.complete(t, obs(City::Shenzhen)).unwrap().unwrap();
        let db = r.db();
        let (body, expiry): (String, i64) = db
            .query_row("SELECT body,expires_at FROM normalized_result", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .unwrap();
        let mut body: serde_json::Value = serde_json::from_str(&body).unwrap();
        let mut expires = expiry;
        match kind {
            "missing-nullable" => {
                body["values"]
                    .as_object_mut()
                    .unwrap()
                    .remove("relativeHumidityPct");
            }
            "all-null" => body["values"]["temperatureC"] = serde_json::Value::Null,
            "temperature" => body["values"]["temperatureC"] = serde_json::json!(1000.),
            "humidity" => body["values"]["relativeHumidityPct"] = serde_json::json!(101.),
            "attribution" => body["source"]["attribution"] = serde_json::json!("other provider"),
            "timezone" => body["source"]["timezone"] = serde_json::json!("UTC"),
            "rule" => body["source"]["freshnessRule"] = serde_json::json!("unreviewed-rule"),
            "license" => body["source"]["licenseRevision"] = serde_json::json!("other-license"),
            "kind" => body["source"]["kind"] = serde_json::json!("forecast"),
            "foreign-result" => body["resultId"] = serde_json::json!("fixture-content-999"),
            "source-future" => {
                body["source"]["sourceAt"] = serde_json::json!("2026-01-01T00:06:00Z")
            }
            "expiry-body" => {
                body["source"]["expiresAt"] = serde_json::json!("2026-01-01T00:18:00Z")
            }
            "expiry-row" => expires += 1,
            _ => unreachable!(),
        }
        db.execute(
            "UPDATE normalized_result SET body=?1,expires_at=?2",
            rusqlite::params![serde_json::to_string(&body).unwrap(), expires],
        )
        .unwrap();
        drop(db);
        let client = r.other();
        assert_eq!(
            client.admit(OWNER, &raw).unwrap_err(),
            ErrorCode::SourceUnavailable,
            "replay {kind}"
        );
        let other = req("fixture-nonce-cache-negative");
        client.authorize_fixture(WAITER, &other, NOW + 120).unwrap();
        assert_eq!(
            client.admit(WAITER, &other).unwrap_err(),
            ErrorCode::SourceUnavailable,
            "fresh cache {kind}"
        );
        let u = usage(&client);
        assert_eq!((u.daily_reserved, u.daily_consumed), (0, 1), "{kind}");
    }
}

#[test]
fn cache_replay_dispatch_binding_rejects_changed_provider_or_scope() {
    for (column, value) in [
        ("provider", "qweather"),
        ("scope_key", "foreign-synthetic-scope"),
    ] {
        let r = Rig::open();
        let raw = req(NONCE);
        let f = prepare(&r.broker, OWNER, &raw);
        let t = r.broker.begin_send(&f).unwrap().unwrap();
        r.broker.complete(t, obs(City::Shenzhen)).unwrap();
        // Column names are constants from the isolated test only.
        let sql = format!("UPDATE provider_dispatch SET {column}=?1");
        r.db().execute(&sql, [value]).unwrap();
        assert_eq!(
            r.other().admit(OWNER, &raw).unwrap_err(),
            ErrorCode::SourceUnavailable,
            "{column}"
        );
        assert_eq!(usage(&r.broker).daily_consumed, 1);
    }
}

#[test]
fn cache_row_cannot_extend_source_lifetime_even_if_matching_body_and_sql_expiry() {
    let r = Rig::open();
    let raw = req(NONCE);
    let f = prepare(&r.broker, OWNER, &raw);
    let t = r.broker.begin_send(&f).unwrap().unwrap();
    let mut data = obs(City::Shenzhen);
    data.source_at = NOW - 1700;
    data.received_at = NOW - 1;
    r.broker.complete(t, data).unwrap();
    let db = r.db();
    let body: String = db
        .query_row("SELECT body FROM normalized_result", [], |r| r.get(0))
        .unwrap();
    let mut body: serde_json::Value = serde_json::from_str(&body).unwrap();
    body["source"]["expiresAt"] = serde_json::json!("2026-01-01T00:06:41Z");
    // Both SQL expiry and wire value match one another, but exceed reviewed sourceAt+1800.
    db.execute(
        "UPDATE normalized_result SET body=?1,expires_at=?2",
        rusqlite::params![serde_json::to_string(&body).unwrap(), NOW + 101],
    )
    .unwrap();
    drop(db);
    assert_eq!(
        r.broker.admit(OWNER, &raw).unwrap_err(),
        ErrorCode::SourceUnavailable
    );
    assert_eq!(usage(&r.broker).daily_consumed, 1);
}
