//! W-S1 synthetic cross-layer regression: actual native runtime and broker.
//! Never opens Tauri, network, a user profile, or a real service identity.
#![allow(dead_code)]

use std::time::{Duration, Instant};
pub type Result<T> = std::result::Result<T, &'static str>;
// Existing desktop module uses its own compact formatting; do not reformat it from this test.
#[rustfmt::skip]
#[path = "../../../p1/core/src/access_context.rs"]
mod access_context;
#[path = "../../../p1/core/src/p4_weather/service_contract.rs"]
mod contract;
#[path = "../../../p1/core/src/error_codes.rs"]
mod error_codes;
#[path = "../../../p1/core/src/p4_weather/service_runtime.rs"]
mod runtime;

use access_context::{live_session, AccessBarrier, SessionLease};
use healthdesk_weather_broker::{
    Admission, Broker, City, Clock, ErrorCode, ErrorEnvelope, FixtureObservation, FixturePolicy,
    Provider, SendTicket,
};
use runtime::{Dispatch, Policy, Runtime, Scope, Status, Ticket};
use std::sync::Arc;

const NOW: i64 = 1767225900;
const IDENTITY: &str = "fixture-install-a";

struct FixtureClock;
impl Clock for FixtureClock {
    fn now(&self) -> Option<i64> {
        Some(NOW)
    }
}
struct Lifecycle {
    barrier: AccessBarrier,
    lease: SessionLease,
}
impl Lifecycle {
    fn create() -> (Self, Runtime) {
        let life = Self {
            barrier: AccessBarrier::new(),
            lease: live_session(),
        };
        let r = Runtime::fixture(NOW * 1000, 1000);
        r.install_fixture(
            Scope {
                account: 1,
                principal: 2,
                member: 7,
                installation: 3,
                policy_rev: 4,
                device_epoch: 5,
                consent_rev: 6,
            },
            Policy::Allowed,
            life.lease.guard(
                life.barrier.clone(),
                life.barrier.generation(),
                Instant::now() + Duration::from_secs(60),
            ),
        )
        .unwrap();
        (life, r)
    }
}
fn broker() -> (tempfile::TempDir, Broker) {
    let dir = tempfile::tempdir().unwrap();
    let b = Broker::open(&dir.path().join("broker.sqlite"), Arc::new(FixtureClock)).unwrap();
    b.install_fixture_policy(FixturePolicy::allowed(
        Provider::VisualCrossing,
        "fixture-r1",
        NOW + 3600,
        10,
    ))
    .unwrap();
    (dir, b)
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
fn start(r: &Runtime) -> (Ticket, Dispatch) {
    let t = r.prepare().unwrap();
    r.start(&t, true).unwrap();
    let d = r.take_dispatch(&t).unwrap();
    r.validate_dispatch(&d).unwrap();
    (t, d)
}
fn grant(b: &Broker, d: &Dispatch) {
    assert_eq!(d.route(), ("POST", "/v1/weather/query"));
    let json: serde_json::Value = serde_json::from_slice(d.body()).unwrap();
    let mut keys = json
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect::<Vec<_>>();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "cityId",
            "policyRevision",
            "product",
            "providerId",
            "purpose",
            "requestId",
            "schemaVersion"
        ]
    );
    assert_eq!(json["requestId"], d.request_id());
    b.authorize_fixture(IDENTITY, d.body(), NOW + 120).unwrap();
}
fn cold_send(b: &Broker, d: &Dispatch) -> SendTicket {
    grant(b, d);
    let Admission::Flight(flight) = b.admit(IDENTITY, d.body()).unwrap() else {
        panic!("expected a cold, authorized flight")
    };
    b.begin_send(&flight).unwrap().unwrap()
}

#[test]
fn actual_native_dispatch_actual_broker_miss_then_hit_delivers_once_without_extra_budget() {
    let (_dir, b) = broker();
    let (_life, r) = Lifecycle::create();
    let (t, d) = start(&r);
    let send = cold_send(&b, &d);
    let response = b.complete(send, observation()).unwrap().unwrap();
    r.finish(d, &serde_json::to_vec(&response).unwrap())
        .unwrap();
    let first = r.validate_delivery(&t).unwrap();
    assert_eq!(first.temperature_c, Some(21.0));
    assert_eq!(first.humidity_pct, None);
    assert_eq!(first.cache_state, contract::CacheState::Miss);
    assert!(r.validate_delivery(&t).is_err());

    let (t2, d2) = start(&r);
    grant(&b, &d2);
    let Admission::Ready(hit) = b.admit(IDENTITY, d2.body()).unwrap() else {
        panic!("expected a separately authorized cache hit")
    };
    r.finish(d2, &serde_json::to_vec(&hit).unwrap()).unwrap();
    let second = r.validate_delivery(&t2).unwrap();
    assert_eq!(second.cache_state, contract::CacheState::Hit);
    assert_eq!(first.content_digest, second.content_digest);
    assert_eq!(first.expires_at_ms, second.expires_at_ms);
    assert!(r.validate_delivery(&t2).is_err());
    assert_eq!(b.usage(Provider::VisualCrossing).unwrap().daily_consumed, 1);
}

#[test]
fn actual_cancellation_on_both_sides_withholds_late_error_without_refund_or_replay() {
    let (_dir, b) = broker();
    let (_life, r) = Lifecycle::create();
    let (t, d) = start(&r);
    let send = cold_send(&b, &d);
    let request_id = d.request_id().to_owned();
    r.cancel(&t).unwrap();
    assert!(d.cancelled());
    assert!(r.validate_dispatch(&d).is_err());
    b.cancel(IDENTITY, &request_id).unwrap();

    let code = b.complete(send, observation()).unwrap_err();
    assert_eq!(code, ErrorCode::PermissionRevoked);
    assert!(b.admit(IDENTITY, d.body()).is_err());
    let bytes = serde_json::to_vec(&ErrorEnvelope::new(Some(&request_id), code)).unwrap();
    assert!(r.finish(d, &bytes).is_err());
    assert!(r.validate_delivery(&t).is_err());
    assert_eq!(b.usage(Provider::VisualCrossing).unwrap().daily_consumed, 1);
}

#[test]
fn actual_broker_provider_revoke_retires_native_authority_from_its_error_envelope() {
    let (_dir, b) = broker();
    let (_life, r) = Lifecycle::create();
    let (t, d) = start(&r);
    let send = cold_send(&b, &d);
    let request_id = d.request_id().to_owned();
    b.revoke_provider(Provider::VisualCrossing).unwrap();
    let code = b.complete(send, observation()).unwrap_err();
    assert_eq!(code, ErrorCode::PermissionRevoked);
    assert!(b.admit(IDENTITY, d.body()).is_err());
    let bytes = serde_json::to_vec(&ErrorEnvelope::new(Some(&request_id), code)).unwrap();
    assert_eq!(
        r.finish(d, &bytes).unwrap_err().code(),
        "weather_service_permission_revoked"
    );
    assert_eq!(r.state(), Status::Unavailable);
    assert!(r.prepare().is_err());
    assert!(r.validate_delivery(&t).is_err());
    assert_eq!(b.usage(Provider::VisualCrossing).unwrap().daily_consumed, 1);
}
