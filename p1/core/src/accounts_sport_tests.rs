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
