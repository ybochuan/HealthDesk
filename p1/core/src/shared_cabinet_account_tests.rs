// Only isolated, generated profiles are used; no user archives.
use super::*;
const PASS: &str="Synthetic IA3 fixture!";
const BACKUP: &str="Synthetic cabinet backup!";
struct Temp(PathBuf);
impl Drop for Temp{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
fn family() -> Result<(Temp, Accounts, Family)> {
    let tmp=Temp(std::env::temp_dir().join(format!("hd-ia3a-test-{}",id()?)));
    let mut a=Accounts::new(tmp.0.clone())?;
    let f=a.authenticate("Synthetic family",PASS,true)?;
    Ok((tmp,a,f))
}
fn create(id:&str) -> SharedCabinetChange {
    serde_json::from_value(serde_json::json!({
        "id":id,"operation":crate::id().unwrap(),"expected":0,"action":"create","reason":"",
        "lot":{"category":"medicine","name":"Synthetic household","owner":"Family","batch":"X-1",
                "purchased":"2024-01-01","opened":"","expires":"2030-01-01","location":"Box",
                "unit":"box","balance":"2.5"}
    })).unwrap()
}
#[test]
fn account_menu_and_members_share_cabinet_but_not_identity_or_ordinary_backups()->Result<()> {
    let (_tmp,mut a,oldmenu)=family()?;
    let menu=a.add_member(&oldmenu.token,"Example child","child","","")?;
    assert!(a.read_household_cabinet(&oldmenu.token).is_err());
    let first=id()?;
    let _=a.save_household_cabinet(&menu.token,create(&first),None)?;
    let s=a.enter(&menu.token,&menu.self_member_id)?;
    assert!(a.read_household_cabinet(&menu.token).is_err());
    let a_book=serde_json::to_value(a.read_household_cabinet(&s.token)?).storage()?;
    assert_eq!(a_book["items"][0]["id"],first);
    let actor=&a_book["items"][0]["history"][0]["actor"];
    assert!(actor["memberContextId"].is_null() && actor["memberContextName"].is_null());
    let principal=actor["principalId"].as_str().unwrap().to_owned();
    let backup=a.current()?.backup(&s.token,PASS)?;
    let menu=a.leave(&s.token)?;
    assert!(a.read_household_cabinet(&s.token).is_err());
    let menu=a.add_member(&menu.token,"Restored sample","restore",&backup,PASS)?;
    let b=a.enter(&menu.token,&menu.members[1].id)?;
    assert_eq!(serde_json::to_value(a.read_household_cabinet(&b.token)?).storage()?,a_book);
    let (m,operation)=(&menu.members[1].id,id()?);
    let change=serde_json::from_value(serde_json::json!({
      "id":first,"expected":1,"action":"stock","operation":operation,"reason":"Synthetic",
      "movement":{"direction":"issue","amount":"1","date":"2024-04-02"}
    })).unwrap();
    let updated=serde_json::to_value(a.save_household_cabinet(&b.token,change,None)?).storage()?;
    let actor=&updated["items"][0]["history"][1]["actor"];
    assert_eq!(actor["principalId"],principal); assert_eq!(actor["memberContextId"],m.as_str());
    a.lock_current(); assert!(a.read_household_cabinet(&b.token).is_err());
    let resumed=a.resume_locked(PASS)?;
    assert_eq!(serde_json::to_value(a.read_household_cabinet(&resumed.token)?).storage()?,updated);
    let other=a.authenticate("Another synthetic account",PASS,true)?;
    assert_eq!(serde_json::to_value(a.read_household_cabinet(&other.token)?).storage()?["items"],serde_json::json!([]));
    assert!(a.read_household_cabinet(&resumed.token).is_err());
    Ok(())
}
#[test]
fn cabinet_backup_is_isolated_validated_and_cannot_overwrite_inventory()->Result<()> {
    let (_tmp,mut a,menu)=family()?;
    let lot=id()?;
    a.save_household_cabinet(&menu.token,create(&lot),None)?;
    let expected=serde_json::to_value(a.read_household_cabinet(&menu.token)?).storage()?;
    let backup=a.backup_household_cabinet(&menu.token,BACKUP)?;
    assert_eq!(a.list_household_cabinet_backups(&menu.token)?,vec![backup.clone()]);
    let dir=a.household_cabinet_folder(&menu.token,"backups")?;
    let full=dir.join(format!("{backup}.hdcab"));
    let db=encrypted_db(&full,BACKUP,false,true)?;
    let mut tables=db.prepare("SELECT name FROM sqlite_schema WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name").storage()?;
    let listed=tables.query_map([],|r|r.get::<_,String>(0)).storage()?.collect::<rusqlite::Result<Vec<_>>>().storage()?;
    assert_eq!(listed,vec!["cabinet_backup_manifest","household_cabinet_events"]);
    drop(tables); drop(db);
    assert!(a.restore_household_cabinet(&menu.token,&backup,BACKUP).is_err());
    assert_eq!(serde_json::to_value(a.read_household_cabinet(&menu.token)?).storage()?,expected);
    // Only the synthetic fixture clears source events here to emulate an empty cabinet on the SAME account.
    a.signed.as_ref().unwrap().db.execute("DELETE FROM household_cabinet_events",[]).storage()?;
    assert!(a.restore_household_cabinet(&menu.token,&backup,"Wrong test password!").is_err());
    assert_eq!(serde_json::to_value(a.restore_household_cabinet(&menu.token,&backup,BACKUP)?).storage()?,expected);
    let other=a.authenticate("Other test household",PASS,true)?;
    assert!(a.list_household_cabinet_backups(&other.token)?.is_empty());
    let target=a.household_cabinet_folder(&other.token,"backups")?.join(format!("{backup}.hdcab"));
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&full,&target).storage()?;
        assert!(a.list_household_cabinet_backups(&other.token)?.is_empty());
        assert!(a.restore_household_cabinet(&other.token,&backup,BACKUP).is_err());
        fs::remove_file(&target).storage()?;
    }
    fs::write(&target,b"synthetic damage").storage()?;
    assert!(a.restore_household_cabinet(&other.token,&backup,BACKUP).is_err());
    assert_eq!(serde_json::to_value(a.read_household_cabinet(&other.token)?).storage()?["items"],serde_json::json!([]));
    fs::copy(full,&target).storage()?; // explicitly placed portable file, independent password, empty destination
    let tamper=encrypted_db(&target,BACKUP,false,false)?;
    // A correctly encrypted file is not a valid typed backup merely because it opens.
    tamper.execute_batch("CREATE TABLE sqliteXforeign(x);").storage()?;
    drop(tamper);
    assert!(a.restore_household_cabinet(&other.token,&backup,BACKUP).is_err());
    assert_eq!(serde_json::to_value(a.read_household_cabinet(&other.token)?).storage()?["items"],serde_json::json!([]));
    let tamper=encrypted_db(&target,BACKUP,false,false)?;
    tamper.execute_batch("DROP TABLE sqliteXforeign; CREATE INDEX extra_manifest_idx ON cabinet_backup_manifest(complete);").storage()?;
    drop(tamper);
    assert!(a.restore_household_cabinet(&other.token,&backup,BACKUP).is_err());
    let tamper=encrypted_db(&target,BACKUP,false,false)?;
    tamper.execute_batch("DROP INDEX extra_manifest_idx;").storage()?;
    drop(tamper);
    let restored=serde_json::to_value(a.restore_household_cabinet(&other.token,&backup,BACKUP)?).storage()?;
    assert_eq!(restored,expected); // source actors preserved, no inferred identity mapping
    let source:String=a.signed.as_ref().unwrap().db.query_row("SELECT source_account_id FROM events WHERE action='cabinet.restored'",[],|r|r.get(0)).storage()?;
    assert_eq!(source,menu.account_id);
    assert!(a.restore_household_cabinet(&other.token,"../account",BACKUP).is_err());
    Ok(())
}
#[test]
fn household_gate_retires_previous_menu_and_member_leases_and_rejects_old_account_schema()->Result<()> {
    let (_tmp,mut a,menu)=family()?;
    let menu_guard=a.household(&menu.token)?.1;
    let next=a.refresh(&menu.token)?;
    assert!(menu_guard.check().is_err());
    let next_guard=a.household(&next.token)?.1;
    let s=a.enter(&next.token,&next.self_member_id)?;
    assert!(next_guard.check().is_err());
    let member_guard=a.household(&s.token)?.1;
    let menu=a.leave(&s.token)?;
    assert!(member_guard.check().is_err());
    let path=a.signed.as_ref().unwrap().vault.root.join("account.db");
    a.signed.as_ref().unwrap().db.execute_batch("PRAGMA user_version=1").storage()?;
    a.logout();
    let before=fs::read(&path).storage()?;
    assert!(matches!(a.authenticate("Synthetic family",PASS,false),Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED)));
    assert_eq!(fs::read(path).storage()?,before);
    assert!(a.read_household_cabinet(&menu.token).is_err());
    Ok(())
}
