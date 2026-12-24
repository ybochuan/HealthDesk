//! Native, root-local installation identity. No account backup or IPC includes it.
use crate::{error_codes as ec, Result};
use std::{
    fs,
    io::{Read, Write},
    path::Path,
};

const ID_FILE: &str = "network-installation-v1";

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

/// No create, repair, fallback or credential access during a local status read.
pub(crate) fn read(root: &Path) -> Result<Option<u128>> {
    let parent = fs::symlink_metadata(root).map_err(|_| ec::STORAGE_FAILED)?;
    if !crate::regular_path(&parent, true) {
        return Err(ec::STORAGE_FAILED);
    }
    let path = root.join(ID_FILE);
    let meta = match fs::symlink_metadata(&path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(ec::STORAGE_FAILED),
    };
    if !crate::regular_path(&meta, false) || meta.len() != 32 {
        return Err(ec::STORAGE_FAILED);
    }
    let file = fs::File::open(&path).map_err(|_| ec::STORAGE_FAILED)?;
    if !crate::regular_path(&file.metadata().map_err(|_| ec::STORAGE_FAILED)?, false) {
        return Err(ec::STORAGE_FAILED);
    }
    let mut bytes = Vec::with_capacity(33);
    file.take(33)
        .read_to_end(&mut bytes)
        .map_err(|_| ec::STORAGE_FAILED)?;
    parse(&bytes).map(Some)
}

/// Called only during a guarded explicit configuration save or explicit model-test setup, under the normal root lease.
/// An interrupted or corrupt identity is rejected rather than silently replaced.
pub(crate) fn initialize(root: &Path) -> Result<u128> {
    if let Some(id) = read(root)? {
        return Ok(id);
    }
    let metadata = fs::symlink_metadata(root).map_err(|_| ec::STORAGE_FAILED)?;
    if !crate::regular_path(&metadata, true) {
        return Err(ec::STORAGE_FAILED);
    }
    let text = crate::id()?;
    let value = parse(text.as_bytes())?;
    let path = root.join(ID_FILE);
    let file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&path);
    let mut file = match file {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            return read(root)?.ok_or(ec::STORAGE_FAILED)
        }
        Err(_) => return Err(ec::STORAGE_FAILED),
    };
    file.write_all(text.as_bytes())
        .map_err(|_| ec::STORAGE_FAILED)?;
    file.sync_all().map_err(|_| ec::STORAGE_FAILED)?;
    #[cfg(unix)]
    fs::File::open(root)
        .and_then(|f| f.sync_all())
        .map_err(|_| ec::STORAGE_FAILED)?;
    Ok(value)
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
