// Synthetic accounts only. These tests call the same Accounts entry points as Tauri.
use super::*;
const PW:&str="Synthetic family owner!";
const BK:&str="Synthetic family backup!";
const TARGET:&str="Different owner password!";
struct Temp(PathBuf);
impl Drop for Temp {fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
fn setup()->Result<(Temp,Accounts,Family)>{
    let dir=Temp(std::env::temp_dir().join(format!("hd-family-test-{}",id()?)));
    let mut a=Accounts::new(dir.0.clone())?;
    let menu=a.authenticate("Family source",PW,true)?;
    Ok((dir,a,menu))
}
#[test]
fn family_menu_only_explicit_scope_and_new_locked_target()->Result<()>{
    use PrivateModule::SafetyCard;
    let (_temp,mut a,mut m)=setup()?;
    let me=m.self_member_id.clone();
    m=a.add_member(&m.token,"Chosen","child","","")?;
    let chosen=m.members[1].id.clone();
    m=a.add_member(&m.token,"Excluded","otherRole","","")?;
    m=a.change_member_state(&m.token,&chosen,1,true)?;
    let active=a.enter(&m.token,&me)?;
    assert!(a.backup_family(&active.token,vec![me.clone()],BK).is_err());
    let private="Independent private fixture!";
    let v=a.current()?;let mut alerts=v.read_alerts(&active.token)?;alerts.enabled=true;v.save_alerts(&active.token,alerts)?;
    let _key=a.current()?.create_private(&active.token,SafetyCard,private,"Synthetic private marker")?;
    m=a.leave(&active.token)?;
    assert!(a.backup_family(&m.token,vec![chosen.clone()],BK).is_err());
    assert!(a.backup_family(&m.token,vec![me.clone(),me.clone()],BK).is_err());
    let pack=a.backup_family(&m.token,vec![me.clone(),chosen.clone()],BK)?;
    assert_eq!(a.list_family_backups(&m.token)?,vec![pack.clone()]);
    assert!(a.preview_family_backup(&m.token,&pack,PW).is_err());
    let preview=a.preview_family_backup(&m.token,&pack,BK)?;
    let p=serde_json::to_value(&preview).storage()?;
    assert_eq!(p["members"].as_array().unwrap().len(),2);
    assert_eq!(p["selfSourceMemberId"],me);
    assert!(p["members"].as_array().unwrap().iter().any(|v|v["sourceMemberId"]==chosen && v["state"]=="archived"));
    assert!(!p.to_string().contains("private") && !p.to_string().contains("Excluded"));
    assert!(a.restore_family(&m.token,&pack,BK,"new family",TARGET,&"0".repeat(64)).is_err());
    assert!(a.restore_family(&m.token,&pack,BK,"Family source",TARGET,&preview.digest).is_err());
    assert!(a.restore_family(&m.token,&pack,BK,"New family",BK,&preview.digest).is_err());
    family_backup::INJECT_DISK_FULL.with(|v|v.set(true));
    let full=a.restore_family(&m.token,&pack,BK,"New family",TARGET,&preview.digest);
    family_backup::INJECT_DISK_FULL.with(|v|v.set(false));assert!(matches!(full,Err(ec::STORAGE_FAILED)));
    let receipt=a.restore_family(&m.token,&pack,BK,"New family",TARGET,&preview.digest)?;
    assert_ne!(receipt.account_id,m.account_id);
    assert_ne!(receipt.members[0].source_member_id,receipt.members[0].target_member_id);
    assert_eq!(a.list_family_backups(&m.token)?,vec![pack]);
    let restored=a.authenticate("new family",TARGET,false)?;
    assert!(restored.members.iter().all(|r|r.name!="Excluded"));
    assert!(restored.members.iter().any(|v|v.name=="Chosen" && v.state=="archived"));
    assert!(!restored.members.iter().any(|r|r.id==me ||r.id==chosen));
    let session=a.enter(&restored.token,&restored.self_member_id)?;
    assert!(!a.current()?.read_alerts(&session.token)?.enabled);
    assert!(a.current()?.private_book(&session.token,SafetyCard,PrivateCredential::Password(TARGET),None).is_err());
    let b=a.current()?.private_book(&session.token,SafetyCard,PrivateCredential::Password(private),None)?;
    assert!(serde_json::to_string(&b).storage()?.contains("Synthetic private marker"));
    Ok(())
}
fn input_path(a:&mut Accounts,m:&Family,id:&str)->Result<PathBuf>{Ok(a.family_backup_folder(&m.token)?.join(format!("{id}.hdfamily")))}
#[test]
fn family_input_bounded_exact_and_strict_inner_password()->Result<()>{
    let (_tmp,mut a,m)=setup()?;
    let pack=a.backup_family(&m.token,vec![m.self_member_id.clone()],BK)?;
    let good=input_path(&mut a,&m,&pack)?;
    let canonical=fs::read(&good).storage()?;
    for kind in ["missing-chunk","bad-inner-key","extra-table","future","changed-byte"] {
        let other=id()?;let dst=input_path(&mut a,&m,&other)?;fs::copy(&good,&dst).storage()?;
        let db=encrypted_db(&dst,BK,false,false)?;
        match kind {
          "missing-chunk"=>{db.execute("DELETE FROM family_chunk WHERE n=0",[]).storage()?;},
          "extra-table"=>{db.execute_batch("CREATE TABLE sqliteXfake(x)").storage()?;},
          "future"=>db.pragma_update(None,"user_version",2u32).storage()?,
          "changed-byte"=>{db.execute("UPDATE family_chunk SET data=zeroblob(length(data)) WHERE n=0",[]).storage()?;},
          _=>{
              // A valid outer pass + legitimately rewritten manifest is not authorization
              // to skip opening and validating the inner member archive at restore time.
              let mut value:serde_json::Value=serde_json::from_str(&db.query_row("SELECT payload FROM family_manifest",[],|r|r.get::<_,String>(0)).storage()?).storage()?;
              value["members"][0]["archive_key"]=serde_json::json!("0".repeat(64));
              let raw=value.to_string();let mut h=Sha256::new();h.update(b"HealthDesk-family-snapshot/1\0");h.update(raw.as_bytes());
              let sig=h.finalize().iter().map(|b|format!("{b:02x}")).collect::<String>();
              db.execute("UPDATE family_manifest SET payload=?, digest=?",params![raw,sig]).storage()?;
          }
        }drop(db);
        let preview=a.preview_family_backup(&m.token,&other,BK);
        if kind=="bad-inner-key"{let p=preview?;assert!(a.restore_family(&m.token,&other,BK,"Broken target",TARGET,&p.digest).is_err());}
        else{assert!(preview.is_err(),"accepted {kind}");}
        assert_eq!(fs::read(&good).storage()?,canonical);
    }
    #[cfg(unix)] {
        let other=id()?;let dst=input_path(&mut a,&m,&other)?;
        std::os::unix::fs::symlink(&good,&dst).storage()?;
        assert!(!a.list_family_backups(&m.token)?.contains(&other));
        assert!(a.preview_family_backup(&m.token,&other,BK).is_err());
    }
    assert!(a.authenticate("Broken target",TARGET,false).is_err());
    Ok(())
}
#[test]
fn family_restore_worker()->Result<()>{
    let Some(root)=std::env::var_os("HD_TEST_FAMILY_ROOT")else{return Ok(())};
    let mut a=Accounts::new(root.into())?;let m=a.authenticate("Family source",PW,false)?;
    let name=a.list_family_backups(&m.token)?.pop().ok_or(ec::INPUT_INVALID)?;
    let p=a.preview_family_backup(&m.token,&name,BK)?;
    a.restore_family(&m.token,&name,BK,"Interrupted target",TARGET,&p.digest)?;
    panic!("worker expected checkpoint")
}
#[test]
fn interrupted_family_restore_preserves_source_and_never_publishes_partial_account()->Result<()>{
    let (temp,mut a,m)=setup()?;
    let pack=a.backup_family(&m.token,vec![m.self_member_id.clone()],BK)?;
    let source=input_path(&mut a,&m,&pack)?;let bytes=fs::read(&source).storage()?;
    a.logout();
    for phase in ["member-staged","ready","published"] {
        let output=std::process::Command::new(std::env::current_exe().storage()?).args(["--exact","accounts::family_backup_tests::family_restore_worker","--nocapture"])
            .env("HD_TEST_FAMILY_ROOT",&temp.0).env("HD_TEST_FAMILY_PHASE",phase).output().storage()?;
        assert_eq!(output.status.code(),Some(87),"{phase}: {}",String::from_utf8_lossy(&output.stderr));
        let restored=a.authenticate("Interrupted target",TARGET,false);
        if phase=="published"{let r=restored?;assert_ne!(r.account_id,m.account_id);assert_eq!(r.members.len(),1);let _=a.enter(&r.token,&r.self_member_id)?;}
        else{assert!(restored.is_err());}
        let old=a.authenticate("Family source",PW,false)?;
        assert_eq!(old.account_id,m.account_id);assert_eq!(old.self_member_id,m.self_member_id);
        assert_eq!(fs::read(&source).storage()?,bytes);
        let work=a.current()?.root.join(".family-restore-work");
        assert_eq!(fs::read_dir(work).storage()?.count(),0);
        a.logout();
    }
    Ok(())
}
#[test]
fn family_explicit_cross_account_file_and_shared_lot_new_identity()->Result<()>{
    let (_temp,mut a,m)=setup()?;
    let lot=id()?;
    let change=serde_json::from_value(serde_json::json!({
        "id":lot,"operation":id()?,"expected":0,"action":"create","reason":"",
        "lot":{"category":"medicine","name":"Fixture shared","owner":"Family","batch":"X-1","purchased":"2024-01-01","opened":"",
               "expires":"2030-01-01","location":"Box","unit":"box","balance":"3"}
    })).storage()?;
    a.save_household_cabinet(&m.token,change,None)?;
    let pack=a.backup_family(&m.token,vec![m.self_member_id.clone()],BK)?;
    let src=input_path(&mut a,&m,&pack)?;
    let importing=a.authenticate("Importing household",PW,true)?;
    let real_actor=a.signed.as_ref().unwrap().identity.owner_principal_id.clone();
    assert!(a.list_family_backups(&importing.token)?.is_empty());
    assert!(a.preview_family_backup(&importing.token,&pack,BK).is_err());
    fs::copy(&src,input_path(&mut a,&importing,&pack)?).storage()?;
    let p=a.preview_family_backup(&importing.token,&pack,BK)?;
    let new=a.restore_family(&importing.token,&pack,BK,"Clean household",TARGET,&p.digest)?;
    assert_ne!(new.account_id,m.account_id);assert_ne!(new.account_id,importing.account_id);
    let imp=serde_json::to_value(a.read_household_cabinet(&importing.token)?).storage()?;
    assert_eq!(imp["items"].as_array().unwrap().len(),0);
    let m2=a.authenticate("Clean household",TARGET,false)?;
    let target=a.signed.as_ref().unwrap();
    let audit_actor:String=target.db.query_row("SELECT principal_id FROM events WHERE action='family.restored'",[],|r|r.get(0)).storage()?;
    assert_eq!(audit_actor,real_actor);assert_ne!(audit_actor,target.identity.owner_principal_id);
    let book=serde_json::to_value(a.read_household_cabinet(&m2.token)?).storage()?;
    assert_eq!(book["items"].as_array().unwrap().len(),1);assert_ne!(book["items"][0]["id"],lot);
    assert_eq!(book["items"][0]["lot"]["balance"],"3");
    Ok(())
}

#[test]
fn family_snapshot_excludes_active_selected_member_without_partial_output()->Result<()>{
    let (temp,mut source,m)=setup()?;
    let mut other=Accounts::new(temp.0.clone())?;
    let menu=other.authenticate("Family source",PW,false)?;
    let active=other.enter(&menu.token,&menu.self_member_id)?;
    assert!(matches!(source.backup_family(&m.token,vec![m.self_member_id.clone()],BK),Err(ec::MEMBER_IN_USE)));
    assert!(source.list_family_backups(&m.token)?.is_empty());
    other.leave(&active.token)?;
    let pack=source.backup_family(&m.token,vec![m.self_member_id.clone()],BK)?;
    assert_eq!(source.list_family_backups(&m.token)?,vec![pack]);Ok(())
}
