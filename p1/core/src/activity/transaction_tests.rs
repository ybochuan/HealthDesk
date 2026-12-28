//! First SD02 transaction boundary. Only synthetic legacy rows; no sport schema or marker.
use super::*;
use rusqlite::{Transaction, TransactionBehavior};
use serde_json::json;

const ROW: &str = r#"{"kind":"run","intensity":"light","distance":"1.500","steps":"","midnights":[],"start":{"date":"2026-12-20","time":"14:00","offset":0,"zone":"UTC"},"end":{"date":"2026-12-20","time":"14:15","offset":0,"zone":"UTC"},"note":"synthetic"}"#;

fn manual(target: &str, operation: &str) -> Result<ActivityChange> {
    serde_json::from_value(json!({"id":target,"operation":operation,"expected":0,"action":"create",
        "row":serde_json::from_str::<serde_json::Value>(ROW).storage()?,"reason":""})).storage()
}

fn attach(target: &str) -> Result<TcxRequest> {
    serde_json::from_value(json!({"action":"Import","choices":[{"target":target,"attach":true,
        "source":{"hash":"b".repeat(64),"file":"synthetic.tcx","index":1,"device":"test",
        "id":"2026-12-20T14:00:00Z","sport":"Running","laps":[{"start":"2026-12-20T14:00:00Z",
        "seconds":"900.100","metres":"2200.030","steps":""}]}}]})).storage()
}

fn payloads(db: &Connection) -> Result<Vec<(i64, String)>> {
    let mut stmt = db.prepare("SELECT seq,payload FROM activity_events ORDER BY seq").storage()?;
    let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).storage()?;
    rows.collect::<rusqlite::Result<_>>().storage()
}

// Same checks run against the actual member transaction below; the caller owns its lifetime.
fn exercise(tx: &Transaction<'_>) -> Result<Vec<ActivityEvent>> {
    assert!(!tx.is_autocommit());
    let (target, op) = (id()?, id()?);
    let change = manual(&target, &op)?;
    let events = match manual_in_tx(tx, change.clone())? {
        ManualWrite::Appended(events) => events,
        ManualWrite::Replay(_) => panic!("first manual operation unexpectedly replayed"),
    };
    let raw = payloads(tx)?;
    let canonical = format!(r#"{{"edit":{{"id":"{target}","operation":"{op}","expected":0,"action":"create","row":{ROW},"reason":""}},"at":"{}"}}"#, events[0].at);
    assert_eq!(raw, vec![(1, canonical)]);
    match manual_in_tx(tx, change.clone())? {
        ManualWrite::Replay(replayed) => assert_eq!(replayed, events),
        ManualWrite::Appended(_) => panic!("exact manual replay wrote a row"),
    }
    let mut conflict = change.clone();
    conflict.row.as_mut().unwrap().distance = "1.501".into();
    assert_eq!(manual_in_tx(tx, conflict).err(), Some(ec::OPERATION_CONFLICT));
    assert_eq!(manual_in_tx(tx, manual(&id()?, &id()?)?).err(), Some(ec::ACTIVITY_OVERLAP));
    assert_eq!(tcx::change_in_tx(tx, 0, attach(&target)?).err(), Some(ec::RECORD_REVISION_CONFLICT));
    assert_eq!(payloads(tx)?, raw);

    let attached = tcx::change_in_tx(tx, 1, attach(&target)?)?;
    assert_eq!(attached.len(), 2);
    assert_eq!(attached[1].edit.action, "tcxAttach");
    assert_eq!(attached[1].edit.expected, 1);
    let e = &attached[1];
    let at = &e.at;
    let operation = &e.edit.operation;
    let batch = &e.edit.reason;
    let hash = "b".repeat(64);
    // Golden old TCX payload: raw lap precision and the separate minute/km projection.
    let tcx_row = r#"{"kind":"run","intensity":"unknown","distance":"2.200","steps":"","midnights":[],"start":{"date":"2026-12-20","time":"14:00","offset":0,"zone":"+00:00"},"end":{"date":"2026-12-20","time":"14:15","offset":0,"zone":"+00:00"},"note":""}"#;
    let source = format!(r#"{{"hash":"{hash}","file":"synthetic.tcx","index":1,"device":"test","id":"2026-12-20T14:00:00Z","sport":"Running","laps":[{{"start":"2026-12-20T14:00:00Z","seconds":"900.100","metres":"2200.030","steps":""}}]}}"#);
    let golden = format!(r#"{{"edit":{{"id":"{target}","operation":"{operation}","expected":1,"action":"tcxAttach","row":{tcx_row},"reason":"{batch}"}},"at":"{at}","tcx":{source}}}"#);
    assert_eq!(payloads(tx)?[1], (2, golden));
    let selected = tcx::change_in_tx(tx, 2, TcxRequest::Select {
        target, operation: attached[1].edit.operation.clone(),
    })?;
    assert_eq!(selected[2].edit.row.as_ref().unwrap().distance, "2.200");
    assert_eq!(selected[2].edit.row.as_ref().unwrap().end.time, "14:15");
    let undone = tcx::change_in_tx(tx, 3, TcxRequest::Undo { batch: attached[1].edit.reason.clone() })?;
    assert_eq!(undone[3].edit.row, change.row);
    assert_eq!(list(tx, None)?, undone);
    let stored = payloads(tx)?;
    assert_eq!(stored.len(), undone.len());
    for ((seq, raw), (i, event)) in stored.iter().zip(undone.iter().enumerate()) {
        assert_eq!(*seq, i as i64 + 1);
        assert_eq!(*raw, serde_json::to_string(event).storage()?);
    }
    assert!(!tx.is_autocommit());
    Ok(undone)
}

// Real member guard and Vault database. Synthetic root never names a user's profile.
#[test]
fn t01_actual_member_owns_rollback_and_commit() -> Result<()> {
    let root = std::env::temp_dir().join(format!("healthdesk-t01-{}", id()?));
    std::fs::create_dir(&root).storage()?;
    struct Temp(std::path::PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
    }
    let tmp = Temp(root);
    let mut accounts = Accounts::new_with_barrier(tmp.0.clone(), AccessBarrier::new())?;
    let family = accounts.authenticate("T01 synthetic", "T01 synthetic password 2026!", true)?;
    let session = accounts.enter(&family.token, &family.self_member_id)?;
    let auth = accounts.capture_member(&session.token)?;
    let db = accounts.current()?.db(&session.token)?;
    let stamp = |db: &Connection| -> Result<(i64, Vec<(i64,String)>)> {
        Ok((db.query_row("PRAGMA user_version", [], |r| r.get(0)).storage()?, payloads(db)?))
    };
    let before = stamp(db)?;
    assert!(before.1.is_empty());
    {
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).storage()?;
        auth.check()?;
        exercise(&tx)?;
        auth.check()?;
        tx.rollback().storage()?;
    }
    assert_eq!(stamp(db)?, before);
    let committed = {
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).storage()?;
        auth.check()?;
        let events = exercise(&tx)?;
        auth.check()?;
        tx.commit().storage()?;
        events
    };
    assert_eq!(stamp(db)?.0, before.0);
    assert_eq!(list(db, None)?, committed);
    accounts.revalidate_member(&auth)?;
    assert_eq!(accounts.current()?.save_activity(&session.token, committed[0].edit.clone())?, committed);
    Ok(())
}
