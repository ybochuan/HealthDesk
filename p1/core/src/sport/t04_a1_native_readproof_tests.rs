//! A1 only. The single-source SQLite declaration lives in memory, never in a Vault.
//! The independent anchor is a live native preview and its held FIT, not a caller hash.
use super::*;
use rusqlite::types::ValueRef::{Blob, Text};

#[derive(Debug, PartialEq)]
enum Review {
    ReadproofOnly(PersistedFitReview),
}
const UNKNOWN: Review = Review::ReadproofOnly(PersistedFitReview::Unknown);
const BAD: &str = ec::INPUT_INVALID;

// Small fixed pages deliberately split base.fit across two chunks. first_idx is
// relative to its kind. Times are exact offsets, including a possible end sample.
fn segments(
    session: &fit::Session,
    mut visit: impl FnMut(&str, usize, usize, u64, u64, &[u8]) -> Result<()>,
) -> Result<()> {
    let start = session.span.start_ms;
    let facts = fit::canonical(session);
    let lines: Vec<_> = facts.split_inclusive('\n').collect();
    let points = 2 + session.laps.len();
    if lines.len() != points + session.samples.len() {
        return Err(BAD);
    }
    visit(
        "session",
        0,
        2,
        0,
        session.span.end_ms - start,
        lines[..2].concat().as_bytes(),
    )?;
    for (i, lap) in session.laps.iter().enumerate() {
        visit(
            "lap",
            i,
            1,
            lap.start_ms - start,
            lap.end_ms - start,
            lines[2 + i].as_bytes(),
        )?;
    }
    for (i, chunk) in session.samples.chunks(2).enumerate() {
        let first = 2 * i;
        let payload = lines[points + first..points + first + chunk.len()].concat();
        visit(
            "chunk",
            first,
            chunk.len(),
            chunk[0].at_ms - start,
            chunk[chunk.len() - 1].at_ms - start,
            payload.as_bytes(),
        )?;
    }
    Ok(())
}

fn fixture(a: &mut Accounts, token: &str, raw: &[u8]) -> Result<(Connection, String)> {
    let p = a.sport_preview_utc(token, raw, DayConfirmation::ConfirmedUtc)?;
    let owner = a.capture_member(token)?;
    Ok((declare(&owner, &p, raw)?, p.ticket))
}

fn declare(owner: &MemberAuthority, p: &SportPreview, raw: &[u8]) -> Result<Connection> {
    let source = StagedSportRef::from_preview(p);
    let db = Connection::open_in_memory().storage()?;
    db.execute_batch("CREATE TABLE declaration(account TEXT,member TEXT,codec TEXT,claim BLOB,projection BLOB) STRICT;
        CREATE TABLE parts(pos INTEGER,kind TEXT,first_idx INTEGER,n INTEGER,lo INTEGER,hi INTEGER,
        source BLOB,revision INTEGER,payload BLOB,digest BLOB) STRICT").storage()?;
    db.execute(
        "INSERT INTO declaration VALUES(?,?,'fixture/fit-canonical-v1',?,?)",
        params![
            owner.account,
            owner.member,
            serde_json::to_vec(&source).storage()?,
            serde_json::to_vec(&p.projection).storage()?
        ],
    )
    .storage()?;
    let mut pos = 0;
    segments(
        &fit::parse(raw).ok_or(BAD)?,
        |kind, first, n, lo, hi, payload| {
            db.execute(
                "INSERT INTO parts VALUES(?,?,?,?,?,?,?,?,?,?)",
                params![
                    pos,
                    kind,
                    first,
                    n,
                    lo,
                    hi,
                    source.source_id,
                    source.source_revision,
                    payload,
                    hash(payload)
                ],
            )
            .storage()?;
            pos += 1;
            Ok(())
        },
    )?;
    Ok(db)
}

fn resolve(a: &mut Accounts, token: &str, ticket: &str, db: &Connection) -> Result<Review> {
    resolve_with_hook(a, token, ticket, db, || {})
}

fn resolve_with_hook(
    a: &mut Accounts,
    token: &str,
    ticket: &str,
    db: &Connection,
    after_read: impl FnOnce(),
) -> Result<Review> {
    let owner = a.capture_member(token)?;
    // sport_inspect re-runs inspect_bytes (fit::parse, canonical and project_day)
    // and checks history, current authority, held ticket and deadline.
    let p = a.sport_inspect(token, ticket)?;
    let session = {
        let opened = a.current()?.checked(token)?;
        let held = opened
            .sport_pending
            .tickets
            .get(ticket)
            .ok_or(ec::SESSION_LOCKED)?;
        fit::parse(&held.raw).ok_or(BAD)?
    };
    let tx = db.unchecked_transaction().storage()?;
    let source = StagedSportRef::from_preview(&p);
    {
        let mut q = tx
            .prepare("SELECT account,member,codec,claim,projection FROM main.declaration")
            .storage()?;
        let mut rows = q.query([]).storage()?;
        let row = rows.next().storage()?.ok_or(BAD)?;
        // Exact native encoding also excludes duplicate keys, unknown fields,
        // alternate numeric encodings, and receipt/mapping-shaped claims.
        if row.get_ref(0).storage()? != Text(owner.account.as_bytes())
            || row.get_ref(1).storage()? != Text(owner.member.as_bytes())
            || row.get_ref(2).storage()? != Text(b"fixture/fit-canonical-v1")
            || row.get_ref(3).storage()? != Blob(&serde_json::to_vec(&source).storage()?)
            || row.get_ref(4).storage()? != Blob(&serde_json::to_vec(&p.projection).storage()?)
            || rows.next().storage()?.is_some()
        {
            return Err(BAD);
        }
    }
    {
        // Read every row, including foreign or trailing rows. SQLite rowid is
        // the append order in this scratch manifest, pos its independent claim.
        let mut q = tx
            .prepare(
                "SELECT pos,kind,first_idx,n,lo,hi,source,revision,payload,digest
            FROM main.parts ORDER BY rowid",
            )
            .storage()?;
        let mut rows = q.query([]).storage()?;
        let mut pos = 0usize;
        let mut digest = Sha256::new();
        segments(&session, |kind, first, n, lo, hi, expected| {
            let row = rows.next().storage()?.ok_or(BAD)?;
            let payload = row.get_ref(8).storage()?.as_blob().map_err(|_| BAD)?;
            if row.get::<_, usize>(0).map_err(|_| BAD)? != pos
                || row.get_ref(1).storage()? != Text(kind.as_bytes())
                || row.get::<_, usize>(2).map_err(|_| BAD)? != first
                || row.get::<_, usize>(3).map_err(|_| BAD)? != n
                || row.get::<_, u64>(4).map_err(|_| BAD)? != lo
                || row.get::<_, u64>(5).map_err(|_| BAD)? != hi
                || row.get_ref(6).storage()? != Blob(&source.source_id)
                || row.get::<_, u32>(7).map_err(|_| BAD)? != source.source_revision
                || payload != expected
                || row.get_ref(9).storage()? != Blob(&hash(payload))
            {
                return Err(BAD);
            }
            digest.update(payload);
            pos += 1;
            Ok(())
        })?;
        if rows.next().storage()?.is_some() || <[u8; 32]>::from(digest.finalize()) != p.fact_hash {
            return Err(BAD);
        }
    }
    tx.rollback().storage()?;
    after_read();
    a.revalidate_member(&owner)?;
    if a.sport_inspect(token, ticket)? != p {
        return Err(BAD);
    }
    owner.check()?;
    Ok(UNKNOWN)
}
#[test]
fn missing_final_chunk_is_not_a_complete_source() -> Result<()> {
    let scratch = Scratch::new()?;
    let mut a = Accounts::new_with_barrier(scratch.0.join("accounts"), AccessBarrier::new())?;
    let m = a.authenticate("A1 synthetic", PASS, true)?;
    let t = a.enter(&m.token, &m.self_member_id)?.token;
    let (db, ticket) = fixture(&mut a, &t, &scratch.bytes())?;
    assert_eq!(resolve(&mut a, &t, &ticket, &db)?, UNKNOWN);
    assert_eq!(
        db.execute("DELETE FROM parts WHERE pos=4", []).storage()?,
        1
    );
    assert_eq!(resolve(&mut a, &t, &ticket, &db).err(), Some(BAD));
    Ok(())
}

fn exercise(
    run: impl FnOnce(&mut Accounts, &str, &[u8], &Connection, &str) -> Result<()>,
) -> Result<()> {
    let scratch = Scratch::new()?;
    let mut a = Accounts::new_with_barrier(scratch.0.join("accounts"), AccessBarrier::new())?;
    let m = a.authenticate("A1 synthetic", PASS, true)?;
    let t = a.enter(&m.token, &m.self_member_id)?.token;
    a.current()?
        .save_activity(&t, t02_c_manual(&id()?, "03:00", "03:05")?)?;
    let before = stamp(&mut a, &t)?;
    let events = t03_a_raw_rows(&mut a, &t)?;
    assert_eq!(events.len(), 1);
    let raw = scratch.bytes();
    let (db, ticket) = fixture(&mut a, &t, &raw)?;
    let idle = a.signed()?.last;
    assert_eq!(
        a.sport_inspect(&t, &ticket)?.fact_hash,
        hash(include_bytes!(
            "../../../../fixtures/sport-contract/v1/base.facts"
        ))
    );
    run(&mut a, &t, &raw, &db, &ticket)?;
    assert_eq!(stamp(&mut a, &t)?, before);
    assert_eq!(t03_a_raw_rows(&mut a, &t)?, events);
    assert_eq!(a.signed()?.last, idle);
    Ok(())
}

#[test]
fn rejects_missing_extra_duplicate_reordered_and_foreign_parts() -> Result<()> {
    exercise(|a, t, raw, db, ticket| {
        let owner = a.capture_member(t)?;
        let p = a.sport_inspect(t, ticket)?;
        for sql in [
            "DELETE FROM declaration",
            "INSERT INTO declaration SELECT * FROM declaration",
            "DELETE FROM parts WHERE kind='session'",
            "DELETE FROM parts WHERE pos=2",
            "DELETE FROM parts WHERE pos=3",
            "INSERT INTO parts SELECT * FROM parts WHERE pos=3",
            "INSERT INTO parts SELECT * FROM parts WHERE pos=1",
            "UPDATE parts SET pos=3 WHERE pos=4",
            "UPDATE parts SET pos=7-pos WHERE pos>=3",
            "UPDATE parts SET kind='unknown' WHERE pos=1",
            "UPDATE parts SET first_idx=0 WHERE pos=4",
            "UPDATE parts SET n=3 WHERE pos=3",
            "UPDATE parts SET hi=59001 WHERE pos=4",
            "UPDATE parts SET lo=29999 WHERE pos=2",
            "UPDATE parts SET hi=-1 WHERE pos=1",
            "UPDATE parts SET digest=zeroblob(32) WHERE pos=4",
            "UPDATE parts SET payload=zeroblob(65537) WHERE pos=3",
            "UPDATE parts SET source=zeroblob(32) WHERE pos=4",
            "UPDATE parts SET revision=2 WHERE pos=1",
            "UPDATE declaration SET account='foreign'",
            "UPDATE declaration SET member='foreign'",
            "UPDATE declaration SET codec='unknown'",
            "UPDATE declaration SET projection=x'00'",
        ] {
            let db = &declare(&owner, &p, raw)?;
            assert_ne!(db.execute(sql, []).storage()?, 0);
            let before = db.total_changes();
            assert_eq!(resolve(a, t, ticket, db).err(), Some(BAD), "{sql}");
            assert_eq!(db.total_changes(), before);
        }
        assert_eq!(resolve(a, t, ticket, db)?, UNKNOWN);
        Ok(())
    })
}

#[test]
fn rehashed_payload_cannot_change_native_facts() -> Result<()> {
    exercise(|a, t, raw, _, ticket| {
        let owner = a.capture_member(t)?;
        let p = a.sport_inspect(t, ticket)?;
        for (index, old, new) in [
            (0, "CYCLING", "RUN"),
            (0, "1234.56", "1234.560"),
            (1, "27500", "27501"),
            (2, "30000", "30001"),
            (3, "- bpm", "0 bpm"),
            (3, "bpm", "rpm"),
            (3, "1000", "1001"),
            (4, "POWER", "CADENCE"),
            (4, "0 W", "- W"),
        ] {
            let db = &declare(&owner, &p, raw)?;
            let data: Vec<u8> = db
                .query_row("SELECT payload FROM parts WHERE pos=?", [index], |r| {
                    r.get(0)
                })
                .storage()?;
            let forged = String::from_utf8(data.clone())
                .unwrap()
                .replace(old, new)
                .into_bytes();
            assert_ne!(data, forged);
            db.execute(
                "UPDATE parts SET payload=?,digest=? WHERE pos=?",
                params![forged, hash(&forged), index],
            )
            .storage()?;
            assert_eq!(resolve(a, t, ticket, db).err(), Some(BAD), "{old}");
        }
        Ok(())
    })
}

#[test]
fn rejects_alternate_claims_even_with_same_raw_and_valid_day() -> Result<()> {
    exercise(|a, t, raw, db, ticket| {
        let native = a.sport_inspect(t, ticket)?;
        let east = a.sport_preview_utc(t, raw, day(480, "2026-12-01"))?;
        assert_eq!(native.fact_hash, east.fact_hash);
        assert_ne!(native.projection_digest, east.projection_digest);
        assert_eq!(resolve(a, t, &east.ticket, db).err(), Some(BAD));
        let original = StagedSportRef::from_preview(&native);
        let mut claims = Vec::new();
        for change in [
            (|c: &mut StagedSportRef| c.source_revision += 1) as fn(&mut StagedSportRef),
            |c| c.parser_version += 1,
            |c| c.schema_version += 1,
            |c| c.source_kind = "TCX".into(),
            |c| c.locator = "session/1".into(),
            |c| c.source_id[0] ^= 1,
            |c| c.file_hash[0] ^= 1,
            |c| c.fact_hash[0] ^= 1,
            |c| c.projection_digest[0] ^= 1,
        ] {
            let mut bad = original.clone();
            change(&mut bad);
            claims.push(serde_json::to_vec(&bad).storage()?);
        }
        let encoded = serde_json::to_string(&original).storage()?;
        for prefix in [
            r#""source_revision":1,"#,
            r#""receipt":true,"#,
            r#""restore_mapping":true,"#,
        ] {
            claims.push(format!("{{{prefix}{}", &encoded[1..]).into_bytes());
        }
        claims.push(native.fact_hash.to_vec());
        for bytes in claims {
            db.execute("UPDATE declaration SET claim=?", [bytes])
                .storage()?;
            assert_eq!(resolve(a, t, ticket, db).err(), Some(BAD));
        }
        Ok(())
    })
}

#[test]
fn accepts_terminal_multi_metric_without_writes_or_new_ticket() -> Result<()> {
    exercise(|a, t, base, _, _| {
        // Fixed base.fit delta: replace final power record by HR/cadence/power at
        // session end. Header length and both CRCs pinned for this exact sample.
        let mut raw = base.to_vec();
        raw[4] = 215;
        raw[13] = 0xd5;
        raw[113] = 4;
        raw[121] = 59;
        raw.splice(125..125, [120, 90]);
        raw.splice(117..117, [3, 1, 2, 4, 1, 2]);
        raw[229..].copy_from_slice(&[0x43, 0x93]);
        let s = fit::parse(&raw).ok_or(BAD)?;
        assert_eq!(s.samples.len(), 5);
        assert!(s.samples[2..].iter().all(|p| p.at_ms == s.span.end_ms));
        assert_eq!(s.samples[0].value, None);
        assert_eq!(s.samples[4].value, Some(0));
        let (db, ticket) = fixture(a, t, &raw)?;
        db.execute_batch("PRAGMA query_only=ON").storage()?;
        let before = db.total_changes();
        let count = a.current()?.checked(t)?.sport_pending.tickets.len();
        for _ in 0..2 {
            assert_eq!(resolve(a, t, &ticket, &db)?, UNKNOWN);
        }
        assert_eq!(a.current()?.checked(t)?.sport_pending.tickets.len(), count);
        assert_eq!(before, db.total_changes());
        Ok(())
    })
}

#[test]
fn same_file_other_member_and_aba_need_fresh_native_authority() -> Result<()> {
    let scratch = Scratch::new()?;
    let mut a = Accounts::new(scratch.0.join("accounts"))?;
    let m = a.authenticate("A1 synthetic", PASS, true)?;
    let m = a.add_member(&m.token, "Child", "child", "", "")?;
    let other = &m
        .members
        .iter()
        .find(|x| x.id != m.self_member_id)
        .unwrap()
        .id;
    let t = a.enter(&m.token, &m.self_member_id)?.token;
    let raw = scratch.bytes();
    let (db, ticket) = fixture(&mut a, &t, &raw)?;
    let menu = a.leave(&t)?;
    let child = a.enter(&menu.token, other)?.token;
    assert_eq!(
        resolve(&mut a, &child, &ticket, &db).err(),
        Some(ec::SESSION_LOCKED)
    );
    let (foreign, child_ticket) = fixture(&mut a, &child, &raw)?;
    assert_eq!(resolve(&mut a, &child, &child_ticket, &db).err(), Some(BAD));
    let menu = a.leave(&child)?;
    let again = a.enter(&menu.token, &m.self_member_id)?.token;
    assert_eq!(
        resolve(&mut a, &again, &ticket, &db).err(),
        Some(ec::SESSION_LOCKED)
    );
    let fresh = a.sport_preview_utc(&again, &raw, DayConfirmation::ConfirmedUtc)?;
    assert_eq!(
        resolve(&mut a, &again, &fresh.ticket, &foreign).err(),
        Some(BAD)
    );
    assert_eq!(resolve(&mut a, &again, &fresh.ticket, &db)?, UNKNOWN);
    Ok(())
}

#[test]
fn expired_ticket_and_late_native_revocation_deny_delivery() -> Result<()> {
    let scratch = Scratch::new()?;
    let barrier = AccessBarrier::new();
    let mut a = Accounts::new_with_barrier(scratch.0.join("accounts"), barrier.clone())?;
    let m = a.authenticate("A1 synthetic", PASS, true)?;
    let t = a.enter(&m.token, &m.self_member_id)?.token;
    let raw = scratch.bytes();
    let (db, ticket) = fixture(&mut a, &t, &raw)?;
    a.current()?
        .checked(&t)?
        .sport_pending
        .tickets
        .get_mut(&ticket)
        .unwrap()
        .deadline = Instant::now();
    assert_eq!(
        resolve(&mut a, &t, &ticket, &db).err(),
        Some(ec::SESSION_LOCKED)
    );
    let preview = a.sport_preview_utc(&t, &raw, DayConfirmation::ConfirmedUtc)?;
    let before = stamp(&mut a, &t)?;
    let result = resolve_with_hook(&mut a, &t, &preview.ticket, &db, move || {
        std::thread::spawn(move || barrier.invalidate())
            .join()
            .unwrap();
    });
    assert_eq!(result.err(), Some(ec::SESSION_LOCKED));
    let resumed = a.resume_locked(PASS)?;
    let after = stamp(&mut a, &resumed.token)?;
    assert_eq!((before.0, before.2, before.3), (after.0, after.2, after.3));
    Ok(())
}
