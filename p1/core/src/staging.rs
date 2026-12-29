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

    pub fn recover(&self, vault: &Vault, account: Option<&Connection>,gate:impl Fn()->Result<()>) -> Result<()> {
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
                    #[cfg(all(test, feature = "sport-workbench-candidate"))]
                    if vault.sport_fixture_enabled() && accounts::sport_member::recover(vault,db,&path,&dest,&key,name,&gate)? {continue;}
                    if w12_copy::registered(db,&path,&key,name,&gate).is_err(){continue;}
                    if let Ok(check) = open(&path, &key, false, true) {
                        if verify(&check).is_ok()
                            && private_space::snapshot_any(&check).is_ok()
                            && alerts::load(&check, None).is_ok_and(|a| !a.enabled)
                        {
                            drop(check);
                            if w12_copy::registered(db,&path,&key,name,&gate).is_ok(){gate()?;let _ = publish(&path, &dest);}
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

// Export scratch stays in the explicitly authorized plaintext output directory.
// The reserved name + synced ownership marker make post-crash cleanup bounded:
// no filename guessing, no recursive directory removal, no legacy .partial scan.
const EXPORT_STAGE_PREFIX:&str=".hd-export-";
const EXPORT_STAGE_SUFFIX:&str=".pending";
const EXPORT_MARKER:&str="owner";
const EXPORT_PART:&str="output.partial";
fn export_marker(id:&str)->String {format!("HealthDesk-export-stage-v1\n{id}\n")}
fn plain_export_metadata(meta:&fs::Metadata, directory:bool)->bool {
    #[cfg(windows)]
    {use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {return false;}
    }
    if directory {meta.is_dir()} else {meta.is_file()}
}


pub(super) struct PlaintextStage {
    dir:PathBuf,
    part:PathBuf,
    owner:Option<fs::File>,
}
impl PlaintextStage {
    pub(super) fn new(dir:&Path,export_id:&str)->Result<(Self,fs::File)> {
        use std::io::Write;
        if !is_id(export_id)||!plain_export_metadata(&fs::symlink_metadata(dir).storage()?,true){return Err(ec::INPUT_INVALID);}
        let dir=dir.join(format!("{EXPORT_STAGE_PREFIX}{export_id}{EXPORT_STAGE_SUFFIX}"));
        fs::create_dir(&dir).storage()?;
        let mut stage=Self{part:dir.join(EXPORT_PART),dir,owner:None};
        let mut owner=fs::OpenOptions::new().read(true).write(true).create_new(true)
            .open(stage.dir.join(EXPORT_MARKER)).storage()?;
        owner.try_lock().storage()?;
        owner.write_all(export_marker(export_id).as_bytes()).storage()?;
        owner.sync_all().storage()?;
        stage.owner=Some(owner);
        let file=fs::OpenOptions::new().write(true).create_new(true).open(&stage.part).storage()?;
        Ok((stage,file))
    }
    pub(super) fn path(&self)->&Path {&self.part}
    pub(super) fn finish(self,target:&Path)->Result<()> {
        if self.dir.parent()!=target.parent()
            ||!plain_export_metadata(&fs::symlink_metadata(&self.dir).storage()?,true)
            ||!plain_export_metadata(&fs::symlink_metadata(&self.part).storage()?,false){
            return Err(ec::INPUT_INVALID);
        }
        publish(&self.part,target)
    }
}
impl Drop for PlaintextStage {
    fn drop(&mut self){
        // Writer must be closed by its owner before the stage is dropped.
        let ours=fs::symlink_metadata(&self.dir).is_ok_and(|m|plain_export_metadata(&m,true));
        if ours{let _=fs::remove_file(&self.part);}
        drop(self.owner.take());
        if ours {
            let _=fs::remove_file(self.dir.join(EXPORT_MARKER));
            let _=fs::remove_dir(&self.dir);
        }
    }
}

pub(super) fn recover_plaintext_stages(dir:&Path)->Result<()> {
    use std::io::Read;
    if !plain_export_metadata(&fs::symlink_metadata(dir).storage()?,true){return Err(ec::STORAGE_FAILED);}
    for entry in fs::read_dir(dir).storage()? {
        let entry=entry.storage()?;
        if !plain_export_metadata(&fs::symlink_metadata(entry.path()).storage()?,true){continue;}
        let name=entry.file_name();
        let Some(id)=name.to_str().and_then(|s|s.strip_prefix(EXPORT_STAGE_PREFIX))
            .and_then(|s|s.strip_suffix(EXPORT_STAGE_SUFFIX)).filter(|s|is_id(s)) else{continue;};
        let folder=entry.path();
        let marker=folder.join(EXPORT_MARKER);
        let part=folder.join(EXPORT_PART);
        // Never follow symlinks or delete an unrelated directory, even with a
        // reserved-looking name. Only a full marker written by new code qualifies.
        let expected=export_marker(id);
        let Ok(meta)=fs::symlink_metadata(&marker) else{continue;};
        if !plain_export_metadata(&meta,false)||meta.len()!=expected.len() as u64{continue;}
        let Ok(owner)=fs::OpenOptions::new().read(true).write(true).open(&marker) else{continue;};
        if owner.try_lock().is_err(){continue;} // another authorized writer still owns it
        let mut content=String::new();
        if (&owner).take(expected.len() as u64+1).read_to_string(&mut content).is_err()||content!=expected{continue;}
        let safe=fs::read_dir(&folder).storage()?.all(|e|e.is_ok_and(|e|{
            let n=e.file_name();
            (n==EXPORT_MARKER||n==EXPORT_PART)&&fs::symlink_metadata(e.path()).is_ok_and(|m|plain_export_metadata(&m,false))
        }));
        if !safe{continue;}
        if part.try_exists().storage()?{fs::remove_file(&part).storage()?;}
        drop(owner);
        fs::remove_file(&marker).storage()?;
        fs::remove_dir(folder).storage()?;
    }
    Ok(())
}
#[cfg(test)]
mod export_stage_tests {
    use super::*;
    #[test]
    fn export_recovery_removes_only_marked_abandoned_stages()->Result<()> {
        let root=std::env::temp_dir().join(format!("hd-export-scratch-{}",id()?));
        fs::create_dir(&root).storage()?;
        let result=(||{
            let live_id=id()?;let (live,file)=PlaintextStage::new(&root,&live_id)?;
            let abandoned_id=id()?;
            let abandoned=root.join(format!("{EXPORT_STAGE_PREFIX}{abandoned_id}{EXPORT_STAGE_SUFFIX}"));
            fs::create_dir(&abandoned).storage()?;
            fs::write(abandoned.join(EXPORT_MARKER),export_marker(&abandoned_id)).storage()?;
            fs::write(abandoned.join(EXPORT_PART),b"synthetic partial").storage()?;
            let unrelated=root.join(format!("{EXPORT_STAGE_PREFIX}{}{EXPORT_STAGE_SUFFIX}",id()?));
            fs::create_dir(&unrelated).storage()?;
            fs::write(unrelated.join(EXPORT_MARKER),b"other owner").storage()?;
            fs::write(unrelated.join(EXPORT_PART),b"unrelated").storage()?;
            fs::write(root.join("legacy.partial"),b"unrelated legacy").storage()?;
            #[cfg(unix)]
            let linked={
                use std::os::unix::fs::symlink;
                let key=id()?;
                let outside=root.join("unrelated-target");
                fs::create_dir(&outside).storage()?;
                fs::write(outside.join(EXPORT_MARKER),export_marker(&key)).storage()?;
                fs::write(outside.join(EXPORT_PART),b"not an export stage").storage()?;
                symlink(&outside,root.join(format!("{EXPORT_STAGE_PREFIX}{key}{EXPORT_STAGE_SUFFIX}"))).storage()?;
                outside
            };
            recover_plaintext_stages(&root)?;
            #[cfg(unix)]
            assert_eq!(fs::read(linked.join(EXPORT_PART)).storage()?,b"not an export stage");
            assert!(!abandoned.exists());
            assert!(live.path().exists());assert!(unrelated.exists());assert!(root.join("legacy.partial").exists());
            drop(file);drop(live);
            Ok(())
        })();
        let _=fs::remove_dir_all(root);
        result
    }

    #[test]
    fn export_stage_worker() -> Result<()> {
        use std::io::Write;
        let Some(root)=std::env::var_os("HD_SYNTHETIC_EXPORT_CRASH_ROOT") else{return Ok(());};
        let Some(key)=std::env::var_os("HD_SYNTHETIC_EXPORT_CRASH_ID") else{return Err(ec::INPUT_INVALID);};
        let root=PathBuf::from(root);
        let id=key.to_str().ok_or(ec::INPUT_INVALID)?;
        let (_stage,mut file)=PlaintextStage::new(&root,id)?;
        file.write_all(b"synthetic hard-stop partial").storage()?;
        file.sync_all().storage()?;
        // Terminate without Drop, exactly as a hard process stop.
        std::process::exit(93);
    }

    #[test]
    fn export_partial_after_process_exit_is_recovered() -> Result<()> {
        let root=std::env::temp_dir().join(format!("hd-export-crash-{}",id()?));
        fs::create_dir(&root).storage()?;
        let result=(||{
            let key=id()?;
            let status=std::process::Command::new(std::env::current_exe().storage()?)
                .arg("--exact").arg("staging::export_stage_tests::export_stage_worker")
                .env("HD_SYNTHETIC_EXPORT_CRASH_ROOT",&root)
                .env("HD_SYNTHETIC_EXPORT_CRASH_ID",&key).status().storage()?;
            assert_eq!(status.code(),Some(93));
            let pending=root.join(format!("{EXPORT_STAGE_PREFIX}{key}{EXPORT_STAGE_SUFFIX}"));
            assert_eq!(fs::read(pending.join(EXPORT_PART)).storage()?,b"synthetic hard-stop partial");
            recover_plaintext_stages(&root)?;
            assert!(!pending.exists());
            Ok(())
        })();
        let _=fs::remove_dir_all(root);
        result
    }

}
