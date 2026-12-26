//! Real Accounts integration tests (no real member data, transport, or IPC).
use super::{
    service_owner::WeatherServiceOwner,
    service_runtime::{Dispatch, Policy, Scope, Status, Ticket},
};
use crate::{
    error_codes as ec, network_policy::grants::Authority, AccessBarrier, Accounts, Result,
};
use std::path::PathBuf;

struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn candidate() -> Result<(Temp, AccessBarrier, Accounts, crate::Family)> {
    let root =
        Temp(std::env::temp_dir().join(format!("healthdesk-weather-owner-{}", crate::id()?)));
    let barrier = AccessBarrier::new();
    let mut accounts = Accounts::new_with_barrier(root.0.clone(), barrier.clone())?;
    let family = accounts.authenticate(
        "Weather fixture household",
        "Test owner synthetic 2026!",
        true,
    )?;
    Ok((root, barrier, accounts, family))
}
fn begin(
    owner: &WeatherServiceOwner,
    accounts: &mut Accounts,
    token: &str,
    rev: u64,
) -> Result<(Ticket, Dispatch)> {
    let member = accounts.capture_member(token)?;
    let (actor, _) = accounts.network_member_binding(&member, rev)?;
    let Authority::Member {
        account,
        principal,
        member: member_id,
        generation,
        policy_revision,
    } = actor
    else {
        return Err(ec::SESSION_LOCKED);
    };
    let guard = accounts.current()?.operation_guard(token)?;
    accounts.revalidate_member(&member)?;
    assert_eq!(guard.network_stamp()?.0, generation);
    // Only this cfg(test) fixture supplies synthetic installation and new consent.
    let scope = Scope {
        account,
        principal,
        member: member_id,
        installation: 1,
        policy_rev: policy_revision,
        device_epoch: rev,
        consent_rev: rev,
    };
    let runtime = owner.fixture_runtime();
    runtime
        .install_fixture(scope, Policy::Allowed, guard)
        .map_err(|_| ec::INTERNAL_UNAVAILABLE)?;
    let ticket = runtime.prepare().map_err(|_| ec::INTERNAL_UNAVAILABLE)?;
    runtime
        .start(&ticket, true)
        .map_err(|_| ec::INTERNAL_UNAVAILABLE)?;
    let dispatch = runtime
        .take_dispatch(&ticket)
        .map_err(|_| ec::INTERNAL_UNAVAILABLE)?;
    Ok((ticket, dispatch))
}
#[test]
fn real_accounts_lifecycle_blocks_old_fixture_dispatches() -> Result<()> {
    let (_temp, barrier, mut accounts, family) = candidate()?;
    let family = accounts.add_member(&family.token, "Fixture child", "child", "", "")?;
    let child = family.members[1].id.clone();
    let member_a = family.self_member_id.clone();
    let owner = WeatherServiceOwner::fixture(1767225900000, 1000);
    let r = owner.fixture_runtime();
    assert!(accounts.capture_member(&family.token).is_err());
    let a = accounts.enter_on_transition(&family.token, &member_a, || {
        owner.invalidate().unwrap();
    })?;
    // Real member token is insufficient for an enabled endpoint.
    let guard = accounts.current()?.operation_guard(&a.token)?;
    let req = serde_json::from_value(
        serde_json::json!({"providerId":"visual-crossing","cityId":"shenzhen","product":"current"}),
    )
    .unwrap();
    assert_eq!(owner.prepare(&guard, req), Err(ec::INTERNAL_UNAVAILABLE));
    let (_old, d) = begin(&owner, &mut accounts, &a.token, 1)?;
    let family = accounts.leave_on_transition(&a.token, || {
        owner.invalidate().unwrap();
    })?;
    assert!(d.cancelled());
    let b = accounts.enter_on_transition(&family.token, &child, || {
        owner.invalidate().unwrap();
    })?;
    let (_bt, dispatch_b) = begin(&owner, &mut accounts, &b.token, 2)?;
    let family = accounts.leave_on_transition(&b.token, || {
        owner.invalidate().unwrap();
    })?;
    let a2 = accounts.enter_on_transition(&family.token, &member_a, || {
        owner.invalidate().unwrap();
    })?;
    let (_a2t, dispatch_a2) = begin(&owner, &mut accounts, &a2.token, 3)?;
    assert!(accounts.capture_member(&a.token).is_err());
    assert!(r.finish(d, b"{}").is_err());
    assert!(r.finish(dispatch_b, b"{}").is_err());
    assert!(r.validate_dispatch(&dispatch_a2).is_ok());
    barrier.invalidate();
    assert!(r.validate_dispatch(&dispatch_a2).is_err());
    accounts.lock_current();
    owner.invalidate()?;
    assert_eq!(r.state(), Status::Unavailable);
    Ok(())
}
