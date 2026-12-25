//! Native, root-local installation identity. No account backup or IPC includes it.
//! Commercial weather activation is an irreversible, installation-wide claim. It
//! never changes the 128-bit identity used by existing account credential scopes.
use crate::{error_codes as ec, Result, Storage};
use std::{
    fs::{self, File, OpenOptions},
    io::{ErrorKind, Read, Write},
    path::Path,
};
const ID_FILE: &str = "network-installation-v1";
// Independent of all quota files. Exclusive creation is a permanent one-time claim
// barrier, never removed on error or when resetting any user-facing preferences.
const COMMERCIAL_CLAIM: &str = "network-installation-commercial-v1.lock";
const V2: &str = "HDNET2:weather-claimed:";
const CLAIM: &str = "HDNET-commercial-claim-v1:";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Record {
    id: u128,
    claimed: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CommercialWeather {
    NoInstallation,
    NeverActivated(u128),
    Claimed(u128),
}

fn parse(bytes: &[u8]) -> Result<u128> {
    if bytes.len() != 32
        || !bytes
            .iter()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(c))
    {
        return Err(ec::STORAGE_FAILED);
    }
    let text = std::str::from_utf8(bytes).map_err(|_| ec::STORAGE_FAILED)?;
    let value = u128::from_str_radix(text, 16).map_err(|_| ec::STORAGE_FAILED)?;
    if value == 0 {
        return Err(ec::STORAGE_FAILED);
    }
    Ok(value)
}

fn record(bytes: &[u8]) -> Result<Record> {
    if let Some(id) = bytes.strip_prefix(V2.as_bytes()) {
        Ok(Record {
            id: parse(id)?,
            claimed: true,
        })
    } else {
        Ok(Record {
            id: parse(bytes)?,
            claimed: false,
        })
    }
}
fn claim_text(id: u128) -> String {
    format!("{CLAIM}{id:032x}")
}
fn read_checked(path: &Path, max: u64) -> Result<Option<Vec<u8>>> {
    let Some(meta) = file_meta(path)? else {
        return Ok(None);
    };
    if meta.len() == 0 || meta.len() > max {
        return Err(ec::STORAGE_FAILED);
    }
    let f = options().open(path).storage()?;
    verify_handle(path, &f)?;
    let mut content = vec![];
    f.take(max + 1).read_to_end(&mut content).storage()?;
    if content.len() as u64 > max {
        return Err(ec::STORAGE_FAILED);
    }
    Ok(Some(content))
}
fn read_record(root: &Path) -> Result<Option<Record>> {
    checked_root(root)?;
    read_checked(&root.join(ID_FILE), (V2.len() + 32) as u64)?
        .map(|b| record(&b))
        .transpose()
}

/// Offline identity reads preserve the old value with either valid identity version.
/// A surviving commercial claim marker also prevents re-creating a missing identity.
pub(crate) fn read(root: &Path) -> Result<Option<u128>> {
    let value = read_record(root)?;
    if value.is_none() && file_meta(&root.join(COMMERCIAL_CLAIM))?.is_some() {
        return Err(ec::STORAGE_FAILED);
    }
    Ok(value.map(|v| v.id))
}
/// Unlike general credential identity reads, this requires complete, mutually
/// consistent commercial state. Interrupted activation blocks weather even if an
/// unrelated existing credential can still resolve its unchanged legacy identity.
pub(crate) fn commercial_weather(root: &Path) -> Result<CommercialWeather> {
    let r = read_record(root)?;
    let claim = read_checked(&root.join(COMMERCIAL_CLAIM), (CLAIM.len() + 32) as u64)?;
    match (r, claim) {
        (None, None) => Ok(CommercialWeather::NoInstallation),
        (Some(Record { id, claimed: false }), None) => Ok(CommercialWeather::NeverActivated(id)),
        (Some(Record { id, claimed: true }), Some(c)) if c == claim_text(id).as_bytes() => {
            Ok(CommercialWeather::Claimed(id))
        }
        _ => Err(ec::STORAGE_FAILED),
    }
}

/// Called only under the normal root lease for an explicit native configuration save.
/// A new ID cannot be created while an earlier commercial claim survives.
pub(crate) fn initialize(root: &Path) -> Result<u128> {
    if let Some(id) = read(root)? {
        return Ok(id);
    }
    checked_root(root)?;
    let text = crate::id()?;
    let value = parse(text.as_bytes())?;
    let path = root.join(ID_FILE);
    let mut f = match options().create_new(true).write(true).open(&path) {
        Ok(f) => f,
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {
            return read(root)?.ok_or(ec::STORAGE_FAILED)
        }
        Err(_) => return Err(ec::STORAGE_FAILED),
    };
    verify_handle(&path, &f)?;
    f.write_all(text.as_bytes()).storage()?;
    f.sync_all().storage()?;
    #[cfg(unix)]
    File::open(root).and_then(|f| f.sync_all()).storage()?;
    Ok(value)
}

/// Only the explicitly authorized native quota activation owner may call this.
/// The dedicated create_new barrier wins across processes; it and the upgraded ID
/// are never undone, even when a guard expires or later quota provisioning fails.
/// Not callable as part of a normal credential save, status read, or request.
pub(crate) fn claim_commercial_weather(
    root: &Path,
    guard: impl Fn() -> Result<()>,
) -> Result<u128> {
    guard()?;
    let CommercialWeather::NeverActivated(id) = commercial_weather(root)? else {
        return Err(ec::OPERATION_CONFLICT);
    };
    let claim_path = root.join(COMMERCIAL_CLAIM);
    let mut serial = options()
        .write(true)
        .create_new(true)
        .open(&claim_path)
        .storage()?;
    verify_handle(&claim_path, &serial)?;
    let text = claim_text(id);
    serial.write_all(text.as_bytes()).storage()?;
    serial.sync_all().storage()?;
    #[cfg(unix)]
    File::open(root).and_then(|f| f.sync_all()).storage()?;
    // A guard failure now leaves an intentionally incomplete, non-repairable activation.
    guard()?;
    let temp = root.join(format!(
        ".network-installation-weather-{}.tmp",
        crate::id()?
    ));
    let mut f = options()
        .write(true)
        .create_new(true)
        .open(&temp)
        .storage()?;
    let result = (|| {
        verify_handle(&temp, &f)?;
        f.write_all(format!("{V2}{id:032x}").as_bytes()).storage()?;
        f.sync_all().storage()?;
        checked_root(root)?;
        if read_record(root)? != Some(Record { id, claimed: false })
            || read_checked(&claim_path, (CLAIM.len() + 32) as u64)?.as_deref()
                != Some(text.as_bytes())
        {
            return Err(ec::STORAGE_FAILED);
        }
        verify_handle(&claim_path, &serial)?;
        verify_handle(&temp, &f)?;
        guard()?;
        publish(&temp, &root.join(ID_FILE))?;
        if commercial_weather(root)? != CommercialWeather::Claimed(id) {
            return Err(ec::STORAGE_FAILED);
        }
        guard()?;
        Ok(id)
    })();
    if result.is_err() && verify_handle(&temp, &f).is_ok() {
        let _ = fs::remove_file(temp);
    }
    result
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    fn folder() -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("hd-installation-{}", crate::id().unwrap()));
        fs::create_dir(&path).unwrap();
        path
    }
    #[test]
    fn read_is_offline_readonly_and_initialization_stays_identical() {
        let p = folder();
        assert_eq!(read(&p).unwrap(), None);
        assert_eq!(fs::read_dir(&p).unwrap().count(), 0);
        let one = initialize(&p).unwrap();
        assert_ne!(one, 0);
        assert_eq!(read(&p).unwrap(), Some(one));
        assert_eq!(initialize(&p).unwrap(), one);
        fs::remove_dir_all(p).unwrap();
    }
    #[test]
    fn invalid_identity_is_rejected_not_replaced() {
        let p = folder();
        let file = p.join("network-installation-v1");
        fs::write(&file, b"invalid").unwrap();
        assert!(read(&p).is_err());
        assert!(initialize(&p).is_err());
        assert_eq!(fs::read(&file).unwrap(), b"invalid");
        fs::remove_dir_all(p).unwrap();
    }
    #[cfg(unix)]
    #[test]
    fn symlink_is_rejected_without_reading_or_writing_target() {
        let p = folder();
        let target = p.join("target");
        fs::write(&target, b"1234567890abcdef1234567890abcdef").unwrap();
        std::os::unix::fs::symlink(&target, p.join("network-installation-v1")).unwrap();
        assert!(read(&p).is_err());
        assert!(initialize(&p).is_err());
        assert_eq!(
            fs::read(&target).unwrap(),
            b"1234567890abcdef1234567890abcdef"
        );
        fs::remove_dir_all(p).unwrap();
    }
}

#[cfg(test)]
mod commercial_tests {
    use super::*;
    fn temp() -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("hd-install-weather-{}", crate::id().unwrap()));
        fs::create_dir(&p).unwrap();
        p
    }
    #[test]
    fn legacy_and_claimed_identity_are_same_and_missing_identity_cannot_reinitialize() {
        let p = temp();
        let old = initialize(&p).unwrap();
        assert_eq!(
            commercial_weather(&p).unwrap(),
            CommercialWeather::NeverActivated(old)
        );
        assert_eq!(claim_commercial_weather(&p, || Ok(())).unwrap(), old);
        assert_eq!(read(&p).unwrap(), Some(old));
        assert_eq!(initialize(&p).unwrap(), old);
        assert_eq!(
            commercial_weather(&p).unwrap(),
            CommercialWeather::Claimed(old)
        );
        assert!(claim_commercial_weather(&p, || Ok(())).is_err());
        fs::remove_file(p.join(ID_FILE)).unwrap();
        assert!(read(&p).is_err());
        assert!(initialize(&p).is_err());
        assert!(!p.join(ID_FILE).exists());
        fs::remove_dir_all(p).unwrap();
    }
    #[test]
    fn malformed_versions_and_id_mismatch_are_not_commercial_claims() {
        let p = temp();
        let id = initialize(&p).unwrap();
        claim_commercial_weather(&p, || Ok(())).unwrap();
        let path = p.join(ID_FILE);
        let raw = fs::read(&path).unwrap();
        fs::write(&path, format!("{V2}{id:032x}\n")).unwrap();
        assert!(read(&p).is_err());
        fs::write(&path, &raw).unwrap();
        fs::write(p.join(COMMERCIAL_CLAIM), claim_text(id + 1)).unwrap();
        assert!(commercial_weather(&p).is_err());
        assert_eq!(read(&p).unwrap(), Some(id)); // Never silently change an unrelated credential key.
        fs::remove_dir_all(p).unwrap();
    }
}
