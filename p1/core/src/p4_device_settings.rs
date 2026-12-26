//! Candidate device preferences, deliberately not an OS permission or a network grant.
//! Only two reviewed public city IDs can be persisted. Nothing uses a member database.
use crate::{error_codes as ec, Accounts, Result, Storage};
use serde::{Deserialize, Deserializer, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{ErrorKind, Read, Write},
    path::Path,
    time::{Duration, Instant},
};

const STATE: &str = "p4-device-settings-v1.json";
const LOCK: &str = "p4-device-settings-v1.lock";
const FORMAT: &str = "healthdesk.p4.device.preferences";
const MAX_BYTES: u64 = 2048;
const MAX_REV: u64 = (1 << 53) - 1; // JavaScript exact integer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum City {
    Shenzhen,
    Beijing,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Refresh {
    #[default]
    Manual,
    M30,
    M60,
    M120,
}

fn required_nullable_city<'de, D: Deserializer<'de>>(
    d: D,
) -> std::result::Result<Option<City>, D::Error> {
    Option::<City>::deserialize(d)
}
// Stop at the third id rather than allocating a vector from an untrusted array length.
fn bounded_favorites<'de, D: Deserializer<'de>>(d: D) -> std::result::Result<Vec<City>, D::Error> {
    struct Bounded;
    impl<'de> serde::de::Visitor<'de> for Bounded {
        type Value = Vec<City>;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("up to two public city IDs")
        }
        fn visit_seq<A: serde::de::SeqAccess<'de>>(
            self,
            mut s: A,
        ) -> std::result::Result<Vec<City>, A::Error> {
            let mut v = Vec::with_capacity(2);
            while let Some(city) = s.next_element::<City>()? {
                if v.len() == 2 || v.contains(&city) {
                    return Err(serde::de::Error::custom("duplicate or excess city"));
                }
                v.push(city);
            }
            Ok(v)
        }
    }
    d.deserialize_seq(Bounded)
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct P4DeviceSettingsChange {
    expected_revision: u64,
    weather_enabled: bool,
    auto_locate: bool,
    notify_alerts: bool,
    network_paused: bool,
    #[serde(deserialize_with = "required_nullable_city")]
    city: Option<City>,
    #[serde(deserialize_with = "bounded_favorites")]
    favorites: Vec<City>,
    refresh: Refresh,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Preferences {
    weather_enabled: bool,
    auto_locate: bool,
    notify_alerts: bool,
    network_paused: bool,
    #[serde(deserialize_with = "required_nullable_city")]
    city: Option<City>,
    #[serde(deserialize_with = "bounded_favorites")]
    favorites: Vec<City>,
    refresh: Refresh,
}
impl Preferences {
    fn valid(&self) -> bool {
        self.favorites.len() <= 2
            && (self.favorites.len() != 2 || self.favorites[0] != self.favorites[1])
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct P4DeviceSettings {
    revision: u64,
    #[serde(flatten)]
    preferences: Preferences,
    weather_runtime_available: bool,
    #[cfg(all(debug_assertions, feature = "p4-air-live-candidate"))]
    air_runtime_available: bool,
    location_runtime_available: bool,
    alert_runtime_available: bool,
}
impl Default for P4DeviceSettings {
    fn default() -> Self {
        Self {
            revision: 0,
            preferences: Preferences::default(),
            weather_runtime_available: crate::legacy_weather_access_available() && cfg!(all(
                debug_assertions,
                feature = "p4-forecast-live-candidate"
            )),
            #[cfg(all(debug_assertions, feature = "p4-air-live-candidate"))]
            air_runtime_available: crate::legacy_weather_access_available(),
            location_runtime_available: cfg!(all(windows, debug_assertions, feature = "p4-location-candidate")),
            alert_runtime_available: false,
        }
    }
}
#[cfg(any(
    test,
    all(
        debug_assertions,
        any(feature = "p4-forecast-smoke", feature = "p4-forecast-live-candidate",feature="p4-w12-history-candidate")
    )
))]
impl P4DeviceSettings {
    pub(crate) fn preview_scope(&self) -> Option<(City, u64)> {
        let p = &self.preferences;
        if !p.weather_enabled || p.network_paused {
            return None;
        }
        Some((p.city?, self.revision))
    }
}
#[cfg(any(test, all(windows, debug_assertions, feature = "p4-location-candidate")))]
impl P4DeviceSettings {
    pub(crate) fn location_revision(&self) -> Option<u64> {
        let p = &self.preferences;
        (p.weather_enabled && p.auto_locate && !p.network_paused).then_some(self.revision)
    }
}
// Format and revision are durable; runtime flags are intentionally never deserialized from disk.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Disk {
    format: String,
    schema_version: u8,
    revision: u64,
    preferences: Preferences,
}
impl Accounts {
    pub fn p4_device_settings(
        &mut self,
        token: &str,
        change: Option<P4DeviceSettingsChange>,
    ) -> Result<P4DeviceSettings> {
        let auth = self.capture_account(token)?;
        let root = self.network_root().to_owned();
        self.with_network_account(&auth, |_, _, guard| sync(&root, change, || guard.check()))
    }
}
/// Native runtime reads the durable revision even when pause has toggled back to false.
/// Reuse the exact fixed-file/layout/guard checks used by the settings panel; never creates files.
pub(crate) fn probe_policy(root: &Path, guard: impl Fn() -> Result<()>) -> Result<(u64, bool)> {
    let view = sync(root, None, guard)?;
    Ok((view.revision, view.preferences.network_paused))
}
/// True local weather preference scope, checked again at every credential
/// gate. Neither city selection nor this revision alone authorizes networking.
#[cfg(any(test, all(windows, debug_assertions, any(feature="p4-w12-history-candidate",feature = "p4-weather-credentials-candidate"))))]
pub(crate) fn commercial_weather_policy(root:&Path,guard:impl Fn()->Result<()>)->Result<(City,u64)> {
    let view=sync(root,None,guard)?;
    if !view.preferences.weather_enabled || view.preferences.network_paused {
        return Err(ec::AI_PERMISSION_DENIED);
    }
    Ok((view.preferences.city.ok_or(ec::AI_PERMISSION_DENIED)?,view.revision))
}

fn checked_root(root: &Path) -> Result<()> {
    if !root.is_absolute()
        || root
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err(ec::STORAGE_FAILED);
    }
    for ancestor in root.ancestors() {
        if !crate::regular_path(&fs::symlink_metadata(ancestor).storage()?, true) {
            return Err(ec::STORAGE_FAILED);
        }
    }
    Ok(())
}
fn file_meta(p: &Path) -> Result<Option<fs::Metadata>> {
    match fs::symlink_metadata(p) {
        Ok(m) if crate::regular_path(&m, false) => Ok(Some(m)),
        Ok(_) => Err(ec::STORAGE_FAILED),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(_) => Err(ec::STORAGE_FAILED),
    }
}
/// Checked handles rather than following a link observed before or after opening.
fn options() -> OpenOptions {
    let mut o = OpenOptions::new();
    o.read(true);
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.custom_flags(0o400000 | 0o4000); /* O_NOFOLLOW | O_NONBLOCK */
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;
        o.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    o
}
fn verify_handle(path: &Path, f: &File) -> Result<()> {
    let path_m = file_meta(path)?.ok_or(ec::STORAGE_FAILED)?;
    let m = f.metadata().storage()?;
    if !crate::regular_path(&m, false) {
        return Err(ec::STORAGE_FAILED);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if m.nlink() != 1 || (m.dev(), m.ino()) != (path_m.dev(), path_m.ino()) {
            return Err(ec::STORAGE_FAILED);
        }
    }
    #[cfg(windows)]
    {
        use std::{mem::MaybeUninit, os::windows::io::AsRawHandle};
        use windows_sys::Win32::Storage::FileSystem::{
            GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION,
        };
        fn identity(f: &File) -> Result<(u32, u32, u32)> {
            let mut info = MaybeUninit::<BY_HANDLE_FILE_INFORMATION>::uninit();
            // The API fills the whole structure on success; both handles stay alive here.
            if unsafe { GetFileInformationByHandle(f.as_raw_handle(), info.as_mut_ptr()) } == 0 {
                return Err(ec::STORAGE_FAILED);
            }
            let info = unsafe { info.assume_init() };
            if info.nNumberOfLinks != 1 || info.dwFileAttributes & 0x400 != 0 {
                return Err(ec::STORAGE_FAILED);
            }
            Ok((
                info.dwVolumeSerialNumber,
                info.nFileIndexHigh,
                info.nFileIndexLow,
            ))
        }
        let named = options().open(path).storage()?;
        if identity(f)? != identity(&named)? {
            return Err(ec::STORAGE_FAILED);
        }
        let _ = path_m;
    }
    Ok(())
}
fn read(root: &Path) -> Result<P4DeviceSettings> {
    let path = root.join(STATE);
    let Some(m) = file_meta(&path)? else {
        return Ok(P4DeviceSettings::default());
    };
    if m.len() > MAX_BYTES {
        return Err(ec::STORAGE_FAILED);
    }
    let f = options().open(&path).storage()?;
    verify_handle(&path, &f)?;
    let mut buf = vec![];
    f.take(MAX_BYTES + 1).read_to_end(&mut buf).storage()?;
    if buf.len() as u64 > MAX_BYTES {
        return Err(ec::STORAGE_FAILED);
    }
    let disk: Disk = serde_json::from_slice(&buf).storage()?;
    if disk.format != FORMAT
        || disk.schema_version != 1
        || !(1..=MAX_REV).contains(&disk.revision)
        || !disk.preferences.valid()
    {
        return Err(ec::STORAGE_FAILED);
    }
    Ok(P4DeviceSettings {
        revision: disk.revision,
        preferences: disk.preferences,
        ..Default::default()
    })
}
// Reject foreign layouts before creating even the empty synchronization file.
// A committed state is always paired with our regular, zero-length lock file.
fn check_layout(root: &Path) -> Result<()> {
    let state = file_meta(&root.join(STATE))?;
    let path = root.join(LOCK);
    if let Some(lock) = file_meta(&path)? {
        if lock.len() != 0 {
            return Err(ec::STORAGE_FAILED);
        }
        let f = options().open(&path).storage()?;
        verify_handle(&path, &f)?;
    } else if state.is_some() {
        return Err(ec::STORAGE_FAILED);
    }
    Ok(())
}
fn writer_lock(root: &Path) -> Result<File> {
    let path = root.join(LOCK);
    let _ = file_meta(&path)?;
    let f = match options().write(true).create_new(true).open(&path) {
        Ok(f) => f,
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {
            options().write(true).open(&path).storage()?
        }
        Err(_) => return Err(ec::STORAGE_FAILED),
    };
    verify_handle(&path, &f)?;
    if f.metadata().storage()?.len() != 0 {
        return Err(ec::STORAGE_FAILED);
    }
    let start = Instant::now();
    loop {
        match f.try_lock() {
            Ok(()) => break,
            Err(fs::TryLockError::WouldBlock) if start.elapsed() < Duration::from_millis(500) => {
                std::thread::sleep(Duration::from_millis(5))
            }
            Err(fs::TryLockError::WouldBlock) => return Err(ec::OPERATION_CONFLICT),
            Err(fs::TryLockError::Error(_)) => return Err(ec::STORAGE_FAILED),
        }
    }
    verify_handle(&path, &f)?;
    Ok(f)
}
#[cfg(not(windows))]
fn publish(src: &Path, dst: &Path) -> Result<()> {
    fs::rename(src, dst).storage()?;
    File::open(dst.parent().ok_or(ec::STORAGE_FAILED)?)
        .storage()?
        .sync_all()
        .storage()
}
#[cfg(windows)]
fn publish(src: &Path, dst: &Path) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
    };
    let a = src
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect::<Vec<_>>();
    let b = dst
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect::<Vec<_>>();
    // Both buffers are terminated Unicode names derived exclusively from the native root.
    if unsafe {
        MoveFileExW(
            a.as_ptr(),
            b.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    } == 0
    {
        Err(ec::STORAGE_FAILED)
    } else {
        Ok(())
    }
}
fn sync(
    root: &Path,
    change: Option<P4DeviceSettingsChange>,
    guard: impl Fn() -> Result<()>,
) -> Result<P4DeviceSettings> {
    guard()?;
    checked_root(root)?;
    check_layout(root)?;
    let Some(c) = change else {
        let settings = read(root)?;
        guard()?;
        return Ok(settings);
    };
    let p = Preferences {
        weather_enabled: c.weather_enabled,
        auto_locate: c.auto_locate,
        notify_alerts: c.notify_alerts,
        network_paused: c.network_paused,
        city: c.city,
        favorites: c.favorites,
        refresh: c.refresh,
    };
    if !p.valid() || c.expected_revision >= MAX_REV {
        return Err(ec::INPUT_INVALID);
    }
    let _serial = writer_lock(root)?;
    let before = read(root)?;
    if before.revision != c.expected_revision {
        return Err(ec::RECORD_REVISION_CONFLICT);
    }
    let next = P4DeviceSettings {
        revision: before.revision + 1,
        preferences: p,
        ..Default::default()
    };
    let bytes = serde_json::to_vec(&Disk {
        format: FORMAT.to_owned(),
        schema_version: 1,
        revision: next.revision,
        preferences: next.preferences.clone(),
    })
    .storage()?;
    let temp = root.join(format!(".p4-device-{}.tmp", crate::id()?));
    let mut f = options()
        .write(true)
        .create_new(true)
        .open(&temp)
        .storage()?;
    let result = (|| {
        verify_handle(&temp, &f)?;
        f.write_all(&bytes).storage()?;
        f.sync_all().storage()?;
        checked_root(root)?;
        // Never replace a foreign/corrupt file that appeared while preparing the change.
        if read(root)? != before {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        verify_handle(&root.join(LOCK), &_serial)?;
        verify_handle(&temp, &f)?;
        guard()?;
        publish(&temp, &root.join(STATE))?;
        guard()?;
        Ok(next)
    })();
    if result.is_err() && verify_handle(&temp, &f).is_ok() {
        let _ = fs::remove_file(temp);
    }
    result
}
#[cfg(test)]
mod tests {
    mod preview_tests {
        include!("p4_weather/preview_tests.rs");
    }
    use super::*;
    use serde_json::json;
    use std::path::PathBuf;
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let d = std::env::temp_dir().join(format!("hd-device-{}", crate::id().unwrap()));
            fs::create_dir(&d).unwrap();
            Self(d)
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn input(rev: u64) -> serde_json::Value {
        json!({"expectedRevision":rev,"weatherEnabled":true,
        "autoLocate":true,"notifyAlerts":true,"networkPaused":true,"city":"shenzhen",
        "favorites":["beijing","shenzhen"],"refresh":"m60"})
    }
    fn change(rev: u64) -> P4DeviceSettingsChange {
        serde_json::from_value(input(rev)).unwrap()
    }
    #[test]
    fn shared_mode_keeps_local_city_favorites_and_location_preference_without_old_send() -> Result<()> {
        let d=Temp::new();
        let mut a=Accounts::new(d.0.clone())?;
        let f=a.authenticate("Shared weather local settings", "Synthetic device settings!",true)?;
        let out=a.p4_device_settings(&f.token,Some(change(0)))?;
        let val=serde_json::to_value(&out).unwrap();
        assert_eq!(val["city"],"shenzhen");
        assert_eq!(val["favorites"],json!(["beijing","shenzhen"]));
        assert_eq!(val["autoLocate"],true);
        assert_eq!(val["weatherRuntimeAvailable"],false);
        #[cfg(all(debug_assertions,feature="p4-air-live-candidate"))]
        assert_eq!(val["airRuntimeAvailable"],false);
        assert_eq!(val["locationRuntimeAvailable"],cfg!(all(windows,debug_assertions,feature="p4-location-candidate")));
        assert_eq!(a.p4_device_settings(&f.token,None)?,out);
        Ok(())
    }

    #[test]
    fn absent_does_not_create_and_shared_after_reopen_but_stale_ticket_denied() -> Result<()> {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let d = Temp::new();
        let mut a = Accounts::new(d.0.clone())?;
        let first = a.authenticate("Device first", "Synthetic device first!", true)?;
        let empty = a.p4_device_settings(&first.token, None)?;
        let expected = json!({"revision":0,"weatherEnabled":false,
            "autoLocate":false,"notifyAlerts":false,"networkPaused":false,"city":null,"favorites":[],
            "refresh":"manual","weatherRuntimeAvailable":cfg!(all(debug_assertions,feature="p4-forecast-live-candidate")),"locationRuntimeAvailable":cfg!(all(windows,debug_assertions,feature="p4-location-candidate")),
            "alertRuntimeAvailable":false});
        #[cfg(all(debug_assertions, feature = "p4-air-live-candidate"))]
        let expected = { let mut v=expected; v["airRuntimeAvailable"]=json!(true); v };
        assert_eq!(serde_json::to_value(empty).unwrap(),expected);
        assert!(!d.0.join(STATE).exists() && !d.0.join(LOCK).exists());
        let saved = a.p4_device_settings(&first.token, Some(change(0)))?;
        assert_eq!(saved.revision, 1);
        assert!(
            saved.weather_runtime_available
                == cfg!(all(
                    debug_assertions,
                    feature = "p4-forecast-live-candidate"
                ))
                && saved.location_runtime_available == cfg!(all(windows, debug_assertions, feature = "p4-location-candidate"))
                && !saved.alert_runtime_available
        );
        let s = a.enter(&first.token, &first.self_member_id)?;
        assert!(a.p4_device_settings(&first.token, None).is_err());
        assert_eq!(a.p4_device_settings(&s.token, None)?, saved);
        a.lock_current();
        assert!(a.p4_device_settings(&s.token, Some(change(1))).is_err());
        drop(a);
        let mut b = Accounts::new(d.0.clone())?;
        let second = b.authenticate("Device second", "Synthetic device second!", true)?;
        assert_eq!(b.p4_device_settings(&second.token, None)?, saved);
        assert_eq!(
            b.p4_device_settings(&second.token, Some(change(0))),
            Err(ec::RECORD_REVISION_CONFLICT)
        );
        let raw = fs::read_to_string(d.0.join(STATE)).unwrap();
        for private in [
            &first.self_member_id,
            &second.self_member_id,
            &s.token,
            &first.token,
        ] {
            assert!(!raw.contains(private));
        }
        for private in [
            "longitude",
            "latitude",
            "memberId",
            "accountId",
            "RuntimeAvailable",
            "grant",
        ] {
            assert!(!raw.contains(private));
        }
        Ok(())
    }
    #[test]
    fn simultaneous_initial_writers_only_one_commit() {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let d = Temp::new();
        let rendezvous = std::sync::Barrier::new(2);
        let operation = || {
            rendezvous.wait();
            sync(&d.0, Some(change(0)), || Ok(())).map(|s| s.revision)
        };
        let (a, b) = std::thread::scope(|s| {
            let t = s.spawn(&operation);
            (operation(), t.join().unwrap())
        });
        assert!(matches!(
            (a, b),
            (Ok(1), Err(ec::RECORD_REVISION_CONFLICT)) | (Err(ec::RECORD_REVISION_CONFLICT), Ok(1))
        ));
    }
    #[test]
    fn strict_dto_and_store_reject_unknowns_keep_foreign_file() {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let mut v = input(0);
        v["longitude"] = json!(114.0);
        assert!(serde_json::from_value::<P4DeviceSettingsChange>(v).is_err());
        for (key, val) in [
            ("city", json!("arbitrary")),
            ("refresh", json!("everySecond")),
            ("favorites", json!(["unknown"])),
        ] {
            let mut v = input(0);
            v[key] = val;
            assert!(serde_json::from_value::<P4DeviceSettingsChange>(v).is_err());
        }
        let mut v = input(0);
        v.as_object_mut().unwrap().remove("city");
        assert!(serde_json::from_value::<P4DeviceSettingsChange>(v).is_err());
        let d = Temp::new();
        let mut duplicate = change(0);
        duplicate.favorites = vec![City::Beijing, City::Beijing];
        assert_eq!(
            sync(&d.0, Some(duplicate), || Ok(())),
            Err(ec::INPUT_INVALID)
        );
        assert!(!d.0.join(STATE).exists());
        fs::write(d.0.join(STATE), b"foreign library").unwrap();
        assert!(sync(&d.0, None, || Ok(())).is_err());
        assert!(sync(&d.0, Some(change(0)), || Ok(())).is_err());
        assert_eq!(fs::read(d.0.join(STATE)).unwrap(), b"foreign library");
    }
    #[test]
    fn stale_and_revoked_commits_preserve_previous_configuration() {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let d = Temp::new();
        sync(&d.0, Some(change(0)), || Ok(())).unwrap();
        let bytes = fs::read(d.0.join(STATE)).unwrap();
        assert_eq!(
            sync(&d.0, Some(change(0)), || Ok(())),
            Err(ec::RECORD_REVISION_CONFLICT)
        );
        assert_eq!(
            sync(&d.0, Some(change(1)), || Err(ec::SESSION_LOCKED)),
            Err(ec::SESSION_LOCKED)
        );
        assert_eq!(fs::read(d.0.join(STATE)).unwrap(), bytes);
    }
    #[test]
    fn commit_gate_and_late_delivery_have_distinct_outcomes() {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        use std::cell::Cell;
        let d = Temp::new();
        let count = Cell::new(0);
        let guarded = |deny| {
            count.set(0);
            sync(&d.0, Some(change(0)), || {
                let n = count.get() + 1;
                count.set(n);
                if n == deny {
                    Err(ec::SESSION_LOCKED)
                } else {
                    Ok(())
                }
            })
        };
        assert_eq!(guarded(2), Err(ec::SESSION_LOCKED));
        assert!(!d.0.join(STATE).exists());
        assert_eq!(guarded(3), Err(ec::SESSION_LOCKED)); // lawful durable commit, no result delivered
        assert_eq!(sync(&d.0, None, || Ok(())).unwrap().revision, 1);
    }
    #[test]
    fn foreign_future_unknown_and_overlarge_are_never_reinitialized() {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let d = Temp::new();
        sync(&d.0, Some(change(0)), || Ok(())).unwrap();
        let path = d.0.join(STATE);
        let original: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        for (key, value) in [
            ("schemaVersion", json!(2)),
            ("format", json!("other")),
            ("revision", json!(0)),
            ("extra", json!("reject")),
        ] {
            let mut foreign = original.clone();
            foreign[key] = value;
            let bytes = serde_json::to_vec(&foreign).unwrap();
            fs::write(&path, &bytes).unwrap();
            assert!(sync(&d.0, None, || Ok(())).is_err());
            assert!(sync(&d.0, Some(change(0)), || Ok(())).is_err());
            assert_eq!(fs::read(&path).unwrap(), bytes);
        }
        fs::write(&path, vec![b' '; MAX_BYTES as usize + 1]).unwrap();
        assert!(sync(&d.0, None, || Ok(())).is_err());
    }
    #[cfg(unix)]
    #[test]
    fn fixed_paths_refuse_symlink_and_hard_link() {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        use std::os::unix::fs::symlink;
        let d = Temp::new();
        let other = Temp::new();
        symlink(&other.0, d.0.join("sibling")).unwrap();
        assert!(sync(&d.0.join("sibling"), Some(change(0)), || Ok(())).is_err());
        assert!(!other.0.join(STATE).exists());
        fs::write(other.0.join("foreign"), b"untouched").unwrap();
        symlink(other.0.join("foreign"), d.0.join(STATE)).unwrap();
        assert!(sync(&d.0, Some(change(0)), || Ok(())).is_err());
        fs::remove_file(d.0.join(STATE)).unwrap();
        fs::hard_link(other.0.join("foreign"), d.0.join(LOCK)).unwrap();
        assert!(sync(&d.0, Some(change(0)), || Ok(())).is_err());
        assert_eq!(fs::read(other.0.join("foreign")).unwrap(), b"untouched");
    }
}
