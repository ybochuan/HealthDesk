//! W-S0 integration only: exercise the exact broker producer and the
//! independent native consumer together. No Tauri/IPC/network or health data.
#[allow(dead_code)]
#[path = "../../../p1/core/src/p4_weather/service_contract.rs"]
mod native;

use healthdesk_weather_broker::*;
use std::sync::Arc;
const NOW: i64 = 1767225900;

struct FixtureClock;
impl Clock for FixtureClock {
    fn now(&self) -> Option<i64> {
        Some(NOW)
    }
}
fn wire() -> serde_json::Value {
    serde_json::from_slice(include_bytes!(
        "../../../docs/p4/weather-service/fixtures/wire-v1.json"
    ))
    .unwrap()
}
fn raw_request(index: usize) -> Vec<u8> {
    serde_json::to_vec(&wire()["requests"][index]["message"]).unwrap()
}
fn broker() -> (tempfile::TempDir, Broker) {
    let d = tempfile::tempdir().unwrap();
    let b = Broker::open(&d.path().join("broker.sqlite"), Arc::new(FixtureClock)).unwrap();
    b.install_fixture_policy(FixturePolicy::allowed(
        Provider::VisualCrossing,
        "fixture-r1",
        NOW + 3600,
        10,
    ))
    .unwrap();
    (d, b)
}
fn observation() -> FixtureObservation {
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
fn start(b: &Broker, id: &str, raw: &[u8]) -> SendTicket {
    b.authorize_fixture(id, raw, NOW + 120).unwrap();
    let flight = match b.admit(id, raw).unwrap() {
        Admission::Flight(f) => f,
        _ => panic!("expected cold flight"),
    };
    b.begin_send(&flight).unwrap().unwrap()
}
fn native_display(
    raw: &[u8],
    result: &[u8],
) -> std::result::Result<native::Display, native::Failure> {
    let mut client = native::Client::fixture(raw, NOW * 1000, 1000)?;
    let pending = client.prepare(raw, NOW * 1000, 1000)?;
    client.complete(pending, result, NOW * 1000, 1001)
}

#[test]
fn exact_broker_wire_is_parsed_by_native_miss_and_hit_with_stable_digest() {
    let (_d, b) = broker();
    let raw = raw_request(0);
    let ticket = start(&b, "fixture-install-a", &raw);
    let result = b.complete(ticket, observation()).unwrap().unwrap();
    let encoded = serde_json::to_vec(&result).unwrap();
    let first = native_display(&raw, &encoded).unwrap();
    assert_eq!(first.temperature_c, Some(21.0));
    assert_eq!(first.humidity_pct, None);
    assert_eq!(first.cache_state, native::CacheState::Miss);
    let other = raw_request(1);
    b.authorize_fixture("fixture-install-b", &other, NOW + 120)
        .unwrap();
    let hit = match b.admit("fixture-install-b", &other).unwrap() {
        Admission::Ready(v) => v,
        _ => panic!("should use cache"),
    };
    let second = native_display(&other, &serde_json::to_vec(&hit).unwrap()).unwrap();
    assert_eq!(second.cache_state, native::CacheState::Hit);
    assert_eq!(first.content_digest, second.content_digest);
    assert_eq!(
        (
            first.source_at_ms,
            first.received_at_ms,
            first.expires_at_ms
        ),
        (
            second.source_at_ms,
            second.received_at_ms,
            second.expires_at_ms
        )
    );
    assert_eq!(b.usage(Provider::VisualCrossing).unwrap().daily_consumed, 1);
}

#[test]
fn all_nine_broker_safety_error_codes_have_exact_native_wire_mapping() {
    let raw = raw_request(0);
    use native::{Failure, ServiceError};
    for (broker, native) in [
        (ErrorCode::Disabled, ServiceError::Disabled),
        (ErrorCode::ContractInvalid, ServiceError::ContractInvalid),
        (
            ErrorCode::PermissionRevoked,
            ServiceError::PermissionRevoked,
        ),
        (ErrorCode::LicensePending, ServiceError::LicensePending),
        (ErrorCode::RateLimited, ServiceError::RateLimited),
        (ErrorCode::QuotaExhausted, ServiceError::QuotaExhausted),
        (
            ErrorCode::SourceUnavailable,
            ServiceError::SourceUnavailable,
        ),
        (ErrorCode::CircuitOpen, ServiceError::CircuitOpen),
        (ErrorCode::Expired, ServiceError::Expired),
    ] {
        let bytes =
            serde_json::to_vec(&ErrorEnvelope::new(Some("fixture-nonce-a"), broker)).unwrap();
        assert_eq!(
            native_display(&raw, &bytes).unwrap_err(),
            Failure::Service(native, None)
        );
    }
    let invalid = serde_json::to_vec(&ErrorEnvelope::new(
        Some("not a valid request"),
        ErrorCode::QuotaExhausted,
    ))
    .unwrap();
    assert!(native::Client::valid_unbound_error(&invalid));
    assert_eq!(
        native_display(&raw, &invalid).unwrap_err(),
        Failure::Invalid
    );
    let wrong = serde_json::to_vec(&ErrorEnvelope::new(
        Some("fixture-nonce-old"),
        ErrorCode::LicensePending,
    ))
    .unwrap();
    assert_eq!(native_display(&raw, &wrong).unwrap_err(), Failure::Invalid);
}

#[test]
fn all_missing_values_do_not_become_a_success_native_must_reject() {
    let (_d, b) = broker();
    let raw = raw_request(0);
    let t = start(&b, "fixture-install-a", &raw);
    let mut obs = observation();
    obs.temperature_c = None;
    obs.relative_humidity_pct = None;
    match b.complete(t, obs) {
        Err(ErrorCode::ContractInvalid) => {}
        Ok(Some(bad)) => panic!(
            "broker produced source result rejected by native: {:?}",
            native_display(&raw, &serde_json::to_vec(&bad).unwrap())
        ),
        other => panic!("expected closed malformed fixture: {other:?}"),
    }
    assert_eq!(b.usage(Provider::VisualCrossing).unwrap().daily_consumed, 1);
}

#[test]
fn source_observation_lifetime_truncates_gateway_response_to_native_scope() {
    let (_d, b) = broker();
    let raw = raw_request(0);
    let t = start(&b, "fixture-install-a", &raw);
    let mut obs = observation();
    obs.source_at = NOW - 1700;
    obs.received_at = NOW - 1;
    obs.expires_at = NOW + 800;
    let result = b.complete(t, obs).unwrap().unwrap();
    let native_result=native_display(&raw,&serde_json::to_vec(&result).unwrap())
        .expect("the frozen synthetic current provider must not emit an expiry beyond the native reviewed source lifetime");
    assert_eq!(native_result.expires_at_ms, (NOW + 100) * 1000);
}

#[test]
fn native_revoke_before_delivery_blocks_even_valid_broker_result() {
    let (_d, b) = broker();
    let raw = raw_request(0);
    let mut client = native::Client::fixture(&raw, NOW * 1000, 1000).unwrap();
    let pending = client.prepare(&raw, NOW * 1000, 1000).unwrap();
    let t = start(&b, "fixture-install-a", &raw);
    let result = b.complete(t, observation()).unwrap().unwrap();
    client.revoke();
    assert_eq!(
        client
            .complete(
                pending,
                &serde_json::to_vec(&result).unwrap(),
                NOW * 1000,
                1001
            )
            .unwrap_err(),
        native::Failure::Denied
    );
    assert_eq!(b.usage(Provider::VisualCrossing).unwrap().daily_consumed, 1);
}

#[test]
fn broker_humidity_only_is_permitted_without_inventing_a_temperature() {
    let (_d, b) = broker();
    let raw = raw_request(0);
    let t = start(&b, "fixture-install-a", &raw);
    let mut obs = observation();
    obs.temperature_c = None;
    obs.relative_humidity_pct = Some(55.0);
    let result = b.complete(t, obs).unwrap().unwrap();
    let display = native_display(&raw, &serde_json::to_vec(&result).unwrap()).unwrap();
    assert_eq!(display.temperature_c, None);
    assert_eq!(display.humidity_pct, Some(55.0));
}

#[test]
fn stricter_240s_policy_keeps_reviewed_r1_rule_and_never_extends_expiry() {
    let d = tempfile::tempdir().unwrap();
    let b = Broker::open(&d.path().join("broker.sqlite"), Arc::new(FixtureClock)).unwrap();
    let mut policy = FixturePolicy::allowed(Provider::VisualCrossing, "fixture-r1", NOW + 3600, 10);
    policy.ttl_seconds = 240;
    b.install_fixture_policy(policy).unwrap();
    let raw = raw_request(0);
    let t = start(&b, "fixture-install-a", &raw);
    let mut obs = observation();
    obs.received_at = NOW - 220;
    let result = b.complete(t, obs).unwrap().unwrap();
    let first = native_display(&raw, &serde_json::to_vec(&result).unwrap()).unwrap();
    assert_eq!(first.expires_at_ms, (NOW + 20) * 1000);
    let other = raw_request(1);
    b.authorize_fixture("fixture-install-b", &other, NOW + 120)
        .unwrap();
    let hit = match b.admit("fixture-install-b", &other).unwrap() {
        Admission::Ready(v) => v,
        _ => panic!("cache expected"),
    };
    let encoded = serde_json::to_vec(&hit).unwrap();
    let cached = native_display(&other, &encoded).unwrap();
    assert_eq!(cached.expires_at_ms, first.expires_at_ms);
    let mut client = native::Client::fixture(&other, NOW * 1000, 1000).unwrap();
    let pending = client.prepare(&other, NOW * 1000, 1000).unwrap();
    assert_eq!(
        client
            .complete(pending, &encoded, (NOW + 20) * 1000, 21000)
            .unwrap_err(),
        native::Failure::Expired
    );
}
