// Rewind the actual native monotonic clocks; never sleep or depend on wall-clock time.
use super::*;
const PASS: &str = "Synthetic IA2 account!";

struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) { let _=fs::remove_dir_all(&self.0); }
}
fn fixture() -> Result<(Temp,Accounts,Family)> {
    let tmp=Temp(std::env::temp_dir().join(format!("healthdesk-ia2-{}",id()?)));
    let mut accounts=Accounts::new(tmp.0.clone())?;
    let family=accounts.authenticate("Family fixture",PASS,true)?;
    Ok((tmp,accounts,family))
}
fn clocks(a:&Accounts) -> (Instant,Instant) {
    let s=a.signed.as_ref().unwrap();
    (s.last,s.vault.active.as_ref().unwrap().last)
}
fn rewind(a:&mut Accounts,account:u64,member:u64) -> (Instant,Instant) {
    let now=Instant::now();
    let s=a.signed.as_mut().unwrap();
    s.last=now-Duration::from_secs(account);
    s.vault.active.as_mut().unwrap().last=now-Duration::from_secs(member);
    clocks(a)
}
#[test]
fn menu_polling_and_member_background_work_never_extend_inactivity() -> Result<()> {
    let (_tmp,mut a,f)=fixture()?;
    let before=Instant::now()-Duration::from_secs(640);
    a.signed.as_mut().unwrap().last=before;
    let _folder=a.folder(&f.token)?;
    let f=a.refresh(&f.token)?;
    assert_eq!(a.signed.as_ref().unwrap().last,before);
    let f=a.add_member(&f.token,"Example","child","","")?;
    assert_eq!(a.signed.as_ref().unwrap().last,before);
    let profile=a.enter(&f.token,&f.self_member_id)?;
    let t=&profile.token;
    let before=rewind(&mut a,790,800);
    let _folder=a.folder(t)?;
    for _ in 0..2 {
        a.current()?.refresh(t)?;
        a.current()?.private_status(t)?;
        a.current()?.read_alerts(t)?;
        a.current()?.reminder_occurrences(t)?;
        a.current()?.export_snapshot(t)?;
    }
    a.current()?.backup(t,PASS)?;
    assert_eq!(clocks(&a),before);
    assert!(a.touch(&f.token).is_err()); // prior menu ticket is invalid
    assert!(a.touch("not-a-session").is_err());
    assert_eq!(clocks(&a),before);
    a.touch(t)?;
    let after=clocks(&a);
    assert!(after.0>before.0 && after.1>before.1);
    Ok(())
}
#[test]
fn either_clock_locks_whole_member_and_forgets_old_authority() -> Result<()> {
    let (_tmp,mut a,f)=fixture()?;
    let mut session=a.enter(&f.token,&f.self_member_id)?;
    for (account,member) in [(900,1),(1,900)] {
        let old=a.capture_member(&session.token)?;
        rewind(&mut a,account,member);
        assert_eq!(a.validate_member(&session.token),Err(ec::SESSION_LOCKED));
        assert!(a.is_locked_profile());
        assert!(a.signed.is_none());
        assert!(a.expire_if_idle()); // IPC already applied it; event is not lost.
        assert!(!a.expire_if_idle());
        assert!(old.check().is_err());
        let next=a.resume_locked(PASS)?;
        assert_ne!(next.token,session.token);
        assert!(a.revalidate_member(&old).is_err());
        assert!(a.touch(&session.token).is_err());
        session=next;
    }
    let f=a.leave(&session.token)?;
    assert!(a.validate_member(&f.token).is_err());
    a.signed.as_mut().unwrap().last-=Duration::from_secs(901);
    assert!(a.expire_if_idle());
    assert!(!a.is_locked_profile());
    assert!(a.enter(&f.token,&f.self_member_id).is_err());
    assert!(!a.expire_if_idle());
    Ok(())
}
#[test]
fn native_revocation_during_work_rejects_old_results_and_private_tickets() -> Result<()> {
    use PrivateCredential::Password;
    let (_tmp,mut a,f)=fixture()?;
    assert!(a.capture_member(&f.token).is_err());
    let s=a.enter(&f.token,&f.self_member_id)?;
    let old=a.capture_member(&s.token)?;
    let barrier=a.barrier.clone();
    let v=a.current()?;
    let t=&s.token;
    let module=PrivateModule::SafetyCard;
    v.private_init(t,module,PASS,"Synthetic")?;
    let grant=v.private_authorize(t,module,Password(PASS))?;
    let book=serde_json::to_value(v.private_view(t,module,&grant)?).unwrap();
    let input=serde_json::json!({"stamp":book["stamp"],"action":"create","id":"",
        "text":"Synthetic new","reason":"","target":"","name":"","data":""});
    let ticket=v.private_prepare_write(t,module,&grant,&id()?)?;
    let err=v.private_confirm_write_guarded(t,module,&ticket,serde_json::from_value(input).unwrap(),||{
        // Same primitive the native system callback uses, with the vault still borrowed.
        barrier.invalidate(); false
    });
    assert!(matches!(err,Err(ec::SESSION_LOCKED)));
    assert_eq!(old.check(),Err(ec::SESSION_LOCKED));
    assert!(a.expire_if_idle());
    let resumed=a.resume_locked(PASS)?;
    assert!(a.revalidate_member(&old).is_err());
    let v=a.current()?;
    let t=&resumed.token;
    assert!(v.private_read(t,module,&grant).is_err());
    let fresh=v.private_authorize(t,module,Password(PASS))?;
    assert_eq!(serde_json::to_value(v.private_view(t,module,&fresh)?).unwrap(),book); // no partial commit
    Ok(())
}
#[test]
fn watchdog_prunes_v15_keys_and_tickets_without_reading_private_content() -> Result<()> {
    let (_tmp,mut a,f)=fixture()?;
    let s=a.enter(&f.token,&f.self_member_id)?;
    let t=&s.token;
    let m=PrivateModule::SafetyCard;
    let v=a.current()?;
    v.private_init(t,m,PASS,"Synthetic")?;
    v.private_test_advance(t,0)?;
    let grant=v.private_authorize(t,m,PrivateCredential::Password(PASS))?;
    let _ticket=v.private_prepare_write(t,m,&grant,&id()?)?;
    let book=serde_json::to_value(v.private_view(t,m,&grant)?).unwrap();
    let scope=PrivateScope{stamp:book["stamp"].as_str().unwrap().into(),
        bodies:vec![book["records"][0]["id"].as_str().unwrap().into()],
        history:vec![],files:vec![],reviewed:true};
    let _permit=v.private_prepare_selected(t,m,&grant,&id()?,scope)?;
    let counts=|a:&Accounts|a.signed.as_ref().unwrap().vault.active.as_ref().unwrap().private_access.counts_for_test();
    assert_eq!(counts(&a),(1,1,1));
    let clock=clocks(&a);
    a.current()?.private_test_advance(t,120)?;
    assert!(!a.expire_if_idle()); assert_eq!(counts(&a),(1,0,0));
    a.current()?.private_test_advance(t,180)?;
    assert!(!a.expire_if_idle()); assert_eq!(counts(&a),(0,0,0));
    assert_eq!(clocks(&a),clock);
    Ok(())
}
#[test]
fn watchdog_prunes_legacy_private_key_without_another_private_command() -> Result<()> {
    let (_tmp,mut a,f)=fixture()?;
    let s=a.enter(&f.token,&f.self_member_id)?;
    let v=a.current()?;
    let m=PrivateModule::SafetyCard;
    v.create_private(&s.token,m,PASS,"Synthetic")?;
    let _grant=v.unlock_private(&s.token,m,PrivateCredential::Password(PASS))?;
    v.active.as_mut().unwrap().private.as_mut().unwrap().issued-=Duration::from_secs(300);
    let clock=clocks(&a);
    assert!(!a.expire_if_idle());
    assert!(a.signed.as_ref().unwrap().vault.active.as_ref().unwrap().private.is_none());
    assert_eq!(clocks(&a),clock);
    Ok(())
}
#[test]
fn private_write_after_durable_commit_suppresses_result_and_replays_once() -> Result<()> {
    use std::cell::Cell;
    let (_tmp,mut a,f)=fixture()?;
    let s=a.enter(&f.token,&f.self_member_id)?;
    let (t,m)=(&s.token,PrivateModule::SafetyCard);
    let v=a.current()?;
    v.private_init(t,m,PASS,"Synthetic")?;
    let grant=v.private_authorize(t,m,PrivateCredential::Password(PASS))?;
    let before=serde_json::to_value(v.private_view(t,m,&grant)?).unwrap();
    let input=serde_json::json!({"stamp":before["stamp"],"action":"create","id":"",
        "text":"Synthetic once","reason":"","target":"","name":"","data":""});
    let op=id()?;
    let ticket=v.private_prepare_write(t,m,&grant,&op)?;
    let calls=Cell::new(0);
    let result=v.private_confirm_write_guarded(t,m,&ticket,serde_json::from_value(input.clone()).unwrap(),||{
        calls.set(calls.get()+1); calls.get()==2
    });
    assert!(matches!(result,Err(ec::PRIVATE_GRANT_EXPIRED)));
    assert_eq!(calls.get(),2);
    v.private_revoke(t,m,&grant)?;
    let grant=v.private_authorize(t,m,PrivateCredential::Password(PASS))?;
    let after=serde_json::to_value(v.private_view(t,m,&grant)?).unwrap();
    assert_ne!(after["stamp"],before["stamp"]);
    let retry=v.private_prepare_write(t,m,&grant,&op)?;
    v.private_confirm_write(t,m,&retry,serde_json::from_value(input).unwrap())?;
    assert_eq!(serde_json::to_value(v.private_view(t,m,&grant)?).unwrap(),after);
    Ok(())
}

#[test]
fn member_transition_side_effects_only_run_for_the_current_ticket() -> Result<()> {
    use std::cell::Cell;
    let (_tmp, mut a, initial) = fixture()?;
    let count = Cell::new(0);
    let changed = || count.set(count.get()+1);
    let active = a.enter_on_transition(&initial.token,&initial.self_member_id,changed)?;
    assert_eq!(count.get(),1);
    let menu = a.leave_on_transition(&active.token,changed)?;
    let next = a.enter_on_transition(&menu.token,&menu.self_member_id,changed)?;
    assert!(a.leave_on_transition(&active.token,changed).is_err());
    assert!(a.enter_on_transition(&initial.token,&initial.self_member_id,changed).is_err());
    assert_eq!(count.get(),3);
    a.validate_member(&next.token)?;
    // A failed family catalogue read is *after* a valid exit; old state must stay revoked.
    a.signed.as_mut().unwrap().db.execute_batch("ALTER TABLE members RENAME TO unavailable_catalog").storage()?;
    assert!(a.leave_on_transition(&next.token,changed).is_err());
    assert_eq!(count.get(),4);
    assert!(a.validate_member(&next.token).is_err());
    Ok(())
}

#[test]
fn delayed_input_renews_only_until_its_own_deadline_and_never_revives_expired_state() -> Result<()> {
    let (_tmp,mut a,f)=fixture()?;
    let t=a.enter(&f.token,&f.self_member_id)?.token;
    rewind(&mut a,890,890);
    let observed=Instant::now()-Duration::from_secs(30);
    a.touch_at(&t,observed)?;
    assert_eq!(clocks(&a),(observed,observed));
    a.touch_at(&t,observed-Duration::from_secs(5))?;
    assert_eq!(clocks(&a),(observed,observed));
    rewind(&mut a,901,899);
    assert!(a.touch_at(&t,observed).is_err());
    assert!(a.is_locked_profile());
    Ok(())
}
