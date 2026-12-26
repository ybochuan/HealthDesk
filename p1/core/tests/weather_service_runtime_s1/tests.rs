use super::runtime::*;
use crate::access_context::{live_session, AccessBarrier, SessionLease};
use serde_json::{json, Value};
use std::time::{Duration, Instant};

const T: i64 = 1767225900000;
fn scope(member: u128) -> Scope {
    Scope {
        account: 1,
        principal: 2,
        member,
        installation: 3,
        policy_rev: 4,
        device_epoch: 5,
        consent_rev: 6,
    }
}
struct Owner {
    barrier: AccessBarrier,
    lease: SessionLease,
}
impl Owner {
    fn new() -> Self {
        Self {
            barrier: AccessBarrier::new(),
            lease: live_session(),
        }
    }
    fn install(&self, r: &Runtime, s: Scope, policy: Policy) {
        r.install_fixture(
            s,
            policy,
            self.lease.guard(
                self.barrier.clone(),
                self.barrier.generation(),
                Instant::now() + Duration::from_secs(60),
            ),
        )
        .unwrap();
    }
}
fn ready() -> (Owner, Runtime) {
    let o = Owner::new();
    let r = Runtime::fixture(T, 1000);
    o.install(&r, scope(7), Policy::Allowed);
    (o, r)
}
fn reply(id: &str) -> Vec<u8> {
    serde_json::to_vec(&json!({"schemaVersion":1,"requestId":id,"status":"ok","providerId":"visual-crossing","cityId":"shenzhen","product":"current","policyRevision":"fixture-r1","resultId":"fixture-content-001","source":{"kind":"observation","timezone":"Asia/Shanghai","sourceAt":"2026-01-01T00:00:00Z","receivedAt":"2026-01-01T00:02:00Z","expiresAt":"2026-01-01T00:17:00Z","freshnessRule":"fixture-current-900s","attribution":"Fixture provider","licenseRevision":"fixture-license-r1"},"cacheState":"miss","values":{"temperatureC":21.0,"relativeHumidityPct":null}})).unwrap()
}
fn started(r: &Runtime) -> (Ticket, Dispatch) {
    let t = r.prepare().unwrap();
    r.start(&t, true).unwrap();
    let d = r.take_dispatch(&t).unwrap();
    (t, d)
}
fn deliver(r: &Runtime) -> Ticket {
    let (t, d) = started(r);
    let bytes = reply(d.request_id());
    r.finish(d, &bytes).unwrap();
    t
}
#[test]
fn no_context_no_permission() {
    let r = Runtime::default();
    assert_eq!(r.state(), Status::Unavailable);
    assert!(r.prepare().is_err());
}
#[test]
fn complete_confirmed_cycle_only_one_delivery() {
    let (_o, r) = ready();
    assert_eq!(r.state(), Status::Idle);
    let p = r.prepare().unwrap();
    assert_eq!(r.state(), Status::Prepared);
    assert!(r.take_dispatch(&p).is_err());
    r.start(&p, true).unwrap();
    assert_eq!(r.state(), Status::Ready);
    assert!(r.start(&p, true).is_err());
    let d = r.take_dispatch(&p).unwrap();
    assert_eq!(r.state(), Status::Running);
    assert!(r.take_dispatch(&p).is_err());
    let v: Value = serde_json::from_slice(d.body()).unwrap();
    assert_eq!(d.route(), ("POST", "/v1/weather/query"));
    assert_eq!(v.as_object().unwrap().len(), 7);
    assert_eq!(v["purpose"], "public-weather-display");
    assert_eq!(v["requestId"], d.request_id());
    let raw = reply(d.request_id());
    assert!(r.validate_delivery(&p).is_err());
    r.finish(d, &raw).unwrap();
    assert_eq!(r.state(), Status::Delivered);
    assert_eq!(r.validate_delivery(&p).unwrap().temperature_c, Some(21.0));
    assert!(r.validate_delivery(&p).is_err());
    assert_eq!(r.state(), Status::Idle);
}
#[test]
fn refused_confirmation_is_terminal() {
    let (_o, r) = ready();
    let t = r.prepare().unwrap();
    assert!(r.start(&t, false).is_err());
    assert!(r.start(&t, true).is_err());
    assert!(r.take_dispatch(&t).is_err());
    assert_eq!(r.state(), Status::Idle);
}
#[test]
fn global_pause_weather_off_old_consent_and_legacy_auth_cannot_prepare() {
    let (o, r) = ready();
    for p in [
        Policy::Paused,
        Policy::WeatherOff,
        Policy::LegacyOnly,
        Policy::Unreviewed,
    ] {
        o.install(&r, scope(7), p);
        assert_eq!(r.state(), Status::Unavailable);
        assert!(r.prepare().is_err());
    }
}
#[test]
fn same_member_new_session_a_b_a_and_old_handle_rejected() {
    let (_o, r) = ready();
    let (old, d) = started(&r);
    let owner_b = Owner::new();
    owner_b.install(&r, scope(8), Policy::Allowed);
    let owner_a2 = Owner::new();
    owner_a2.install(&r, scope(7), Policy::Allowed);
    let (new, nd) = started(&r);
    assert!(r.cancel(&old).is_err());
    assert!(d.cancelled());
    let b = reply(d.request_id());
    assert!(r.finish(d, &b).is_err());
    assert_eq!(r.state(), Status::Running);
    let b = reply(nd.request_id());
    r.finish(nd, &b).unwrap();
    assert!(r.validate_delivery(&old).is_err());
    assert!(r.validate_delivery(&new).is_ok());
}
#[test]
fn scope_change_invalidates_even_same_member_receipts() {
    for i in 0..4 {
        let (_old, r) = ready();
        let o = Owner::new();
        let (t, d) = started(&r);
        let mut s = scope(7);
        match i {
            0 => s.account = 9,
            1 => s.installation = 10,
            2 => s.policy_rev = 11,
            _ => s.consent_rev = 12,
        };
        let g = o.lease.guard(
            o.barrier.clone(),
            o.barrier.generation(),
            Instant::now() + Duration::from_secs(60),
        );
        let result = r.install_fixture(s, Policy::Allowed, g);
        // This owner is bound to one installation. A different installation
        // must create a separate owner, not reset this owner's revision floor.
        assert_eq!(result.is_ok(), i != 1);
        assert!(d.cancelled());
        let b = reply(d.request_id());
        assert!(r.finish(d, &b).is_err());
        assert!(r.validate_delivery(&t).is_err());
    }
}
#[test]
fn actual_os_barrier_lock_suspend_and_session_drop() {
    let (o, r) = ready();
    let (_, d) = started(&r);
    o.barrier.invalidate();
    let b = reply(d.request_id());
    assert!(r.finish(d, &b).is_err());
    assert_eq!(r.state(), Status::Unavailable);
    let mut fresh = scope(7);
    fresh.consent_rev += 1;
    o.install(&r, fresh, Policy::Allowed);
    let t = deliver(&r);
    drop(o);
    assert!(r.validate_delivery(&t).is_err());
    assert_eq!(r.state(), Status::Unavailable);
}
#[test]
fn explicit_invalidate_clears_pending_and_delivered() {
    let (o, r) = ready();
    let (a, d) = started(&r);
    r.invalidate().unwrap();
    assert!(d.cancelled());
    let b = reply(d.request_id());
    assert!(r.finish(d, &b).is_err());
    assert!(r.cancel(&a).is_err());
    let mut fresh = scope(7);
    fresh.consent_rev += 1;
    o.install(&r, fresh, Policy::Allowed);
    let t = deliver(&r);
    r.invalidate().unwrap();
    assert!(r.validate_delivery(&t).is_err());
}
#[test]
fn cancel_matches_task_at_all_phases() {
    let (_o, r) = ready();
    let p = r.prepare().unwrap();
    r.cancel(&p).unwrap();
    assert!(r.start(&p, true).is_err());
    let p = r.prepare().unwrap();
    r.start(&p, true).unwrap();
    r.cancel(&p).unwrap();
    assert!(r.take_dispatch(&p).is_err());
    let (t, d) = started(&r);
    r.cancel(&t).unwrap();
    assert!(d.cancelled());
    let b = reply(d.request_id());
    assert!(r.finish(d, &b).is_err());
    let p = deliver(&r);
    r.cancel(&p).unwrap();
    assert!(r.validate_delivery(&p).is_err());
    assert_eq!(r.state(), Status::Idle);
}
#[test]
fn monotonic_and_wall_timeouts_at_each_phase() {
    for (w, m) in [(T + 60000, 1000), (T, 61000)] {
        let (_o, r) = ready();
        let p = r.prepare().unwrap();
        r.set_time(w, m);
        assert!(r.start(&p, true).is_err());
        assert!(r.take_dispatch(&p).is_err());
    }
}
#[test]
fn source_expiry_at_delivery_time_uses_earliest_clock() {
    let (_o, r) = ready();
    let (t, d) = started(&r);
    let mut v: Value = serde_json::from_slice(&reply(d.request_id())).unwrap();
    v["source"]["expiresAt"] = json!("2026-01-01T00:05:01Z");
    r.finish(d, &serde_json::to_vec(&v).unwrap()).unwrap();
    r.set_time(T, 2000);
    assert!(r.validate_delivery(&t).is_err());
}
#[test]
fn backwards_clock_after_observation_invalidates_not_merely_pauses() {
    let (_o, r) = ready();
    let (t, d) = started(&r);
    r.set_time(T + 1000, 2000);
    assert_eq!(r.state(), Status::Running);
    r.set_time(T + 500, 2100);
    assert_eq!(r.state(), Status::Unavailable);
    assert!(d.cancelled());
    r.set_time(T + 2000, 2200);
    let b = reply(d.request_id());
    assert!(r.finish(d, &b).is_err());
    assert!(r.validate_delivery(&t).is_err());
}
#[test]
fn wrong_nonce_safe_error_and_no_stuck_slot() {
    let (_o, r) = ready();
    let (_t, d) = started(&r);
    assert_eq!(
        r.finish(d, &reply("wrong")).unwrap_err().code(),
        "weather_service_contract_invalid"
    );
    assert_eq!(r.state(), Status::Idle);
    let (_t, d) = started(&r);
    let e = json!({"schemaVersion":1,"requestId":d.request_id(),"status":"error","code":"weather_service_quota_exhausted"});
    assert_eq!(
        r.finish(d, &serde_json::to_vec(&e).unwrap())
            .unwrap_err()
            .code(),
        "weather_service_quota_exhausted"
    );
    assert_eq!(r.state(), Status::Idle);
}
#[test]
fn only_one_dispatch_even_parallel_and_wrong_owner_ticket() {
    let (_o, r) = ready();
    let (_o2, r2) = ready();
    let t = r.prepare().unwrap();
    let t2 = r2.prepare().unwrap();
    assert!(r2.start(&t, true).is_err());
    assert!(r.start(&t2, true).is_err());
    r.start(&t, true).unwrap();
    std::thread::scope(|s| {
        let handles: Vec<_> = (0..16)
            .map(|_| {
                let rr = &r;
                let tt = &t;
                s.spawn(move || rr.take_dispatch(tt).is_ok())
            })
            .collect();
        assert_eq!(
            handles
                .into_iter()
                .map(|h| h.join().unwrap())
                .filter(|v| *v)
                .count(),
            1
        );
    });
}

#[test]
fn abandoned_worker_is_terminal_and_cancellable() {
    let (_o, r) = ready();
    let (t, d) = started(&r);
    assert!(r.validate_dispatch(&d).is_ok());
    drop(d);
    assert_eq!(r.state(), Status::Idle);
    assert!(r.take_dispatch(&t).is_err());
    assert!(r.prepare().is_ok());
}
#[test]
fn disabled_or_revoked_server_policy_drops_local_context() {
    for k in [
        "weather_service_disabled",
        "weather_service_permission_revoked",
        "weather_service_license_pending",
    ] {
        let (o, r) = ready();
        let (_, d) = started(&r);
        let err = json!({"schemaVersion":1,"requestId":d.request_id(),"status":"error","code":k});
        assert_eq!(
            r.finish(d, &serde_json::to_vec(&err).unwrap())
                .unwrap_err()
                .code(),
            k
        );
        assert_eq!(r.state(), Status::Unavailable);
        assert!(r.prepare().is_err());
        let g = o.lease.guard(
            o.barrier.clone(),
            o.barrier.generation(),
            Instant::now() + Duration::from_secs(60),
        );
        assert!(r.install_fixture(scope(7), Policy::Allowed, g).is_err());
    }
}
#[test]
fn a_pending_prepare_cannot_replace_active_authority_or_refresh_its_ttl() {
    let (_o, r) = ready();
    let (t, d) = started(&r);
    assert!(r.prepare().is_err());
    r.set_time(T, 61000);
    assert!(r.validate_dispatch(&d).is_err());
    assert!(d.cancelled());
    assert!(r.validate_delivery(&t).is_err());
}

#[test]
fn cancel_under_rollback_or_missing_clock_is_terminal() {
    for missing in [false, true] {
        let (_o, r) = ready();
        let (t, d) = started(&r);
        if missing {
            r.set_time_missing();
        } else {
            r.set_time(T - 1, 1001);
        }
        assert!(r.cancel(&t).is_ok());
        assert!(d.cancelled());
        r.set_time(T + 1, 1002);
        assert!(r.validate_dispatch(&d).is_err());
        assert!(r.prepare().is_err());
    }
}
#[test]
fn explicit_denial_does_not_require_live_guard_or_clock_and_old_allow_cannot_revive() {
    let (o, r) = ready();
    let (_, d) = started(&r);
    r.set_time_missing();
    let mut denied = scope(7);
    denied.policy_rev += 1;
    let dead = o
        .lease
        .guard(o.barrier.clone(), o.barrier.generation(), Instant::now());
    assert!(r.install_fixture(denied, Policy::Paused, dead).is_ok());
    assert!(d.cancelled());
    r.set_time(T + 1, 1002);
    let fresh = || {
        o.lease.guard(
            o.barrier.clone(),
            o.barrier.generation(),
            Instant::now() + Duration::from_secs(60),
        )
    };
    assert!(r
        .install_fixture(scope(7), Policy::Allowed, fresh())
        .is_err());
    assert!(r.install_fixture(denied, Policy::Allowed, fresh()).is_err());
    assert!(r.prepare().is_err());
    denied.consent_rev += 1;
    assert!(r.install_fixture(denied, Policy::Allowed, fresh()).is_ok());
    assert!(r.prepare().is_ok());
}
#[test]
fn higher_policy_revision_and_session_generation_cannot_roll_back() {
    let (old, r) = ready();
    let now = Owner::new();
    let mut newer = scope(7);
    newer.policy_rev += 1;
    now.install(&r, newer, Policy::Allowed);
    let (_, d) = started(&r);
    let stamp = || {
        old.lease.guard(
            old.barrier.clone(),
            old.barrier.generation(),
            Instant::now() + Duration::from_secs(60),
        )
    };
    assert!(r.install_fixture(newer, Policy::Allowed, stamp()).is_err());
    assert!(d.cancelled());
    let live = || {
        now.lease.guard(
            now.barrier.clone(),
            now.barrier.generation(),
            Instant::now() + Duration::from_secs(60),
        )
    };
    assert!(r
        .install_fixture(scope(7), Policy::Allowed, live())
        .is_err());
    assert!(r.prepare().is_err());
}
#[test]
fn rollback_observed_during_prepare_rejects_reinstall_of_same_authority() {
    let (o, r) = ready();
    let (_t, d) = started(&r);
    r.set_time(T - 1, 1002);
    assert!(r.prepare().is_err());
    assert!(d.cancelled());
    r.set_time(T + 10, 1003);
    let g = o.lease.guard(
        o.barrier.clone(),
        o.barrier.generation(),
        Instant::now() + Duration::from_secs(60),
    );
    assert!(r.install_fixture(scope(7), Policy::Allowed, g).is_err());
    assert!(r.prepare().is_err());
}

#[test]
fn new_consent_cannot_reset_clock_high_water() {
    let (o, r) = ready();
    let (t, d) = started(&r);
    r.set_time(T + 500, 1500);
    assert!(r.validate_dispatch(&d).is_ok());
    r.set_time(T + 100, 1600);
    assert!(r.cancel(&t).is_ok());
    let mut fresh = scope(7);
    fresh.consent_rev += 1;
    let g = || {
        o.lease.guard(
            o.barrier.clone(),
            o.barrier.generation(),
            Instant::now() + Duration::from_secs(60),
        )
    };
    assert!(r.install_fixture(fresh, Policy::Allowed, g()).is_err());
    r.set_time(T + 600, 1700);
    assert!(r.install_fixture(scope(7), Policy::Allowed, g()).is_err());
    assert!(r.install_fixture(fresh, Policy::Allowed, g()).is_ok());
    assert!(r.prepare().is_ok());
}
