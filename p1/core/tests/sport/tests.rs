use super::*;

fn bytes(name: &str) -> Vec<u8> {
    static DATA: std::sync::OnceLock<HashMap<String, Vec<u8>>> = std::sync::OnceLock::new();
    DATA.get_or_init(|| {
        let mut data = HashMap::new();
        fixtures::with_files(|root| {
            for line in
                include_str!("../../../../fixtures/sport-contract/v1/fixtures.sha256").lines()
            {
                let (expected, file) = line.split_once("  ").unwrap();
                let raw = fs::read(root.join(file)).unwrap();
                let actual: String = hash(&raw).iter().map(|b| format!("{b:02x}")).collect();
                assert_eq!(expected, actual);
                data.insert(file.to_owned(), raw);
            }
        });
        data
    })[name]
        .clone()
}

#[test]
fn preview_rejects_bad_inputs_and_cancel_never_writes() -> Result<()> {
    let (mut desk, t) = Desk::new()?;
    let f = bytes("base.fit");
    for name in [
        "crc.fit",
        "over.fit",
        "overbytes.fit",
        "length.fit",
        "developer.fit",
        "timer.fit",
    ] {
        assert!(desk.preview(&t, &bytes(name), Some(0)).is_err());
    }
    assert!(desk.preview(&t, &f, None).is_err());
    assert!(desk.preview(&t, &f, Some(841)).is_err());
    let p = desk.preview(&t, &f, Some(480))?;
    assert_eq!(p.elapsed, 59000);
    assert_eq!(p.timer, 56500);
    assert_eq!(p.distance, Some(123456));
    assert_eq!(p.hash, hash(&f));
    assert!(desk.cancel(&id()?, &p.ticket).is_err());
    desk.cancel(&t, &p.ticket)?;
    assert!(desk.commit(&t, &p.ticket, &id()?, p.revision).is_err());
    desk.assert_empty(&t)?;
    Ok(())
}

#[test]
fn stale_changed_expired_and_revoked() -> Result<()> {
    let (mut d, t) = Desk::new()?;
    let f = bytes("base.fit");
    for mode in 0..4 {
        let p = d.preview(&t, &f, Some(0))?;
        let held = d.pending.get_mut(&p.ticket).unwrap();
        match mode {
            0 => held.raw[0] ^= 1,
            1 => held.deadline = Instant::now(),
            2 => held.parser += 1,
            _ => held.digest[0] ^= 1,
        }
        assert!(d.commit(&t, &p.ticket, &id()?, 0).is_err());
    }
    let p = d.preview(&t, &f, Some(0))?;
    assert!(d.commit(&t, &p.ticket, &id()?, 1).is_err());
    d.assert_empty(&t)?;
    let (mut b, bt) = Desk::new()?;
    assert!(b.commit(&bt, &p.ticket, &id()?, 0).is_err());
    assert!(d.commit(&bt, &p.ticket, &id()?, 0).is_err());
    d.vault.barrier.invalidate();
    assert!(d.commit(&t, &p.ticket, &id()?, 0).is_err());
    assert!(d.pending.is_empty());
    let t2 = d.login()?;
    assert!(d.commit(&t2, &p.ticket, &id()?, 0).is_err());
    d.assert_empty(&t2)?;
    Ok(())
}

#[test]
fn stale_revision_and_native_overlap() -> Result<()> {
    let (mut d, t) = Desk::new()?;
    let f = bytes("base.fit");
    let p = d.preview(&t, &f, Some(0))?;
    let row = project(&fit::parse(&f).unwrap(), 0)?;
    d.vault.save_activity(
        &t,
        ActivityChange {
            id: id()?,
            operation: id()?,
            expected: 0,
            action: "create".into(),
            row: Some(row),
            reason: String::new(),
        },
    )?;
    assert_eq!(
        d.commit(&t, &p.ticket, &id()?, 0).unwrap_err(),
        ec::RECORD_REVISION_CONFLICT
    );
    let next = d.preview(&t, &f, Some(0))?;
    assert_eq!(next.state, PreviewState::Overlap);
    assert_eq!(
        d.commit(&t, &next.ticket, &id()?, 1).unwrap_err(),
        ec::ACTIVITY_OVERLAP
    );
    assert_eq!(d.vault.refresh(&t)?.activities.len(), 1);
    assert!(!installed(d.vault.db(&t)?)?);
    Ok(())
}

#[test]
fn rollback_and_lost_response() -> Result<()> {
    let (mut d, t) = Desk::new()?;
    let f = bytes("base.fit");
    for fault in [Fault::AfterSource, Fault::AfterEvent, Fault::AfterReceipt] {
        let p = d.preview(&t, &f, Some(0))?;
        d.fault = fault;
        assert!(d.commit(&t, &p.ticket, &id()?, 0).is_err());
        d.assert_empty(&t)?;
    }
    let p = d.preview(&t, &f, Some(0))?;
    let op = id()?;
    d.fault = Fault::LostResponse;
    assert!(d.commit(&t, &p.ticket, &op, 0).is_err());
    let receipt = d.reconcile(&t, &op)?.unwrap();
    assert_eq!(d.commit(&t, &p.ticket, &op, 0)?, receipt);
    assert_eq!(
        d.commit(&t, &p.ticket, &op, 1).unwrap_err(),
        ec::OPERATION_CONFLICT
    );
    assert!(d.commit(&t, &p.ticket, &id()?, 0).is_err());
    assert!(d.reconcile(&id()?, &op).is_err());
    let (mut b, bt) = Desk::new()?;
    assert!(b.reconcile(&bt, &op)?.is_none());
    Ok(())
}

#[test]
fn encrypted_round_trip_and_dedup() -> Result<()> {
    let (mut d, t) = Desk::new()?;
    let mut f = bytes("base.fit");
    let p = d.preview(&t, &f, Some(480))?;
    f.fill(0);
    let op = id()?;
    let receipt = d.commit(&t, &p.ticket, &op, 0)?;
    let next = d.preview(&t, &bytes("base.fit"), Some(480))?;
    assert_eq!(next.state, PreviewState::Duplicate);
    assert!(d.commit(&t, &next.ticket, &id()?, 1).is_err());
    assert_eq!(
        d.commit(&t, &next.ticket, &op, 1).unwrap_err(),
        ec::OPERATION_CONFLICT
    );
    let detail = d.reopen(&t, &op)?;
    assert_eq!(detail.receipt, receipt);
    assert_eq!(d.reconcile(&t, &op)?, Some(receipt));
    assert_eq!(
        detail.facts,
        include_str!("../../../../fixtures/sport-contract/v1/base.facts")
    );
    assert_eq!(detail.row.distance, "1.235");
    assert_eq!(detail.row.start.time, "08:00");
    assert_eq!(detail.row.end.time, "08:01");
    assert_eq!(detail.row.start.offset, 480);
    Ok(())
}

#[test]
fn quotas_lock_and_precommit_revocation() -> Result<()> {
    let (mut d, t) = Desk::new()?;
    let f = bytes("base.fit");
    let mut tickets = Vec::new();
    for _ in 0..20 {
        tickets.push(d.preview(&t, &f, Some(0))?.ticket)
    }
    assert!(d.preview(&t, &f, Some(0)).is_err());
    d.vault.lock();
    let next = d.login()?;
    assert!(d.commit(&next, &tickets[0], &id()?, 0).is_err());
    let p = d.preview(&next, &f, Some(0))?;
    d.fault = Fault::Revoke;
    assert_eq!(d.commit(&next, &p.ticket, &id()?, 0).unwrap_err(), LOCKED);
    let last = d.login()?;
    d.assert_empty(&last)?;
    Ok(())
}

#[test]
fn full_chunks_midnight_and_missing_block() -> Result<()> {
    let (mut d, t) = Desk::new()?;
    let p = d.preview(&t, &bytes("limit.fit"), Some(0))?;
    let op = id()?;
    d.commit(&t, &p.ticket, &op, 0)?;
    let db = d.vault.db(&t)?;
    let counts: (i64, i64, i64) = db
        .query_row(
            "SELECT count(*),sum(point_count),max(point_count) FROM sport_stream_chunk",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .storage()?;
    assert_eq!(counts, (17, 4096, 256));
    let detail = ledger::read(db, &d.profile, &op)?;
    assert_eq!(
        detail.facts,
        include_str!("../../../../fixtures/sport-contract/v1/limit.facts")
    );
    assert_eq!(detail.row.midnights, vec![0]);
    db.execute("DELETE FROM sport_stream_chunk WHERE chunk_no=1", [])
        .storage()?;
    assert!(d.reopen(&t, &op).is_err());
    Ok(())
}

#[test]
fn reject_damaged_receipt_and_corrupt_chunk() -> Result<()> {
    let (mut d, t) = Desk::new()?;
    let p = d.preview(&t, &bytes("terminal.fit"), Some(-300))?;
    let op = id()?;
    d.commit(&t, &p.ticket, &op, 0)?;
    let db = d.vault.db(&t)?;
    assert_eq!(
        ledger::read(db, &d.profile, &op)?.facts,
        include_str!("../../../../fixtures/sport-contract/v1/terminal.facts")
    );
    for sql in [
        "UPDATE sport_operation SET receipt=x'01'",
        "UPDATE sport_operation SET canonical_request_digest=zeroblob(32)",
        "UPDATE sport_source SET file_sha256=zeroblob(32)",
        "UPDATE sport_stream_chunk SET payload=x'01'",
        "UPDATE sport_stream_chunk SET sha256=zeroblob(32)",
        "UPDATE sport_session SET timer_ms=0",
        "UPDATE sport_session SET start_utc_ms=start_utc_ms+1,end_utc_ms=end_utc_ms+1",
        "UPDATE activity_events SET payload=replace(payload,'1.235','1.234')",
        "CREATE TABLE extraneous(id INTEGER)",
        "UPDATE sport_activity_head SET head_revision=2",
        "UPDATE sport_link SET status='retired'",
        "UPDATE sport_interval SET facts=x'01'",
    ] {
        let tx = db.transaction().storage()?;
        tx.execute(sql, []).storage()?;
        assert!(ledger::read(&tx, &d.profile, &op).is_err(), "{sql}");
        tx.rollback().storage()?;
    }
    Ok(())
}

#[test]
fn preview_limits_and_member_lease_binding() -> Result<()> {
    let (mut a, at) = Desk::new()?;
    let (mut b, bt) = Desk::new()?;
    let f = bytes("limit.fit");
    for _ in 0..4 {
        a.preview(&at, &f, Some(0))?;
    }
    assert!(a.preview(&at, &bytes("base.fit"), Some(0)).is_err());
    let ticket = a.pending.keys().next().unwrap().clone();
    a.cancel(&at, &ticket)?;
    let p = a.preview(&at, &bytes("base.fit"), Some(0))?;
    assert_eq!(p.state, PreviewState::New);
    // Even moving a live staged object between owners must not change its authority.
    b.pending
        .insert(p.ticket.clone(), a.pending.remove(&p.ticket).unwrap());
    assert_eq!(b.commit(&bt, &p.ticket, &id()?, 0).unwrap_err(), LOCKED);
    b.assert_empty(&bt)?;
    a.assert_empty(&at)?;
    Ok(())
}

#[test]
fn revocation_after_commit_suppresses_delivery_without_rollback() -> Result<()> {
    let (mut d, t) = Desk::new()?;
    let p = d.preview(&t, &bytes("base.fit"), Some(0))?;
    let op = id()?;
    d.fault = Fault::RevokeAfterCommit;
    assert_eq!(d.commit(&t, &p.ticket, &op, 0).unwrap_err(), LOCKED);
    assert!(d.reconcile(&t, &op).is_err());
    // Inspect the isolated file independently, never return this data to the revoked caller.
    let db = encrypted_db(&d.vault.path(&d.profile, false)?, &d.pass, false, true)?;
    assert_eq!(ledger::read(&db, &d.profile, &op)?.receipt.operation, op);
    assert_eq!(list(&db, None)?.len(), 1);
    Ok(())
}
