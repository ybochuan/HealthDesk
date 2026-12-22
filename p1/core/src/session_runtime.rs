//! Native OS availability. A wake/unlock removes only its own inhibition; neither is an application login.
use std::fs::{self, File, OpenOptions};
use std::path::Path;
use std::sync::atomic::{AtomicU8, Ordering};

// OS inhibition is not a session generation. The actual revocation generation is the
// shared healthdesk::AccessBarrier; the independent bits below prevent a wake from
// clearing WTS lock (or vice versa). Pending is consumed only under the Accounts mutex.
pub(crate) const WTS: u8 = 1;
pub(crate) const ASLEEP: u8 = 2;
const PENDING: u8 = 4;
pub(crate) struct OsGate(AtomicU8);
impl OsGate {
    pub(crate) const fn new() -> Self { Self(AtomicU8::new(0)) }
    pub(crate) fn available(&self) -> bool { self.0.load(Ordering::SeqCst) == 0 }
    // A cleaner for an older request also handles requests coalesced before it gets the mutex.
    pub(crate) fn inhibit(&self, reason:u8) -> bool {
        self.0.fetch_or(reason | PENDING, Ordering::SeqCst) & PENDING == 0
    }
    pub(crate) fn release(&self, reason:u8) { self.0.fetch_and(!reason, Ordering::SeqCst); }
    pub(crate) fn take_cleanup(&self) -> bool { self.0.fetch_and(!PENDING, Ordering::SeqCst) & PENDING != 0 }
}
pub(crate) struct RootLease { _handle: File }
impl RootLease {
    // OS advisory lock, not existence of a stale PID file. Never unlink a held lock:
    // a replacement inode could allow a second appliance to use the same root.
    pub(crate) fn acquire(root: &Path) -> std::io::Result<Self> {
        fs::create_dir_all(root)?;
        let handle=OpenOptions::new().read(true).write(true).create(true).truncate(false)
            .open(root.join(".healthdesk-instance.lock"))?;
        handle.try_lock()?;
        Ok(Self{_handle:handle})
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resume_is_not_wts_unlock_and_does_not_clear_pending_key_cleanup() {
        let gate = OsGate::new();
        assert!(gate.available());
        gate.inhibit(WTS); gate.inhibit(ASLEEP);
        gate.release(ASLEEP); assert!(!gate.available());
        gate.release(WTS); assert!(!gate.available());
        assert!(gate.take_cleanup()); assert!(gate.available());
        assert!(!gate.take_cleanup());
    }
    #[test]
    fn cleanup_while_suspended_does_not_grant_access() {
        let gate = OsGate::new(); gate.inhibit(ASLEEP);
        assert!(gate.take_cleanup()); assert!(!gate.available());
        gate.release(WTS); assert!(!gate.available());
        gate.release(ASLEEP); assert!(gate.available());
    }
    #[test]
    fn tray_or_fast_lock_unlock_still_requires_cleanup() {
        let gate = OsGate::new(); gate.inhibit(0);
        assert!(!gate.available()); assert!(gate.take_cleanup());
        gate.inhibit(WTS); gate.release(WTS); assert!(!gate.available());
        gate.inhibit(WTS); assert!(gate.take_cleanup()); assert!(!gate.available());
        gate.release(WTS); assert!(gate.available());
    }
    #[test]
    fn lease_is_per_root_and_released_on_drop(){
        let root=std::env::temp_dir().join(format!("hd-ia2-lease-{}",std::process::id()));
        let dir=root.join("a"); let other=root.join("b");
        let lease=RootLease::acquire(&dir).unwrap();
        assert!(RootLease::acquire(&dir).is_err());
        assert!(RootLease::acquire(&other).is_ok());
        drop(lease); assert!(RootLease::acquire(&dir).is_ok());
        std::fs::remove_dir_all(root).unwrap();
    }
}
