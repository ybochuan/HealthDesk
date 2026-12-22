//! Native-only access checks. No health payloads, web-provided scopes or serializable grants.
use super::{error_codes as ec, Duration, Instant, Result};
use std::sync::{Arc,Weak,atomic::{AtomicU64,Ordering}};

pub(crate) const IDLE_LIMIT:Duration=Duration::from_secs(900);

/// Shared with OS event handlers. Revocation does not wait for the Accounts mutex or the database.
#[derive(Clone,Default)]
pub struct AccessBarrier(Arc<AtomicU64>);
impl AccessBarrier {
    pub fn new()->Self {Self::default()}
    pub fn generation(&self)->u64 {self.0.load(Ordering::SeqCst)}
    pub fn invalidate(&self){self.0.fetch_add(1,Ordering::SeqCst);}
}
/// Only the open native vault owns a strong reference. Dropping or replacing it
/// invalidates all outstanding guards, even after re-entering the same profile.
pub(crate) struct SessionLease(Arc<()>);
pub(crate) fn live_session()->SessionLease {SessionLease(Arc::new(()))}
impl SessionLease {
    pub(crate) fn guard(&self,barrier:AccessBarrier,generation:u64,deadline:Instant)->OperationGuard {
        OperationGuard{live:Arc::downgrade(&self.0),barrier,generation,deadline}
    }
}
pub struct OperationGuard {
    live:Weak<()>,barrier:AccessBarrier,generation:u64,deadline:Instant,
}
impl OperationGuard {
    pub fn check(&self)->Result<()> {
        if self.live.strong_count()==0 || self.generation!=self.barrier.generation() || Instant::now()>=self.deadline {
            return Err(ec::SESSION_LOCKED);
        }
        Ok(())
    }
}
