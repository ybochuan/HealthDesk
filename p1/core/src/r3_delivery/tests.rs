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
    assert!(check_batch(&sleep, &s).is_ok()); // end is exclusive, not a sampled instant
    sleep.to_utc = "2026-04-02T21:59:59.998Z".into();
    assert!(check_batch(&sleep, &s).is_err()); // a single out-of-range millisecond rejects the whole interval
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

struct MobileTmp(std::path::PathBuf);
impl MobileTmp {
    fn new() -> Result<Self> {
        Ok(Self(
            std::env::temp_dir().join(format!("hd-r3-fixture-{}", crate::id()?)),
        ))
    }
}
impl Drop for MobileTmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
#[test]
fn one_commit_rejects_other_pending_once_batches() -> Result<()> {
    let temp = MobileTmp::new()?;
    let mut v = crate::Vault::new(temp.0.join("synth"))?;
    let s = v.unlock(None, "Synthetic test password!")?;
    let g = v.operation_guard(&s.token)?;
    let gr = grant(&s.profile);
    let mut inbox = R3Inbox::default();
    inbox.bind(R3Window::new(Duration::from_secs(60))?);
    let db = v.db(&s.token)?;
    let a = data();
    let mut b = a.clone();
    b["batch_id"] = json!("batch-two");
    b["events"][0]["identity"]["external_id"] = json!("weigh-02");
    let ra = inbox.upload(db, &g, &gr, &serde_json::to_vec(&a).unwrap(), || Ok(()))?;
    let rb = inbox.upload(db, &g, &gr, &serde_json::to_vec(&b).unwrap(), || Ok(()))?;
    let rows = inbox.rows(&gr)?;
    assert_eq!(rows.len(), 2);
    let tb = inbox.review(&rows[1].pending_id, &gr)?.ticket;
    let ta = inbox.review(&rows[0].pending_id, &gr)?.ticket;
    assert_eq!(
        inbox
            .confirm(
                db,
                &g,
                &gr,
                &"e".repeat(32),
                &rows[0].pending_id,
                &ta,
                || Ok(())
            )?
            .status,
        "committed"
    );
    assert!(inbox.rows(&gr)?.is_empty());
    let id = &rows[1].pending_id;
    assert!(inbox.review(id, &gr).is_err());
    assert!(inbox
        .confirm(db, &g, &gr, &"e".repeat(32), id, &tb, || Ok(()))
        .is_err());
    assert_eq!(
        inbox.receipt(db, &gr, &rb.batch_id, &rb.digest)?.status,
        "rejected"
    );
    assert_eq!(
        inbox
            .upload(db, &g, &gr, &serde_json::to_vec(&b).unwrap(), || Ok(()))?
            .status,
        "rejected"
    );
    assert_eq!(
        inbox.receipt(db, &gr, &ra.batch_id, &ra.digest)?.status,
        "committed"
    );
    assert_eq!(crate::ingest_ledger::history(db, &g, None, 10)?.len(), 1);
    Ok(())
}
#[test]
fn utc_daily_steps_covers_complete_last_date_but_nothing_beyond() -> Result<()> {
    let mut g = grant(&"1".repeat(32));
    g.source_namespace = "fixture.pedometer".into();
    g.metrics = vec!["steps".into()];
    g.from_utc = "2026-01-18T00:00:00.000Z".into();
    g.to_utc = "2026-01-18T23:59:59.999Z".into();
    let mut b = data();
    b["source"]["namespace"] = json!("fixture.pedometer");
    b["events"][0]["payload"] = json!({"kind":"daily_steps","date":"2026-01-18",
   "start":{"utc":"2026-01-18T00:00:00.000Z","offset_min":0,"zone":"Etc/UTC"},
   "end":{"utc":"2026-01-19T00:00:00.000Z","offset_min":0,"zone":"Etc/UTC"},"value":650,"unit":"count"});
    let (_, p, _) =
        crate::ingest_contract::validate_batch(&serde_json::to_vec(&b).unwrap()).unwrap();
    assert_eq!(p[0]["view"]["count"], json!(650));
    assert!(check_batch(&g, &b).is_ok());
    let tmp = MobileTmp::new()?;
    let mut v = crate::Vault::new(tmp.0.join("scope")).unwrap();
    let session = v.unlock(None, "Synthetic regression passphrase!").unwrap();
    let guard = v.operation_guard(&session.token).unwrap();
    g.member_id = session.profile;
    let db = v.db(&session.token).unwrap();
    let mut inbox = R3Inbox::default();
    inbox.bind(R3Window::new(Duration::from_secs(60)).unwrap());
    assert_eq!(
        inbox
            .upload(db, &guard, &g, &serde_json::to_vec(&b).unwrap(), || Ok(()))?
            .status,
        "pending"
    );
    assert_eq!(inbox.rows(&g)?.len(), 1);
    assert!(crate::ingest_ledger::history(db, &guard, None, 10)
        .unwrap()
        .is_empty());
    let mut dst = b.clone();
    let payload = &mut dst["events"][0]["payload"];
    payload["date"] = json!("2026-03-29");
    payload["start"] =
        json!({"utc":"2026-03-29T00:00:00.000Z","offset_min":0,"zone":"Europe/London"});
    payload["end"] =
        json!({"utc":"2026-03-29T23:00:00.000Z","offset_min":60,"zone":"Europe/London"});
    let (_, proj, _) =
        crate::ingest_contract::validate_batch(&serde_json::to_vec(&dst).unwrap()).unwrap();
    assert_eq!(proj[0]["elapsed_ms"], json!(23 * 3600 * 1000));
    let mut dstg = g.clone();
    dstg.from_utc = "2026-03-29T00:00:00.000Z".into();
    dstg.to_utc = "2026-03-29T23:59:59.999Z".into();
    assert!(check_batch(&dstg, &dst).is_ok());
    let mut over = b.clone();
    over["events"][0]["payload"]["end"]["utc"] = json!("2026-01-19T00:00:00.001Z");
    assert!(check_batch(&g, &over).is_err());
    let mut point = data();
    let mut scale = grant(&g.member_id);
    scale.from_utc = g.from_utc.clone();
    scale.to_utc = g.to_utc.clone();
    point["events"][0]["payload"]["at"]["utc"] = json!("2026-01-18T23:59:59.999Z");
    assert!(check_batch(&scale, &point).is_ok());
    point["events"][0]["payload"]["at"]["utc"] = json!("2026-01-19T00:00:00.000Z");
    assert!(check_batch(&scale, &point).is_err());
    Ok(())
}

#[test]
fn retry_rejected_receipts_do_not_block_active_inbox_or_revive_batches() -> Result<()> {
    let temp = MobileTmp::new()?;
    let mut v = crate::Vault::new(temp.0.join("scope"))?;
    let session = v.unlock(None, "Synthetic test pass!")?;
    let guard = v.operation_guard(&session.token)?;
    let mut gr = grant(&session.profile);
    gr.once = false;
    let db = v.db(&session.token)?;
    let mut q = R3Inbox::default();
    q.bind(R3Window::new(Duration::from_secs(60))?);
    let payload = |id: usize| {
        let mut b = data();
        b["batch_id"] = json!(format!("r3-batch-{id}"));
        serde_json::to_vec(&b).unwrap()
    };
    let mut first = None;
    for i in 0..MAX_SLOTS {
        let saved = q.upload(db, &guard, &gr, &payload(i), || Ok(()))?;
        q.reject(&q.rows(&gr)?[0].pending_id, &gr)?;
        first.get_or_insert(saved);
    }
    assert!(q.bindings().is_empty());
    let mut next = gr.clone();
    next.binding_id = "9".repeat(32);
    for i in 0..MAX_SLOTS {
        assert_eq!(
            q.upload(db, &guard, &next, &payload(i), || Ok(()))?.status,
            "pending"
        );
    }
    assert_eq!(
        q.upload(db, &guard, &next, &payload(MAX_SLOTS), || Ok(())),
        Err(ec::DEVICE_PAIR_RATE_LIMITED)
    );
    let first = first.unwrap();
    let lookup = q.receipt(db, &gr, &first.batch_id, &first.digest)?;
    assert_eq!(lookup.status, "rejected");
    assert_eq!(q.upload(db, &guard, &gr, &payload(0), || Ok(()))?, lookup);
    assert_eq!(
        q.receipt(db, &next, &first.batch_id, &first.digest)?.status,
        "pending"
    );
    let mut newer = gr.clone();
    newer.generation += 1;
    assert!(q
        .receipt(db, &newer, &first.batch_id, &first.digest)
        .is_err());
    q.discard(&gr.binding_id, gr.generation);
    assert!(q.receipt(db, &gr, &first.batch_id, &first.digest).is_err());
    assert_eq!(q.rows(&next)?.len(), MAX_SLOTS);
    q.stop();
    assert!(q
        .receipt(db, &next, &first.batch_id, &first.digest)
        .is_err());
    Ok(())
}

#[test]
fn window_receipt_budget_never_evicts_an_accepted_batch() -> Result<()> {
    let temp = MobileTmp::new()?;
    let mut v = crate::Vault::new(temp.0.join("quota"))?;
    let s = v.unlock(None, "Synthetic test password!")?;
    let g = v.operation_guard(&s.token)?;
    let mut gr = grant(&s.profile);
    gr.once = false;
    let db = v.db(&s.token)?;
    let mut inbox = R3Inbox::default();
    inbox.bind(R3Window::new(Duration::from_secs(120))?);
    let mut b = data();
    let mut first = None;
    // Drive the native inbox directly: bypass the stricter per-binding and per-minute
    // transport gates to exercise the worst-case 15min * 20 batches/min memory budget.
    for i in 0..300 {
        b["batch_id"] = json!(format!("receipt-{i}"));
        let r = inbox.upload(db, &g, &gr, &serde_json::to_vec(&b).unwrap(), || Ok(()))?;
        first.get_or_insert(r);
        inbox.reject(&inbox.rows(&gr)?[0].pending_id, &gr)?;
    }
    b["batch_id"] = json!("one-more");
    assert_eq!(
        inbox.upload(db, &g, &gr, &serde_json::to_vec(&b).unwrap(), || Ok(())),
        Err(ec::DEVICE_PAIR_RATE_LIMITED)
    );
    let first = first.unwrap();
    assert_eq!(
        inbox
            .receipt(db, &gr, &first.batch_id, &first.digest)?
            .status,
        "rejected"
    );
    inbox.bind(R3Window::new(Duration::from_secs(60))?);
    assert!(inbox
        .receipt(db, &gr, &first.batch_id, &first.digest)
        .is_err());
    assert_eq!(
        inbox
            .upload(db, &g, &gr, &serde_json::to_vec(&b).unwrap(), || Ok(()))?
            .status,
        "pending"
    );
    Ok(())
}

#[test]
fn m3_confirmation_fences_and_atomic_revision_conflict() -> Result<()> {
    let tmp = MobileTmp::new()?;
    let mut v = crate::Vault::new(tmp.0.join("m3"))?;
    let session = v.unlock(None, "Synthetic M3 password!")?;
    let guard = v.operation_guard(&session.token)?;
    let mut g = grant(&session.profile);
    g.source_namespace = ingest_contract::MANUAL_WEIGHT.into();
    g.once = false;
    let mut batch: Value =
        serde_json::from_slice(include_bytes!("../ingest_contract/m3.json")).unwrap();
    assert!(check_batch(&g, &batch).is_err());
    g.capture = "manual".into();
    let db = v.db(&session.token)?;
    let actor = "e".repeat(32);
    let mut inbox = R3Inbox::default();
    for stage in 1..=3 {
        let window = R3Window::new(Duration::from_secs(60))?;
        inbox.bind(window.clone());
        inbox.upload(
            db,
            &guard,
            &g,
            &ingest_contract::canonical_bytes(&batch),
            || Ok(()),
        )?;
        let id = inbox.rows(&g)?[0].pending_id.clone();
        let ticket = inbox.review(&id, &g)?.ticket;
        let n = std::cell::Cell::new(0);
        let result = inbox.confirm(db, &guard, &g, &actor, &id, &ticket, || {
            n.set(n.get() + 1);
            if n.get() == stage {
                window.close();
            }
            Ok(())
        });
        assert!(result.is_err());
        assert_eq!(n.get(), stage);
        assert_eq!(
            ingest_ledger::history(db, &guard, None, 10)?.len(),
            if stage == 3 { 2 } else { 0 }
        );
    }
    inbox.bind(R3Window::new(Duration::from_secs(60))?);
    assert_eq!(
        inbox
            .upload(
                db,
                &guard,
                &g,
                &ingest_contract::canonical_bytes(&batch),
                || Ok(())
            )?
            .status,
        "committed"
    );
    batch["batch_id"] = json!("conflict");
    batch["events"][0]["revision"] = json!(2);
    batch["events"][1]["payload"]["value"] = json!("1.00");
    inbox.upload(
        db,
        &guard,
        &g,
        &ingest_contract::canonical_bytes(&batch),
        || Ok(()),
    )?;
    let id = inbox.rows(&g)?[0].pending_id.clone();
    let ticket = inbox.review(&id, &g)?.ticket;
    assert_eq!(
        inbox
            .confirm(db, &guard, &g, &actor, &id, &ticket, || Ok(()))
            .unwrap_err(),
        ec::RECORD_REVISION_CONFLICT
    );
    assert_eq!(ingest_ledger::history(db, &guard, None, 10)?.len(), 2);
    assert_eq!(ingest_ledger::receipts(db, &guard, None, 10)?.len(), 1);
    Ok(())
}

#[cfg(feature = "sport-workbench-candidate")]
#[path = "b5_wire_tests.rs"]
mod b5_wire_tests;
