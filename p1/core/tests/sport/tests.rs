use super::*;

pub(super) fn bytes(name: &str) -> Vec<u8> {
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
    assert_eq!(p.timer, Some(56500));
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
    let row = project(&SportSession::decode(&f, 0)?.0, 0)?;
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
        "INSERT INTO sport_interval SELECT source_id,revision,'pause',ordinal,start_elapsed_ms,end_elapsed_ms,facts,origin,coverage FROM sport_interval",
        "UPDATE sport_operation SET receipt=CAST(receipt || ' ' AS BLOB)",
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

#[test]
fn touching_projected_minutes_do_not_overlap() -> Result<()> {
    let (mut d, t) = Desk::new()?;
    let a = d.preview(&t, &bytes("base.fit"), Some(0))?;
    let root = d.commit(&t, &a.ticket, &id()?, 0)?;
    let b = d.preview(&t, &bytes("limit.fit"), Some(0))?;
    assert_eq!(
        d.attach(&t, &b.ticket, &id()?, b.revision, &root.activity, 1)
            .unwrap_err(),
        ec::ACTIVITY_OVERLAP
    );
    Ok(())
}

fn pair() -> Result<(Desk, String, Receipt, Receipt)> {
    let (mut d, t) = Desk::new()?;
    let a = d.preview(&t, &bytes("base.fit"), Some(0))?;
    let root = d.commit(&t, &a.ticket, &id()?, 0)?;
    // encode.py activity(count=303), crosses midnight with two chunks.
    let hex = include_str!("../../../../fixtures/sport-contract/v1/overlap.hex").trim();
    let raw: Vec<_> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect();
    assert_eq!(
        hash(&raw)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>(),
        "3be9485055b14d19266b679ada48bb51dcb6221e7612566a4048f788a9530f59"
    );
    let b = d.preview(&t, &raw, Some(0))?;
    let op = id()?;
    let second = d.attach(&t, &b.ticket, &op, b.revision, &root.activity, 1)?;
    assert_eq!(
        second,
        d.attach(&t, &b.ticket, &op, b.revision, &root.activity, 1)?
    );
    assert!(d
        .attach(&t, &b.ticket, &op, b.revision, &root.activity, 2)
        .is_err());
    assert_eq!(d.vault.refresh(&t)?.activities.len(), 1);
    Ok((d, t, root, second))
}

#[test]
fn attach_switch_undo_preserves_one_count_and_history() -> Result<()> {
    let (mut d, t, a, b) = pair()?;
    assert_eq!(d.summary(&t)?.len(), 1);
    assert_eq!(d.summary(&t)?[0].1, 1);
    assert!(d.select(&t, &id()?, &b.source, 1).is_err());
    assert!(d.undo(&t, &id()?, &a.batch, 2).is_err());
    let op = id()?;
    let r = d.select(&t, &op, &b.source, 2)?;
    assert_eq!(r, d.select(&t, &op, &b.source, 2)?);
    assert!(d.select(&t, &op, &a.source, 2).is_err());
    assert_eq!(d.summary(&t)?, vec![(b.source.clone(), 6)]);
    assert!(d.undo(&t, &id()?, &b.batch, 3).is_err());
    d.select(&t, &id()?, &a.source, 3)?;
    let undo = id()?;
    let u = d.undo(&t, &undo, &b.batch, 4)?;
    assert_eq!(u, d.undo(&t, &undo, &b.batch, 4)?);
    assert_eq!(d.summary(&t)?, vec![(a.source.clone(), 1)]);
    assert!(d.select(&t, &id()?, &b.source, 5).is_err());
    assert!(d.undo(&t, &id()?, &b.batch, 5).is_err());
    d.undo(&t, &id()?, &a.batch, 5)?;
    assert!(d.summary(&t)?.is_empty());
    assert_eq!(d.reconcile(&t, &b.operation)?, Some(b));
    assert_eq!(d.reconcile(&t, &op)?, Some(r));
    assert_eq!(d.reopen(&t, &a.operation)?.receipt, a);
    Ok(())
}

#[test]
fn overlapping_switch_and_later_manual_edit_are_blocked() -> Result<()> {
    let (mut d, t, a, b) = pair()?;
    let mut earlier = a.projection.clone();
    earlier.start.date = "2026-11-30".into();
    earlier.end.date = earlier.start.date.clone();
    earlier.start.time = "23:56".into();
    earlier.end.time = "23:57".into();
    d.vault.save_activity(
        &t,
        ActivityChange {
            id: id()?,
            operation: id()?,
            expected: 0,
            action: "create".into(),
            row: Some(earlier),
            reason: String::new(),
        },
    )?;
    assert_eq!(
        d.select(&t, &id()?, &b.source, 2).unwrap_err(),
        ec::ACTIVITY_OVERLAP
    );
    assert_eq!(d.summary(&t)?, vec![(a.source.clone(), 1)]);
    let mut row = a.projection.clone();
    row.note = "synthetic revision".into();
    d.vault.save_activity(
        &t,
        ActivityChange {
            id: a.activity.clone(),
            operation: id()?,
            expected: 1,
            action: "correct".into(),
            row: Some(row),
            reason: "synthetic".into(),
        },
    )?;
    assert!(d.undo(&t, &id()?, &b.batch, 2).is_err());
    assert!(d.select(&t, &id()?, &b.source, 2).is_err());
    assert_eq!(d.vault.refresh(&t)?.activities.len(), 3);
    Ok(())
}

#[test]
fn foreign_sources_and_interrupted_mutations_fail_closed() -> Result<()> {
    let (mut d, t, a, b) = pair()?;
    let (mut other, ot) = Desk::new()?;
    assert!(other.select(&ot, &id()?, &b.source, 2).is_err());
    assert!(other.undo(&ot, &id()?, &a.batch, 2).is_err());
    assert!(d.select(&ot, &id()?, &b.source, 2).is_err());
    let op = id()?;
    d.fault = Fault::AfterReceipt;
    assert!(d.select(&t, &op, &b.source, 2).is_err());
    assert!(d.reconcile(&t, &op)?.is_none());
    assert_eq!(d.summary(&t)?, vec![(a.source, 1)]);
    d.fault = Fault::LostResponse;
    assert!(d.select(&t, &op, &b.source, 2).is_err());
    assert_eq!(
        d.reconcile(&t, &op)?.unwrap(),
        d.select(&t, &op, &b.source, 2)?
    );
    Ok(())
}

#[test]
fn encrypted_family_roundtrip_changes_identity_not_history() -> Result<()> {
    let (mut d, t, a, b) = pair()?;
    let switched = d.select(&t, &id()?, &b.source, 2)?;
    let (mut e, et, c, other) = pair()?;
    e.undo(&et, &id()?, &other.batch, 2)?;
    let pass = id()?;
    let mut archive = backup::family(&mut [(&mut d, &t), (&mut e, &et)], &pass)?;
    let missing = archive.members.pop().unwrap();
    assert!(archive.restore(&pass).is_err());
    archive.members.push(missing);
    archive.members.reverse();
    assert!(archive.restore(&pass).is_err());
    archive.members.reverse();
    assert!(archive.restore(&id()?).is_err());
    let mut restored = archive.restore(&pass)?;
    assert_eq!(restored.len(), 2);
    let (mut y, yt) = restored.pop().unwrap();
    let (mut x, xt) = restored.pop().unwrap();
    assert_ne!(x.profile, d.profile);
    assert_ne!(y.profile, e.profile);
    assert!(x.summary(&t).is_err());
    assert!(y.summary(&xt).is_err());
    assert_eq!(x.summary(&xt)?, vec![(b.source.clone(), 6)]);
    assert_eq!(y.summary(&yt)?, vec![(c.source, 1)]);
    assert_eq!(x.reconcile(&xt, &switched.operation)?, Some(switched));
    assert!(x.reconcile(&xt, &other.operation)?.is_none());
    assert!(y.select(&yt, &id()?, &other.source, 3).is_err());
    x.select(&xt, &id()?, &a.source, 3)?;
    assert_eq!(x.summary(&xt)?, vec![(a.source, 1)]);
    assert_eq!(d.summary(&t)?, vec![(b.source, 6)]);
    Ok(())
}

#[test]
fn restore_rejects_partial_or_malformed_member_and_old_opener() -> Result<()> {
    let (mut d, t, _, _) = pair()?;
    let pass = id()?;
    assert!(backup::family(&mut [(&mut d, &id()?)], &pass).is_err());
    let archive = backup::family(&mut [(&mut d, &t)], &pass)?;
    let file = &archive.members[0].path;
    let before = fs::read(file).storage()?;
    assert_ne!(&before[..16], b"SQLite format 3\0");
    for ro in [true, false] {
        assert_eq!(
            open(file, &pass, false, ro).err(),
            Some(ec::RESTORE_SCHEMA_UNSUPPORTED)
        );
        assert_eq!(before, fs::read(file).storage()?);
    }
    let db = encrypted_db(file, &pass, false, false)?;
    db.execute("DELETE FROM sport_stream_chunk WHERE chunk_no=1", [])
        .storage()?;
    drop(db);
    assert!(archive.restore(&pass).is_err());
    assert_eq!(d.summary(&t)?.len(), 1);
    d.vault
        .db(&t)?
        .execute("UPDATE sport_activity_head SET head_revision=42", [])
        .storage()?;
    assert!(backup::family(&mut [(&mut d, &t)], &pass).is_err());
    Ok(())
}

#[test]
fn same_projection_advances_head_without_event() -> Result<()> {
    let (mut d, t) = Desk::new()?;
    let a = d.preview(&t, &bytes("base.fit"), Some(0))?;
    let root = d.commit(&t, &a.ticket, &id()?, 0)?;
    let b = d.preview(&t, &bytes("terminal.fit"), Some(0))?;
    let next = d.attach(&t, &b.ticket, &id()?, b.revision, &root.activity, 1)?;
    d.select(&t, &id()?, &next.source, 2)?;
    d.select(&t, &id()?, &root.source, 3)?;
    assert!(d.select(&t, &id()?, &next.source, 2).is_err());
    assert_eq!(d.vault.refresh(&t)?.activities.len(), 1);
    assert_eq!(d.summary(&t)?, vec![(root.source, 1)]);
    Ok(())
}

#[test]
fn xml_golden_and_negative_controls() -> Result<()> {
    for (name, expected) in [
        (
            "run.tcx",
            include_str!("../../../../fixtures/sport-contract/v1/run.facts"),
        ),
        (
            "walk.gpx",
            include_str!("../../../../fixtures/sport-contract/v1/walk.facts"),
        ),
    ] {
        let raw = bytes(name);
        let src = std::str::from_utf8(&raw).unwrap();
        assert_eq!(xml::preview(&raw)?, expected);
        for i in 0..raw.len() {
            assert!(xml::preview(&raw[..i]).is_err());
        }
        for bad in [
            format!("<!DOCTYPE x SYSTEM 'file:///invalid'>{src}"),
            format!("{src}!"),
            src.replace("+08:00", ""),
            src.replacen("+08:00", "-04:00", 1),
            src.replace("08:00:59", "08:00:00"),
            src.replace("2026-12", "2026-13"),
            src.replace("http:", "https:"),
            src.replace("2026", "&#50;026"),
        ] {
            assert!(xml::preview(bad.as_bytes()).is_err());
        }
    }
    for (file, cases) in [
        (
            "run.tcx",
            [
                ("Running", "Other"),
                ("110", "300"),
                ("50.05", "NaN"),
                (">16<", ">21<"),
                ("Trackpoint", "Position"),
            ],
        ),
        (
            "walk.gpx",
            [
                ("trk", "rte"),
                ("walking", "unknown"),
                ("2.5", "1e300"),
                ("lat=\"0", "lat=\"91"),
                ("ele", "extensions"),
            ],
        ),
    ] {
        let src = String::from_utf8(bytes(file)).unwrap();
        for (a, b) in cases {
            assert!(src.contains(a));
            assert!(xml::preview(src.replace(a, b).as_bytes()).is_err());
        }
    }
    assert!(xml::preview(&vec![0; 4194305]).is_err());
    Ok(())
}

#[test]
fn xml_limits_and_declared_sport() -> Result<()> {
    let run = String::from_utf8(bytes("run.tcx")).unwrap();
    let cycling = run.replace("Running", "Biking");
    assert_eq!(
        xml::preview(cycling.as_bytes())?,
        xml::preview(run.as_bytes())?.replace("RUN", "CYCLING")
    );
    let walk = String::from_utf8(bytes("walk.gpx")).unwrap();
    let (head, body) = walk.split_once("<trkseg>").unwrap();
    let (_, tail) = body.rsplit_once("</trkseg>").unwrap();
    for (segments, points, ok) in [(256, 16, true), (257, 2, false), (1, 4097, false)] {
        let mut src = head.to_owned();
        for i in 0..segments {
            src.push_str("<trkseg>");
            for j in 0..points {
                let t =
                    chrono::DateTime::from_timestamp(1796083200 + i * points + j, 0).ok_or(BAD)?;
                src.push_str(&format!(
                    "<trkpt lat=\"0\" lon=\"0\"><ele>0.0</ele><time>{}</time></trkpt>",
                    t.format("%Y-%m-%dT%H:%M:%S%:z")
                ));
            }
            src.push_str("</trkseg>");
        }
        src.push_str(tail);
        assert_eq!(xml::preview(src.as_bytes()).is_ok(), ok);
    }
    Ok(())
}

#[test]
fn xml_commit_restore_and_replay() -> Result<()> {
    for (file, kind, golden) in [
        (
            "run.tcx",
            "run",
            include_str!("../../../../fixtures/sport-contract/v1/run.facts"),
        ),
        (
            "walk.gpx",
            "walk",
            include_str!("../../../../fixtures/sport-contract/v1/walk.facts"),
        ),
    ] {
        let (mut d, t) = Desk::new()?;
        let raw = bytes(file);
        assert!(d.preview(&t, &raw, Some(0)).is_err());
        let p = d.preview(&t, &raw, Some(480))?;
        assert_eq!(p.timer, if kind == "run" { Some(52000) } else { None });
        assert_eq!(p.distance, if kind == "run" { Some(15015) } else { None });
        let op = id()?;
        let r = d.commit(&t, &p.ticket, &op, 0)?;
        assert_eq!(r.projection.kind, kind);
        assert_eq!(r.projection.start.time, "08:00");
        assert_eq!(
            r.projection.distance,
            if kind == "run" { "0.150" } else { "" }
        );
        assert_eq!(r, d.commit(&t, &p.ticket, &op, 0)?);
        assert_eq!(
            d.preview(&t, &raw, Some(480))?.state,
            PreviewState::Duplicate
        );
        let pass = id()?;
        let archive = backup::family(&mut [(&mut d, &t)], &pass)?;
        let (mut copy, ct) = archive.restore(&pass)?.pop().unwrap();
        assert_eq!(copy.reopen(&ct, &op)?.facts, golden);
        assert_eq!(d.reopen(&t, &op)?.facts, golden);
    }
    Ok(())
}

#[test]
fn xml_failures_leave_no_events() -> Result<()> {
    let (mut d, t) = Desk::new()?;
    let raw = bytes("walk.gpx");
    let p = d.preview(&t, &raw, Some(480))?;
    d.pending.get_mut(&p.ticket).unwrap().raw[1] = b'x';
    assert!(d.commit(&t, &p.ticket, &id()?, 0).is_err());
    let p = d.preview(&t, &raw, Some(480))?;
    d.fault = Fault::AfterReceipt;
    assert!(d.commit(&t, &p.ticket, &id()?, 0).is_err());
    d.assert_empty(&t)
}

#[test]
fn attach_biking_tcx_to_fit_and_reject_wrong_sport() -> Result<()> {
    let (mut d, t) = Desk::new()?;
    let p = d.preview(&t, &bytes("base.fit"), Some(480))?;
    let root = d.commit(&t, &p.ticket, &id()?, 0)?;
    let run = bytes("run.tcx");
    let wrong = d.preview(&t, &run, Some(480))?;
    assert!(d
        .attach(&t, &wrong.ticket, &id()?, 1, &root.activity, 1)
        .is_err());
    let biking = String::from_utf8(run).unwrap().replace("Running", "Biking");
    let next = d.preview(&t, biking.as_bytes(), Some(480))?;
    let r = d.attach(&t, &next.ticket, &id()?, 1, &root.activity, 1)?;
    d.select(&t, &id()?, &r.source, 2)?;
    assert_eq!(d.summary(&t)?, vec![(r.source.clone(), 1)]);
    d.select(&t, &id()?, &root.source, 3)?;
    d.undo(&t, &id()?, &r.batch, 4)?;
    assert_eq!(d.summary(&t)?, vec![(root.source, 1)]);
    Ok(())
}

#[test]
fn reject_changed_xml_metadata_or_segments() -> Result<()> {
    let (mut d, t) = Desk::new()?;
    let p = d.preview(&t, &bytes("walk.gpx"), Some(480))?;
    let op = id()?;
    d.commit(&t, &p.ticket, &op, 0)?;
    let db = d.vault.db(&t)?;
    for sql in [
        "UPDATE sport_session SET timer_ms=0",
        "UPDATE sport_session SET original_sport='Running'",
        "UPDATE sport_session SET start_offset=0",
        "UPDATE sport_source SET stable_record_locator='activity/0'",
        "UPDATE sport_import_batch SET format='FIT'",
        "DELETE FROM sport_interval WHERE ordinal=0",
        "UPDATE sport_interval SET start_elapsed_ms=12000 WHERE ordinal=1",
        "UPDATE sport_interval SET kind='lap'",
        "UPDATE sport_stream_chunk SET metric='POWER'",
    ] {
        let tx = db.transaction().storage()?;
        assert!(tx.execute(sql, []).storage()? > 0);
        assert!(ledger::read(&tx, &d.profile, &op).is_err(), "{sql}");
        tx.rollback().storage()?;
    }
    Ok(())
}

// Only the child creates a random synthetic member. No input path, profile,
// token or key is accepted by the writer. The parent owns the temp directory.
#[test]
fn xml_process_exit_at_commit_boundary() -> Result<()> {
    use std::{io::Write, process::Command};
    const PHASE: &str = "HEALTHDESK_SD02_TEST_EXIT";
    if let Ok(phase) = std::env::var(PHASE) {
        let (mut d, t) = Desk::new()?;
        let p = d.preview(&t, &bytes("run.tcx"), Some(480))?;
        let op = id()?;
        d.fault = match phase.as_str() {
            "before" => Fault::ExitBeforeCommit,
            "after" => Fault::ExitAfterCommit,
            _ => return Err(BAD),
        };
        // Captured pipe to the parent only. No live profile or login lease.
        println!("\nSD02 {} {} {}", d.profile, d.pass, op);
        std::io::stdout().flush().storage()?;
        d.commit(&t, &p.ticket, &op, 0)?;
        return Err(BAD);
    }
    struct Root(PathBuf);
    impl Drop for Root {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    for (phase, code) in [("before", 81), ("after", 82)] {
        let path = std::env::temp_dir().join(format!("sd02-crash-{}", id()?));
        fs::create_dir(&path).storage()?;
        let dir = Root(path);
        let output = Command::new(std::env::current_exe().storage()?)
            .args([
                "--exact",
                "activity::sport_slice::tests::xml_process_exit_at_commit_boundary",
                "--nocapture",
            ])
            .env(PHASE, phase)
            .env("TMPDIR", &dir.0)
            .env("TEMP", &dir.0)
            .env("TMP", &dir.0)
            .output()
            .storage()?;
        assert_eq!(output.status.code(), Some(code));
        let text = std::str::from_utf8(&output.stdout).map_err(|_| BAD)?;
        let line = text
            .lines()
            .find_map(|line| line.strip_prefix("SD02 "))
            .ok_or(BAD)?;
        let values = line.split_whitespace().collect::<Vec<_>>();
        let [profile, pass, op] = values.as_slice() else {
            return Err(BAD);
        };
        if !values.iter().all(|v| is_id(v)) {
            return Err(BAD);
        }
        let root = fs::read_dir(&dir.0)
            .storage()?
            .flatten()
            .find(|v| {
                v.file_name()
                    .to_string_lossy()
                    .starts_with("sd02-synthetic-")
            })
            .ok_or(BAD)?
            .path();
        let file = root.join("profiles").join(format!("{profile}.db"));
        let db = encrypted_db(&file, pass, false, false)?;
        verify(&db)?;
        assert_eq!(installed(&db)?, phase == "after");
        assert_eq!(list(&db, None)?.len(), usize::from(phase == "after"));
        if phase == "after" {
            let detail = ledger::read(&db, profile, op)?;
            assert_eq!(
                detail.facts,
                include_str!("../../../../fixtures/sport-contract/v1/run.facts")
            );
            assert_eq!(detail.receipt.operation, *op);
        } else {
            assert!(ledger::receipt(&db, profile, op)?.is_none());
        }
    }
    Ok(())
}
