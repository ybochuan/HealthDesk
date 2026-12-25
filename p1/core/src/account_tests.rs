#[test]
fn account_and_member_boundaries()->Result<()>{
 let dir=folder();
 let mut a=Accounts::new(dir.0.clone())?;
 let family=a.authenticate("林晓",PASS,true)?;
 assert_eq!(family.members.len(),1);
 let me=&family.members[0].id;
 let s=a.enter(&family.token,me)?;
 let entry=sample();
 a.current()?.add(&s.token,entry.clone())?;
 let menu=a.leave(&s.token)?;
 assert!(a.current()?.add(&s.token,sample()).is_err());
 assert!(a.enter(&family.token,me).is_err());
 let updated=a.add_member(&menu.token,"小明","child","", "")?;
 assert_eq!(updated.members.len(),2);
 assert!(a.add_member(&updated.token,"小明","child","","").is_err());
 let child=a.enter(&updated.token,&updated.members[1].id)?;
 assert!(child.entries.is_empty());
 assert!(a.current()?.add(&s.token,sample()).is_err());
 a.logout();
 assert!(a.enter(&updated.token,me).is_err());
 assert!(a.authenticate("林晓",PASS,true).is_err());
 assert!(a.authenticate("林晓",BK,false).is_err());
 let other=a.authenticate("Alice",PASS,true)?;
 assert!(a.enter(&other.token,me).is_err());
 a.logout();
 assert!(a.authenticate("ALICE",PASS,true).is_err());
 let mut a=Accounts::new(dir.0.clone())?;
 let f=a.authenticate("林晓",PASS,false)?;
 assert_eq!(f.members.len(),2);
 assert_eq!(a.enter(&f.token,me)?.entries,vec![entry]);
 Ok(())
}
#[test]
fn ia4_family_catalog_does_not_list_or_adopt_global_legacy_ids()->Result<()>{
 let dir=folder();
 let mut old=Vault::new(dir.0.clone())?;
 let s=old.unlock(None,PASS)?;
 old.add(&s.token,sample())?;
 let backup=old.backup(&s.token,BK)?;
 old.lock();
 let path=old.path(&s.profile,false)?;
 let before=fs::read(&path).storage()?;
 let mut a=Accounts::new(dir.0.clone())?;
 for username in ["Tester","Other family"] {
    let f=a.authenticate(username,BK,true)?;
    let payload=serde_json::to_value(&f).storage()?;
    assert!(payload.get("legacy").is_none(),"old root is not a family source");
    assert!(a.add_member(&f.token,"A","legacy",&s.profile,PASS).is_err());
    assert!(a.add_member(&f.token,"B","oldBackup",&backup,BK).is_err());
 }
 assert_eq!(fs::read(path).storage()?,before);
 Ok(())
}

#[test]
fn ia1_account_identity_and_concurrent_member_edits() -> Result<()> {
    let dir = folder();
    let mut a = Accounts::new(dir.0.clone())?;
    let f = a.authenticate("Family Login", PASS, true)?;
    let who = f.self_member_id.clone();
    let account = f.account_id.clone();
    assert_eq!(who, f.members[0].id);
    assert_ne!(account, who);
    let json = serde_json::to_value(&f).unwrap();
    assert_eq!(json["accountId"], account);
    assert_eq!(json["selfMemberId"], who);
    assert!(json.get("ownerPrincipalId").is_none());
    assert_eq!(json["members"][0]["creationOrigin"], "registration");
    assert!(a.edit_member(&f.token, &who, 1, "New self", "child", "").is_err());
    assert!(a.change_member_state(&f.token, &who, 1, true).is_err());
    a.edit_member(&f.token, &who, 1, "New self", "selfRole", "Dad")?;
    let f = a.authenticate("FAMILY LOGIN", PASS, false)?;
    assert_eq!(f.account_id, account);
    assert_eq!(f.self_member_id, who);
    let view = serde_json::to_value(&f).unwrap();
    assert_eq!(view["username"], "Family Login");
    assert_eq!(view["members"][0]["name"], "New self");
    assert_eq!(view["members"][0]["revision"], 2);
    assert!(matches!(a.edit_member(&f.token,&who,1,"Lost update","selfRole","Dad"),Err(error_codes::RECORD_REVISION_CONFLICT)));
    let f = a.add_member_labeled(&f.token,"Lin","child","","","A")?;
    let child = f.members[1].id.clone();
    assert!(matches!(a.add_member_labeled(&f.token," LIN ","child","","","a"),Err(error_codes::MEMBER_EXISTS)));
    assert!(matches!(a.add_member(&f.token,"LIN","child","",""),Err(error_codes::MEMBER_EXISTS)));
    let f = a.add_member_labeled(&f.token,"Lin","relative","","","B")?;
    assert!(matches!(a.edit_member(&f.token,&child,1,"Lin","child","B"),Err(error_codes::MEMBER_EXISTS)));
    let session = a.enter(&f.token,&child)?;
    assert!(matches!(a.edit_member(&session.token,&child,1,"Wrong","child","A"),Err(error_codes::SESSION_LOCKED)));
    a.logout();
    let other = a.authenticate("Other family",PASS,true)?;
    assert_ne!(account,other.account_id);
    assert!(a.edit_member(&other.token,&child,1,"Wrong","child","A").is_err());
    assert!(a.change_member_state(&other.token,&child,1,true).is_err());
    Ok(())
}

#[test]
fn ia1_archive_is_not_deletion_and_old_sessions_cannot_resume() -> Result<()> {
    let dir = folder();
    let mut a = Accounts::new(dir.0.clone())?;
    let f = a.authenticate("Example",PASS,true)?;
    let f = a.add_member(&f.token,"Example child","child","","")?;
    let child = f.members[1].id.clone();
    let profile = a.enter(&f.token,&child)?;
    a.current()?.add(&profile.token,sample())?;
    let mut alerts = a.current()?.read_alerts(&profile.token)?;
    alerts.enabled = true;
    a.current()?.save_alerts(&profile.token,alerts)?;
    let f = a.leave(&profile.token)?;
    assert_eq!(a.change_member_state(&f.token,&child,1,true).err(),Some(error_codes::MEMBER_ALERTS_ENABLED),"archive with reminders enabled must report the exact denial");
    let profile = a.enter(&f.token,&child)?;
    let mut alerts = a.current()?.read_alerts(&profile.token)?;
    alerts.enabled = false;
    a.current()?.save_alerts(&profile.token,alerts)?;
    let mut admin = Accounts::new(dir.0.clone())?;
    let f = admin.authenticate("Example",PASS,false)?;
    assert!(matches!(admin.change_member_state(&f.token,&child,1,true),Err(error_codes::MEMBER_IN_USE)));
    a.lock_current();
    assert!(matches!(admin.change_member_state(&f.token,&child,1,true),Err(error_codes::MEMBER_IN_USE)));
    assert!(a.resume_locked(BK).is_err());
    assert!(matches!(admin.change_member_state(&f.token,&child,1,true),Err(error_codes::MEMBER_IN_USE)));
    a.logout();
    let f = admin.change_member_state(&f.token,&child,1,true)?;
    assert!(admin.enter(&f.token,&child).is_err());
    assert!(admin.edit_member(&f.token,&child,2,"Cannot edit archived","child","").is_err());
    let f = admin.change_member_state(&f.token,&child,2,false)?;
    assert!(a.resume_locked(PASS).is_err());
    assert!(a.touch(&profile.token).is_err());
    let reopened = admin.enter(&f.token,&child)?;
    assert_eq!(reopened.entries.len(),1);
    assert!(!admin.current()?.read_alerts(&reopened.token)?.enabled);
    Ok(())
}

#[test]
fn ia1_old_account_format_is_rejected_without_modification() -> Result<()> {
    use sha2::{Digest,Sha256};
    let dir = folder();
    let mut a = Accounts::new(dir.0.clone())?;
    let hash:String = Sha256::digest(b"old account").iter().map(|b|format!("{b:02x}")).collect();
    let root = dir.0.join("accounts").join(hash);
    fs::create_dir(&root).unwrap();
    let path = root.join("account.db");
    let old = encrypted_db(&path,PASS,true,false)?;
    old.execute_batch("CREATE TABLE members(id TEXT PRIMARY KEY,name TEXT NOT NULL,role TEXT NOT NULL,secret TEXT NOT NULL)").storage()?;
    drop(old);
    let before = fs::read(&path).unwrap();
    assert!(matches!(a.authenticate("Old account",PASS,false),Err(error_codes::ACCOUNT_SCHEMA_UNSUPPORTED)));
    assert!(matches!(a.authenticate("Old account",BK,false),Err(error_codes::AUTH_INVALID_CREDENTIALS)));
    assert_eq!(fs::read(path).unwrap(),before);
    assert!(!root.join("profiles").exists());
    Ok(())
}


#[test]
fn ia1_old_binary_cannot_read_new_family_as_old_schema() -> Result<()> {
    use sha2::{Digest,Sha256};
    let dir=folder();
    let mut a=Accounts::new(dir.0.clone())?;
    let f=a.authenticate("Format fixture",PASS,true)?;
    let hash:String=Sha256::digest(b"format fixture").iter().map(|b|format!("{b:02x}")).collect();
    let db=encrypted_db(&dir.0.join("accounts").join(hash).join("account.db"),PASS,false,true)?;
    assert!(db.prepare("SELECT name FROM members WHERE role='selfRole'").is_err());
    let (owner,self_id):(String,String)=db.query_row("SELECT owner_principal_id,self_member_id FROM account_meta",[],
        |r|Ok((r.get(0)?,r.get(1)?))).storage()?;
    assert!(is_id(&owner));
    assert_ne!(owner,f.account_id);
    assert_ne!(owner,self_id);
    let count:i64=db.query_row("SELECT COUNT(*) FROM events WHERE principal_id=? AND member_id=? AND action='member.created' AND revision=1",
        params![owner,self_id],|r|r.get(0)).storage()?;
    assert_eq!(count,1);
    Ok(())
}

#[test]
fn ia1_session_metadata_comes_from_the_member_at_entry_and_resume() -> Result<()> {
    let dir=folder();
    let mut first=Accounts::new(dir.0.clone())?;
    let family=first.authenticate("Metadata fixture",PASS,true)?;
    let id=family.self_member_id.clone();
    let mut editor=Accounts::new(dir.0.clone())?;
    let f=editor.authenticate("Metadata fixture",PASS,false)?;
    let f=editor.edit_member(&f.token,&id,1,"Current name","selfRole","current")?;
    let session=first.enter(&family.token,&id)?;
    let value=serde_json::to_value(&session).unwrap();
    assert_eq!(value["member"]["id"],id);
    assert_eq!(value["member"]["name"],"Current name");
    assert_eq!(value["member"]["label"],"current");
    assert_eq!(value["member"]["revision"],2);
    assert!(matches!(editor.edit_member(&f.token,&id,2,"While open","selfRole","other"),Err(error_codes::MEMBER_IN_USE)));
    first.lock_current();
    assert!(matches!(editor.edit_member(&f.token,&id,2,"While locked","selfRole","other"),Err(error_codes::MEMBER_IN_USE)));
    let resumed=first.resume_locked(PASS)?;
    let value=serde_json::to_value(&resumed).unwrap();
    assert_eq!(value["member"]["id"],id);
    assert_eq!(value["member"]["name"],"Current name");
    assert_eq!(value["member"]["label"],"current");
    assert_eq!(value["member"]["revision"],2);
    Ok(())
}

#[test]
fn ia1_lock_lease_prevents_archive_even_after_another_process_disables_tray_reminders() -> Result<()> {
    let dir=folder();
    let mut background=Accounts::new(dir.0.clone())?;
    let f=background.authenticate("Tray lease",PASS,true)?;
    let f=background.add_member(&f.token,"Member","child","","")?;
    let id=f.members[1].id.clone();
    let s=background.enter(&f.token,&id)?;
    let mut alerts=background.current()?.read_alerts(&s.token)?;
    alerts.enabled=true;
    background.current()?.save_alerts(&s.token,alerts)?;
    // A real locked app could retain already-armed anonymous tray deadlines.
    background.lock_current();
    let mut editor=Accounts::new(dir.0.clone())?;
    let f=editor.authenticate("Tray lease",PASS,false)?;
    let s=editor.enter(&f.token,&id)?;
    let mut alerts=editor.current()?.read_alerts(&s.token)?;
    alerts.enabled=false;
    editor.current()?.save_alerts(&s.token,alerts)?;
    let f=editor.leave(&s.token)?;
    assert!(matches!(editor.change_member_state(&f.token,&id,1,true),Err(error_codes::MEMBER_IN_USE)));
    background.logout();
    let f=editor.change_member_state(&f.token,&id,1,true)?;
    assert!(editor.enter(&f.token,&id).is_err());
    Ok(())
}
