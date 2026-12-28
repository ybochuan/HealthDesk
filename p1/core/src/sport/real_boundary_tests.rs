//! Actual Accounts/Vault/ActivityEvent boundary tests for synthetic member roots.
//! No sport schema/marker, IPC, real profile or candidate event production writes.
//! The tests are gated by the existing sport-workbench-candidate test feature.
use crate::{
    activity, error_codes as ec, id, schema_objects, AccessBarrier, Accounts, ActivityChange,
    ActivityEvent, Family, Result, Storage, TcxRequest,
};
use serde_json::{json, Value};
use std::{fs, path::PathBuf};

const LOGIN: &str = "Sport boundary fixture";
const PASS: &str = "Sport synthetic member 2026!";
const BACKUP: &str = "Sport synthetic backup 2026!";

struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        // Exact newly-created synthetic fixture directory only.
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn fixture() -> Result<(Temp, AccessBarrier, Accounts, Family)> {
    let root = std::env::temp_dir().join(format!("healthdesk-sport-boundary-{}", id()?));
    fs::create_dir(&root).storage()?;
    let tmp = Temp(root);
    let barrier = AccessBarrier::new();
    let mut a = Accounts::new_with_barrier(tmp.0.clone(), barrier.clone())?;
    let f = a.authenticate(LOGIN, PASS, true)?;
    let f = a.add_member(&f.token, "Synthetic child", "child", "", "")?;
    Ok((tmp, barrier, a, f))
}

fn row(distance: &str) -> Value {
    json!({
        "kind":"run","intensity":"moderate","distance":distance,"steps":"",
        "midnights":[480],
        "start":{"date":"2026-12-20","time":"23:50","offset":480,"zone":"+08:00"},
        "end":{"date":"2026-12-21","time":"00:05","offset":480,"zone":"+08:00"},
        "note":"synthetic"
    })
}

fn change(
    target: &str,
    op: &str,
    expected: usize,
    action: &str,
    value: Value,
) -> Result<ActivityChange> {
    serde_json::from_value(json!({
        "id":target,"operation":op,"expected":expected,"action":action,
        "row":value,"reason":if action=="create" {""} else {"synthetic review"}
    }))
    .storage()
}

fn manual(target: &str) -> Result<ActivityChange> {
    change(target, &id()?, 0, "create", row("1.500"))
}

fn tcx(target: &str, attach: bool) -> Result<TcxRequest> {
    serde_json::from_value(json!({
        "action":"Import", "choices":[{"target":target,"attach":attach,"source":{
            "hash":"a".repeat(64),"file":"fixture.tcx","index":1,
            "device":"Synthetic","id":"2026-12-20T23:50:00+08:00","sport":"Running",
            "laps":[{"start":"2026-12-20T23:50:00+08:00","seconds":"900.100","metres":"2200.030","steps":""}]
        }}]
    })).storage()
}

fn activity_snapshot(a: &mut Accounts, token: &str) -> Result<Vec<ActivityEvent>> {
    let auth = a.capture_member(token)?;
    let events = activity::list(a.current()?.db(token)?, None)?;
    a.revalidate_member(&auth)?;
    Ok(events)
}

#[test]
fn rb01_member_authority_rejects_menu_and_unissued_tokens() -> Result<()> {
    let (_tmp, _barrier, mut a, f) = fixture()?;
    assert_eq!(a.capture_member(&f.token).err(), Some(ec::SESSION_LOCKED));
    assert_eq!(
        a.capture_member("not-issued").err(),
        Some(ec::SESSION_LOCKED)
    );
    let s = a.enter(&f.token, &f.self_member_id)?;
    let auth = a.capture_member(&s.token)?;
    a.revalidate_member(&auth)?;
    assert_eq!(a.capture_member(&f.token).err(), Some(ec::SESSION_LOCKED));
    assert_eq!(
        a.capture_member("not-issued").err(),
        Some(ec::SESSION_LOCKED)
    );
    a.logout();
    Ok(())
}

#[test]
fn rb02_real_member_and_account_switch_never_revives_old_authority() -> Result<()> {
    let (_tmp, _barrier, mut a, f) = fixture()?;
    let me = f.self_member_id.clone();
    let child = f.members[1].id.clone();
    let target = id()?;
    let write = manual(&target)?;
    let s = a.enter(&f.token, &me)?;
    let old_a = a.capture_member(&s.token)?;
    let first = a.current()?.save_activity(&s.token, write.clone())?;
    let f = a.leave(&s.token)?;
    let b = a.enter(&f.token, &child)?;
    assert!(b.activities.is_empty());
    assert_eq!(a.revalidate_member(&old_a), Err(ec::SESSION_LOCKED));
    assert_eq!(
        a.current()?.save_activity(&s.token, write.clone()).err(),
        Some(ec::SESSION_LOCKED)
    );
    let old_b = a.capture_member(&b.token)?;
    let f = a.leave(&b.token)?;
    let fresh = a.enter(&f.token, &me)?;
    assert_eq!(fresh.activities, first);
    assert_eq!(a.revalidate_member(&old_a), Err(ec::SESSION_LOCKED));
    assert_eq!(a.revalidate_member(&old_b), Err(ec::SESSION_LOCKED));
    let active = a.capture_member(&fresh.token)?;
    a.revalidate_member(&active)?;
    a.logout();
    let other = a.authenticate("Other sport fixture", PASS, true)?;
    assert!(a.enter(&other.token, &me).is_err());
    let own = a.enter(&other.token, &other.self_member_id)?;
    assert!(own.activities.is_empty());
    assert_eq!(a.revalidate_member(&active), Err(ec::SESSION_LOCKED));
    // The same synthetic activity and operation ID in a distinct real member DB is independent.
    let second = a.current()?.save_activity(&own.token, write)?;
    assert_eq!(second.len(), 1);
    a.logout();
    Ok(())
}

#[test]
fn rb03_native_os_barrier_and_resume_deny_stale_member_authority() -> Result<()> {
    let (_tmp, barrier, mut a, f) = fixture()?;
    let s = a.enter(&f.token, &f.self_member_id)?;
    let write = manual(&id()?)?;
    let before = a.current()?.save_activity(&s.token, write.clone())?;
    let old = a.capture_member(&s.token)?;
    let guard = a.current()?.operation_guard(&s.token)?;
    std::thread::spawn(move || barrier.invalidate())
        .join()
        .unwrap();
    assert_eq!(guard.check(), Err(ec::SESSION_LOCKED));
    assert_eq!(old.check(), Err(ec::SESSION_LOCKED));
    assert_eq!(a.revalidate_member(&old), Err(ec::SESSION_LOCKED));
    assert!(a.is_locked_profile());
    assert_eq!(a.current().err(), Some(ec::SESSION_LOCKED));
    let fresh = a.resume_locked(PASS)?;
    assert_eq!(fresh.activities, before);
    assert_eq!(a.revalidate_member(&old), Err(ec::SESSION_LOCKED));
    assert_eq!(
        a.current()?.save_activity(&s.token, write).err(),
        Some(ec::SESSION_LOCKED)
    );
    a.logout();
    Ok(())
}

#[test]
fn rb04_same_member_two_native_connections_serialize_revision_and_overlap() -> Result<()> {
    let (tmp, _barrier, mut a, f) = fixture()?;
    let mut b = Accounts::new(tmp.0.clone())?;
    let fb = b.authenticate(LOGIN, PASS, false)?;
    let sa = a.enter(&f.token, &f.self_member_id)?;
    let sb = b.enter(&fb.token, &fb.self_member_id)?;
    assert!(sa.activities.is_empty() && sb.activities.is_empty());
    let key = id()?;
    let first = manual(&key)?;
    let committed = a.current()?.save_activity(&sa.token, first.clone())?;
    assert_eq!(b.current()?.save_activity(&sb.token, first)?, committed);
    let used = serde_json::to_value(&committed[0]).storage()?;
    let used_op = used["edit"]["operation"]
        .as_str()
        .ok_or(ec::INPUT_INVALID)?;
    let conflicting = change(&key, used_op, 0, "create", row("1.601"))?;
    assert_eq!(
        b.current()?.save_activity(&sb.token, conflicting).err(),
        Some(ec::OPERATION_CONFLICT)
    );

    let correction = change(&key, &id()?, 1, "correct", row("1.600"))?;
    let stale = change(&key, &id()?, 1, "correct", row("1.700"))?;
    let after = a.current()?.save_activity(&sa.token, correction)?;
    assert_eq!(
        b.current()?.save_activity(&sb.token, stale).err(),
        Some(ec::RECORD_REVISION_CONFLICT)
    );
    assert_eq!(
        b.current()?.save_activity(&sb.token, manual(&id()?)?).err(),
        Some(ec::ACTIVITY_OVERLAP)
    );
    assert_eq!(activity_snapshot(&mut b, &sb.token)?, after);
    a.logout();
    b.logout();
    Ok(())
}

#[test]
fn rb05_existing_tcx_manual_replay_attach_select_undo_and_export() -> Result<()> {
    let (_tmp, _barrier, mut a, f) = fixture()?;
    let s = a.enter(&f.token, &f.self_member_id)?;
    let key = id()?;
    let first = manual(&key)?;
    let original = a.current()?.save_activity(&s.token, first.clone())?;
    assert_eq!(a.current()?.save_activity(&s.token, first)?, original);
    // A distinct new TCX activity cannot overlap an existing manual activity.
    assert_eq!(
        a.current()?
            .change_tcx(&s.token, original.len(), tcx(&id()?, false)?)
            .err(),
        Some(ec::ACTIVITY_OVERLAP)
    );

    let attached = a
        .current()?
        .change_tcx(&s.token, original.len(), tcx(&key, true)?)?;
    assert_eq!(attached.len(), 2);
    assert_eq!(
        a.current()?
            .change_tcx(&s.token, original.len(), tcx(&key, true)?)
            .err(),
        Some(ec::RECORD_REVISION_CONFLICT)
    );

    // An attachment is not the effective source until explicitly selected.
    let view = activity::ordinary_export_records(&attached)?;
    assert_eq!(view.len(), 1);
    assert!(!view[0].source_imported);
    assert_eq!(view[0].distance, "1.500");
    assert_eq!(
        a.current()?
            .change_tcx(&s.token, attached.len(), tcx(&key, true)?)
            .err(),
        Some(ec::IMPORT_TCX_DUPLICATE)
    );
    let payload = serde_json::to_value(&attached[1]).storage()?;
    let select: TcxRequest = serde_json::from_value(
        json!({"action":"Select","target":key,"operation":payload["edit"]["operation"]}),
    )
    .storage()?;
    let batch = payload["edit"]["reason"]
        .as_str()
        .ok_or(ec::INPUT_INVALID)?;
    let selected = a.current()?.change_tcx(&s.token, attached.len(), select)?;
    let view = activity::ordinary_export_records(&selected)?;
    assert_eq!(view.len(), 1);
    assert!(view[0].source_imported);
    assert_eq!(view[0].distance, "2.200");
    assert_eq!(view[0].minutes, 15);
    let undo = serde_json::from_value(json!({"action":"Undo","batch":batch})).storage()?;
    let undone = a.current()?.change_tcx(&s.token, selected.len(), undo)?;
    let view = activity::ordinary_export_records(&undone)?;
    assert_eq!(view.len(), 1);
    assert!(!view[0].source_imported);
    assert_eq!(view[0].distance, "1.500");
    assert_eq!(activity_snapshot(&mut a, &s.token)?, undone);
    a.logout();
    Ok(())
}

#[test]
fn rb06_old_activity_replay_rejects_unregistered_sport_event_without_schema_writes() -> Result<()> {
    let (_tmp, _barrier, mut a, f) = fixture()?;
    let s = a.enter(&f.token, &f.self_member_id)?;
    let events = a.current()?.save_activity(&s.token, manual(&id()?)?)?;
    let db = a.current()?.db(&s.token)?;
    let marker: i64 = db
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .storage()?;
    let schema = schema_objects(db)?;

    assert!((11..=15).contains(&marker));
    assert!(schema
        .iter()
        .all(|(_, name, _, _)| !name.starts_with("sport_")));
    // Negative test only: inject an unregistered event into a transaction which is
    // never committed, then use the real old replay reader to observe refusal.
    {
        let tx = db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .storage()?;
        let fake = json!({"schema_version":1,"action":"sportImport","operation_id":id()?});
        tx.execute(
            "INSERT INTO activity_events(payload) VALUES(?)",
            [serde_json::to_string(&fake).storage()?],
        )
        .storage()?;
        assert!(activity::list(&tx, None).is_err());
        tx.rollback().storage()?;
    }
    {
        let tx = db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .storage()?;
        let mut unregistered = serde_json::to_value(&events[0]).storage()?;
        unregistered["edit"]["id"] = json!(id()?);
        unregistered["edit"]["operation"] = json!(id()?);
        unregistered["edit"]["action"] = json!("sportImport");
        unregistered["edit"]["reason"] = json!(id()?);
        tx.execute(
            "INSERT INTO activity_events(payload) VALUES(?)",
            [serde_json::to_string(&unregistered).storage()?],
        )
        .storage()?;
        assert!(activity::list(&tx, None).is_err());
        tx.rollback().storage()?;
    }
    assert_eq!(schema_objects(db)?, schema);
    assert_eq!(
        db.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
            .storage()?,
        marker
    );
    assert_eq!(activity::list(db, None)?, events);
    a.logout();
    Ok(())
}

#[test]
fn rb07_existing_member_backup_restores_activity_events_and_keeps_other_member_unchanged(
) -> Result<()> {
    let (_tmp, _barrier, mut a, f) = fixture()?;
    let me = f.self_member_id.clone();
    let child = f.members[1].id.clone();
    let s = a.enter(&f.token, &me)?;
    let key = id()?;
    let manual = a.current()?.save_activity(&s.token, manual(&key)?)?;
    let original = a
        .current()?
        .change_tcx(&s.token, manual.len(), tcx(&key, true)?)?;
    let backup = a.backup_member_with_receipt(&s.token, BACKUP)?;
    let f = a.leave(&s.token)?;
    a.settings_verify_backup(&f.token, crate::BackupKind::Member, &backup, BACKUP)?;
    let s = a.enter(&f.token, &child)?;
    assert!(s.activities.is_empty());
    let f = a.leave(&s.token)?;
    let restored = a.add_member(
        &f.token,
        "Restored synthetic sport",
        "restore",
        &backup,
        BACKUP,
    )?;
    let id = restored
        .members
        .iter()
        .find(|m| m.id != me && m.id != child)
        .ok_or(ec::INPUT_INVALID)?
        .id
        .clone();
    let copied = a.enter(&restored.token, &id)?;
    assert_eq!(copied.activities, original);
    let f = a.leave(&copied.token)?;
    let b = a.enter(&f.token, &child)?;
    assert!(b.activities.is_empty());
    let f = a.leave(&b.token)?;
    let unchanged = a.enter(&f.token, &me)?;
    assert_eq!(unchanged.activities, original);
    a.logout();
    Ok(())
}

#[test]
fn rb08_real_member_lease_blocks_archive_then_epoch_change_retires_authority() -> Result<()> {
    let (tmp, _barrier, mut a, f) = fixture()?;
    let child = f.members[1].id.clone();
    let s = a.enter(&f.token, &child)?;
    let original = a.current()?.save_activity(&s.token, manual(&id()?)?)?;
    let old = a.capture_member(&s.token)?;
    let mut admin = Accounts::new(tmp.0.clone())?;
    let f = admin.authenticate(LOGIN, PASS, false)?;
    assert_eq!(
        admin.change_member_state(&f.token, &child, 1, true).err(),
        Some(ec::MEMBER_IN_USE)
    );
    a.lock_current();
    assert_eq!(old.check(), Err(ec::SESSION_LOCKED));
    assert_eq!(
        admin.change_member_state(&f.token, &child, 1, true).err(),
        Some(ec::MEMBER_IN_USE)
    );
    a.logout();
    assert_eq!(old.check(), Err(ec::SESSION_LOCKED));
    let f = admin.change_member_state(&f.token, &child, 1, true)?;
    assert!(admin.enter(&f.token, &child).is_err());
    let f = admin.change_member_state(&f.token, &child, 2, false)?;
    let fresh = admin.enter(&f.token, &child)?;
    assert_eq!(admin.revalidate_member(&old), Err(ec::SESSION_LOCKED));
    assert_eq!(fresh.activities, original);
    admin.logout();
    Ok(())
}
