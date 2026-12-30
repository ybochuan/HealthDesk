use super::*;
use std::path::PathBuf;

const PASS: &str = "T02 synthetic password 2026!";

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Result<Self> {
        let p = std::env::temp_dir().join(format!("sd02-t02-{}", id()?));
        std::fs::create_dir(&p).storage()?;
        Ok(Self(p))
    }
    fn bytes(&self) -> Vec<u8> {
        let path = if let Some(dir) = std::env::var_os("SPORT_FIXTURES") {
            PathBuf::from(dir)
        } else {
            let d = self.0.join("fixtures");
            std::fs::create_dir(&d).unwrap();
            let out = std::process::Command::new(if cfg!(windows) { "python" } else { "python3" })
                .args(["-I", "-B", "-c", include_str!("../../../fixtures/sport-contract/v1/encode.py")])
                .arg(&d).output().unwrap();
            assert!(out.status.success());
            d
        };
        let raw = std::fs::read(path.join("base.fit")).unwrap();
        let sha: [u8;32] = Sha256::digest(&raw).into();
        assert_eq!(sha.iter().map(|v|format!("{v:02x}")).collect::<String>(),
            "d765fbe9791a29c21ced24c861cac18f7c958f9c4d7b726b31128beab1437753");
        raw
    }
}
impl Drop for Scratch {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}
type Stamp = (i64, i64, Vec<(String,String,String,Option<String>)>, Vec<u8>);
fn stamp(a: &mut Accounts, token: &str) -> Result<Stamp> {
    let db = a.current()?.db(token)?;
    Ok((db.query_row("PRAGMA user_version",[],|r|r.get(0)).storage()?,
        db.query_row("SELECT total_changes()",[],|r|r.get(0)).storage()?,
        schema_objects(db)?,
        serde_json::to_vec(&activity::list(db,None)?).storage()?))
}

#[test]
fn t02_native_owner_read_only_preview_and_cancel() -> Result<()> {
    let scratch = Scratch::new()?;
    let raw = scratch.bytes();
    let mut a = Accounts::new_with_barrier(scratch.0.join("accounts"), AccessBarrier::new())?;
    let family = a.authenticate("T02 synthetic",PASS,true)?;
    let session = a.enter(&family.token,&family.self_member_id)?;
    let before = stamp(&mut a,&session.token)?;
    let idle = a.signed()?.last;
    let view = a.sport_preview_utc(&session.token,&raw,DayConfirmation::ConfirmedUtc)?;
    assert_eq!(view.file_hash, <[u8;32]>::from(Sha256::digest(&raw)));
    assert_eq!(view.fact_hash, <[u8;32]>::from(Sha256::digest(include_bytes!("../../../fixtures/sport-contract/v1/base.facts"))));
    assert_eq!(view.elapsed_ms,59000);
    assert_eq!(view.distance_cm,Some(123456));
    assert_eq!(a.sport_inspect(&session.token,&view.ticket)?,view);
    assert_eq!(stamp(&mut a,&session.token)?,before);
    assert_eq!(a.signed()?.last,idle);
    a.sport_cancel(&session.token,&view.ticket)?;
    assert!(a.sport_inspect(&session.token,&view.ticket).is_err());
    assert_eq!(stamp(&mut a,&session.token)?,before);
    Ok(())
}

#[test]
fn t02_member_switch_aba_and_lock_retire_tickets() -> Result<()> {
    let scratch=Scratch::new()?;
    let raw=scratch.bytes();
    let mut a=Accounts::new_with_barrier(scratch.0.join("accounts"),AccessBarrier::new())?;
    let family=a.authenticate("T02 synthetic",PASS,true)?;
    let owner=family.self_member_id.clone();
    let family=a.add_member(&family.token,"Child","child","","")?;
    let other=family.members.iter().find(|m|m.id!=owner).unwrap().id.clone();
    let first=a.enter(&family.token,&owner)?;
    let p=a.sport_preview_utc(&first.token,&raw,DayConfirmation::ConfirmedUtc)?;
    let family=a.leave(&first.token)?;
    assert!(a.sport_preview_utc(&family.token,&raw,DayConfirmation::ConfirmedUtc).is_err());
    let second=a.enter(&family.token,&other)?;
    assert!(a.sport_inspect(&second.token,&p.ticket).is_err());
    assert!(a.sport_inspect(&first.token,&p.ticket).is_err());
    let q=a.sport_preview_utc(&second.token,&raw,DayConfirmation::ConfirmedUtc)?;
    assert_ne!(p.source_id,q.source_id);
    let family=a.leave(&second.token)?;
    let again=a.enter(&family.token,&owner)?;
    assert!(a.sport_inspect(&again.token,&p.ticket).is_err());
    assert!(a.sport_inspect(&again.token,&q.ticket).is_err());
    let r=a.sport_preview_utc(&again.token,&raw,DayConfirmation::ConfirmedUtc)?;
    assert_eq!(p.source_id,r.source_id);
    a.lock_current();
    let resumed=a.resume_locked(PASS)?;
    assert!(a.sport_inspect(&resumed.token,&r.ticket).is_err());
    assert!(activity::list(a.current()?.db(&resumed.token)?,None)?.is_empty());
    Ok(())
}

#[test]
fn t02_real_os_barrier_after_decode_denies_preview() -> Result<()> {
    let scratch=Scratch::new()?;
    let raw=scratch.bytes();
    let barrier=AccessBarrier::new();
    let mut a=Accounts::new_with_barrier(scratch.0.join("accounts"),barrier.clone())?;
    let family=a.authenticate("T02 synthetic",PASS,true)?;
    let session=a.enter(&family.token,&family.self_member_id)?;
    let before=stamp(&mut a,&session.token)?;
    let result=a.sport_preview_with_hook(&session.token,&raw,DayConfirmation::ConfirmedUtc,
        move|| std::thread::spawn(move||barrier.invalidate()).join().unwrap());
    assert_eq!(result.err(),Some(ec::SESSION_LOCKED));
    assert!(a.capture_member(&session.token).is_err());
    let resumed=a.resume_locked(PASS)?;
    let after=stamp(&mut a,&resumed.token)?;
    assert_eq!((after.0,after.2,after.3),(before.0,before.2,before.3));
    assert!(a.current()?.checked(&resumed.token)?.sport_pending.tickets.is_empty());
    Ok(())
}

#[test]
fn t02_tamper_ttl_bounds_and_cancel_are_fail_closed() -> Result<()> {
    let scratch=Scratch::new()?;
    let raw=scratch.bytes();
    let mut a=Accounts::new_with_barrier(scratch.0.join("accounts"),AccessBarrier::new())?;
    let family=a.authenticate("T02 synthetic",PASS,true)?;
    let session=a.enter(&family.token,&family.self_member_id)?;
    let before=stamp(&mut a,&session.token)?;
    assert!(a.sport_preview_utc(&session.token,&raw,DayConfirmation::Unknown).is_err());
    assert!(a.sport_preview_utc(&session.token,&[0;20],DayConfirmation::ConfirmedUtc).is_err());
    assert!(a.sport_preview_utc(&session.token,&vec![0;4*1024*1024+1],DayConfirmation::ConfirmedUtc).is_err());
    let p=a.sport_preview_utc(&session.token,&raw,DayConfirmation::ConfirmedUtc)?;
    a.current()?.checked(&session.token)?.sport_pending.tickets.get_mut(&p.ticket).unwrap().raw[0]^=1;
    assert!(a.sport_inspect(&session.token,&p.ticket).is_err());
    assert!(a.sport_cancel(&session.token,&p.ticket).is_err());
    assert!(!a.current()?.checked(&session.token)?.sport_pending.tickets.contains_key(&p.ticket));
    let mut tickets=Vec::new();
    for _ in 0..20 { tickets.push(a.sport_preview_utc(&session.token,&raw,DayConfirmation::ConfirmedUtc)?.ticket); }
    assert!(a.sport_preview_utc(&session.token,&raw,DayConfirmation::ConfirmedUtc).is_err());
    a.current()?.checked(&session.token)?.sport_pending.tickets.get_mut(&tickets[0]).unwrap().deadline=Instant::now()-Duration::from_secs(1);
    assert!(a.sport_inspect(&session.token,&tickets[0]).is_err());
    let r=a.sport_preview_utc(&session.token,&raw,DayConfirmation::ConfirmedUtc)?;
    a.sport_cancel(&session.token,&r.ticket)?;
    assert_eq!(stamp(&mut a,&session.token)?,before);
    Ok(())
}

#[test]
fn t02_existing_activity_revision_invalidates_readonly_ticket() -> Result<()> {
    let scratch=Scratch::new()?;
    let raw=scratch.bytes();
    let mut a=Accounts::new_with_barrier(scratch.0.join("accounts"),AccessBarrier::new())?;
    let family=a.authenticate("T02 synthetic",PASS,true)?;
    let session=a.enter(&family.token,&family.self_member_id)?;
    let p=a.sport_preview_utc(&session.token,&raw,DayConfirmation::ConfirmedUtc)?;
    let change: activity::ActivityChange=serde_json::from_value(serde_json::json!({
        "id":id()?,"operation":id()?,"expected":0,"action":"create",
        "row":{"kind":"run","intensity":"light","distance":"1.500","steps":"","midnights":[],
            "start":{"date":"2026-12-20","time":"14:00","offset":0,"zone":"UTC"},
            "end":{"date":"2026-12-20","time":"14:15","offset":0,"zone":"UTC"},"note":"synthetic"},
        "reason":""
    })).storage()?;
    a.current()?.save_activity(&session.token,change)?;
    let after=stamp(&mut a,&session.token)?;
    assert_eq!(a.sport_inspect(&session.token,&p.ticket).err(),Some(ec::RECORD_REVISION_CONFLICT));
    assert_eq!(stamp(&mut a,&session.token)?,after);
    Ok(())
}


#[test]
fn t02_two_accounts_same_file_have_distinct_native_scope() -> Result<()> {
    let scratch=Scratch::new()?;
    let raw=scratch.bytes();
    let mut a=Accounts::new_with_barrier(scratch.0.join("accounts"),AccessBarrier::new())?;
    let one=a.authenticate("T02 owner one",PASS,true)?;
    let s=a.enter(&one.token,&one.self_member_id)?;
    let p=a.sport_preview_utc(&s.token,&raw,DayConfirmation::ConfirmedUtc)?;
    a.logout();
    let two=a.authenticate("T02 owner two",PASS,true)?;
    let t=a.enter(&two.token,&two.self_member_id)?;
    let q=a.sport_preview_utc(&t.token,&raw,DayConfirmation::ConfirmedUtc)?;
    assert_ne!(p.source_id,q.source_id);
    assert_eq!(p.fact_hash,q.fact_hash);
    assert!(a.sport_inspect(&t.token,&p.ticket).is_err());
    assert!(activity::list(a.current()?.db(&t.token)?,None)?.is_empty());
    Ok(())
}

// Exercise the same final delivery fence at the exact frozen ticket boundary,
// without slowing or overriding the real session/barrier clock.
#[test]
fn t02_final_delivery_fence_checks_exact_deadline_and_real_guard() -> Result<()> {
    let scratch=Scratch::new()?;
    let raw=scratch.bytes();
    let barrier=AccessBarrier::new();
    let mut a=Accounts::new_with_barrier(scratch.0.join("accounts"),barrier.clone())?;
    let family=a.authenticate("T02 synthetic",PASS,true)?;
    let session=a.enter(&family.token,&family.self_member_id)?;
    let p=a.sport_preview_utc(&session.token,&raw,DayConfirmation::ConfirmedUtc)?;
    let held=a.current()?.checked(&session.token)?.sport_pending.tickets.get(&p.ticket).unwrap();
    assert!(held.check_delivery(held.deadline-Duration::from_secs(1)).is_ok());
    assert_eq!(held.check_delivery(held.deadline),Err(ec::SESSION_LOCKED));
    std::thread::spawn(move||barrier.invalidate()).join().unwrap();
    assert_eq!(held.check_delivery(Instant::now()),Err(ec::SESSION_LOCKED));
    Ok(())
}


// T02-B PROSPECTIVE RED TESTS — NOT EXECUTED. No implementation in this branch.
fn day(offset_minutes: i32, date: &str) -> DayConfirmation {
    DayConfirmation::ConfirmedFixed {
        offset_minutes,
        local_start: chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").unwrap(),
    }
}
fn ms(s: &str) -> u64 {
    chrono::DateTime::parse_from_rfc3339(s).unwrap().timestamp_millis().try_into().unwrap()
}

#[test]
fn t02_b_explicit_offset_is_bound_to_actual_local_date_and_raw_fact() -> Result<()> {
    let scratch=Scratch::new()?;
    let raw=scratch.bytes();
    let mut a=Accounts::new_with_barrier(scratch.0.join("accounts"),AccessBarrier::new())?;
    let family=a.authenticate("T02 synthetic",PASS,true)?;
    let session=a.enter(&family.token,&family.self_member_id)?;
    let before=stamp(&mut a,&session.token)?;
    let utc=a.sport_preview_utc(&session.token,&raw,DayConfirmation::ConfirmedUtc)?;
    let east=a.sport_preview_utc(&session.token,&raw,day(480,"2026-12-01"))?;
    let west=a.sport_preview_utc(&session.token,&raw,day(-300,"2026-11-30"))?;
    assert_eq!(east.projection.offset_minutes,480);
    assert_eq!(west.projection.start_local_date,"2026-11-30");
    assert_eq!(utc.source_id,east.source_id);
    assert_eq!(utc.fact_hash,west.fact_hash);
    assert_ne!(utc.projection_digest,east.projection_digest);
    for invalid in [DayConfirmation::Unknown, day(480,"2026-11-30"),
                    day(841,"2026-12-01"),day(-841,"2026-11-30"),day(0,"2026-12-01")] {
        assert_eq!(a.sport_preview_utc(&session.token,&raw,invalid).err(),Some(ec::INPUT_INVALID));
    }
    for valid in [day(840,"2026-12-01"),day(-840,"2026-11-30")] {
        assert!(a.sport_preview_utc(&session.token,&raw,valid).is_ok());
    }
    assert_eq!(a.sport_inspect(&session.token,&west.ticket)?,west);
    a.current()?.checked(&session.token)?.sport_pending.tickets.get_mut(&east.ticket).unwrap()
        .preview.day=DayConfirmation::ConfirmedUtc;
    assert_eq!(a.sport_inspect(&session.token,&east.ticket).err(),Some(ec::INPUT_INVALID));
    assert_eq!(stamp(&mut a,&session.token)?,before);
    Ok(())
}

#[test]
fn t02_b_projection_cross_midnight_uses_existing_minute_rounding() -> Result<()> {
    let a=ms("2026-11-30T15:59:00Z");
    let b=ms("2026-11-30T16:00:00Z");
    let p=project_day(a,b,Some(123456),day(480,"2026-11-30"))?;
    assert_eq!(p.start_local_date,"2026-11-30");
    assert_eq!(p.end_local_date,"2026-12-01");
    assert_eq!(p.midnight_utc_minutes,vec![(b/60000) as i64]);
    assert_eq!(p.end_minute-p.start_minute,1);
    assert_eq!(p.distance_km.as_deref(),Some("1.235"));
    let p=project_day(a+1000,a+30000,None,day(480,"2026-11-30"))?;
    assert_eq!(p.end_minute-p.start_minute,1);
    assert!(p.distance_km.is_none());
    let p=project_day(a,a+90000,Some(0),day(480,"2026-11-30"))?;
    assert_eq!(p.end_minute-p.start_minute,2);
    assert_eq!(p.distance_km.as_deref(),Some("0.000"));
    assert!(project_day(b,a,None,DayConfirmation::ConfirmedUtc).is_err());
    Ok(())
}

#[test]
fn t02_b_staging_duplicate_conflict_and_different_bytes_are_not_commit_proof() -> Result<()> {
    let scratch=Scratch::new()?;
    let raw=scratch.bytes();
    let dir=std::env::var_os("SPORT_FIXTURES").map(PathBuf::from).unwrap_or_else(||scratch.0.join("fixtures"));
    let different=std::fs::read(dir.join("legacy.fit")).unwrap();
    assert_eq!(hash(&different).iter().map(|v|format!("{v:02x}")).collect::<String>(),
        "b4396c08c8182379fa0e6a27c348a8c76351be0943c3399f4661f68058ee9f83");
    let mut a=Accounts::new_with_barrier(scratch.0.join("accounts"),AccessBarrier::new())?;
    let family=a.authenticate("T02 synthetic",PASS,true)?;
    let session=a.enter(&family.token,&family.self_member_id)?;
    let before=stamp(&mut a,&session.token)?;
    let p=a.sport_preview_utc(&session.token,&raw,DayConfirmation::ConfirmedUtc)?;
    let initial=a.sport_review(&session.token,&p.ticket)?;
    assert!(!initial.exact_staged_duplicate && !initial.staged_source_conflict && !initial.possible_staged_duplicate);
    assert_eq!(initial.persisted_fit, PersistedFitReview::Unknown);
    let q=a.sport_preview_utc(&session.token,&raw,DayConfirmation::ConfirmedUtc)?;
    assert!(a.sport_review(&session.token,&q.ticket)?.exact_staged_duplicate);
    let r=a.sport_preview_utc(&session.token,&raw,day(480,"2026-12-01"))?;
    assert!(a.sport_review(&session.token,&r.ticket)?.staged_source_conflict);
    let s=a.sport_preview_utc(&session.token,&different,DayConfirmation::ConfirmedUtc)?;
    assert_eq!(p.fact_hash,s.fact_hash);
    assert_ne!(p.source_id,s.source_id);
    let review=a.sport_review(&session.token,&s.ticket)?;
    assert!(review.possible_staged_duplicate);
    assert!(!review.exact_staged_duplicate);
    a.sport_cancel(&session.token,&q.ticket)?;
    a.sport_cancel(&session.token,&r.ticket)?;
    a.sport_cancel(&session.token,&s.ticket)?;
    let clean=a.sport_review(&session.token,&p.ticket)?;
    assert!(!clean.exact_staged_duplicate && !clean.staged_source_conflict && !clean.possible_staged_duplicate);
    assert_eq!(a.sport_inspect(&session.token,&p.ticket)?,p);
    assert_eq!(stamp(&mut a,&session.token)?,before);
    Ok(())
}

#[test]
fn t02_b_legacy_active_fold_and_half_open_projected_overlap() -> Result<()> {
    let scratch=Scratch::new()?;
    let raw=scratch.bytes();
    let mut a=Accounts::new_with_barrier(scratch.0.join("accounts"),AccessBarrier::new())?;
    let family=a.authenticate("T02 synthetic",PASS,true)?;
    let session=a.enter(&family.token,&family.self_member_id)?;
    let key=id()?;
    let create=|k:&str,from:&str,to:&str|->Result<activity::ActivityChange>{
        serde_json::from_value(serde_json::json!({
            "id":k,"operation":id()?,"expected":0,"action":"create",
            "row":{"kind":"run","intensity":"light","distance":"1.000","steps":"","midnights":[],
                "start":{"date":"2026-12-01","time":from,"offset":0,"zone":"UTC"},
                "end":{"date":"2026-12-01","time":to,"offset":0,"zone":"UTC"},"note":""},"reason":""
        })).storage()
    };
    a.current()?.save_activity(&session.token,create(&key,"00:00","00:01")?)?;
    a.current()?.save_activity(&session.token,create(&id()?,"00:01","00:02")?)?;
    let before=stamp(&mut a,&session.token)?;
    let p=a.sport_preview_utc(&session.token,&raw,DayConfirmation::ConfirmedUtc)?;
    assert!(a.sport_review(&session.token,&p.ticket)?.legacy_projection_overlap);
    assert_eq!(stamp(&mut a,&session.token)?,before);
    let action=|expected,action:&str|->Result<activity::ActivityChange>{
        serde_json::from_value(serde_json::json!({"id":key,"operation":id()?,
            "expected":expected,"action":action,"row":null,"reason":"synthetic review"})).storage()
    };
    a.current()?.save_activity(&session.token,action(1,"voidResult")?)?;
    assert_eq!(a.sport_review(&session.token,&p.ticket).err(),Some(ec::RECORD_REVISION_CONFLICT));
    let q=a.sport_preview_utc(&session.token,&raw,DayConfirmation::ConfirmedUtc)?;
    assert!(!a.sport_review(&session.token,&q.ticket)?.legacy_projection_overlap);
    a.current()?.save_activity(&session.token,action(2,"reinstate")?)?;
    let r=a.sport_preview_utc(&session.token,&raw,DayConfirmation::ConfirmedUtc)?;
    assert!(a.sport_review(&session.token,&r.ticket)?.legacy_projection_overlap);
    Ok(())
}


// Compare-tickets must remain valid until actual review delivery, not merely
// while the classification is computed. No sleeps or simulated member guards.
#[test]
fn t02_b_comparison_ticket_expiry_before_delivery_denies_and_cleans() -> Result<()> {
    let scratch=Scratch::new()?;
    let raw=scratch.bytes();
    let mut a=Accounts::new_with_barrier(scratch.0.join("accounts"),AccessBarrier::new())?;
    let family=a.authenticate("T02 synthetic",PASS,true)?;
    let session=a.enter(&family.token,&family.self_member_id)?;
    let before=stamp(&mut a,&session.token)?;
    let p=a.sport_preview_utc(&session.token,&raw,DayConfirmation::ConfirmedUtc)?;
    let q=a.sport_preview_utc(&session.token,&raw,DayConfirmation::ConfirmedUtc)?;
    assert!(a.sport_review(&session.token,&p.ticket)?.exact_staged_duplicate);
    let result=a.sport_review_with_hook(&session.token,&p.ticket,|a|{
        // Deterministic comparison-ticket boundary only; the original member
        // authority, absolute lease and selected ticket are untouched.
        a.current()?.checked(&session.token)?.sport_pending.tickets.get_mut(&q.ticket).unwrap().deadline=
            Instant::now()-Duration::from_secs(1);
        Ok(())
    });
    assert_eq!(result.err(),Some(ec::SESSION_LOCKED));
    assert!(!a.current()?.checked(&session.token)?.sport_pending.tickets.contains_key(&q.ticket));
    assert!(!a.sport_review(&session.token,&p.ticket)?.exact_staged_duplicate);
    assert_eq!(stamp(&mut a,&session.token)?,before);
    Ok(())
}

#[test]
fn t02_b_comparison_raw_corruption_denies_and_drops_only_bad_ticket() -> Result<()> {
    let scratch=Scratch::new()?;
    let raw=scratch.bytes();
    let mut a=Accounts::new_with_barrier(scratch.0.join("accounts"),AccessBarrier::new())?;
    let family=a.authenticate("T02 synthetic",PASS,true)?;
    let session=a.enter(&family.token,&family.self_member_id)?;
    let before=stamp(&mut a,&session.token)?;
    let p=a.sport_preview_utc(&session.token,&raw,DayConfirmation::ConfirmedUtc)?;
    let q=a.sport_preview_utc(&session.token,&raw,DayConfirmation::ConfirmedUtc)?;
    a.current()?.checked(&session.token)?.sport_pending.tickets.get_mut(&q.ticket).unwrap().raw[0]^=1;
    assert_eq!(a.sport_review(&session.token,&p.ticket).err(),Some(ec::INPUT_INVALID));
    assert!(!a.current()?.checked(&session.token)?.sport_pending.tickets.contains_key(&q.ticket));
    assert_eq!(a.sport_inspect(&session.token,&p.ticket)?,p);
    assert!(!a.sport_review(&session.token,&p.ticket)?.exact_staged_duplicate);
    assert_eq!(stamp(&mut a,&session.token)?,before);
    Ok(())
}


// T02-C: native read-only review across existing legacy activity history,
// separate Accounts connections, real revocation and owner scope.
fn t02_c_view(a: &mut Accounts, token: &str, raw: &[u8], expected_overlap: bool) -> Result<SportPreview> {
    let before=stamp(a,token)?;
    let p=a.sport_preview_utc(token,raw,DayConfirmation::ConfirmedUtc)?;
    let v=a.sport_review(token,&p.ticket)?;
    assert_eq!(v.legacy_projection_overlap,expected_overlap);
    assert_eq!(v.persisted_fit,PersistedFitReview::Unknown);
    assert_eq!(stamp(a,token)?,before);
    Ok(p)
}
fn t02_c_manual(key: &str, from: &str, to: &str) -> Result<activity::ActivityChange> {
    serde_json::from_value(serde_json::json!({
        "id":key,"operation":id()?,"expected":0,"action":"create",
        "row":{"kind":"run","intensity":"light","distance":"1.000","steps":"","midnights":[],
            "start":{"date":"2026-12-01","time":from,"offset":0,"zone":"UTC"},
            "end":{"date":"2026-12-01","time":to,"offset":0,"zone":"UTC"},"note":""},"reason":""
    })).storage()
}
fn t02_c_tcx(target: &str, attach: bool, hashchar: &str, start: &str) -> Result<TcxRequest> {
    serde_json::from_value(serde_json::json!({
        "action":"Import","choices":[{"target":target,"attach":attach,"source":{
            "hash":hashchar.repeat(64),"file":"fixture.tcx","index":1,
            "device":"Synthetic","id":start,"sport":"Running",
            "laps":[{"start":start,"seconds":"59.000","metres":"120.000","steps":""}]
        }}]
    })).storage()
}

#[test]
fn t02_c_tcx_import_attach_select_undo_updates_readonly_review() -> Result<()> {
    let scratch=Scratch::new()?;
    let raw=scratch.bytes();
    let mut a=Accounts::new_with_barrier(scratch.0.join("accounts"),AccessBarrier::new())?;
    let f=a.authenticate("T02 synthetic",PASS,true)?;
    let s=a.enter(&f.token,&f.self_member_id)?;
    let token=&s.token;
    let p0=t02_c_view(&mut a,token,&raw,false)?;
    let standalone=id()?;
    let imported=a.current()?.change_tcx(token,0,t02_c_tcx(&standalone,false,"a","2026-12-01T00:00:00Z")?)?;
    assert_eq!(a.sport_review(token,&p0.ticket).err(),Some(ec::RECORD_REVISION_CONFLICT));
    let p1=t02_c_view(&mut a,token,&raw,true)?;
    let payload=serde_json::to_value(&imported[0]).storage()?;
    let undo:TcxRequest=serde_json::from_value(serde_json::json!({"action":"Undo","batch":payload["edit"]["reason"]})).storage()?;
    let undone=a.current()?.change_tcx(token,imported.len(),undo)?;
    assert_eq!(a.sport_review(token,&p1.ticket).err(),Some(ec::RECORD_REVISION_CONFLICT));
    let p2=t02_c_view(&mut a,token,&raw,false)?;
    assert!(activity::ordinary_export_records(&undone)?.is_empty());
    let key=id()?;
    let manual=a.current()?.save_activity(token,t02_c_manual(&key,"00:00","00:03")?)?;
    assert_eq!(a.sport_review(token,&p2.ticket).err(),Some(ec::RECORD_REVISION_CONFLICT));
    let p3=t02_c_view(&mut a,token,&raw,true)?;
    let attached=a.current()?.change_tcx(token,manual.len(),t02_c_tcx(&key,true,"b","2026-12-01T00:02:00Z")?)?;
    assert_eq!(a.sport_review(token,&p3.ticket).err(),Some(ec::RECORD_REVISION_CONFLICT));
    let p4=t02_c_view(&mut a,token,&raw,true)?;
    let v=activity::ordinary_export_records(&attached)?;
    assert_eq!(v.len(),1);assert!(!v[0].source_imported);
    let payload=serde_json::to_value(attached.last().ok_or(ec::INPUT_INVALID)?).storage()?;
    let select:TcxRequest=serde_json::from_value(serde_json::json!({"action":"Select","target":key,"operation":payload["edit"]["operation"]})).storage()?;
    let selected=a.current()?.change_tcx(token,attached.len(),select)?;
    assert_eq!(a.sport_review(token,&p4.ticket).err(),Some(ec::RECORD_REVISION_CONFLICT));
    let p5=t02_c_view(&mut a,token,&raw,false)?;
    let v=activity::ordinary_export_records(&selected)?;
    assert_eq!(v.len(),1);assert!(v[0].source_imported);
    let undo:TcxRequest=serde_json::from_value(serde_json::json!({"action":"Undo","batch":payload["edit"]["reason"]})).storage()?;
    let restored=a.current()?.change_tcx(token,selected.len(),undo)?;
    assert_eq!(a.sport_review(token,&p5.ticket).err(),Some(ec::RECORD_REVISION_CONFLICT));
    let p6=t02_c_view(&mut a,token,&raw,true)?;
    assert_eq!(p0.source_id,p6.source_id);
    assert_eq!(p0.fact_hash,p6.fact_hash);
    let v=activity::ordinary_export_records(&restored)?;
    assert_eq!(v.len(),1);assert!(!v[0].source_imported);
    assert_eq!(v[0].distance,"1.000");
    Ok(())
}

#[test]
fn t02_c_second_native_connection_changes_history_after_review() -> Result<()> {
    let scratch=Scratch::new()?;
    let raw=scratch.bytes();
    let root=scratch.0.join("accounts");
    let mut a=Accounts::new_with_barrier(root.clone(),AccessBarrier::new())?;
    let f=a.authenticate("T02 synthetic",PASS,true)?;
    let mut b=Accounts::new(root)?;
    let fb=b.authenticate("T02 synthetic",PASS,false)?;
    let sa=a.enter(&f.token,&f.self_member_id)?;
    let sb=b.enter(&fb.token,&fb.self_member_id)?;
    let before=stamp(&mut a,&sa.token)?;
    let p=t02_c_view(&mut a,&sa.token,&raw,false)?;
    let q=t02_c_view(&mut a,&sa.token,&raw,false)?;
    assert!(a.sport_review(&sa.token,&p.ticket)?.exact_staged_duplicate);
    let mut committed=None;
    let result=a.sport_review_with_hook(&sa.token,&p.ticket,|_|{
        committed=Some(b.current()?.save_activity(&sb.token,t02_c_manual(&id()?,"00:00","00:02")?)?);
        Ok(())
    });
    assert_eq!(result.err(),Some(ec::RECORD_REVISION_CONFLICT));
    assert!(!a.current()?.checked(&sa.token)?.sport_pending.tickets.contains_key(&p.ticket));
    assert!(!a.current()?.checked(&sa.token)?.sport_pending.tickets.contains_key(&q.ticket));
    let committed=committed.unwrap();
    assert_eq!(activity::list(a.current()?.db(&sa.token)?,None)?,committed);
    assert_eq!(activity::list(b.current()?.db(&sb.token)?,None)?,committed);
    let after=stamp(&mut a,&sa.token)?;
    assert_eq!((after.0,after.1,after.2),(before.0,before.1,before.2));
    assert_eq!(committed.len(),1);
    let p2=t02_c_view(&mut a,&sa.token,&raw,true)?;
    assert_eq!(p.source_id,p2.source_id);
    assert_eq!(p.fact_hash,p2.fact_hash);
    assert!(!a.sport_review(&sa.token,&p2.ticket)?.exact_staged_duplicate);
    Ok(())
}

#[test]
fn t02_c_review_final_actual_barrier_retires_owner() -> Result<()> {
    let scratch=Scratch::new()?;
    let raw=scratch.bytes();
    let barrier=AccessBarrier::new();
    let mut a=Accounts::new_with_barrier(scratch.0.join("accounts"),barrier.clone())?;
    let f=a.authenticate("T02 synthetic",PASS,true)?;
    let s=a.enter(&f.token,&f.self_member_id)?;
    let before=stamp(&mut a,&s.token)?;
    let idle=a.signed()?.last;
    let p=t02_c_view(&mut a,&s.token,&raw,false)?;
    let q=t02_c_view(&mut a,&s.token,&raw,false)?;
    assert!(a.sport_review(&s.token,&p.ticket)?.exact_staged_duplicate);
    assert_eq!(a.signed()?.last,idle);
    let result=a.sport_review_with_hook(&s.token,&p.ticket,move |_|{
        std::thread::spawn(move||barrier.invalidate()).join().unwrap();Ok(())
    });
    assert_eq!(result.err(),Some(ec::SESSION_LOCKED));
    assert!(a.capture_member(&s.token).is_err());
    let resumed=a.resume_locked(PASS)?;
    assert!(a.sport_review(&resumed.token,&p.ticket).is_err());
    assert!(a.sport_review(&resumed.token,&q.ticket).is_err());
    assert!(a.current()?.checked(&resumed.token)?.sport_pending.tickets.is_empty());
    let after=stamp(&mut a,&resumed.token)?;
    assert_eq!((after.0,after.2,after.3),(before.0,before.2,before.3));
    Ok(())
}

#[test]
fn t02_c_same_file_review_remains_local_to_member_and_account() -> Result<()> {
    let scratch=Scratch::new()?;
    let raw=scratch.bytes();
    let mut a=Accounts::new_with_barrier(scratch.0.join("accounts"),AccessBarrier::new())?;
    let f=a.authenticate("T02 owner one",PASS,true)?;
    let owner=f.self_member_id.clone();
    let f=a.add_member(&f.token,"Synthetic child","child","","")?;
    let child=f.members.iter().find(|m|m.id!=owner).unwrap().id.clone();
    let s=a.enter(&f.token,&owner)?;
    let p=t02_c_view(&mut a,&s.token,&raw,false)?;
    let q=t02_c_view(&mut a,&s.token,&raw,false)?;
    assert!(a.sport_review(&s.token,&p.ticket)?.exact_staged_duplicate);
    let f=a.leave(&s.token)?;
    let c=a.enter(&f.token,&child)?;
    assert!(a.sport_review(&c.token,&p.ticket).is_err());
    let cp=t02_c_view(&mut a,&c.token,&raw,false)?;
    assert_ne!(cp.source_id,p.source_id);
    let check=a.sport_review(&c.token,&cp.ticket)?;
    assert!(!check.exact_staged_duplicate && !check.possible_staged_duplicate && !check.staged_source_conflict);
    let f=a.leave(&c.token)?;
    let again=a.enter(&f.token,&owner)?;
    assert!(a.sport_review(&again.token,&q.ticket).is_err());
    let same=t02_c_view(&mut a,&again.token,&raw,false)?;
    assert_eq!(p.source_id,same.source_id);
    assert!(!a.sport_review(&again.token,&same.ticket)?.exact_staged_duplicate);
    a.logout();
    let other=a.authenticate("T02 owner two",PASS,true)?;
    let os=a.enter(&other.token,&other.self_member_id)?;
    assert!(a.sport_review(&os.token,&same.ticket).is_err());
    let op=t02_c_view(&mut a,&os.token,&raw,false)?;
    assert_ne!(op.source_id,p.source_id);
    let check=a.sport_review(&os.token,&op.ticket)?;
    assert!(!check.exact_staged_duplicate && !check.possible_staged_duplicate && !check.staged_source_conflict);
    assert_eq!(check.persisted_fit,PersistedFitReview::Unknown);
    Ok(())
}

#[test]
fn t02_c_precise_nonoverlap_can_collide_in_legacy_minute_projection() -> Result<()> {
    let a=ms("2026-11-30T15:59:40Z");
    let b=ms("2026-11-30T15:59:50Z");
    let c=ms("2026-11-30T15:59:51Z");
    let d=ms("2026-11-30T15:59:59Z");
    let p=project_day(a,b,None,day(480,"2026-11-30"))?;
    let q=project_day(c,d,None,day(480,"2026-11-30"))?;
    assert!(b<c);
    assert!(overlaps((p.start_minute,p.end_minute),(q.start_minute,q.end_minute)));
    assert_eq!(p.exact_end_local_date,"2026-11-30");
    assert_eq!(p.end_local_date,"2026-12-01");
    assert_eq!(p.midnight_utc_minutes,vec![p.end_minute]);
    assert!(project_day(a,a+604800001,None,DayConfirmation::ConfirmedUtc).is_err());
    assert!(project_day(a,b,None,DayConfirmation::Unknown).is_err());
    assert!(project_day(u64::MAX-1000,u64::MAX,None,DayConfirmation::ConfirmedUtc).is_err());
    Ok(())
}


// T03-A: staged typed reference proof in the legacy layout; no actual sport
// event can be persisted. Only the explicitly negative synthetic probe inserts
// an illegal old-layout payload, and it must rollback.
fn t03_a_raw_rows(a: &mut Accounts, token: &str) -> Result<Vec<(i64,String)>> {
    let db=a.current()?.db(token)?;
    let mut stmt=db.prepare("SELECT seq,payload FROM activity_events ORDER BY seq").storage()?;
    let rows=stmt.query_map([],|r|Ok((r.get(0)?,r.get(1)?))).storage()?;
    rows.collect::<rusqlite::Result<_>>().storage()
}

#[test]
fn t03_a_strict_staged_ref_shape_and_no_tcx_or_missing_claim() -> Result<()> {
    let scratch=Scratch::new()?;
    let raw=scratch.bytes();
    let mut a=Accounts::new_with_barrier(scratch.0.join("accounts"),AccessBarrier::new())?;
    let f=a.authenticate("T03 synthetic",PASS,true)?;
    let s=a.enter(&f.token,&f.self_member_id)?;
    let before=stamp(&mut a,&s.token)?;
    let p=a.sport_preview_utc(&s.token,&raw,DayConfirmation::ConfirmedUtc)?;
    let claim=StagedSportRef::from_preview(&p);
    assert_eq!(claim.schema_version,1);
    assert_eq!(claim.source_revision,1);
    assert_eq!(claim.locator,"session/0");
    assert_eq!(claim.source_id,p.source_id);
    let json=serde_json::to_value(&claim).storage()?;
    let round:StagedSportRef=serde_json::from_value(json.clone()).storage()?;
    assert_eq!(round,claim);
    let mut unknown=json.clone();unknown["future"]=serde_json::json!(true);
    assert!(serde_json::from_value::<StagedSportRef>(unknown).is_err());
    for field in ["source_id","source_revision","file_hash","fact_hash","projection_digest","locator"] {
        let mut missing=json.clone();missing.as_object_mut().unwrap().remove(field);
        assert!(serde_json::from_value::<StagedSportRef>(missing).is_err());
    }
    assert_eq!(a.sport_ref_probe(&s.token,&p.ticket,None,false,RefProbeMode::ProofOnly).err(),Some(ec::INPUT_INVALID));
    assert_eq!(a.sport_ref_probe(&s.token,&p.ticket,Some(&claim),true,RefProbeMode::ProofOnly).err(),Some(ec::INPUT_INVALID));
    a.sport_ref_probe(&s.token,&p.ticket,Some(&claim),false,RefProbeMode::ProofOnly)?;
    assert_eq!(a.sport_review(&s.token,&p.ticket)?.persisted_fit,PersistedFitReview::Unknown);
    assert_eq!(stamp(&mut a,&s.token)?,before);
    Ok(())
}

#[test]
fn t03_a_staged_ref_wrong_scope_tamper_or_expired_is_denied() -> Result<()> {
    let scratch=Scratch::new()?;
    let raw=scratch.bytes();
    let mut a=Accounts::new_with_barrier(scratch.0.join("accounts"),AccessBarrier::new())?;
    let f=a.authenticate("T03 synthetic",PASS,true)?;
    let owner=f.self_member_id.clone();
    let f=a.add_member(&f.token,"Synthetic child","child","","")?;
    let child=f.members.iter().find(|m|m.id!=owner).unwrap().id.clone();
    let s=a.enter(&f.token,&owner)?;
    let before=stamp(&mut a,&s.token)?;
    let p=a.sport_preview_utc(&s.token,&raw,DayConfirmation::ConfirmedUtc)?;
    let claim=StagedSportRef::from_preview(&p);
    let mut bad=Vec::new();
    let mut c=claim.clone();c.schema_version+=1;bad.push(c);
    let mut c=claim.clone();c.source_revision+=1;bad.push(c);
    let mut c=claim.clone();c.parser_version+=1;bad.push(c);
    let mut c=claim.clone();c.locator="session/1".into();bad.push(c);
    let mut c=claim.clone();c.source_kind="TCX".into();bad.push(c);
    let mut c=claim.clone();c.source_id[0]^=1;bad.push(c);
    let mut c=claim.clone();c.file_hash[0]^=1;bad.push(c);
    let mut c=claim.clone();c.fact_hash[0]^=1;bad.push(c);
    let mut c=claim.clone();c.projection_digest[0]^=1;bad.push(c);
    for bad_claim in bad {
        assert_eq!(a.sport_ref_probe(&s.token,&p.ticket,Some(&bad_claim),false,RefProbeMode::ProofOnly).err(),Some(ec::INPUT_INVALID));
    }
    a.sport_ref_probe(&s.token,&p.ticket,Some(&claim),false,RefProbeMode::ProofOnly)?;
    assert_eq!(stamp(&mut a,&s.token)?,before);
    let f=a.leave(&s.token)?;
    let c=a.enter(&f.token,&child)?;
    let child_before=stamp(&mut a,&c.token)?;
    assert_eq!(a.sport_ref_probe(&c.token,&p.ticket,Some(&claim),false,RefProbeMode::ProofOnly).err(),Some(ec::SESSION_LOCKED));
    let cp=a.sport_preview_utc(&c.token,&raw,DayConfirmation::ConfirmedUtc)?;
    let child_claim=StagedSportRef::from_preview(&cp);
    assert_ne!(claim.source_id,child_claim.source_id);
    assert_eq!(a.sport_ref_probe(&c.token,&cp.ticket,Some(&claim),false,RefProbeMode::ProofOnly).err(),Some(ec::INPUT_INVALID));
    a.sport_ref_probe(&c.token,&cp.ticket,Some(&child_claim),false,RefProbeMode::ProofOnly)?;
    a.current()?.checked(&c.token)?.sport_pending.tickets.get_mut(&cp.ticket).unwrap().deadline=
        Instant::now()-Duration::from_secs(1);
    assert_eq!(a.sport_ref_probe(&c.token,&cp.ticket,Some(&child_claim),false,RefProbeMode::ProofOnly).err(),Some(ec::SESSION_LOCKED));
    assert!(!a.current()?.checked(&c.token)?.sport_pending.tickets.contains_key(&cp.ticket));
    assert_eq!(stamp(&mut a,&c.token)?,child_before);
    Ok(())
}

#[test]
fn t03_a_real_legacy_transaction_rejects_sportref_and_rolls_back_reopen() -> Result<()> {
    let scratch=Scratch::new()?;
    let raw=scratch.bytes();
    let mut a=Accounts::new_with_barrier(scratch.0.join("accounts"),AccessBarrier::new())?;
    let f=a.authenticate("T03 synthetic",PASS,true)?;
    let s=a.enter(&f.token,&f.self_member_id)?;
    let events=a.current()?.save_activity(&s.token,t02_c_manual(&id()?,"02:00","02:01")?)?;
    let before=stamp(&mut a,&s.token)?;
    let rows=t03_a_raw_rows(&mut a,&s.token)?;
    let p=a.sport_preview_utc(&s.token,&raw,DayConfirmation::ConfirmedUtc)?;
    let claim=StagedSportRef::from_preview(&p);
    let old=serde_json::to_value(&events[0]).storage()?;
    assert_eq!(serde_json::from_value::<activity::ActivityEvent>(old.clone()).storage()?,events[0]);
    let mut unsupported=old.clone();unsupported["sportRef"]=serde_json::to_value(&claim).storage()?;
    assert!(serde_json::from_value::<activity::ActivityEvent>(unsupported.clone()).is_err());
    unsupported["tcx"]=serde_json::json!(null);
    assert!(serde_json::from_value::<activity::ActivityEvent>(unsupported).is_err());
    // The probe must use actual old member IMMEDIATE, observe illegal payload
    // rejection through activity::list, and explicitly rollback. SQLite total_changes
    // counts the one attempted fixture INSERT, even once it rolls back.
    a.sport_ref_probe(&s.token,&p.ticket,Some(&claim),false,RefProbeMode::RejectLegacyPayload)?;
    let after=stamp(&mut a,&s.token)?;
    assert_eq!((after.0,after.2,after.3),(before.0,before.2.clone(),before.3.clone()));
    assert_eq!(after.1,before.1+1);
    assert_eq!(t03_a_raw_rows(&mut a,&s.token)?,rows);
    assert_eq!(activity::list(a.current()?.db(&s.token)?,None)?,events);
    a.logout();
    let f=a.authenticate("T03 synthetic",PASS,false)?;
    let s=a.enter(&f.token,&f.self_member_id)?;
    let reopened=stamp(&mut a,&s.token)?;
    assert_eq!((reopened.0,reopened.2,reopened.3),(before.0,before.2,before.3));
    assert_eq!(t03_a_raw_rows(&mut a,&s.token)?,rows);
    assert_eq!(activity::list(a.current()?.db(&s.token)?,None)?,events);
    assert!(a.sport_inspect(&s.token,&p.ticket).is_err());
    Ok(())
}

#[test]
fn t03_a_real_guard_revoked_during_ref_proof_denies_and_rolls_back() -> Result<()> {
    let scratch=Scratch::new()?;
    let raw=scratch.bytes();
    let barrier=AccessBarrier::new();
    let mut a=Accounts::new_with_barrier(scratch.0.join("accounts"),barrier.clone())?;
    let f=a.authenticate("T03 synthetic",PASS,true)?;
    let s=a.enter(&f.token,&f.self_member_id)?;
    let before=stamp(&mut a,&s.token)?;
    let p=a.sport_preview_utc(&s.token,&raw,DayConfirmation::ConfirmedUtc)?;
    let claim=StagedSportRef::from_preview(&p);
    let result=a.sport_ref_probe_with_hook(&s.token,&p.ticket,Some(&claim),false,RefProbeMode::ProofOnly,
        move ||std::thread::spawn(move||barrier.invalidate()).join().unwrap());
    assert_eq!(result.err(),Some(ec::SESSION_LOCKED));
    assert!(a.capture_member(&s.token).is_err());
    let resumed=a.resume_locked(PASS)?;
    let after=stamp(&mut a,&resumed.token)?;
    assert_eq!((after.0,after.2,after.3),(before.0,before.2,before.3));
    assert!(a.sport_ref_probe(&resumed.token,&p.ticket,Some(&claim),false,RefProbeMode::ProofOnly).is_err());
    assert!(a.current()?.checked(&resumed.token)?.sport_pending.tickets.is_empty());
    Ok(())
}

// T03-B3: real legacy journal history readproof; no persistent SportRef or new activity writes.
#[test]
fn t03_b3_tcx_history_readproof_after_attach_select_and_undo() -> Result<()> {
    let scratch=Scratch::new()?;
    let raw=scratch.bytes();
    let mut a=Accounts::new_with_barrier(scratch.0.join("accounts"),AccessBarrier::new())?;
    let f=a.authenticate("T03 B3 synthetic",PASS,true)?;
    let s=a.enter(&f.token,&f.self_member_id)?;
    let token=&s.token;
    let target=id()?;
    let manual=a.current()?.save_activity(token,t02_c_manual(&target,"00:00","00:03")?)?;
    let p=a.sport_preview_utc(token,&raw,DayConfirmation::ConfirmedUtc)?;
    let claim=StagedSportRef::from_preview(&p);
    let before=stamp(&mut a,token)?;
    let raw_before=t03_a_raw_rows(&mut a,token)?;
    let one=a.sport_history_probe(token,&p.ticket,&claim,&target,1)?;
    assert_eq!((one.revision,one.active,one.selected_tcx,one.live_tcx,one.retired_tcx),(1,true,false,0,0));
    assert_eq!(a.sport_history_probe(token,&p.ticket,&claim,&target,0).err(),Some(ec::RECORD_REVISION_CONFLICT));
    let mut wrong=claim.clone();wrong.fact_hash[0]^=1;
    assert_eq!(a.sport_history_probe(token,&p.ticket,&wrong,&target,1).err(),Some(ec::INPUT_INVALID));
    assert_eq!(stamp(&mut a,token)?,before);
    assert_eq!(t03_a_raw_rows(&mut a,token)?,raw_before);
    let attached=a.current()?.change_tcx(token,manual.len(),t02_c_tcx(&target,true,"b","2026-12-01T00:02:00Z")?)?;
    assert_eq!(a.sport_history_probe(token,&p.ticket,&claim,&target,2).err(),Some(ec::RECORD_REVISION_CONFLICT));
    let p=a.sport_preview_utc(token,&raw,DayConfirmation::ConfirmedUtc)?;
    let claim=StagedSportRef::from_preview(&p);
    let before=stamp(&mut a,token)?;
    let raw_before=t03_a_raw_rows(&mut a,token)?;
    let two=a.sport_history_probe(token,&p.ticket,&claim,&target,2)?;
    assert_eq!((two.revision,two.active,two.selected_tcx,two.live_tcx,two.retired_tcx),(2,true,false,1,0));
    assert_eq!(two.persisted_fit,PersistedFitReview::Unknown);
    assert_eq!(stamp(&mut a,token)?,before);
    assert_eq!(t03_a_raw_rows(&mut a,token)?,raw_before);
    let payload=serde_json::to_value(attached.last().ok_or(ec::INPUT_INVALID)?).storage()?;
    let select:TcxRequest=serde_json::from_value(serde_json::json!({"action":"Select","target":target,"operation":payload["edit"]["operation"]})).storage()?;
    let selected=a.current()?.change_tcx(token,attached.len(),select)?;
    assert_eq!(a.sport_history_probe(token,&p.ticket,&claim,&target,3).err(),Some(ec::RECORD_REVISION_CONFLICT));
    let p=a.sport_preview_utc(token,&raw,DayConfirmation::ConfirmedUtc)?;
    let claim=StagedSportRef::from_preview(&p);
    let three=a.sport_history_probe(token,&p.ticket,&claim,&target,3)?;
    assert_eq!((three.revision,three.active,three.selected_tcx,three.live_tcx,three.retired_tcx),(3,true,true,1,0));
    let undo:TcxRequest=serde_json::from_value(serde_json::json!({"action":"Undo","batch":payload["edit"]["reason"]})).storage()?;
    a.current()?.change_tcx(token,selected.len(),undo)?;
    let p=a.sport_preview_utc(token,&raw,DayConfirmation::ConfirmedUtc)?;
    let claim=StagedSportRef::from_preview(&p);
    let before=stamp(&mut a,token)?;
    let raw_before=t03_a_raw_rows(&mut a,token)?;
    let four=a.sport_history_probe(token,&p.ticket,&claim,&target,4)?;
    assert_eq!((four.revision,four.active,four.selected_tcx,four.live_tcx,four.retired_tcx),(4,true,false,0,1));
    assert_eq!(four.persisted_fit,PersistedFitReview::Unknown);
    assert_eq!(stamp(&mut a,token)?,before);
    assert_eq!(t03_a_raw_rows(&mut a,token)?,raw_before);
    Ok(())
}

#[test]
fn t03_b3_undone_standalone_retains_history_and_member_scope() -> Result<()> {
    let scratch=Scratch::new()?;
    let raw=scratch.bytes();
    let mut a=Accounts::new_with_barrier(scratch.0.join("accounts"),AccessBarrier::new())?;
    let f=a.authenticate("T03 B3 synthetic",PASS,true)?;
    let owner=f.self_member_id.clone();
    let f=a.add_member(&f.token,"Synthetic child","child","","")?;
    let child=f.members.iter().find(|m|m.id!=owner).unwrap().id.clone();
    let s=a.enter(&f.token,&owner)?;
    let target=id()?;
    let imported=a.current()?.change_tcx(&s.token,0,t02_c_tcx(&target,false,"a","2026-12-01T00:00:00Z")?)?;
    let payload=serde_json::to_value(&imported[0]).storage()?;
    let undo:TcxRequest=serde_json::from_value(serde_json::json!({"action":"Undo","batch":payload["edit"]["reason"]})).storage()?;
    a.current()?.change_tcx(&s.token,imported.len(),undo)?;
    let p=a.sport_preview_utc(&s.token,&raw,DayConfirmation::ConfirmedUtc)?;
    let claim=StagedSportRef::from_preview(&p);
    let before=stamp(&mut a,&s.token)?;
    let old=a.sport_history_probe(&s.token,&p.ticket,&claim,&target,2)?;
    assert_eq!((old.revision,old.active,old.selected_tcx,old.live_tcx,old.retired_tcx),(2,false,false,0,1));
    assert_eq!(a.sport_history_probe(&s.token,&p.ticket,&claim,&id()?,0).err(),Some(ec::RECORD_STATE_CONFLICT));
    assert_eq!(stamp(&mut a,&s.token)?,before);
    let f=a.leave(&s.token)?;
    let c=a.enter(&f.token,&child)?;
    assert!(a.sport_history_probe(&c.token,&p.ticket,&claim,&target,2).is_err());
    let q=a.sport_preview_utc(&c.token,&raw,DayConfirmation::ConfirmedUtc)?;
    let child_claim=StagedSportRef::from_preview(&q);
    let child_before=stamp(&mut a,&c.token)?;
    assert_eq!(a.sport_history_probe(&c.token,&q.ticket,&child_claim,&target,2).err(),Some(ec::RECORD_STATE_CONFLICT));
    assert_eq!(stamp(&mut a,&c.token)?,child_before);
    Ok(())
}

#[cfg(test)]
#[path = "sport/t04_a1_native_readproof_tests.rs"]
mod t04_a1;
