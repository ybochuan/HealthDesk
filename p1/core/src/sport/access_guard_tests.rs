//! Exact native access_context.rs negative controls, no Vault/profile/IPC.
use super::{error_codes,Duration,Instant};
use super::access_context::{AccessBarrier, live_session};
#[test]
fn exact_real_lease_drop_is_not_revived_by_relogin() {
    let barrier=AccessBarrier::new();
    let lease=live_session();
    let old=lease.guard(barrier.clone(),barrier.generation(),Instant::now()+Duration::from_secs(60));
    let old_stamp=old.network_stamp().unwrap().0;
    drop(lease);
    assert_eq!(old.check(),Err(error_codes::SESSION_LOCKED));
    let next=live_session();
    let new=next.guard(barrier.clone(),barrier.generation(),Instant::now()+Duration::from_secs(60));
    assert_ne!(old_stamp,new.network_stamp().unwrap().0);
    assert_eq!(old.check(),Err(error_codes::SESSION_LOCKED));
    assert_eq!(new.check(),Ok(()));
}
#[test]
fn exact_real_cross_thread_os_barrier_revokes_without_waiting() {
    let barrier=AccessBarrier::new();
    let lease=live_session();
    let guard=lease.guard(barrier.clone(),barrier.generation(),Instant::now()+Duration::from_secs(60));
    assert_eq!(guard.check(),Ok(()));
    std::thread::spawn(move || barrier.invalidate()).join().unwrap();
    assert_eq!(guard.check(),Err(error_codes::SESSION_LOCKED));
}
#[test]
fn exact_real_deadline_is_nonrenewing() {
    let barrier=AccessBarrier::new();
    let lease=live_session();
    let expired=lease.guard(barrier.clone(),barrier.generation(),Instant::now()-Duration::from_secs(1));
    for _ in 0..10{assert_eq!(expired.check(),Err(error_codes::SESSION_LOCKED))}
    let renewed=lease.guard(barrier.clone(),barrier.generation(),Instant::now()+Duration::from_secs(60));
    assert_eq!(renewed.check(),Ok(()));
    assert_eq!(expired.check(),Err(error_codes::SESSION_LOCKED));
}
#[test]
fn exact_real_stale_generation_rejects_new_guard() {
    let barrier=AccessBarrier::new();
    let lease=live_session();
    let generation=barrier.generation(); barrier.invalidate();
    let stale=lease.guard(barrier.clone(),generation,Instant::now()+Duration::from_secs(60));
    assert_eq!(stale.check(),Err(error_codes::SESSION_LOCKED));
}
