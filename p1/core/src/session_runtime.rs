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
// Live commercial candidates may never open the daily-use root, including a
// temp-root link or reparse point. Explicit opt-in is independent of WebView IPC.
#[cfg(any(test,all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate"))))]
pub(crate) fn commercial_candidate_gate(id:Option<&str>,flag:Option<&str>)->std::io::Result<()> {
    if flag!=Some("1")||!id.is_some_and(|s|s.len()==32&&s.bytes().all(|b|b.is_ascii_hexdigit())){
        return Err(std::io::Error::other("Commercial weather requires an explicit isolated debug run"));
    }
    Ok(())
}
#[cfg(any(test,all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate"))))]
pub(crate) fn commercial_candidate_root(root:&Path,daily:&Path)->std::io::Result<std::path::PathBuf>{
    use std::io::{Error,ErrorKind};
    let invalid=||Error::other("Commercial weather candidate root is not isolated");
    let parent=fs::canonicalize(root.parent().ok_or_else(invalid)?)?;
    let candidate=parent.join(root.file_name().ok_or_else(invalid)?);
    // Reject aliases of the candidate itself, including Windows junctions.
    match fs::symlink_metadata(&candidate){
        Ok(m)=>{
            if !m.is_dir()||m.file_type().is_symlink(){return Err(invalid());}
            #[cfg(windows)] {
                use std::os::windows::fs::MetadataExt;
                if m.file_attributes()&0x400!=0{return Err(invalid());}
            }
        },
        Err(e) if e.kind()==ErrorKind::NotFound=>{},
        Err(e)=>return Err(e),
    }
    // Resolve the nearest available daily ancestor without opening archive contents.
    let mut ancestor=daily;
    let mut tail=Vec::new();
    let mut resolved=loop{
        match fs::canonicalize(ancestor){
            Ok(p)=>break p,
            Err(e) if e.kind()==ErrorKind::NotFound=>{
                tail.push(ancestor.file_name().ok_or_else(invalid)?.to_owned());
                ancestor=ancestor.parent().ok_or_else(invalid)?;
            },
            Err(e)=>return Err(e),
        }
    };
    for name in tail.into_iter().rev(){resolved.push(name);}
    #[cfg(windows)]
    let overlap={
        let a=std::path::PathBuf::from(candidate.to_string_lossy().to_lowercase());
        let b=std::path::PathBuf::from(resolved.to_string_lossy().to_lowercase());
        a.starts_with(&b)||b.starts_with(&a)
    };
    #[cfg(not(windows))]
    let overlap=candidate.starts_with(&resolved)||resolved.starts_with(&candidate);
    if overlap{return Err(invalid());}
    Ok(candidate)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn commercial_weather_candidate_never_falls_back_to_daily_root(){
        let root=std::env::temp_dir().join(format!("hd-commercial-isolation-{}",std::process::id()));
        let _=fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let daily=root.join("daily");fs::create_dir(&daily).unwrap();
        assert!(commercial_candidate_gate(None,Some("1")).is_err());
        assert!(commercial_candidate_gate(Some("invalid"),Some("1")).is_err());
        assert!(commercial_candidate_gate(Some("0123456789abcdef0123456789abcdef"),None).is_err());
        commercial_candidate_gate(Some("0123456789abcdef0123456789abcdef"),Some("1")).unwrap();
        let test=root.join("test");
        assert_eq!(commercial_candidate_root(&test,&daily).unwrap(),fs::canonicalize(&root).unwrap().join("test"));
        assert!(commercial_candidate_root(&daily,&daily).is_err());
        assert!(commercial_candidate_root(&daily.join("test"),&daily).is_err());
        #[cfg(unix)] {
            std::os::unix::fs::symlink(&daily,&test).unwrap();
            assert!(commercial_candidate_root(&test,&daily).is_err());
        }
        fs::remove_dir_all(root).unwrap();
    }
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
