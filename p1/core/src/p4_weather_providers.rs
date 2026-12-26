//! Installation-local weather source choice; no credential, endpoint configuration, grant or network I/O.
//! Four directory entries are planning-only until a dedicated provider is separately reviewed.
use crate::{error_codes as ec, Accounts, Result, Storage};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{ErrorKind, Read, Write},
    path::Path,
    time::{Duration, Instant},
};

const STATE: &str = "p4-weather-provider-v1.json";
const LOCK: &str = "p4-weather-provider-v1.lock";
const FORMAT: &str = "healthdesk.p4.weather.provider";
const MAX_BYTES: u64 = 1024;
const MAX_REV: u64 = (1 << 53) - 1;
/// Only reviewed directory IDs, never caller-supplied network targets.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Provider {
    #[default]
    OpenMeteo,
    Qweather,
    VisualCrossing,
    MetNorway,
    Weatherapi,
}
const DIRECTORY: [Provider; 5] = [
    Provider::Qweather,
    Provider::VisualCrossing,
    Provider::MetNorway,
    Provider::Weatherapi,
    Provider::OpenMeteo,
];

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProviderRow {
    id: Provider,
    name: &'static str,
    status: &'static str,
    commercial_use: &'static str,
    credentials: &'static str,
    forecast_runtime_available: bool,
    air_runtime_available: bool,
    docs_url: &'static str,
    terms_url: &'static str,
}
impl Provider {
    fn row(self) -> ProviderRow {
        let (name,credentials,docs_url,terms_url)=match self {
            Self::OpenMeteo=>("Open-Meteo","nonePersonal","https://open-meteo.com/en/docs","https://open-meteo.com/en/terms"),
            Self::Qweather=>("QWeather","keyAndHost","https://dev.qweather.com/en/help/","https://www.qweather.com/terms/developers-eula"),
            Self::VisualCrossing=>("Visual Crossing","projectKey","https://www.visualcrossing.com/resources/documentation/visual-crossing-weather-free-plan-free-weather-data-for-analysts-and-api-developers/","https://www.visualcrossing.com/weather-service-terms/"),
            Self::MetNorway=>("MET Norway","identifiedClient","https://api.met.no/","https://docs.api.met.no/doc/TermsOfService.html"),
            Self::Weatherapi=>("WeatherAPI.com","projectKey","https://www.weatherapi.com/pricing","https://www.weatherapi.com/terms"),
        };
        let forecast_runtime_available = crate::legacy_weather_access_available() && self == Self::OpenMeteo
            && cfg!(all(
                debug_assertions,
                feature = "p4-forecast-live-candidate"
            ));
        let air_runtime_available = crate::legacy_weather_access_available() && self == Self::OpenMeteo
            && cfg!(all(debug_assertions, feature = "p4-air-live-candidate"));
        ProviderRow {
            id: self,
            name,
            credentials,
            docs_url,
            terms_url,
            forecast_runtime_available,
            air_runtime_available,
            status: if forecast_runtime_available || air_runtime_available {
                "personalDebugCandidate"
            } else {
                "notConnected"
            },
            commercial_use: if self == Self::OpenMeteo {
                "paidOrSelfHosted"
            } else {
                "conditional"
            },
        }
    }
}
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct P4WeatherProviderChange {
    expected_revision: u64,
    provider: Provider,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Selection {
    revision: u64,
    provider: Provider,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct P4WeatherProviders {
    revision: u64,
    provider: Provider,
    providers: [ProviderRow; 5],
}
impl From<Selection> for P4WeatherProviders {
    fn from(s: Selection) -> Self {
        Self {
            revision: s.revision,
            provider: s.provider,
            providers: DIRECTORY.map(Provider::row),
        }
    }
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Disk {
    format: String,
    schema_version: u8,
    revision: u64,
    provider: Provider,
}

impl Accounts {
    pub fn p4_weather_providers(
        &mut self,
        token: &str,
        change: Option<P4WeatherProviderChange>,
    ) -> Result<P4WeatherProviders> {
        let auth = self.capture_account(token)?;
        let root = self.network_root().to_owned();
        self.with_network_account(&auth, |_, _, guard| {
            sync(&root, change, || guard.check()).map(Into::into)
        })
    }

    /// Always check the native selection, not the renderer's selected tab or compile capability.
    pub(crate) fn open_meteo_provider_revision(&mut self, token: &str) -> Result<u64> {
        let auth = self.capture_account(token)?;
        let root = self.network_root().to_owned();
        self.with_network_account(&auth, |_, _, guard| {
            let s = sync(&root, None, || guard.check())?;
            if s.provider != Provider::OpenMeteo {
                return Err(ec::AI_PERMISSION_DENIED);
            }
            Ok(s.revision)
        })
    }
}

/// Native-only current commercial selection. Read from the durable registry
/// independently of a renderer-supplied row, source or revision.
#[cfg(any(test, all(windows, debug_assertions, feature = "p4-weather-credentials-candidate")))]
pub(crate) fn commercial_policy(root:&Path,guard:impl Fn()->Result<()>) -> Result<(crate::p4_weather_credentials::WeatherCredentialProvider,u64)> {
    use crate::p4_weather_credentials::WeatherCredentialProvider;
    let s=sync(root,None,guard)?;
    let provider=match s.provider {
        Provider::Qweather=>WeatherCredentialProvider::Qweather,
        Provider::Weatherapi=>WeatherCredentialProvider::Weatherapi,
        _=>return Err(ec::AI_PERMISSION_DENIED),
    };
    if s.revision==0{return Err(ec::AI_PERMISSION_DENIED);}
    Ok((provider,s.revision))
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
fn read(root: &Path) -> Result<Selection> {
    let path = root.join(STATE);
    let Some(m) = file_meta(&path)? else {
        return Ok(Selection::default());
    };
    if m.len() > MAX_BYTES {
        return Err(ec::STORAGE_FAILED);
    }
    let f = options().open(&path).storage()?;
    verify_handle(&path, &f)?;
    let mut bytes = Vec::with_capacity(m.len() as usize);
    f.take(MAX_BYTES + 1).read_to_end(&mut bytes).storage()?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(ec::STORAGE_FAILED);
    }
    let disk: Disk = serde_json::from_slice(&bytes).storage()?;
    if disk.format != FORMAT || disk.schema_version != 1 || !(1..=MAX_REV).contains(&disk.revision)
    {
        return Err(ec::STORAGE_FAILED);
    }
    Ok(Selection {
        revision: disk.revision,
        provider: disk.provider,
    })
}
fn check_layout(root: &Path) -> Result<()> {
    let state = file_meta(&root.join(STATE))?;
    let path = root.join(LOCK);
    if let Some(lock) = file_meta(&path)? {
        // An incomplete first publication (or missing state after a prior Save)
        // is not equivalent to never selecting a provider. Fail closed.
        if state.is_none() || lock.len() != 0 {
            return Err(ec::STORAGE_FAILED);
        }
        let f = options().open(&path).storage()?;
        verify_handle(&path, &f)?;
    } else if state.is_some() {
        return Err(ec::STORAGE_FAILED);
    }
    Ok(())
}
fn writer_lock(root: &Path) -> Result<(File, bool)> {
    writer_lock_at(root, LOCK)
}
fn writer_lock_at(root: &Path, name: &str) -> Result<(File, bool)> {
    let path = root.join(name);
    let _ = file_meta(&path)?;
    let (f, created) = match options().write(true).create_new(true).open(&path) {
        Ok(f) => (f, true),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {
            (options().write(true).open(&path).storage()?, false)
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
    Ok((f, created))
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
    change: Option<P4WeatherProviderChange>,
    guard: impl Fn() -> Result<()>,
) -> Result<Selection> {
    guard()?;
    checked_root(root)?;
    check_layout(root)?;
    let Some(c) = change else {
        let selected = read(root)?;
        guard()?;
        return Ok(selected);
    };
    if c.expected_revision >= MAX_REV {
        return Err(ec::INPUT_INVALID);
    }
    // A stale initial expected revision must never create an incomplete marker.
    if read(root)?.revision != c.expected_revision {
        return Err(ec::RECORD_REVISION_CONFLICT);
    }
    let (serial, initial_lock) = writer_lock(root)?;
    let result = (|| {
        let before = read(root)?;
        if before.revision != c.expected_revision {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        // Even reselecting the same source retires outstanding approvals.
        let next = Selection {
            provider: c.provider,
            revision: before.revision + 1,
        };
        let bytes = serde_json::to_vec(&Disk {
            format: FORMAT.into(),
            schema_version: 1,
            revision: next.revision,
            provider: next.provider,
        })
        .storage()?;
        let temp = root.join(format!(".p4-weather-provider-{}.tmp", crate::id()?));
        let mut f = options()
            .write(true)
            .create_new(true)
            .open(&temp)
            .storage()?;
        let publication = (|| {
            verify_handle(&temp, &f)?;
            f.write_all(&bytes).storage()?;
            f.sync_all().storage()?;
            checked_root(root)?;
            if read(root)? != before {
                return Err(ec::RECORD_REVISION_CONFLICT);
            }
            verify_handle(&root.join(LOCK), &serial)?;
            verify_handle(&temp, &f)?;
            guard()?;
            publish(&temp, &root.join(STATE))?;
            guard()?;
            Ok(next)
        })();
        if publication.is_err() && verify_handle(&temp, &f).is_ok() {
            let _ = fs::remove_file(temp);
        }
        publication
    })();
    // Only retire the empty marker created by this very attempt on an uncommitted
    // initial selection. A durable publication (even withheld after lock) must remain.
    // Any contender with a handle to this now-removed marker fails its own handle check.
    if result.is_err()
        && initial_lock
        && matches!(file_meta(&root.join(STATE)), Ok(None))
        && verify_handle(&root.join(LOCK), &serial).is_ok()
    {
        let _ = fs::remove_file(root.join(LOCK));
    }
    result
}
#[cfg(test)]
mod tests;

#[allow(dead_code)]
pub(crate) mod quota;

#[cfg(any(test,all(windows,debug_assertions,feature="p4-w12-history-candidate")))]
pub(crate) fn history_revision(root:&Path,guard:impl Fn()->Result<()>)->Result<u64>{
    let s=sync(root,None,guard)?;
    if s.provider!=Provider::OpenMeteo{return Err(ec::AI_PERMISSION_DENIED)}
    Ok(s.revision)
}
