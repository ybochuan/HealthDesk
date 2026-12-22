// One writer per vault. A crashed process releases the OS lock without running Drop.
// Only files in our private work directory with a generated name are candidates.
use super::*;
use crate::error_codes as ec;

pub(super) struct Writer {
    dir: PathBuf,
    _lock: fs::File,
}

fn remove_stage(path: &Path) {
    for suffix in ["-journal", "-wal", "-shm", ""] {
        let mut name = path.as_os_str().to_owned();
        name.push(suffix);
        let _ = fs::remove_file(name);
    }
}

impl Writer {
    pub fn acquire(vault: &Vault) -> Result<Self> {
        let dir = vault.root.join(".staging");
        fs::create_dir_all(&dir).storage()?;
        if !fs::symlink_metadata(&dir).storage()?.is_dir() {
            return Err(ec::STORAGE_FAILED);
        }
        let lock = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(dir.join("writer.lock"))
            .storage()?;
        lock.try_lock().storage()?;
        Ok(Self { dir, _lock: lock })
    }

    pub fn recover(&self, vault: &Vault, account: Option<&Connection>) -> Result<()> {
        use rusqlite::OptionalExtension;
        for item in fs::read_dir(&self.dir).storage()? {
            let item = item.storage()?;
            if !item.file_type().storage()?.is_file() {
                continue;
            }
            let path = item.path();
            let Some(name) = path
                .file_stem()
                .and_then(|s| s.to_str())
                .filter(|n| is_id(n))
            else {
                continue;
            };
            match path.extension().and_then(|s| s.to_str()) {
                Some("copy") => remove_stage(&path),
                Some("member") => {
                    let Some(db) = account else { continue };
                    let key: Option<String> = db
                        .query_row("SELECT secret FROM members WHERE id=?", [name], |r| {
                            r.get(0)
                        })
                        .optional()
                        .storage()?;
                    let Some(key) = key else {
                        remove_stage(&path);
                        continue;
                    };
                    let dest = vault.path(name, false)?;
                    // Never overwrite a published profile. A previous link may already exist.
                    if dest.try_exists().storage()? {
                        continue;
                    }
                    // Keep an unreadable registered copy for retry. Do not expose it
                    // or block access to other profiles when a move cannot finish.
                    if let Ok(check) = open(&path, &key, false, true) {
                        if verify(&check).is_ok()
                            && private_space::snapshot_any(&check).is_ok()
                            && alerts::load(&check, None).is_ok_and(|a| !a.enabled)
                        {
                            drop(check);
                            let _ = publish(&path, &dest);
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    pub fn stage(&self, name: &str, member: bool) -> Result<Stage<'_>> {
        if !is_id(name) {
            return Err(ec::INPUT_INVALID);
        }
        let path = self
            .dir
            .join(name)
            .with_extension(if member { "member" } else { "copy" });
        if path.try_exists().storage()? {
            return Err(ec::FILE_ALREADY_EXISTS);
        }
        Ok(Stage {
            path,
            discard: true,
            _writer: self,
        })
    }
}

pub(super) struct Stage<'a> {
    pub path: PathBuf,
    discard: bool,
    _writer: &'a Writer,
}
impl Stage<'_> {
    pub fn sync(&self) -> Result<()> {
        fs::OpenOptions::new()
            .write(true)
            .open(&self.path)
            .storage()?
            .sync_all()
            .storage()
    }
    // Once the member row is durable, the file must survive even a failed move.
    pub fn registered(&mut self) {
        self.discard = false
    }
    pub fn finish(mut self, dest: &Path) -> Result<()> {
        publish(&self.path, dest)?;
        self.discard = false;
        Ok(())
    }
}
impl Drop for Stage<'_> {
    fn drop(&mut self) {
        if self.discard {
            remove_stage(&self.path)
        }
    }
}

// Same-volume publication, without the replace-existing flag.
#[cfg(windows)]
pub(super) fn publish(path: &Path, dest: &Path) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_WRITE_THROUGH};
    let wide = |p: &Path| {
        p.as_os_str()
            .encode_wide()
            .chain(Some(0))
            .collect::<Vec<_>>()
    };
    let src = wide(&fs::canonicalize(path).storage()?);
    let parent = fs::canonicalize(dest.parent().ok_or(ec::STORAGE_FAILED)?).storage()?;
    let dst = wide(&parent.join(dest.file_name().ok_or(ec::STORAGE_FAILED)?));
    // Both nul-terminated buffers live across this synchronous call.
    if unsafe { MoveFileExW(src.as_ptr(), dst.as_ptr(), MOVEFILE_WRITE_THROUGH) } == 0 {
        return Err(if dest.exists() {
            ec::FILE_ALREADY_EXISTS
        } else {
            ec::STORAGE_FAILED
        });
    }
    Ok(())
}
#[cfg(not(windows))]
pub(super) fn publish(path: &Path, dest: &Path) -> Result<()> {
    fs::hard_link(path, dest).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            ec::FILE_ALREADY_EXISTS
        } else {
            ec::STORAGE_FAILED
        }
    })?;
    let _ = fs::remove_file(path);
    Ok(())
}
