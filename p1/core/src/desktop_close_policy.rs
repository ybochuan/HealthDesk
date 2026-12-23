//! Device-only opt-in. Never overrides the reminder lock/close rules or the explicit tray quit.
use super::*;
use std::io::Write;
use std::sync::{Mutex,atomic::{AtomicBool,Ordering}};
const MARKER:&str="workspace-close-to-tray-v1";
const MAGIC:&[u8]=b"HealthDesk close to tray v1\n";

#[derive(Clone,Copy,Debug,Eq,PartialEq,Deserialize,Serialize)]
#[serde(rename_all="camelCase")]
pub enum CloseMode{Automatic,AlwaysTray}

pub struct DesktopClosePolicy {
    marker:PathBuf,
    always:AtomicBool,
    serial:Mutex<()>,
}
impl DesktopClosePolicy {
    pub fn new(root:&Path)->Self {
        let store=Self{marker:root.join(MARKER),always:AtomicBool::new(false),serial:Mutex::new(())};
        let _=store.read();
        store
    }
    fn mode(&self)->Result<CloseMode>{
        let m=match fs::symlink_metadata(&self.marker){
            Ok(m)=>m,
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>return Ok(CloseMode::Automatic),
            Err(_)=>return Err(error_codes::STORAGE_FAILED),
        };
        if !regular_path(&m,false)||m.len()!=MAGIC.len() as u64
            ||fs::read(&self.marker).storage()?.as_slice()!=MAGIC {return Err(error_codes::STORAGE_FAILED);}
        Ok(CloseMode::AlwaysTray)
    }
    pub fn read(&self)->Result<CloseMode>{
        let _guard=self.serial.lock().map_err(|_|error_codes::STORAGE_FAILED)?;
        let mode=self.mode()?;
        self.always.store(mode==CloseMode::AlwaysTray,Ordering::SeqCst);
        Ok(mode)
    }
    pub fn save(&self,mode:CloseMode)->Result<CloseMode>{
        let _guard=self.serial.lock().map_err(|_|error_codes::STORAGE_FAILED)?;
        let before=self.mode()?;
        if before!=mode{
            if mode==CloseMode::AlwaysTray{
                let mut f=fs::OpenOptions::new().write(true).create_new(true).open(&self.marker).storage()?;
                let result=f.write_all(MAGIC).and_then(|_|f.sync_all()).storage();
                drop(f);
                if let Err(e)=result{let _=fs::remove_file(&self.marker);return Err(e);}
            }else{fs::remove_file(&self.marker).storage()?;}
        }
        let actual=self.mode()?;
        self.always.store(actual==CloseMode::AlwaysTray,Ordering::SeqCst);
        if actual!=mode{return Err(error_codes::STORAGE_FAILED);}
        Ok(actual)
    }
    pub fn should_hide(&self,reminders_enabled:bool)->bool{
        reminders_enabled||self.always.load(Ordering::SeqCst)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn marker_roundtrip_does_not_weaken_reminder_lock_policy()->Result<()> {
        let root=std::env::temp_dir().join(format!("hd-close-policy-{}",crate::id()?));
        fs::create_dir_all(&root).storage()?;
        let result=(||{
            let store=DesktopClosePolicy::new(&root);
            assert_eq!(store.read()?,CloseMode::Automatic);
            assert!(!store.should_hide(false));assert!(store.should_hide(true));
            store.save(CloseMode::AlwaysTray)?;
            assert!(store.should_hide(false));assert!(store.should_hide(true));
            let reopened=DesktopClosePolicy::new(&root);
            assert_eq!(reopened.read()?,CloseMode::AlwaysTray);
            reopened.save(CloseMode::Automatic)?;
            assert!(!DesktopClosePolicy::new(&root).should_hide(false));
            fs::write(root.join(MARKER),b"foreign").storage()?;
            let foreign=DesktopClosePolicy::new(&root);
            assert!(foreign.read().is_err());assert!(foreign.save(CloseMode::Automatic).is_err());
            assert_eq!(fs::read(root.join(MARKER)).storage()?,b"foreign");
            assert!(foreign.should_hide(true));
            Ok(())
        })();
        let _=fs::remove_dir_all(root);result
    }
}
