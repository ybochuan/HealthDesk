//! T03-B5: existing R0/R3 behavior, synthetic isolated encrypted vault only.
//! No proposed sport protocol, provider grant, sender or persistent SportRef.
use super::*;

fn fixture(index: usize) -> Value {
    let golden: Value = serde_json::from_str(include_str!(
        "../../../../p0/fixtures/mobile-ingest-r0/golden.json"
    ))
    .unwrap();
    let mut batch = golden[index]["batch"].clone();
    batch["source"]["channel"] = json!("device_bridge");
    batch
}

fn bytes(value: &Value) -> Vec<u8> {
    serde_json::to_vec(value).unwrap()
}

#[test]
fn existing_kinds_preserve_r3_receipts_and_reject_sport_or_future_version() -> Result<()> {
    let tmp = MobileTmp::new()?;
    let mut vault = crate::Vault::new(tmp.0.join("b5"))?;
    let session = vault.unlock(None, "Synthetic B5 password!")?;
    let guard = vault.operation_guard(&session.token)?;
    let db = vault.db(&session.token)?;
    let mut inbox = R3Inbox::default();
    inbox.bind(R3Window::new(Duration::from_secs(120))?);
    for (index, metric, binding) in [(0, "weight", "1"), (3, "sleep", "2"), (5, "steps", "3")] {
        let b = fixture(index);
        let mut g = grant(&session.profile);
        g.source_namespace = b["source"]["namespace"].as_str().unwrap().into();
        g.binding_id = binding.repeat(32);
        g.metrics = vec![metric.into()];
        let (_, projection, digest) = ingest_contract::validate_device(&bytes(&b))?;
        let before = ingest_ledger::copy(db, None)?;
        for replacement in ["sport_session", "sport_ref", "activity"] {
            let mut bad = b.clone();
            bad["events"][0]["payload"]["kind"] = json!(replacement);
            assert!(ingest_contract::validate_device(&bytes(&bad)).is_err());
            assert!(check_batch(&g, &bad).is_err());
            assert!(inbox.upload(db, &guard, &g, &bytes(&bad), || Ok(())).is_err());
        }
        let mut future = b.clone();
        future["schema_version"] = json!(2);
        assert!(inbox.upload(db, &guard, &g, &bytes(&future), || Ok(())).is_err());
        let mut mixed = b.clone();
        let mut sport = b["events"][0].clone();
        sport["payload"]["kind"] = json!("sport_session");
        mixed["events"].as_array_mut().unwrap().push(sport);
        assert!(inbox.upload(db, &guard, &g, &bytes(&mixed), || Ok(())).is_err());
        assert!(inbox.rows(&g)?.is_empty());
        assert_eq!(ingest_ledger::copy(db, None)?, before);
        let staged = inbox.upload(db, &guard, &g, &bytes(&b), || Ok(()))?;
        assert_eq!(staged.status, "pending");
        assert_eq!(staged.digest, digest);
        assert_eq!(ingest_ledger::copy(db, None)?, before);
        let row = inbox.rows(&g)?.pop().unwrap();
        let review = inbox.review(&row.pending_id, &g)?;
        assert_eq!(review.projections, projection);
        let committed = inbox.confirm(db, &guard, &g, &"e".repeat(32), &row.pending_id, &review.ticket, || Ok(()))?;
        assert_eq!(committed.status, "committed");
        assert_eq!(inbox.receipt(db, &g, &staged.batch_id, &digest)?, committed);
        assert_eq!(inbox.upload(db, &guard, &g, &bytes(&b), || Ok(()))?, committed);
        assert!(inbox.rows(&g)?.is_empty());
    }
    assert_eq!(ingest_ledger::history(db, &guard, None, 10)?.len(), 3);
    Ok(())
}

#[test]
fn cancelled_review_unknown_receipt_and_old_generation_do_not_confirm() -> Result<()> {
    let tmp = MobileTmp::new()?;
    let mut vault = crate::Vault::new(tmp.0.join("b5"))?;
    let session = vault.unlock(None, "Synthetic B5 password!")?;
    let guard = vault.operation_guard(&session.token)?;
    let db = vault.db(&session.token)?;
    let mut inbox = R3Inbox::default();
    inbox.bind(R3Window::new(Duration::from_secs(120))?);
    let g = grant(&session.profile);
    let b = fixture(0);
    let staged = inbox.upload(db, &guard, &g, &bytes(&b), || Ok(()))?;
    let row = inbox.rows(&g)?.pop().unwrap();
    let review = inbox.review(&row.pending_id, &g)?;
    let before = ingest_ledger::copy(db, None)?;
    inbox.cancel(&row.pending_id, &review.ticket, &g)?;
    assert!(inbox.confirm(db, &guard, &g, &"e".repeat(32), &row.pending_id, &review.ticket, || Ok(())).is_err());
    assert!(inbox.receipt(db, &g, "unknown-batch", &staged.digest).is_err());
    for variant in ["binding", "generation", "member"] {
        let mut other = g.clone();
        match variant {
            "binding" => other.binding_id = "9".repeat(32),
            "generation" => other.generation += 1,
            _ => other.member_id = "9".repeat(32),
        }
        assert!(inbox.receipt(db, &other, &staged.batch_id, &staged.digest).is_err());
        assert!(inbox.confirm(db, &guard, &other, &"e".repeat(32), &row.pending_id, &review.ticket, || Ok(())).is_err());
    }
    inbox.reject(&row.pending_id, &g)?;
    assert_eq!(inbox.receipt(db, &g, &staged.batch_id, &staged.digest)?.status, "rejected");
    assert_eq!(inbox.upload(db, &guard, &g, &bytes(&b), || Ok(()))?.status, "rejected");
    assert!(inbox.rows(&g)?.is_empty());
    assert_eq!(ingest_ledger::copy(db, None)?, before);
    Ok(())
}

#[test]
fn restored_historical_receipt_preserves_fact_but_does_not_authorize_new_owner() -> Result<()> {
    let tmp = MobileTmp::new()?;
    let mut vault = crate::Vault::new(tmp.0.join("b5"))?;
    let session = vault.unlock(None, "Synthetic B5 password!")?;
    let guard = vault.operation_guard(&session.token)?;
    let g = grant(&session.profile);
    let mut inbox = R3Inbox::default();
    inbox.bind(R3Window::new(Duration::from_secs(120))?);
    let db = vault.db(&session.token)?;
    let b = fixture(0);
    let st = inbox.upload(db, &guard, &g, &bytes(&b), || Ok(()))?;
    let row = inbox.rows(&g)?.pop().unwrap();
    let review = inbox.review(&row.pending_id, &g)?;
    inbox.confirm(db, &guard, &g, &"e".repeat(32), &row.pending_id, &review.ticket, || Ok(()))?;
    let before = ingest_ledger::copy(db, None)?;
    let backup = vault.backup(&session.token, "Synthetic B5 archive password!")?;
    vault.lock();
    inbox.stop();
    let target = vault.restore(&backup, "Synthetic B5 archive password!", "Synthetic B5 target password!")?;
    assert_ne!(target, session.profile);
    let restored = vault.unlock(Some(target.clone()), "Synthetic B5 target password!")?;
    let guard = vault.operation_guard(&restored.token)?;
    let db = vault.db(&restored.token)?;
    assert_eq!(ingest_ledger::copy(db, None)?, before);
    assert_eq!(ingest_ledger::history(db, &guard, None, 10)?.len(), 1);
    let mut other = g.clone();
    other.member_id = target;
    // An archive does not open a receive window, issue a grant or restore a review ticket.
    assert!(inbox.receipt(db, &other, &st.batch_id, &st.digest).is_err());
    inbox.bind(R3Window::new(Duration::from_secs(120))?);
    assert!(inbox.receipt(db, &other, &st.batch_id, &st.digest).is_err());
    assert!(inbox.confirm(db, &guard, &other, &"e".repeat(32), &row.pending_id, &review.ticket, || Ok(())).is_err());
    assert_eq!(ingest_ledger::copy(db, None)?, before);
    Ok(())
}
