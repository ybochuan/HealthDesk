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

#[test]
fn ia4_member_restore_rejects_unknown_layout_without_publishing() -> Result<()> {
    let (_temp, mut a, m) = setup()?;
    let s = a.enter(&m.token, &m.self_member_id)?;
    let backup = a.current()?.backup(&s.token, BK)?;
    let m = a.leave(&s.token)?;
    let path = a.current()?.path(&backup,true)?;
    let src = encrypted_db(&path,BK,false,false)?;
    src.execute_batch("CREATE TABLE synthetic_future_notes(note TEXT); INSERT INTO synthetic_future_notes VALUES('fixture');").storage()?;
    let n: i64=src.query_row("SELECT count(*) FROM synthetic_future_notes",[],|r|r.get(0)).storage()?;
    assert_eq!(n,1); drop(src);
    let before=fs::read(&path).storage()?;
    assert!(matches!(a.add_member(&m.token,"Restored fixture","restore",&backup,BK),Err(ec::RESTORE_SCHEMA_UNSUPPORTED)), "unknown business table must not silently disappear");
    assert_eq!(a.refresh(&m.token)?.members.len(),1);
    assert_eq!(fs::read(&path).storage()?,before);
    Ok(())
}
#[test]
fn ia4_missing_member_remains_visible_and_requires_partial_backup_consent() -> Result<()> {
    let (_temp, mut a, m)=setup()?;
    let m=a.add_member(&m.token,"Fixture child","child","","")?;
    let id=m.members.iter().find(|m|m.name=="Fixture child").unwrap().id.clone();
    let source=a.current()?.path(&id,false)?;
    fs::rename(&source,source.with_extension("moved-synthetic")).storage()?;
    let m=a.refresh(&m.token)?;
    let row=m.members.iter().find(|m|m.id==id).expect("unavailable member must remain in roster");
    assert_eq!(serde_json::to_value(row).storage()?["profileAvailable"],false);
    assert!(a.enter(&m.token,&id).is_err());
    assert!(a.backup_family(&m.token,vec![m.self_member_id.clone()],BK).is_err());
    assert!(a.list_family_backups(&m.token)?.is_empty());
    assert!(a.backup_family_confirmed(&m.token,vec![m.self_member_id.clone()],&[m.self_member_id.clone()],BK).is_err());
    let pack=a.backup_family_confirmed(&m.token,vec![m.self_member_id.clone()],&[id],BK)?;
    assert_eq!(a.preview_family_backup(&m.token,&pack,BK)?.members.len(),1);
    Ok(())
}

#[test]
fn ia4_restore_cleanup_keeps_unrecognized_files_and_reports_conflict() -> Result<()> {
    let (_temp,mut a,_m)=setup()?;
    let v=a.current()?;
    let dir=v.root.join(".family-restore-work"); fs::create_dir_all(&dir).storage()?;
    let id=crate::id()?; let own=dir.join(&id);fs::create_dir(&own).storage()?;
    fs::write(own.join("restore-owner"),format!("HealthDesk-family-restore-parent/1:{id}")).storage()?;
    let file=own.join("unrecognized-canary.txt");fs::write(&file,b"synthetic unknown").storage()?;
    assert!(family_backup::recover_stages(v).is_err());
    assert_eq!(fs::read(file).storage()?,b"synthetic unknown");
    Ok(())
}


#[test]
fn ia4_new_manifest_does_not_claim_a_strangers_profile_shaped_file() -> Result<()> {
    let (_tmp,mut a,_m)=setup()?;
    let v=a.current()?;
    let stage_id=id()?;let known=id()?;let stranger=id()?;
    let stage=v.root.join(".family-restore-work").join(&stage_id);
    let profiles=stage.join("account/profiles");fs::create_dir_all(&profiles).storage()?;
    fs::write(stage.join("restore-owner"),format!("HealthDesk-family-restore-parent/2:{stage_id}\n{known}\n")).storage()?;
    let owned=profiles.join(format!("{known}.db"));let extra=profiles.join(format!("{stranger}.db"));
    fs::write(&owned,b"owned").storage()?;fs::write(&extra,b"foreign").storage()?;
    assert!(family_backup::recover_stages(v).is_err());
    assert_eq!(fs::read(&extra).storage()?,b"foreign");assert!(owned.exists());
    fs::remove_file(extra).storage()?;
    family_backup::recover_stages(v)?;assert!(!stage.exists());
    Ok(())
}
#[test]
fn ia4_backup_preserves_empty_known_extension_but_refuses_unknown_table() -> Result<()> {
    let (_tmp,mut a,m)=setup()?;
    let s=a.enter(&m.token,&m.self_member_id)?;
    let v=a.current()?;
    v.db(&s.token)?.execute_batch(body_profile::CREATE).storage()?;
    let backup=v.backup(&s.token,BK)?;
    let archived=encrypted_db(&v.path(&backup,true)?,BK,false,true)?;
    assert_eq!(archived.query_row("SELECT COUNT(*) FROM body_profiles",[],|r|r.get::<_,i64>(0)).storage()?,0);
    drop(archived);
    v.db(&s.token)?.execute_batch("CREATE TABLE synthetic_future_data(note TEXT); INSERT INTO synthetic_future_data VALUES('fixture');").storage()?;
    let before=v.backup_ids()?;
    assert!(matches!(v.backup(&s.token,BK),Err(ec::RESTORE_SCHEMA_UNSUPPORTED)));
    assert_eq!(v.backup_ids()?,before);
    assert_eq!(v.db(&s.token)?.query_row("SELECT COUNT(*) FROM synthetic_future_data",[],|r|r.get::<_,i64>(0)).storage()?,1);
    let m=a.leave(&s.token)?;
    let m=a.add_member(&m.token,"Empty optional","restore",&backup,BK)?;
    let resumed=a.enter(&m.token,&m.members.iter().find(|m|m.name=="Empty optional").unwrap().id)?;
    assert_eq!(a.current()?.db(&resumed.token)?.query_row("SELECT COUNT(*) FROM body_profiles",[],|r|r.get::<_,i64>(0)).storage()?,0);
    Ok(())
}
#[test]
fn ia4_staging_root_reports_unowned_entries_and_preserves_them() -> Result<()> {
    let (_tmp,mut a,m)=setup()?;
    let v=a.current()?;
    let stage=v.root.join(".family-restore-work");
    fs::create_dir_all(&stage).storage()?;
    let file=stage.join("unrelated-file");fs::write(&file,b"unknown").storage()?;
    assert!(family_backup::recover_stages(v).is_err());
    assert_eq!(fs::read(&file).storage()?,b"unknown");
    assert!(a.refresh(&m.token)?.restore_cleanup_pending);
    Ok(())
}

#[test]
fn oral_member_scope_and_restored_lot_isolation()->Result<()>{
    use serde_json::json;
    let (_temp,mut a,m)=setup()?;
    let m=a.add_member(&m.token,"Other","child","","")?;
    let lot=id()?;
    let change=serde_json::from_value(serde_json::json!({
        "id":lot,"operation":id()?,"expected":0,"action":"create","reason":"",
        "lot":{"category":"medicine","name":"Fixture shared","owner":"Family","batch":"X-1","purchased":"2024-01-01","opened":"",
               "expires":"2030-01-01","location":"Box","unit":"box","balance":"3"}
    })).storage()?;
    a.save_household_cabinet(&m.token,change,None)?;

    let session=a.enter(&m.token,&m.self_member_id)?;
    let t=&session.token;
    let mut payload=json!({
        "id":id()?,"operation":id()?,"expected":0,"action":"create","reason":"",
        "row":{"kind":"brush","teeth":[11,55],"date":"2025-01-01","time":"10:00","seconds":120,
        "product":"Synthetic brush","detail":"","note":"Synthetic note","lot":lot}
    });
    let save=|a:&mut Accounts,v:&serde_json::Value|->Result<serde_json::Value>{
        let c=serde_json::from_value(v.clone()).storage()?;
        serde_json::to_value(a.oral_records(t,Some(c))?).storage()
    };
    for teeth in [json!([19]),json!([56]),json!([11,11]),json!([0])]{
        let mut bad=payload.clone();bad["row"]["teeth"]=teeth;
        assert!(save(&mut a,&bad).is_err());
    }
    let mut bad=payload.clone();
    bad["row"]["lot"]=json!(id()?);
    assert!(save(&mut a,&bad).is_err());
    let first=save(&mut a,&payload)?;
    assert_eq!(first["events"][0]["change"]["row"]["lot"],lot);
    assert_eq!(save(&mut a,&payload)?,first);
    let days=serde_json::to_value(a.current()?.oral_calendar(t)?).storage()?;
    assert_eq!(days[0]["kind"],"brush");
    assert!(!days.to_string().contains("Synthetic"));
    payload["row"]["seconds"]=json!(90);
    assert!(save(&mut a,&payload).is_err());
    payload["operation"]=json!(id()?);
    payload["action"]=json!("edit");
    payload["reason"]=json!("correction");
    assert!(save(&mut a,&payload).is_err());
    payload["expected"]=json!(1);
    save(&mut a,&payload)?;
    for (expected,action) in [(1,"void"),(2,"restore")]{
        let change=serde_json::from_value(json!({"id":lot,"operation":id()?,"expected":expected,"action":action,"reason":"Synthetic lot state"})).storage()?;
        a.save_household_cabinet(t,change,None)?;
        assert_eq!(a.oral_lots(t)?.contains_key(&lot),action=="restore");
        let view=serde_json::to_value(a.oral_records(t,None)?).storage()?;
        assert_eq!(view["events"][0]["change"]["row"]["lot"].is_string(),action=="restore");
    }
    let m=a.leave(t)?;
    assert!(a.oral_records(t,None).is_err());
    let other=a.enter(&m.token,&m.members[1].id)?;
    let view=serde_json::to_value(a.oral_records(&other.token,None)?).storage()?;
    assert_eq!(view["events"],json!([]));
    let m=a.leave(&other.token)?;
    let pack=a.backup_family(&m.token,vec![m.self_member_id.clone()],BK)?;
    let preview=a.preview_family_backup(&m.token,&pack,BK)?;
    a.restore_family(&m.token,&pack,BK,"Other family",TARGET,&preview.digest)?;
    let fresh=a.authenticate("Other family",TARGET,false)?;
    let new=a.enter(&fresh.token,&fresh.self_member_id)?;
    let view=serde_json::to_value(a.oral_records(&new.token,None)?).storage()?;
    assert_eq!(view["events"][1]["change"]["row"]["seconds"],90);
    assert!(!view.to_string().contains(&lot));
    Ok(())
}

#[test]
fn meal_snapshot_midnight_scope_and_restore()->Result<()>{
    use serde_json::json;
    let (_temp,mut a,m)=setup()?;
    let m=a.add_member(&m.token,"Other","child","","")?;
    let active=a.enter(&m.token,&m.self_member_id)?;
    let t=&active.token;
    let template=id()?;
    let meal=id()?;
    let oral=id()?;
    a.oral_records(t,Some(serde_json::from_value(json!({
        "id":oral,"operation":id()?,"expected":0,"action":"create","reason":"",
        "row":{"kind":"brush","teeth":[],"date":"2025-01-01","time":"10:00","seconds":90,
        "product":"Brush","detail":"","note":""}
    })).storage()?))?;
    let save=|a:&mut Accounts,payload:&serde_json::Value|->Result<serde_json::Value>{
        let c=serde_json::from_value(payload.clone()).storage()?;
        serde_json::to_value(a.current()?.meal_records(t,Some(c))?).storage()
    };
    let mut draft=json!({"id":template,"operation":id()?,"expected":0,"action":"create","reason":"",
        "row":{"kind":"dinner","name":"Synthetic dinner","meal":null,"tags":["home"],"source":"Synthetic source","note":"Synthetic note",
        "foods":[{"name":"Soup","drink":false,"amount":null,"unit":""},{"name":"Water","drink":true,"amount":"100.00","unit":"mL"}]}});
    save(&mut a,&draft)?;
    let mut entry=draft.clone();
    entry["id"]=json!(meal);entry["operation"]=json!(id()?);
    entry["row"]["name"]=json!(null);
    entry["row"]["meal"]=json!({"origin":{"id":template,"revision":1},"start":"2025-12-31T23:50","end":"2026-01-01T00:15","day":"2026-01-01","links":[format!("oral:{oral}")]});
    for (key,bad) in [("end",json!("2025-12-31T22:00")),("day",json!("2026-02-29")),("links",json!([format!("dose:{}",id()?)])),("links",json!([format!("symptom:{}",id()?)]))]{
        let mut invalid=entry.clone();invalid["row"]["meal"][key]=bad;
        assert!(save(&mut a,&invalid).is_err());
    }
    for amount in [json!("1e3"),json!("-1"),json!("0.1234567"),json!(null)]{
        let mut invalid=entry.clone();invalid["row"]["foods"][1]["amount"]=amount;
        assert!(save(&mut a,&invalid).is_err());
    }
    let first=save(&mut a,&entry)?;
    assert_eq!(first,save(&mut a,&entry)?);
    let day=serde_json::to_value(a.current()?.meal_calendar(t)?).storage()?;
    assert_eq!(day,json!([{"date":"2026-01-01","time":"23:50","kind":"dinner","id":meal}]));
    draft["operation"]=json!(id()?);draft["action"]=json!("edit");draft["reason"]=json!("Correction");
    draft["row"]["foods"][0]["name"]=json!("Revised soup");
    assert!(save(&mut a,&draft).is_err());
    draft["expected"]=json!(1);
    let edited=save(&mut a,&draft)?;
    entry["id"]=json!(id()?);entry["operation"]=json!(id()?);
    assert!(save(&mut a,&entry).is_err());
    let m=a.leave(t)?;
    let other=a.enter(&m.token,&m.members[1].id)?;
    assert!(a.current()?.meal_calendar(&other.token)?.is_empty());
    assert!(a.current()?.meal_records(t,None).is_err());
    let m=a.leave(&other.token)?;
    let pack=a.backup_family(&m.token,vec![m.self_member_id.clone()],BK)?;
    let preview=a.preview_family_backup(&m.token,&pack,BK)?;
    a.restore_family(&m.token,&pack,BK,"Meals restored",TARGET,&preview.digest)?;
    let family=a.authenticate("Meals restored",TARGET,false)?;
    let new=a.enter(&family.token,&family.self_member_id)?;
    let view=serde_json::to_value(a.current()?.meal_records(&new.token,None)?).storage()?;
    assert_eq!(view,edited);
    assert_eq!(view["events"][1]["food"]["row"]["foods"][0]["name"],"Soup");
    assert_eq!(view["events"][1]["food"]["row"]["foods"][1]["amount"],"100.00");
    Ok(())
}

#[test]
fn member_backup_round2_linked_root_is_not_a_member_backup_directory()->Result<()>{
    let (tmp,mut a,m)=setup()?;
    let dir=a.folder(&m.token)?;
    let s=a.enter(&m.token,&m.self_member_id)?;
    let pack=a.current()?.backup(&s.token,BK)?;
    let m=a.leave(&s.token)?;
    // Keep all IDs, bytes and directories synthetic. A moved directory still
    // holds a viable backup; a failure must be due to path type, not bad data.
    let outside=tmp.0.join("relocated-fixture");
    fs::rename(&dir,&outside).storage()?;
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside,&dir).storage()?;
    #[cfg(windows)]
    {
        // NTFS directory junctions do not need developer-mode symlink privileges.
        let result=std::process::Command::new("cmd.exe").args(["/d","/c","mklink","/j"])
            .arg(&dir).arg(&outside).output().storage()?;
        assert!(result.status.success(),"could not prepare synthetic NTFS junction");
    }
    let before=fs::read(outside.join(format!("{pack}.hdb"))).storage()?;
    assert!(a.folder(&m.token).is_err(),"must not open redirected backup folder");
    assert!(a.refresh(&m.token).is_err(),"must not enumerate redirected folder");
    assert!(a.add_member(&m.token,"Not restored","restore",&pack,BK).is_err(),"reject redirected input");
    let s=a.enter(&m.token,&m.self_member_id)?;
    assert!(a.current()?.backup(&s.token,BK).is_err(),"must not publish into redirected folder");
    assert_eq!(fs::read_dir(&outside).storage()?.count(),1);
    assert_eq!(fs::read(outside.join(format!("{pack}.hdb"))).storage()?,before);
    #[cfg(unix)] fs::remove_file(&dir).storage()?;
    #[cfg(windows)] fs::remove_dir(&dir).storage()?;
    fs::rename(&outside,&dir).storage()?;
    let m=a.leave(&s.token)?;
    assert_eq!(m.members.len(),1);
    assert_eq!(m.backups,vec![pack.clone()]);
    let m=a.add_member(&m.token,"Restored","restore",&pack,BK)?;
    assert_eq!(m.members.len(),2);
    Ok(())
}

#[test]
fn family_restore_round2_ready_gate_rejects_incomplete_targets()->Result<()>{
    let (_tmp,mut a,m)=setup()?;
    let m=a.add_member(&m.token,"Selected second","child","","")?;
    let source_ids:Vec<_>=m.members.iter().map(|member|member.id.clone()).collect();
    let pack=a.backup_family(&m.token,source_ids.clone(),BK)?;
    let original=input_path(&mut a,&m,&pack)?;
    let before=fs::read(&original).storage()?;
    let profile_before=source_ids.iter().map(|id|fs::read(a.current()?.path(id,false)?).storage()).collect::<Result<Vec<_>>>()?;
    let target=a.current()?.root.parent().unwrap().join(Sha256::digest(b"retry target").iter().map(|b|format!("{b:02x}")).collect::<String>());
    let p=a.preview_family_backup(&m.token,&pack,BK)?;
    type Fault=fn(&Path,&[String])->Result<()>;
    let faults:[(&str,Fault);5]=[
       ("missing member",|stage,ids|fs::remove_file(stage.join(format!("account/profiles/{}.db",ids[1]))).storage()),
       ("missing account db",|stage,_|fs::remove_file(stage.join("account/account.db")).storage()),
       ("missing required directory",|stage,_|fs::remove_dir(stage.join("account/backups")).storage()),
       ("truncated ownership manifest",|stage,ids|{
           let marker=stage.join("restore-owner");
           let original=fs::read_to_string(&marker).storage()?;
           let header=original.lines().next().unwrap();
           fs::write(marker,format!("{header}\n{}\n",ids[0])).storage()?;
           fs::remove_file(stage.join(format!("account/profiles/{}.db",ids[1]))).storage()
       }),
       ("unsettled DB sidecar",|stage,ids|fs::write(stage.join(format!("account/profiles/{}.db-wal",ids[0])),b"fixture").storage()),
    ];
    for (label,fault) in faults {
        family_backup::BEFORE_READY.with(|v|v.set(Some(fault)));
        assert!(matches!(a.restore_family(&m.token,&pack,BK,"Retry target",TARGET,&p.digest),Err(ec::STORAGE_FAILED)),
                "must reject {label} at publication");
        assert!(!target.try_exists().storage()?,"never publish a partial account");
        assert_eq!(fs::read(&original).storage()?,before);
        for (id,bytes) in source_ids.iter().zip(&profile_before){
            assert_eq!(&fs::read(a.current()?.path(id,false)?).storage()?,bytes);
        }
        assert_eq!(fs::read_dir(a.current()?.root.join(".family-restore-work")).storage()?.count(),0,
                   "partial known-owned stage must still be recoverable");
    }
    let receipt=a.restore_family(&m.token,&pack,BK,"Retry target",TARGET,&p.digest)?;
    assert_eq!(receipt.members.len(),2);
    let m=a.authenticate("Retry target",TARGET,false)?;
    assert!(m.members.iter().all(|v|v.profile_available));
    Ok(())
}

#[cfg(unix)]
#[test]
fn member_backup_round2_nonregular_leaf_does_not_open()->Result<()>{
    let (tmp,mut a,m)=setup()?;
    let s=a.enter(&m.token,&m.self_member_id)?;
    let pack=a.current()?.backup(&s.token,BK)?;
    let m=a.leave(&s.token)?;
    let path=a.folder(&m.token)?.join(format!("{pack}.hdb"));
    let fixture=tmp.0.join("other-file");
    fs::rename(&path,&fixture).storage()?;
    std::os::unix::fs::symlink(&fixture,&path).storage()?;
    let m=a.refresh(&m.token)?;
    assert!(!m.backups.contains(&pack));
    assert!(a.add_member(&m.token,"Not restored","restore",&pack,BK).is_err());
    assert_eq!(a.refresh(&m.token)?.members.len(),1);
    Ok(())
}

#[test]
fn body_links_are_member_scoped_and_replayed()->Result<()>{
    use serde_json::json;
    let (_temp,mut a,m)=setup()?;
    let m=a.add_member(&m.token,"Other","child","","")?;
    let t=a.enter(&m.token,&m.self_member_id)?.token;
    let case=id()?;
    let course=json!({"operation":id()?,"action":"create","expected":0,"reason":"","id":case,
        "row":{"kind":"course","name":"Synthetic","source":"self","start":"2025-02-02","end":null,"note":""}});
    a.current()?.save_episode(&t,serde_json::from_value(course).storage()?)?;
    let change=|n,edit:serde_json::Value|->Result<BodyChange>{
        serde_json::from_value(json!({"operation":id()?,"expected":n,"edit":edit})).storage()
    };
    let key=format!("episode:{case}");
    let v=a.current()?;
    for bad in [json!({"action":"link","region":8,"key":format!("episode:{}",id()?)}),
        json!({"action":"link","region":11,"key":key}),json!({"action":"map","region":2,"metrics":["bp","bp"]}),
        json!({"action":"link","region":1,"key":format!("private:{case}")})]{
        assert!(v.body_links(&t,Some(change(0,bad)?)).is_err());
    }
    let c=change(0,json!({"action":"link","region":8,"key":key}))?;
    v.body_links(&t,Some(c.clone()))?;
    v.body_links(&t,Some(c))?;
    v.body_links(&t,Some(change(1,json!({"action":"map","region":8,"metrics":["temp","pulse"]}))?))?;
    v.body_links(&t,Some(change(2,json!({"action":"hide","region":8,"key":key,"hidden":true}))?))?;
    let state=serde_json::to_value(v.body_links(&t,Some(change(3,json!({"action":"show","visible":false}))?))?).storage()?;
    assert_eq!(state["links"]["8"][&key],true);
    let m=a.leave(&t)?;
    let other=a.enter(&m.token,&m.members[1].id)?;
    assert!(a.current()?.body_links(&t,None).is_err());
    assert_eq!(serde_json::to_value(a.current()?.body_links(&other.token,None)?).storage()?["revision"],0);
    let m=a.leave(&other.token)?;
    let pack=a.backup_family(&m.token,vec![m.self_member_id.clone()],BK)?;
    let preview=a.preview_family_backup(&m.token,&pack,BK)?;
    a.restore_family(&m.token,&pack,BK,"Body family",TARGET,&preview.digest)?;
    let family=a.authenticate("Body family",TARGET,false)?;
    let new=a.enter(&family.token,&family.self_member_id)?;
    let v=a.current()?;
    assert_eq!(serde_json::to_value(v.body_links(&new.token,None)?).storage()?,state);
    let void=json!({"operation":id()?,"action":"voidResult","expected":1,"reason":"Synthetic","id":case,"row":null});
    v.save_episode(&new.token,serde_json::from_value(void).storage()?)?;
    assert_eq!(serde_json::to_value(v.body_links(&new.token,None)?).storage()?["links"],json!({}));
    Ok(())
}

#[test]
fn d1_password_rotation_preserves_member_and_independent_backup()->Result<()> {
    let (_tmp,mut a,m)=setup()?;
    let pack=a.backup_family(&m.token,vec![m.self_member_id.clone()],BK)?;
    let prior=a.preview_family_backup(&m.token,&pack,BK)?.digest;
    let profile=a.current()?.path(&m.self_member_id,false)?;
    let bytes=fs::read(&profile).storage()?;
    assert_eq!(a.change_account_password(&m.token,TARGET,PW),Err(ec::AUTH_INVALID_CREDENTIALS));
    assert!(a.change_account_password(&m.token,PW,PW).is_err());
    assert!(a.change_account_password(&m.token,PW,"short").is_err());
    let session=a.enter(&m.token,&m.self_member_id)?;
    assert!(a.change_account_password(&session.token,PW,TARGET).is_err());
    let fresh=a.leave(&session.token)?;
    assert!(a.change_account_password(&m.token,PW,TARGET).is_err());
    a.change_account_password(&fresh.token,PW,TARGET)?;
    assert_eq!(fs::read(profile).storage()?,bytes);
    assert!(a.enter(&fresh.token,&m.self_member_id).is_err());
    assert!(a.authenticate("Family source",PW,false).is_err());
    let after=a.authenticate("Family source",TARGET,false)?;
    assert_eq!(after.account_id,m.account_id);
    assert_eq!(after.self_member_id,m.self_member_id);
    assert_eq!(a.preview_family_backup(&after.token,&pack,BK)?.digest,prior);
    a.restore_family(&after.token,&pack,BK,"Recovered D1",PW,&prior)?;
    a.enter(&after.token,&m.self_member_id)?;
    let copy=a.authenticate("Recovered D1",PW,false)?;
    a.enter(&copy.token,&copy.self_member_id)?;
    Ok(())
}

#[test]
fn d1_registration_fails_closed_at_each_boundary()->Result<()> {
    let (tmp,mut a,m)=setup()?;
    let parent=tmp.0.join("accounts");
    let work=parent.join(".registration-work");
    let unknown=work.join(id()?);
    fs::create_dir(&unknown).storage()?;
    fs::write(unknown.join("unknown"),b"untouched").storage()?;
    let target=parent.join("never-published");
    for limit in 1..=5 {
        let step=std::cell::Cell::new(0);
        let result=family_backup::register(&parent,&target,"New","new",PW,||{
            step.set(step.get()+1);
            if step.get()==limit {Err(ec::SESSION_LOCKED)}else{Ok(())}
        });
        assert_eq!(result,Err(ec::SESSION_LOCKED));
        assert!(!target.exists());
        assert_eq!(fs::read_dir(&work).storage()?.count(),1);
        assert_eq!(fs::read(unknown.join("unknown")).storage()?,b"untouched");
    }
    a.authenticate("New",PW,true)?;
    assert_eq!(a.authenticate("Family source",PW,false)?.account_id,m.account_id);
    Ok(())
}

#[test]
fn d1_registration_worker()->Result<()> {
    let Some(root)=std::env::var_os("HD_D1_WORKER") else{return Ok(())};
    let parent=PathBuf::from(root).join("accounts");
    let steps=std::cell::Cell::new(0);
    family_backup::register(&parent,&parent.join("interrupted"),"New","new",PW,||{
        steps.set(steps.get()+1);
        if steps.get()==5 {std::process::exit(88)}
        Ok(())
    })
}

#[test]
fn d1_next_registration_cleans_only_owned_interrupted_files()->Result<()> {
    let (tmp,mut a,m)=setup()?;
    let parent=tmp.0.join("accounts");
    let work=parent.join(".registration-work");
    let old=parent.join("legacy.tmp");
    fs::create_dir(&old).storage()?;
    fs::write(old.join("account.db"),b"legacy").storage()?;
    let interrupt=||->Result<()> {
        let out=std::process::Command::new(std::env::current_exe().storage()?)
            .args(["--exact","accounts::family_backup_tests::d1_registration_worker"])
            .env("HD_D1_WORKER",&tmp.0).output().storage()?;
        assert_eq!(out.status.code(),Some(88));
        assert!(!parent.join("interrupted").exists());
        Ok(())
    };
    interrupt()?;
    let abandoned=fs::read_dir(&work).storage()?.next().unwrap().storage()?.path();
    let foreign=abandoned.join("account/foreign");
    fs::write(&foreign,b"external").storage()?;
    interrupt()?;
    assert_eq!(fs::read_dir(&work).storage()?.count(),2);
    a.authenticate("New",PW,true)?;
    assert_eq!(fs::read_dir(&work).storage()?.count(),1);
    assert_eq!(fs::read(foreign).storage()?,b"external");
    assert!(abandoned.join("account/account.db").is_file());
    assert_eq!(fs::read(old.join("account.db")).storage()?,b"legacy");
    assert_eq!(a.authenticate("Family source",PW,false)?.account_id,m.account_id);
    Ok(())
}

#[test]
fn workspace_preferences_are_member_scoped_versioned_and_replayed()->Result<()> {
    use serde_json::json;
    let (_tmp,mut a,m)=setup()?;
    let m=a.add_member(&m.token,"Other workspace","child","","")?;
    let first=a.enter(&m.token,&m.self_member_id)?.token;
    let change=|expected,view:&str,cards:serde_json::Value|->Result<WorkspacePreferenceChange>{
        serde_json::from_value(json!({"operation":id()?,"expected":expected,"view":view,"cards":cards})).storage()
    };
    let valid=json!(["bp","pulse","weight","temp"]);
    let v=a.current()?;
    assert!(v.workspace_preferences(&first,Some(change(0,"trend",json!(["bp","bp","weight","temp"]))?)).is_err());
    let edit=change(0,"activity",valid.clone())?;
    let s=serde_json::to_value(v.workspace_preferences(&first,Some(edit.clone()))?).storage()?;
    assert_eq!(s["revision"],1);
    assert_eq!(s["view"],"activity");
    assert_eq!(s["cards"],valid);
    assert_eq!(serde_json::to_value(v.workspace_preferences(&first,Some(edit))?).storage()?,s);
    assert!(v.workspace_preferences(&first,Some(change(0,"trend",valid.clone())?)).is_err());
    let mut nav=s["navigation"].clone();
    nav["order"].as_array_mut().ok_or(error_codes::INPUT_INVALID)?.rotate_left(1);
    nav["hidden"]=json!(["sleep"]);
    let make_nav=|expected,nav:serde_json::Value|->Result<WorkspacePreferenceChange>{
        serde_json::from_value(json!({"operation":id()?,"expected":expected,"view":"activity","cards":valid.clone(),"navigation":nav})).storage()
    };
    let mut invalid=nav.clone();invalid["hidden"]=json!(["overview"]);
    assert!(v.workspace_preferences(&first,Some(make_nav(1,invalid)?)).is_err());
    let s=serde_json::to_value(v.workspace_preferences(&first,Some(make_nav(1,nav.clone())?))?).storage()?;
    assert_eq!(s["navigation"],nav);
    let s=serde_json::to_value(v.workspace_preferences(&first,Some(change(2,"activity",valid.clone())?))?).storage()?;
    assert_eq!(s["navigation"],nav); // a legacy S3a edit omitting navigation cannot erase it
    let m=a.leave(&first)?;
    let other=a.enter(&m.token,&m.members[1].id)?.token;
    assert!(a.current()?.workspace_preferences(&first,None).is_err());
    assert_eq!(serde_json::to_value(a.current()?.workspace_preferences(&other,None)?).storage()?["revision"],0);
    let m=a.leave(&other)?;
    let pack=a.backup_family(&m.token,vec![m.self_member_id.clone()],BK)?;
    let digest=a.preview_family_backup(&m.token,&pack,BK)?.digest;
    a.restore_family(&m.token,&pack,BK,"Workspace family",TARGET,&digest)?;
    let family=a.authenticate("Workspace family",TARGET,false)?;
    let new=a.enter(&family.token,&family.self_member_id)?.token;
    assert_eq!(serde_json::to_value(a.current()?.workspace_preferences(&new,None)?).storage()?,s);
    Ok(())
}
