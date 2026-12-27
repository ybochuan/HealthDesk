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
#[cfg(any(test, all(windows, feature = "app-updater")))]
impl OsGate {
    /// Caller keeps the Accounts mutex across this entire operation.
    pub(crate) fn install_after_receipt<T, E>(
        &self,
        receipt: impl FnOnce() -> Result<(), E>,
        current: impl FnOnce() -> bool,
        revoked: E,
        install: impl FnOnce() -> Result<T, E>,
    ) -> Result<T, E> {
        // Sync the public attempt receipt before admission: filesystem stalls cannot
        // let a previous sign-out check authorize a later handoff. This is only an
        // attempt record; it never claims successful dispatch or installation.
        receipt()?;
        const UPDATE_HANDOFF: u8 = 8;
        // OS.inhibit uses the same atomic word and never waits on this command.
        // While Accounts is held, no other command can consume a pending lock
        // or start another login. A prior inhibit wins even if unlock raced it.
        // If this CAS wins, the delivery to the installer is logically committed;
        // a later OS event inhibits new operations but cannot recall that handoff.
        if !current() || self.0.compare_exchange(
            0, UPDATE_HANDOFF, Ordering::SeqCst, Ordering::SeqCst,
        ).is_err() { return Err(revoked); }
        struct Handoff<'a>(&'a OsGate);
        impl Drop for Handoff<'_> {
            fn drop(&mut self) { self.0.release(UPDATE_HANDOFF); }
        }
        let _handoff = Handoff(self);
        install()
    }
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
// Live commercial and location candidates may never open the daily-use root,
// including a temp-root link or reparse point. Independent opt-ins are native.
#[cfg(any(test,all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate"))))]
pub(crate) fn commercial_candidate_gate(id:Option<&str>,flag:Option<&str>)->std::io::Result<()> {
    if flag!=Some("1")||!id.is_some_and(|s|s.len()==32&&s.bytes().all(|b|b.is_ascii_hexdigit())){
        return Err(std::io::Error::other("Commercial weather requires an explicit isolated debug run"));
    }
    Ok(())
}
#[cfg(any(test,all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate",feature="p4-location-candidate",feature="p4-w12-history-candidate"))))]
pub(crate) fn commercial_candidate_root(root:&Path,daily:&Path)->std::io::Result<std::path::PathBuf>{
    use std::io::{Error,ErrorKind};
    let invalid=||Error::other("Weather candidate root is not isolated");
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
#[cfg(any(test,all(windows,debug_assertions,feature="p4-location-candidate")))]
pub(crate) fn location_candidate_gate(id:Option<&str>,flag:Option<&str>)->std::io::Result<()> {
    if flag!=Some("1")||!id.is_some_and(|s|s.len()==32&&s.bytes().all(|b|b.is_ascii_hexdigit())){
        return Err(std::io::Error::other("Windows location requires an explicit isolated debug run"));
    }
    Ok(())
}
#[cfg(any(test,all(windows,debug_assertions,feature="p4-location-candidate")))]
pub(crate) fn location_candidate_root(root:&Path,daily:&Path)->std::io::Result<std::path::PathBuf>{
    commercial_candidate_root(root,daily)
}
#[cfg(any(test,all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate",feature="p4-location-candidate",feature="p4-w12-history-candidate"))))]
pub(crate) struct WeatherCandidatePaths {
    pub root: std::path::PathBuf,
    pub profile: std::path::PathBuf,
}
#[cfg(any(test,all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate",feature="p4-location-candidate",feature="p4-w12-history-candidate"))))]
fn same_candidate_path(a:&Path,b:&Path)->bool {
    #[cfg(windows)] { a.to_string_lossy().to_lowercase()==b.to_string_lossy().to_lowercase() }
    #[cfg(not(windows))] { a==b }
}
#[cfg(any(test,all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate",feature="p4-location-candidate",feature="p4-w12-history-candidate"))))]
pub(crate) fn weather_candidate_paths(temp:&Path,daily:&Path,id:&str,browser_override:Option<&Path>)
    ->std::io::Result<WeatherCandidatePaths>{
    let invalid=||std::io::Error::other("Weather candidate browser profile is not isolated");
    if id.len()!=32||!id.bytes().all(|b|b.is_ascii_hexdigit()){return Err(invalid());}
    let root=commercial_candidate_root(&temp.join(format!("healthdesk-e2e-{id}")),daily)?;
    let profile=commercial_candidate_root(&temp.join(format!("healthdesk-e2e-{id}-wv")),daily)?;
    // The second root must be separate from both the daily application data
    // and the candidate's native archive, not an alias or nested path.
    commercial_candidate_root(&profile,&root)?;
    if let Some(path)=browser_override{
        let supplied=commercial_candidate_root(path,daily)?;
        if !same_candidate_path(&supplied,&profile){return Err(invalid());}
    }
    Ok(WeatherCandidatePaths{root,profile})
}
#[cfg(all(windows,debug_assertions,any(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate",feature="p4-location-candidate",feature="p4-w12-history-candidate")))]
pub(crate) fn windows_daily_data_root()->std::io::Result<std::path::PathBuf>{
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::{
        System::Com::CoTaskMemFree,
        UI::Shell::{SHGetKnownFolderPath,FOLDERID_LocalAppData,KF_FLAG_DONT_VERIFY},
    };
    let invalid=||std::io::Error::other("Cannot identify the daily HealthDesk root");
    let mut raw: *mut u16=std::ptr::null_mut();
    // Native known folder matches the ordinary app_local_data_dir, regardless
    // of an overridden process LOCALAPPDATA environment variable.
    let hr=unsafe{SHGetKnownFolderPath(&FOLDERID_LocalAppData,KF_FLAG_DONT_VERIFY as u32,
        std::ptr::null_mut(),&mut raw)};
    struct FreeKnownFolder(*mut u16);
    impl Drop for FreeKnownFolder{fn drop(&mut self){if !self.0.is_null(){
        unsafe{CoTaskMemFree(self.0.cast())}
    }}}
    let owner=FreeKnownFolder(raw);
    if hr<0||owner.0.is_null(){return Err(invalid());}
    let mut len=0usize;
    while len<32768 && unsafe{*owner.0.add(len)}!=0{len+=1;}
    if len==0||len==32768{return Err(invalid());}
    let native=std::ffi::OsString::from_wide(unsafe{std::slice::from_raw_parts(owner.0,len)});
    let path=std::path::PathBuf::from(native);
    if !path.is_absolute(){return Err(invalid());}
    Ok(path.join("dev.healthdesk.desktop"))
}

// GAP-01 batch 1: release isolated data root (design scheme A).
// Explicit CLI argument only; no environment variable participates. Every
// validation failure is fatal before Tauri builds a window, and nothing
// falls back to the daily root.
pub(crate) const ISOLATED_ROOT_PREFIX:&str="healthdesk-release-smoke-";
pub(crate) const ISOLATED_TOKEN_FILE:&str=".healthdesk-isolated-token";
pub(crate) struct IsolatedRoot{pub root:std::path::PathBuf,pub profile:std::path::PathBuf}
fn isolated_invalid()->std::io::Error{std::io::Error::other("Isolated data root rejected")}
pub(crate) fn parse_isolated_root_arg<I>(args:I)->std::io::Result<Option<std::path::PathBuf>>
where I:IntoIterator<Item=std::ffi::OsString>{
    let mut found:Option<std::path::PathBuf>=None;
    let mut iter=args.into_iter();
    while let Some(arg)=iter.next(){
        let text=arg.to_string_lossy();
        let value=if text=="--isolated-data-root"{
            Some(iter.next().ok_or_else(isolated_invalid)?)
        }else if let Some(rest)=text.strip_prefix("--isolated-data-root="){
            if rest.is_empty(){return Err(isolated_invalid());}
            Some(std::ffi::OsString::from(rest))
        }else{None};
        if let Some(value)=value{
            if found.is_some(){return Err(isolated_invalid());}
            found=Some(std::path::PathBuf::from(value));
        }
    }
    Ok(found)
}
fn isolated_name_ok(name:&str)->bool{
    name.strip_prefix(ISOLATED_ROOT_PREFIX).is_some_and(|rest|
        rest.len()==32&&rest.bytes().all(|b|b.is_ascii_hexdigit()))
}
pub(crate) fn validate_isolated_root(path:&Path,temp:&Path)->std::io::Result<IsolatedRoot>{
    if !path.is_absolute(){return Err(isolated_invalid());}
    let name=path.file_name().and_then(|n|n.to_str()).ok_or_else(isolated_invalid)?;
    if !isolated_name_ok(name){return Err(isolated_invalid());}
    // Direct child of the canonical temp directory only: no nested paths,
    // no parent traversal, no alias of the daily root.
    let temp=fs::canonicalize(temp)?;
    let parent=fs::canonicalize(path.parent().ok_or_else(isolated_invalid)?)?;
    if parent!=temp{return Err(isolated_invalid());}
    let root=temp.join(name);
    let meta=fs::symlink_metadata(&root)?;
    if !meta.is_dir()||meta.file_type().is_symlink(){return Err(isolated_invalid());}
    #[cfg(windows)]{
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes()&0x400!=0{return Err(isolated_invalid());}
    }
    // The caller pre-creates the root holding exactly one token file.
    // Anything else means the directory is not a fresh smoke root.
    let mut entries=fs::read_dir(&root)?;
    let entry=entries.next().ok_or_else(isolated_invalid)??;
    if entries.next().is_some(){return Err(isolated_invalid());}
    if entry.file_name()!=ISOLATED_TOKEN_FILE{return Err(isolated_invalid());}
    let token_meta=fs::symlink_metadata(entry.path())?;
    if !token_meta.is_file()||token_meta.file_type().is_symlink(){return Err(isolated_invalid());}
    let token=fs::read_to_string(entry.path())?;
    let token=token.trim();
    if token.len()!=64||!token.bytes().all(|b|b.is_ascii_hexdigit()){return Err(isolated_invalid());}
    // One-time token: consume it so a second launch cannot reuse the root.
    fs::remove_file(entry.path())?;
    Ok(IsolatedRoot{profile:root.join("webview2-profile"),root})
}
pub(crate) fn isolated_root_not_daily(root:&Path,daily:&Path)->std::io::Result<()>{
    // Defence in depth for a daily root that somehow lives under temp.
    let mut ancestor=daily;let mut tail=Vec::new();
    let mut resolved=loop{
        match fs::canonicalize(ancestor){
            Ok(p)=>break p,
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{
                tail.push(ancestor.file_name().ok_or_else(isolated_invalid)?.to_owned());
                ancestor=ancestor.parent().ok_or_else(isolated_invalid)?;
            },
            Err(e)=>return Err(e),
        }
    };
    for name in tail.into_iter().rev(){resolved.push(name);}
    // Canonicalize the isolated root too: on Windows canonicalize adds the
    // \\?\ verbatim prefix, so comparing a raw root against a canonicalized
    // daily path would never see the overlap.
    let root=fs::canonicalize(root).unwrap_or_else(|_|root.to_path_buf());
    #[cfg(windows)]
    let overlap={
        let a=std::path::PathBuf::from(root.to_string_lossy().to_lowercase());
        let b=std::path::PathBuf::from(resolved.to_string_lossy().to_lowercase());
        a.starts_with(&b)||b.starts_with(&a)
    };
    #[cfg(not(windows))]
    let overlap=root.starts_with(&resolved)||resolved.starts_with(&root);
    if overlap{Err(isolated_invalid())}else{Ok(())}
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn updater_refuses_lock_and_suspend_during_durable_receipt() {
        for reason in [WTS, ASLEEP, 0] {
            let gate = OsGate::new();
            let result: Result<(), &str> = gate.install_after_receipt(
                || { gate.inhibit(reason); Ok(()) },
                || true, "revoked", || panic!("installer invoked after revocation"),
            );
            assert_eq!(result, Err("revoked"));
            assert!(gate.take_cleanup());
            gate.release(reason);
            assert!(gate.available());
        }
    }
    #[test]
    fn updater_lock_unlock_between_stamp_and_handoff_still_denies_dispatch() {
        let gate = OsGate::new();
        let result: Result<(), &str> = gate.install_after_receipt(
            || Ok(()), || {
                // The stamp check observed an available session. Simulate a subsequent
                // lock and immediate unlock; cleanup cannot run while Accounts is held.
                std::thread::scope(|s| { s.spawn(|| { gate.inhibit(WTS); gate.release(WTS); }); });
                true
            }, "revoked", || panic!("installer invoked after lock/unlock"),
        );
        assert_eq!(result, Err("revoked"));
        assert!(gate.take_cleanup());
        assert!(gate.available());
    }
    #[test]
    fn updater_rechecks_generation_and_never_dispatches_if_receipt_fails() {
        let gate = OsGate::new();
        let stale: Result<(), &str> = gate.install_after_receipt(
            || Ok(()), || false, "revoked", || panic!("installer invoked for stale session"),
        );
        assert_eq!(stale, Err("revoked"));
        let failed: Result<(), &str> = gate.install_after_receipt(
            || Err("disk"), || true, "revoked", || panic!("installer invoked after receipt failure"),
        );
        assert_eq!(failed, Err("disk"));
        assert!(gate.available());
    }
    #[test]
    fn updater_handoff_preserves_later_os_inhibition_even_if_installer_fails() {
        let gate = OsGate::new();
        let result: Result<(), &str> = gate.install_after_receipt(
            || Ok(()), || true, "revoked", || {
                assert!(!gate.available());
                assert!(gate.inhibit(WTS));
                Err("install")
            },
        );
        assert_eq!(result, Err("install"));
        assert!(gate.take_cleanup());
        assert!(!gate.available());
        gate.release(WTS);
        assert!(gate.available());
        assert_eq!(gate.install_after_receipt(|| Ok(()), || true, "revoked", || Ok(1)), Ok(1));
        assert!(gate.available());
    }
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
    fn location_candidate_has_independent_opt_in_and_isolated_data_root(){
        let root=std::env::temp_dir().join(format!("hd-location-isolation-{}",std::process::id()));
        let _=fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let daily=root.join("daily");fs::create_dir(&daily).unwrap();
        let id="0123456789abcdef0123456789abcdef";
        assert!(location_candidate_gate(None,Some("1")).is_err());
        assert!(location_candidate_gate(Some("invalid"),Some("1")).is_err());
        assert!(location_candidate_gate(Some(id),None).is_err());
        assert!(location_candidate_gate(Some(id),Some("0")).is_err());
        location_candidate_gate(Some(id),Some("1")).unwrap();
        let test=root.join("test");
        assert_eq!(location_candidate_root(&test,&daily).unwrap(),fs::canonicalize(&root).unwrap().join("test"));
        assert!(location_candidate_root(&daily,&daily).is_err());
        assert!(location_candidate_root(&daily.join("test"),&daily).is_err());
        #[cfg(unix)] {
            std::os::unix::fs::symlink(&daily,&test).unwrap();
            assert!(location_candidate_root(&test,&daily).is_err());
        }
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn weather_candidate_browser_profile_is_fixed_and_never_aliases_daily_root(){
        let root=std::env::temp_dir().join(format!("hd-weather-profile-isolation-{}",std::process::id()));
        let _=fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let daily=root.join("daily");fs::create_dir(&daily).unwrap();
        let id="0123456789abcdef0123456789abcdef";
        let data=root.join(format!("healthdesk-e2e-{id}"));
        let wv=root.join(format!("healthdesk-e2e-{id}-wv"));
        let canonical=fs::canonicalize(&root).unwrap();
        let paths=weather_candidate_paths(&root,&daily,id,None).unwrap();
        assert_eq!(paths.root,canonical.join(data.file_name().unwrap()));
        assert_eq!(paths.profile,canonical.join(wv.file_name().unwrap()));
        assert!(!data.exists()&&!wv.exists()); // preflight is read-only
        assert!(weather_candidate_paths(&root,&daily,id,Some(&daily)).is_err());
        assert!(weather_candidate_paths(&root,&daily,id,Some(&data)).is_err());
        assert!(weather_candidate_paths(&root,&daily,id,Some(&root.join("unrelated"))).is_err());
        assert!(weather_candidate_paths(&root,&daily,"not-a-test-id",None).is_err());
        assert!(weather_candidate_paths(&daily,&daily,id,None).is_err());
        assert!(weather_candidate_paths(&root,&wv,id,None).is_err());
        assert!(weather_candidate_paths(&root,&daily,id,Some(&wv)).is_ok());
        let lease=RootLease::acquire(&paths.root).unwrap();
        assert!(RootLease::acquire(&paths.root).is_err());
        drop(lease);
        #[cfg(unix)] {
            std::os::unix::fs::symlink(&daily,&wv).unwrap();
            assert!(weather_candidate_paths(&root,&daily,id,None).is_err());
            fs::remove_file(&wv).unwrap();
            fs::remove_dir_all(&data).unwrap();
            std::os::unix::fs::symlink(&daily,&data).unwrap();
            assert!(weather_candidate_paths(&root,&daily,id,None).is_err());
        }
        fs::remove_dir_all(root).unwrap();
    }

    fn isolated_fixture(tag:&str)->(std::path::PathBuf,std::path::PathBuf){
        let base=std::env::temp_dir().join(format!("hd-isolated-{tag}-{}",std::process::id()));
        let _=fs::remove_dir_all(&base);fs::create_dir_all(&base).unwrap();
        let root=base.join(format!("{ISOLATED_ROOT_PREFIX}{}", "0123456789abcdef".repeat(2)));
        fs::create_dir(&root).unwrap();
        fs::write(root.join(ISOLATED_TOKEN_FILE),"ab".repeat(32)).unwrap();
        (base,root)
    }
    #[test]
    fn isolated_root_arg_parsing_is_explicit_and_fail_closed(){
        let os=|v:&[&str]|v.iter().map(std::ffi::OsString::from).collect::<Vec<_>>();
        assert_eq!(parse_isolated_root_arg(os(&[])).unwrap(),None);
        assert_eq!(parse_isolated_root_arg(os(&["--other"])).unwrap(),None);
        assert_eq!(parse_isolated_root_arg(os(&["--isolated-data-root","/tmp/x"])).unwrap(),
            Some(std::path::PathBuf::from("/tmp/x")));
        assert_eq!(parse_isolated_root_arg(os(&["--isolated-data-root=/tmp/x"])).unwrap(),
            Some(std::path::PathBuf::from("/tmp/x")));
        assert!(parse_isolated_root_arg(os(&["--isolated-data-root"])).is_err());
        assert!(parse_isolated_root_arg(os(&["--isolated-data-root="])).is_err());
        assert!(parse_isolated_root_arg(os(&["--isolated-data-root","/tmp/a","--isolated-data-root","/tmp/b"])).is_err());
    }
    #[test]
    fn isolated_root_accepts_fresh_token_root_and_consumes_token(){
        let (base,root)=isolated_fixture("ok");
        let got=validate_isolated_root(&root,&base).unwrap();
        assert_eq!(got.root,fs::canonicalize(&base).unwrap().join(root.file_name().unwrap()));
        assert_eq!(got.profile,got.root.join("webview2-profile"));
        assert!(!root.join(ISOLATED_TOKEN_FILE).exists());
        // Token consumed: a second launch against the same root is rejected.
        assert!(validate_isolated_root(&root,&base).is_err());
        fs::remove_dir_all(base).unwrap();
    }
    #[test]
    fn isolated_root_rejects_out_of_bounds_and_bad_token(){
        let (base,root)=isolated_fixture("bad");
        // Outside the temp constraint.
        assert!(validate_isolated_root(&root,&base.join("elsewhere")).is_err());
        // Nested below temp instead of a direct child.
        let nested=base.join("sub").join(root.file_name().unwrap());
        fs::create_dir_all(&nested).unwrap();
        fs::write(nested.join(ISOLATED_TOKEN_FILE),"ab".repeat(32)).unwrap();
        assert!(validate_isolated_root(&nested,&base).is_err());
        // Wrong directory name shape.
        let wrong=base.join("healthdesk-release-smoke-short");
        fs::create_dir(&wrong).unwrap();
        fs::write(wrong.join(ISOLATED_TOKEN_FILE),"ab".repeat(32)).unwrap();
        assert!(validate_isolated_root(&wrong,&base).is_err());
        // Relative path.
        assert!(validate_isolated_root(Path::new("healthdesk-release-smoke-0123456789abcdef0123456789abcdef"),&base).is_err());
        // Extra file beside the token: not a fresh root.
        fs::write(root.join("stale.txt"),"x").unwrap();
        assert!(validate_isolated_root(&root,&base).is_err());
        fs::remove_file(root.join("stale.txt")).unwrap();
        // Malformed token.
        fs::write(root.join(ISOLATED_TOKEN_FILE),"not-a-token").unwrap();
        assert!(validate_isolated_root(&root,&base).is_err());
        // Missing token.
        fs::remove_file(root.join(ISOLATED_TOKEN_FILE)).unwrap();
        assert!(validate_isolated_root(&root,&base).is_err());
        // Daily-root overlap defence.
        assert!(isolated_root_not_daily(&root,&root).is_err());
        assert!(isolated_root_not_daily(&root,&root.join("daily")).is_err());
        assert!(isolated_root_not_daily(&root,&base.join("daily-elsewhere")).is_ok());
        fs::remove_dir_all(base).unwrap();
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

#[cfg(any(test,all(windows,debug_assertions,feature="p4-w12-history-candidate")))]
pub(crate) fn w12_candidate_gate(id:Option<&str>,flag:Option<&str>)->std::io::Result<()> {
    if flag != Some("1") || !id.is_some_and(|s|s.len()==32 && s.bytes().all(|b|b.is_ascii_hexdigit())) {
        return Err(std::io::Error::other("W12 requires an isolated debug run"));
    }
    Ok(())
}

#[test]
fn w12_isolated_before_builder_default_negative() {
    let id = "a1".repeat(16);
    assert!(w12_candidate_gate(None,Some("1")).is_err());
    assert!(w12_candidate_gate(Some(&id),None).is_err());
    assert!(w12_candidate_gate(Some(&id),Some("1")).is_ok());
}
