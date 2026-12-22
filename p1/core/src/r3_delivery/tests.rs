use super::*;
use crate::accounts::accounts_device::DeviceGrant;
use serde_json::json;
fn data() -> Value {
    let all: Value = serde_json::from_str(include_str!(
        "../../../../p0/fixtures/mobile-ingest-r0/golden.json"
    ))
    .unwrap();
    let mut b = all[0]["batch"].clone();
    b["source"]["channel"] = json!("device_bridge");
    b
}
fn grant(member: &str) -> DeviceGrant {
    DeviceGrant {
        account_id: "a".repeat(32),
        binding_id: "b".repeat(32),
        device_id: "c".repeat(32),
        slot_id: "d".repeat(32),
        member_id: member.into(),
        mode: "self".into(),
        capture: "system".into(),
        source_namespace: "fixture.scale".into(),
        source_instance: "demo-01".into(),
        from_utc: "2026-01-01T00:00:00.000Z".into(),
        to_utc: "2027-01-01T00:00:00.000Z".into(),
        generation: 1,
        metrics: vec!["weight".into()],
        once: true,
        valid_until: chrono::Utc::now().timestamp() + 3600,
    }
}
#[test]
fn linked_device_inbox_no_implicit_write_and_durable_one_shot() -> Result<()> {
    let root = std::env::temp_dir().join(format!("healthdesk-r3-{}", crate::id()?));
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _clean = Cleanup(root.clone());
    let mut v = crate::Vault::new(root)?;
    let s = v.unlock(None, "Synthetic test pass!")?;
    let g = v.operation_guard(&s.token)?;
    let grant = grant(&s.profile);
    let mut b = data();
    let db = v.db(&s.token)?;
    let mut inbox = R3Inbox::default();
    inbox.bind(R3Window::new(Duration::from_secs(60))?);
    let staged = inbox.upload(db, &g, &grant, &serde_json::to_vec(&b).unwrap(), || Ok(()))?;
    assert_eq!(staged.status, "pending");
    assert!(crate::ingest_ledger::history(db, &g, None, 10)?.is_empty());
    let id = inbox.rows(&grant)?[0].pending_id.clone();
    let review = inbox.review(&id, &grant)?;
    assert!(inbox
        .confirm(db, &g, &grant, &"e".repeat(32), &id, "wrong ticket", || Ok(
            ()
        ))
        .is_err());
    let result = inbox.confirm(db, &g, &grant, &"e".repeat(32), &id, &review.ticket, || {
        Ok(())
    })?;
    assert_eq!(result.status, "committed");
    assert_eq!(
        inbox
            .receipt(db, &grant, &result.batch_id, &result.digest)?
            .status,
        "committed"
    );
    let mut other = grant.clone();
    other.binding_id = "0".repeat(32);
    assert!(inbox
        .receipt(db, &other, &result.batch_id, &result.digest)
        .is_err());
    b["batch_id"] = json!("two");
    assert!(inbox
        .upload(db, &g, &grant, &serde_json::to_vec(&b).unwrap(), || Ok(()))
        .is_err());
    assert_eq!(crate::ingest_ledger::history(db, &g, None, 10)?.len(), 1);
    Ok(())
}

#[test]
fn scope_interval_metric_member_and_retry_limits_are_native() -> Result<()> {
    let g = grant(&"1".repeat(32));
    let mut b = data();
    assert!(check_batch(&g, &b).is_ok());
    b["source"]["channel"] = json!("file");
    assert!(check_batch(&g, &b).is_err());
    b = data();
    b["source"]["instance"] = json!("different");
    assert!(check_batch(&g, &b).is_err());
    let mut delegated = g.clone();
    delegated.mode = "delegate".into();
    assert!(check_batch(&delegated, &data()).is_err());
    delegated.capture = "manual".into();
    assert!(check_batch(&delegated, &data()).is_ok());
    let golden: Value = serde_json::from_str(include_str!(
        "../../../../p0/fixtures/mobile-ingest-r0/golden.json"
    ))
    .unwrap();
    let mut s = golden[3]["batch"].clone();
    s["source"]["channel"] = json!("device_bridge");
    let mut sleep = g.clone();
    sleep.source_namespace = "fixture.sleep".into();
    sleep.metrics = vec!["sleep".into()];
    assert!(check_batch(&sleep, &s).is_ok());
    sleep.to_utc = "2026-04-02T21:59:59.999Z".into();
    assert!(check_batch(&sleep, &s).is_err()); // entire interval, not just start
    sleep.metrics = vec!["weight".into()];
    sleep.to_utc = g.to_utc.clone();
    assert!(check_batch(&sleep, &s).is_err());
    let mut combined = data();
    combined["events"]
        .as_array_mut()
        .unwrap()
        .push(s["events"][0].clone());
    assert!(check_batch(&g, &combined).is_err()); // one disallowed event rejects whole batch
    Ok(())
}
#[test]
fn rollback_and_downgrade_gate_source_separation_and_clean_restore() -> Result<()> {
    let root = std::env::temp_dir().join(format!("healthdesk-r3-{}", crate::id()?));
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _clean = Cleanup(root.clone());
    let mut v = crate::Vault::new(root)?;
    let s = v.unlock(None, "Synthetic profile password!")?;
    let op = v.operation_guard(&s.token)?;
    let g = grant(&s.profile);
    let actor = "e".repeat(32);
    let raw = serde_json::to_vec(&data()).unwrap();
    let db = v.db(&s.token)?;
    let mut inbox = R3Inbox::default();
    let first = R3Window::new(Duration::from_secs(60))?;
    inbox.bind(first.clone());
    inbox.upload(db, &op, &g, &raw, || Ok(()))?;
    let id = inbox.rows(&g)?[0].pending_id.clone();
    let t = inbox.review(&id, &g)?.ticket;
    let n = std::cell::Cell::new(0);
    let cancelled = || {
        n.set(n.get() + 1);
        if n.get() == 2 {
            first.close();
        }
        Ok(())
    };
    assert!(inbox
        .confirm(db, &op, &g, &actor, &id, &t, cancelled)
        .is_err());
    assert!(crate::ingest_ledger::history(db, &op, None, 10)?.is_empty()); // accepted SQL never escapes failed commit guard
    inbox.bind(R3Window::new(Duration::from_secs(60))?);
    let mut committed = None;
    for bid in ["b", "1"] {
        let mut source = g.clone();
        source.binding_id = bid.repeat(32);
        inbox.upload(db, &op, &source, &raw, || Ok(()))?;
        let p = inbox.rows(&source)?[0].pending_id.clone();
        let t = inbox.review(&p, &source)?.ticket;
        committed = Some(inbox.confirm(db, &op, &source, &actor, &p, &t, || Ok(()))?);
    }
    let r = committed.unwrap();
    let history = crate::ingest_ledger::history(db, &op, None, 10)?;
    assert_eq!(history.len(), 2);
    assert!(history
        .iter()
        .all(|x| x.device_bound && !x.submitter_verified));
    assert_eq!(
        db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        1211
    );
    let before = crate::ingest_ledger::copy(db, None)?;
    db.pragma_update(None, "user_version", 411).unwrap();
    assert!(crate::ingest_ledger::copy(db, None).is_err());
    db.pragma_update(None, "user_version", 1211).unwrap();
    let bak = v.backup(&s.token, "Synthetic backup password!")?;
    v.lock();
    let m = v.restore(
        &bak,
        "Synthetic backup password!",
        "Synthetic new password!",
    )?;
    let back = v.unlock(Some(m.clone()), "Synthetic new password!")?;
    let guard = v.operation_guard(&back.token)?;
    let db = v.db(&back.token)?;
    assert_eq!(before, crate::ingest_ledger::copy(db, None)?);
    let mut new_grant = g.clone();
    new_grant.member_id = m;
    assert!(inbox
        .receipt(db, &new_grant, &r.batch_id, &r.digest)
        .is_err());
    assert_eq!(
        crate::ingest_ledger::history(db, &guard, None, 10)?.len(),
        2
    );
    Ok(())
}
