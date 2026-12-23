//! Read-only support summaries. Never walk arbitrary paths or inspect private module metadata.
use super::*;
use crate::error_codes as ec;
use std::time::{SystemTime,UNIX_EPOCH};
#[derive(Clone,Copy,Debug,Deserialize,Serialize,PartialEq,Eq)]
#[serde(rename_all="camelCase")]
pub enum BackupKind {Member,Family,Cabinet}
impl BackupKind{
    pub(crate) fn location(self)->(&'static str,&'static str){match self{
        Self::Member=>("backups","hdb"),
        Self::Family=>("family-backups","hdfamily"),
        Self::Cabinet=>("household-cabinet-backups","hdcab"),
    }}
}
#[derive(Default,Debug,Serialize)]
#[serde(rename_all="camelCase")]
pub struct BackupUsage {pub bytes:u64,pub count:u64,pub latest_ms:Option<u64>}
#[derive(Debug,Serialize)]
#[serde(rename_all="camelCase")]
pub struct StorageUsage{
    pub archive_bytes:u64,pub member_backups:BackupUsage,pub family_backups:BackupUsage,pub cabinet_backups:BackupUsage,
}
fn metadata(path:&Path,dir:bool)->Result<Option<fs::Metadata>>{
    match fs::symlink_metadata(path){
        Ok(m) if regular_path(&m,dir)=>Ok(Some(m)),
        Ok(_)=>Err(ec::STORAGE_FAILED),
        Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(None),
        Err(_)=>Err(ec::STORAGE_FAILED),
    }
}
fn sum(a:u64,b:u64)->Result<u64>{a.checked_add(b).ok_or(ec::STORAGE_FAILED)}
fn millis(time:SystemTime)->Option<u64>{time.duration_since(UNIX_EPOCH).ok()?.as_millis().try_into().ok()}
fn files(root:&Path,dir:&str,ext:&str,g:&OperationGuard)->Result<Vec<(String,fs::Metadata)>>{
    g.check()?;
    if metadata(root,true)?.is_none(){return Err(ec::STORAGE_FAILED);}
    let path=root.join(dir);
    if metadata(&path,true)?.is_none(){return Ok(vec![]);}
    let mut out=vec![];
    for entry in fs::read_dir(path).storage()?{
        g.check()?;
        let e=entry.storage()?;
        let Some(name)=e.file_name().to_str().and_then(|n|n.strip_suffix(&format!(".{ext}"))).filter(|n|is_id(n)).map(str::to_owned) else{continue};
        // Known-format file with a reparse/symlink is an untrusted layout, not a backup.
        let Some(m)=metadata(&e.path(),false)? else{continue};
        if m.len()>0{
            if out.len()>=100_000{return Err(ec::STORAGE_FAILED);}
            out.push((name,m));
        }
    }
    g.check()?; Ok(out)
}
pub(crate) fn backup_ids(root:&Path,kind:BackupKind,g:&OperationGuard)->Result<Vec<String>>{
    let (dir,ext)=kind.location();
    let mut rows=files(root,dir,ext,g)?;
    rows.sort_by(|a,b|b.1.modified().ok().cmp(&a.1.modified().ok()).then(a.0.cmp(&b.0)));
    Ok(rows.into_iter().map(|(id,_)|id).collect())
}
pub(crate) fn backup_path(root:&Path,kind:BackupKind,id:&str,g:&OperationGuard)->Result<PathBuf>{
    if !is_id(id){return Err(ec::INPUT_INVALID);}
    if metadata(root,true)?.is_none(){return Err(ec::STORAGE_FAILED);}
    let (dir,ext)=kind.location();let folder=root.join(dir);
    if metadata(&folder,true)?.is_none(){return Err(ec::INPUT_INVALID);}
    let p=folder.join(format!("{id}.{ext}"));
    if !metadata(&p,false)?.is_some_and(|m|m.len()>0){return Err(ec::INPUT_INVALID);}
    g.check()?;Ok(p)
}
fn backup_usage(root:&Path,kind:BackupKind,g:&OperationGuard)->Result<BackupUsage>{
    let (dir,ext)=kind.location();let mut out=BackupUsage::default();
    for (_,m) in files(root,dir,ext,g)?{
        out.bytes=sum(out.bytes,m.len())?;out.count=sum(out.count,1)?;
        out.latest_ms=out.latest_ms.max(m.modified().ok().and_then(millis));
    }
    Ok(out)
}
pub(crate) fn storage(root:&Path,g:&OperationGuard)->Result<StorageUsage>{
    g.check()?;
    if metadata(root,true)?.is_none(){return Err(ec::STORAGE_FAILED);}
    let mut archive_bytes=metadata(&root.join("account.db"),false)?.ok_or(ec::STORAGE_FAILED)?.len();
    for (_,m) in files(root,"profiles","db",g)?{archive_bytes=sum(archive_bytes,m.len())?;}
    let out=StorageUsage{archive_bytes,member_backups:backup_usage(root,BackupKind::Member,g)?,family_backups:backup_usage(root,BackupKind::Family,g)?,cabinet_backups:backup_usage(root,BackupKind::Cabinet,g)?};
    g.check()?;Ok(out)
}
pub(crate) fn check_db(db:&Connection,g:&OperationGuard)->Result<()>{
    g.check()?;
    if db.query_row("PRAGMA quick_check",[],|r|r.get::<_,String>(0)).storage()? != "ok"
        || db.prepare("PRAGMA cipher_integrity_check").storage()?.exists([]).storage()? {
        return Err(ec::STORAGE_FAILED);
    }
    g.check()
}
#[derive(Clone,Debug,Deserialize,Serialize,PartialEq,Eq)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct Diagnostics {pub version:String,pub architecture:String,pub database:CheckState,pub ocr:OcrState,pub webview_version:Option<String>}
#[derive(Clone,Copy,Debug,Deserialize,Serialize,PartialEq,Eq)]
#[serde(rename_all="camelCase")]
pub enum CheckState{Passed}
#[derive(Clone,Copy,Debug,Deserialize,Serialize,PartialEq,Eq)]
#[serde(rename_all="camelCase")]
pub enum OcrState{Ready,NotLoaded}
impl Diagnostics{
    pub fn new(loaded:bool,webview:Option<String>)->Self{
        let webview_version=webview.filter(|v|v.len()<=32&&v.split('.').count()>=2&&v.split('.').all(|s|!s.is_empty()&&s.bytes().all(|b|b.is_ascii_digit())));
        Self{version:env!("CARGO_PKG_VERSION").into(),architecture:std::env::consts::ARCH.into(),database:CheckState::Passed,ocr:if loaded{OcrState::Ready}else{OcrState::NotLoaded},webview_version}
    }
}
// Only a freshly reconstructed *native* snapshot may be supplied, not arbitrary text.
// No user-controlled path, original error, record ID, or content enters the JSON.
pub fn diagnostics_folder(root:&Path)->Result<PathBuf>{
    if metadata(root,true)?.is_none(){return Err(ec::STORAGE_FAILED);}
    let dir=root.join("support-diagnostics");
    match fs::create_dir(&dir){Ok(())=>{},Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>{},Err(_)=>return Err(ec::STORAGE_FAILED)}
    if metadata(&dir,true)?.is_none(){return Err(ec::STORAGE_FAILED);}
    Ok(dir)
}
pub fn export_diagnostics(root:&Path,report:&Diagnostics,guard:impl Fn()->Result<()>)->Result<()>{
    guard()?;
    if *report!=Diagnostics::new(report.ocr==OcrState::Ready,report.webview_version.clone()){return Err(ec::INPUT_INVALID);}
    let dir=diagnostics_folder(root)?;
    let name=id()?;
    let stage=dir.join(format!(".{name}.tmp"));
    let target=dir.join(format!("healthdesk-diagnostic-{name}.json"));
    let mut f=fs::OpenOptions::new().write(true).create_new(true).open(&stage).storage()?;
    let result=(||{
        use std::io::Write;
        f.write_all(&serde_json::to_vec_pretty(report).storage()?).storage()?;
        f.sync_all().storage()?;
        drop(f);
        guard()?;
        if metadata(&dir,true)?.is_none(){return Err(ec::STORAGE_FAILED);}
        // create_new stage has an unpredictable name; publishing fails rather than overwrites existing file.
        if fs::symlink_metadata(&target).is_ok(){return Err(ec::STORAGE_FAILED);}
        fs::hard_link(&stage,&target).storage()?;
        if let Err(e)=fs::remove_file(&stage).storage(){let _=fs::remove_file(&target);return Err(e);}
        if let Err(e)=guard(){let _=fs::remove_file(&target);return Err(e);}
        Ok(())
    })();
    if result.is_err(){let _=fs::remove_file(stage);}
    result
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn support_scope_and_verified_read_only_backups()->Result<()>{
        let root=std::env::temp_dir().join(format!("healthdesk-support-{}",id()?));
        let result=(||{
            let mut a=Accounts::new(root.clone())?;
            let pass="Synthetic-Account-Pass!";
            let secret="Synthetic-Backup-Pass!";
            let family=a.authenticate("Synthetic Support",pass,true)?;
            let session=a.enter(&family.token,&family.members[0].id)?;
            a.settings_database_check(&session.token)?;
            assert!(a.settings_storage(&session.token).is_err());
            assert_eq!(a.settings_last_backup(&session.token)?,None);
            let member_id=a.backup_member_with_receipt(&session.token,secret)?;
            assert!(a.settings_last_backup(&session.token)?.is_some());
            let menu=a.leave(&session.token)?;
            assert!(a.settings_last_backup(&session.token).is_err());
            let u=a.settings_storage(&menu.token)?;
            assert!(u.archive_bytes>0);
            assert_eq!(u.member_backups.count,1);
            assert!(u.member_backups.latest_ms.is_some());
            assert_eq!(u.family_backups.count,0);
            let selected=a.settings_backup_ids(&menu.token,BackupKind::Member)?;
            assert_eq!(selected,vec![member_id.clone()]);
            assert!(a.settings_verify_backup(&menu.token,BackupKind::Member,&member_id,pass).is_err());
            a.settings_verify_backup(&menu.token,BackupKind::Member,&member_id,secret)?;
            let cabinet=a.backup_household_cabinet(&menu.token,secret)?;
            let ids=menu.members.iter().map(|m|m.id.clone()).collect();
            let family_id=a.backup_family(&menu.token,ids,secret)?;
            a.settings_verify_backup(&menu.token,BackupKind::Cabinet,&cabinet,secret)?;
            a.settings_verify_backup(&menu.token,BackupKind::Family,&family_id,secret)?;
            let u=a.settings_storage(&menu.token)?;
            assert_eq!((u.member_backups.count,u.family_backups.count,u.cabinet_backups.count),(1,1,1));
            assert!(a.settings_verify_backup(&menu.token,BackupKind::Family,"../bad",secret).is_err());
            assert!(a.settings_database_check(&session.token).is_err());
            a.logout();
            let reopened=a.authenticate("Synthetic Support",pass,false)?;
            let reopened_session=a.enter(&reopened.token,&reopened.members[0].id)?;
            assert!(a.settings_last_backup(&reopened_session.token)?.is_some());
            a.logout();
            let other=a.authenticate("Synthetic Other",pass,true)?;
            let u=a.settings_storage(&other.token)?;
            assert_eq!((u.member_backups.count,u.family_backups.count,u.cabinet_backups.count),(0,0,0));
            assert!(a.settings_verify_backup(&other.token,BackupKind::Member,&member_id,secret).is_err());
            assert!(a.settings_storage(&menu.token).is_err());
            let other_session=a.enter(&other.token,&other.members[0].id)?;
            assert_eq!(a.settings_last_backup(&other_session.token)?,None);
            Ok(())
        })();
        let _=fs::remove_dir_all(root);result
    }
    #[test]
    fn diagnostics_only_fixed_native_fields_and_export_guard()->Result<()>{
        let root=std::env::temp_dir().join(format!("healthdesk-support-{}",id()?));
        fs::create_dir(&root).storage()?;
        let report=Diagnostics::new(false,Some("145.0.1.2".into()));
        assert!(Diagnostics::new(false,Some("D:/secret".into())).webview_version.is_none());
        let result=(||{
            assert!(serde_json::from_value::<Diagnostics>(serde_json::json!({"version":"0.1.0","architecture":"x86_64","database":"passed","ocr":"notLoaded","webviewVersion":null,"token":"secret"})).is_err());
            let mut forged=report.clone();forged.version="private path".into();
            assert!(export_diagnostics(&root,&forged,||Ok(())).is_err());
            export_diagnostics(&root,&report,||Ok(()))?;
            let list:Vec<_>=fs::read_dir(root.join("support-diagnostics")).storage()?.collect();
            assert_eq!(list.len(),1);
            let path=list.into_iter().next().unwrap().storage()?.path();
            let bytes=fs::read(path).storage()?;
            assert_eq!(serde_json::from_slice::<Diagnostics>(&bytes).storage()?,report);
            assert!(export_diagnostics(&root,&report,||Err(ec::SESSION_LOCKED)).is_err());
            assert_eq!(fs::read_dir(root.join("support-diagnostics")).storage()?.count(),1);
            Ok(())
        })();
        let _=fs::remove_dir_all(root);result
    }
}
