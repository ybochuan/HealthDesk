use super::service_owner::*;
use crate::{
    access_context::{live_session, AccessBarrier},
    error_codes as ec,
    service_runtime::{Policy, Scope, Status},
};
use serde_json::{json, Value};
use std::time::{Duration, Instant};

fn selection() -> ServiceSelection {
    serde_json::from_value(
        json!({"providerId":"visual-crossing","cityId":"shenzhen","product":"current"}),
    )
    .unwrap()
}
fn start() -> ServiceStart {
    serde_json::from_value(json!({"ticket":"fixture-a","confirmed":true})).unwrap()
}
fn cancel() -> ServiceCancel {
    serde_json::from_value(json!({"ticket":"fixture-a"})).unwrap()
}
#[test]
fn no_real_capability_even_main_window() {
    let owner = WeatherServiceOwner::default();
    for main in [false, true] {
        let v = serde_json::to_value(owner.capabilities(main)).unwrap();
        assert_eq!(v["schemaVersion"], 1);
        assert_eq!(v["mode"], "disabled");
        assert_eq!(v["runtimeAvailable"], false);
        assert_eq!(v["actualAuthorization"], false);
        assert_eq!(v["policyRevision"], Value::Null);
        for f in ["allowedProviders", "allowedCities", "allowedProducts"] {
            assert_eq!(v[f], json!([]), "{f}");
        }
        for f in [
            "display",
            "operationalCache",
            "archiveNew",
            "privateBackup",
            "authorizedFamilyRestore",
            "derivedExport",
        ] {
            assert_eq!(v[f], false, "{f}");
        }
        assert_eq!(
            v["reason"],
            if main {
                "not-connected"
            } else {
                "window-unavailable"
            }
        );
        assert_eq!(v.as_object().unwrap().len(), 15);
    }
}
#[test]
fn valid_native_guard_is_not_a_service_permission() {
    let owner = WeatherServiceOwner::default();
    let b = AccessBarrier::new();
    let session = live_session();
    let g = session.guard(
        b.clone(),
        b.generation(),
        Instant::now() + Duration::from_secs(60),
    );
    assert_eq!(
        owner.prepare(&g, selection()),
        Err(ec::INTERNAL_UNAVAILABLE)
    );
    assert_eq!(owner.start(&g, start()), Err(ec::INTERNAL_UNAVAILABLE));
    assert_eq!(owner.cancel(&g, cancel()), Err(ec::INTERNAL_UNAVAILABLE));
    b.invalidate();
    assert_eq!(owner.prepare(&g, selection()), Err(ec::SESSION_LOCKED));
    assert_eq!(owner.start(&g, start()), Err(ec::SESSION_LOCKED));
    assert_eq!(owner.cancel(&g, cancel()), Err(ec::SESSION_LOCKED));
}
#[test]
fn request_shapes_reject_coordinates_urls_keys_and_other_purposes() {
    let q = json!({"providerId":"visual-crossing","cityId":"shenzhen","product":"current"});
    for k in [
        "host",
        "url",
        "key",
        "lat",
        "latitude",
        "long",
        "memberId",
        "health",
        "test",
        "fixture",
        "purpose",
        "policyRevision",
    ] {
        let mut x = q.clone();
        x[k] = json!("x");
        assert!(
            serde_json::from_value::<ServiceSelection>(x).is_err(),
            "{k}"
        );
    }
    for (k, v) in [
        ("providerId", "https://evil.invalid"),
        ("cityId", "22.0"),
        ("product", "history"),
        ("product", "arbitrary"),
    ] {
        let mut x = q.clone();
        x[k] = json!(v);
        assert!(serde_json::from_value::<ServiceSelection>(x).is_err());
    }
    let raw = r#"{"providerId":"visual-crossing","providerId":"visual-crossing","cityId":"shenzhen","product":"current"}"#;
    assert!(serde_json::from_str::<ServiceSelection>(raw).is_err());
    assert!(serde_json::from_value::<ServiceStart>(
        json!({"ticket":"fixture-a","confirmed":true,"fixture":true})
    )
    .is_err());
    assert!(
        serde_json::from_value::<ServiceCancel>(json!({"ticket":"x","token":"other"})).is_err()
    );
}
#[test]
fn malformed_ticket_does_not_touch_owner() {
    let owner = WeatherServiceOwner::default();
    let b = AccessBarrier::new();
    let l = live_session();
    let g = l.guard(
        b.clone(),
        b.generation(),
        Instant::now() + Duration::from_secs(60),
    );
    for t in [
        String::new(),
        "x".repeat(97),
        "https://bad.invalid/x".to_owned(),
    ] {
        let x = serde_json::from_value(json!({"ticket":t,"confirmed":true})).unwrap();
        assert_eq!(owner.start(&g, x), Err(ec::INPUT_INVALID));
        let x = serde_json::from_value(json!({"ticket":t})).unwrap();
        assert_eq!(owner.cancel(&g, x), Err(ec::INPUT_INVALID));
    }
}
#[test]
fn actual_barrier_and_owner_retirement_block_late_fixture_delivery() {
    const T: i64 = 1767225900000;
    let owner = WeatherServiceOwner::fixture(T, 1000);
    let runtime = owner.fixture_runtime();
    let b = AccessBarrier::new();
    let l = live_session();
    let scope = Scope {
        account: 1,
        principal: 2,
        member: 3,
        installation: 4,
        policy_rev: 5,
        device_epoch: 6,
        consent_rev: 7,
    };
    let g = || {
        l.guard(
            b.clone(),
            b.generation(),
            Instant::now() + Duration::from_secs(60),
        )
    };
    runtime
        .install_fixture(scope, Policy::Allowed, g())
        .unwrap();
    let t = runtime.prepare().unwrap();
    runtime.start(&t, true).unwrap();
    let d = runtime.take_dispatch(&t).unwrap();
    b.invalidate(); // OS gate changes before asynchronous Accounts cleanup.
    assert!(runtime.validate_dispatch(&d).is_err());
    assert!(d.cancelled());
    owner.invalidate().unwrap();
    assert_eq!(runtime.state(), Status::Unavailable);
    let mut fresh = scope;
    fresh.consent_rev += 1;
    runtime
        .install_fixture(fresh, Policy::Allowed, g())
        .unwrap();
    let n = runtime.prepare().unwrap();
    runtime.start(&n, true).unwrap();
    let next = runtime.take_dispatch(&n).unwrap();
    // stale old request cannot retire the current new task.
    assert!(runtime.finish(d, b"{}").is_err());
    assert!(runtime.validate_dispatch(&next).is_ok());
    owner.invalidate().unwrap();
    assert!(next.cancelled());
    assert!(runtime.finish(next, b"{}").is_err());
}
