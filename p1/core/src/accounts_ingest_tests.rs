// No file paths, real profiles, devices or operating-system records.
use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
const PW: &str = "Fixture-only owner!";
struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn setup() -> Result<(Temp, Accounts, Family)> {
    let dir = Temp(std::env::temp_dir().join(format!("hd-r2-account-{}", id()?)));
    let mut a = Accounts::new(dir.0.clone())?;
    let menu = a.authenticate("R2 family", PW, true)?;
    let menu = a.add_member_labeled(&menu.token, "Twin", "child", "", "", "A")?;
    let menu = a.add_member_labeled(&menu.token, "Twin", "child", "", "", "B")?;
    Ok((dir, a, menu))
}
fn file(rows: &[(&str, &str, &str, &str, &str)]) -> Vec<u8> {
    let mut slots = vec![];
    for (slot, source, batch, mode, value) in rows {
        let raw=json!({"schema_version":1,"batch_id":batch,"source":{"namespace":"fixture.scale","instance":source,"channel":"file"},
            "events":[{"op":"upsert","identity":{"external_id":format!("record-{batch}")},"revision":1,"origin":{"app":"test.logger","device":null},
                "payload":{"kind":"weight","at":{"utc":"2026-02-12T01:02:03.000Z","offset_min":480,"zone":"Asia/Shanghai"},"value":value,"unit":"g"}}]}).to_string();
        let encoded = json!({"sha256":Sha256::digest(raw.as_bytes()).iter().map(|b|format!("{b:02x}")).collect::<String>(),
                            "r0_base64":STANDARD.encode(raw.as_bytes())});
        let slot_id = format!("{slot:0>32}");
        if let Some(existing) = slots
            .iter_mut()
            .find(|v: &&mut Value| v["local_slot_id"] == slot_id)
        {
            existing["batches"].as_array_mut().unwrap().push(encoded);
        } else {
            slots.push(json!({"local_slot_id":slot_id,"alias_hint":"Twin","claimed_mode":mode,"batches":[encoded]}));
        }
    }
    serde_json::to_vec(&json!({"envelope_version":1,"package_id":"a35f1009fbcd44bd8953b092ace74230","groups":slots})).unwrap()
}
fn trio() -> Vec<u8> {
    file(&[
        ("1", "care-a", "batch-a", "delegate", "60125.00"),
        ("2", "care-b", "batch-b", "delegate", "60125.00"),
        ("3", "own-a", "batch-c", "self", "60125.00"),
    ])
}
#[test]
fn r2_maps_twins_and_second_device_explicitly_and_replays_without_misattribution() -> Result<()> {
    let (_dir, mut a, mut menu) = setup()?;
    let twins = [menu.members[1].id.clone(), menu.members[2].id.clone()];
    let initial_id = menu.self_member_id.clone();
    let p = a.ingest_package_preview(&menu.token, trio())?;
    let meta = serde_json::to_string(&p).storage()?;
    assert!(!meta.contains("60125") && !meta.contains("own-a"));
    for (ix, target) in [0, 1, 0].into_iter().enumerate() {
        let r = a.ingest_group_prepare(
            &menu.token,
            &p.ticket,
            &p.groups[ix].group_id,
            &twins[target],
            1,
        )?;
        assert_eq!(r.member_label, ["A", "B"][target]);
        assert!(!r.submitter_verified);
        assert_eq!(r.events.len(), 1);
        let out = a.ingest_group_commit(&menu.token, &p.ticket, &r.review_ticket)?;
        assert_eq!(serde_json::to_value(out).unwrap()["receipt"]["inserted"], 1);
    }
    assert!(a.ingest_history(&menu.token, None, 50).is_err());
    let p = a.ingest_package_preview(&menu.token, trio())?;
    assert!(a
        .ingest_group_prepare(&menu.token, &p.ticket, &p.groups[0].group_id, &twins[1], 1)
        .is_err());
    let r = a.ingest_group_prepare(&menu.token, &p.ticket, &p.groups[0].group_id, &twins[0], 1)?;
    let out = a.ingest_group_commit(&menu.token, &p.ticket, &r.review_ticket)?;
    assert_eq!(
        serde_json::to_value(out).unwrap()["receipt"]["replayed"],
        true
    );
    for (target, n) in [(&initial_id, 0), (&twins[0], 2), (&twins[1], 1)] {
        let s = a.enter(&menu.token, target)?;
        assert_eq!(a.ingest_history(&s.token, None, 50)?.len(), n);
        assert!(a.ingest_package_preview(&s.token, trio()).is_err());
        menu = a.leave(&s.token)?;
    }
    let other = a.authenticate("Other R2 family", PW, true)?;
    let p = a.ingest_package_preview(&other.token, trio())?;
    assert!(a
        .ingest_group_prepare(&other.token, &p.ticket, &p.groups[0].group_id, &twins[0], 1)
        .is_err());
    let s = a.enter(&other.token, &other.self_member_id)?;
    assert!(a.ingest_history(&s.token, None, 50)?.is_empty());
    Ok(())
}
#[test]
fn canceled_tickets_archived_members_and_changed_epochs_cannot_commit() -> Result<()> {
    let (dir, mut a, menu) = setup()?;
    let me = &menu.self_member_id;
    let twin = &menu.members[1].id;
    let p = a.ingest_package_preview(&menu.token, trio())?;
    let stale = a.ingest_group_prepare(&menu.token, &p.ticket, &p.groups[0].group_id, twin, 1)?;
    let current = a.ingest_group_prepare(&menu.token, &p.ticket, &p.groups[0].group_id, me, 1)?;
    a.cancel_ingest_review(&menu.token, &p.ticket, &stale.review_ticket)?;
    assert!(matches!(
        a.ingest_group_commit(&menu.token, &p.ticket, &stale.review_ticket),
        Err(ec::IMPORT_REVIEW_EXPIRED)
    ));
    a.cancel_ingest_review(&menu.token, &p.ticket, &current.review_ticket)?;
    assert!(a
        .ingest_group_commit(&menu.token, &p.ticket, &current.review_ticket)
        .is_err());
    let p2 = a.ingest_package_preview(&menu.token, trio())?;
    a.cancel_ingest_package(&menu.token, &p.ticket)?;
    let review =
        a.ingest_group_prepare(&menu.token, &p2.ticket, &p2.groups[0].group_id, twin, 1)?;
    let mut second = Accounts::new(dir.0.clone())?;
    let other = second.authenticate("R2 family", PW, false)?;
    let other = second.change_member_state(&other.token, twin, 1, true)?;
    assert!(a
        .ingest_group_commit(&menu.token, &p2.ticket, &review.review_ticket)
        .is_err());
    assert!(a
        .ingest_group_prepare(&menu.token, &p2.ticket, &p2.groups[0].group_id, twin, 2)
        .is_err());
    second.change_member_state(&other.token, twin, 2, false)?;
    assert!(a
        .ingest_group_prepare(&menu.token, &p2.ticket, &p2.groups[0].group_id, twin, 1)
        .is_err());
    let review =
        a.ingest_group_prepare(&menu.token, &p2.ticket, &p2.groups[0].group_id, twin, 3)?;
    a.signed.as_mut().unwrap().ingest.as_mut().unwrap().expires =
        Instant::now() - Duration::from_secs(1);
    assert!(matches!(
        a.ingest_group_commit(&menu.token, &p2.ticket, &review.review_ticket),
        Err(ec::IMPORT_REVIEW_EXPIRED)
    ));
    a.touch(&menu.token)?;
    assert!(a.signed.as_ref().unwrap().ingest.is_none());
    let p = a.ingest_package_preview(&menu.token, trio())?;
    let review = a.ingest_group_prepare(&menu.token, &p.ticket, &p.groups[0].group_id, twin, 3)?;
    let active = a.enter(&menu.token, twin)?;
    assert!(a
        .ingest_group_commit(&menu.token, &p.ticket, &review.review_ticket)
        .is_err());
    assert!(a
        .ingest_group_commit(&active.token, &p.ticket, &review.review_ticket)
        .is_err());
    assert!(a.ingest_receipts(&active.token, None, 10)?.is_empty());
    let m = a.leave(&active.token)?;
    let p = a.ingest_package_preview(&m.token, trio())?;
    let r = a.ingest_group_prepare(&m.token, &p.ticket, &p.groups[0].group_id, twin, 3)?;
    a.lock_current();
    assert!(matches!(
        a.ingest_group_commit(&m.token, &p.ticket, &r.review_ticket),
        Err(ec::SESSION_LOCKED)
    ));
    Ok(())
}
fn change_batch(bytes: Vec<u8>, new_package: &str, external: &str) -> Vec<u8> {
    let mut obj: Value = serde_json::from_slice(&bytes).unwrap();
    obj["package_id"] = json!(new_package);
    let w = &mut obj["groups"][0]["batches"][0];
    let mut b: Value =
        serde_json::from_slice(&STANDARD.decode(w["r0_base64"].as_str().unwrap()).unwrap())
            .unwrap();
    b["events"][0]["identity"]["external_id"] = json!(external);
    let raw = b.to_string();
    w["sha256"] = json!(Sha256::digest(raw.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>());
    w["r0_base64"] = json!(STANDARD.encode(raw.as_bytes()));
    serde_json::to_vec(&obj).unwrap()
}
#[test]
fn failed_or_unknown_group_is_reserved_only_for_same_member_not_a_receipt() -> Result<()> {
    let (_dir, mut a, mut menu) = setup()?;
    let aa = menu.members[1].id.clone();
    let bb = menu.members[2].id.clone();
    let good = file(&[("1", "scale-a", "a", "self", "60000")]);
    let p = a.ingest_package_preview(&menu.token, good)?;
    let r = a.ingest_group_prepare(&menu.token, &p.ticket, &p.groups[0].group_id, &aa, 1)?;
    a.ingest_group_commit(&menu.token, &p.ticket, &r.review_ticket)?;
    let conflict = change_batch(
        file(&[
            ("1", "scale-a", "conflict", "delegate", "90000"),
            ("1", "scale-b", "later", "delegate", "60000"),
        ]),
        "000000000000000000000000000000fa",
        "record-a",
    );
    let p = a.ingest_package_preview(&menu.token, conflict.clone())?;
    let r = a.ingest_group_prepare(&menu.token, &p.ticket, &p.groups[0].group_id, &aa, 1)?;
    assert!(a
        .ingest_group_commit(&menu.token, &p.ticket, &r.review_ticket)
        .is_err());
    let p = a.ingest_package_preview(&menu.token, conflict)?;
    assert!(matches!(
        a.ingest_group_prepare(&menu.token, &p.ticket, &p.groups[0].group_id, &bb, 1),
        Err(ec::IMPORT_TARGET_CONFLICT)
    ));
    // Second batch of this slot has a different source; slot still cannot be retargeted.
    assert!(matches!(
        a.ingest_group_prepare(&menu.token, &p.ticket, &p.groups[1].group_id, &bb, 1),
        Err(ec::IMPORT_TARGET_CONFLICT)
    ));
    let r = a.ingest_group_prepare(&menu.token, &p.ticket, &p.groups[1].group_id, &aa, 1)?;
    a.ingest_group_commit(&menu.token, &p.ticket, &r.review_ticket)?;
    for (target, n) in [(&aa, 2), (&bb, 0)] {
        let s = a.enter(&menu.token, target)?;
        assert_eq!(a.ingest_history(&s.token, None, 50)?.len(), n);
        assert_eq!(a.ingest_receipts(&s.token, None, 50)?.len(), n);
        menu = a.leave(&s.token)?;
    }
    Ok(())
}
#[test]
fn recovered_family_and_member_keep_facts_receipts_not_authority_or_import_targets() -> Result<()> {
    let (_dir, mut a, m) = setup()?;
    let p = a.ingest_package_preview(&m.token, trio())?;
    let target = &m.members[1].id;
    let r = a.ingest_group_prepare(&m.token, &p.ticket, &p.groups[0].group_id, target, 1)?;
    a.ingest_group_commit(&m.token, &p.ticket, &r.review_ticket)?;
    let source_act = a.enter(&m.token, target)?;
    let member_bk = a
        .current()?
        .backup(&source_act.token, "Fixture backup key!")?;
    let menu = a.leave(&source_act.token)?;
    let copied = a.add_member(
        &menu.token,
        "restored",
        "restore",
        &member_bk,
        "Fixture backup key!",
    )?;
    let c = copied
        .members
        .iter()
        .find(|m| m.name == "restored")
        .unwrap();
    let act = a.enter(&copied.token, &c.id)?;
    assert_eq!(a.ingest_history(&act.token, None, 10)?.len(), 1);
    assert_eq!(a.ingest_receipts(&act.token, None, 10)?.len(), 1);
    let menu = a.leave(&act.token)?;
    let bk = a.backup_family(
        &menu.token,
        vec![menu.self_member_id.clone(), target.clone()],
        "Family backup key!",
    )?;
    let prev = a.preview_family_backup(&menu.token, &bk, "Family backup key!")?;
    a.restore_family(
        &menu.token,
        &bk,
        "Family backup key!",
        "Clean Import",
        "New family key!",
        &prev.digest,
    )?;
    let new = a.authenticate("Clean Import", "New family key!", false)?;
    assert_ne!(m.account_id, new.account_id);
    let reservations: i64 = a
        .signed
        .as_ref()
        .unwrap()
        .db
        .query_row(
            "SELECT count(*) FROM events WHERE action='ingest.target'",
            [],
            |r| r.get(0),
        )
        .storage()?;
    assert_eq!(reservations, 0);
    let member = &new.members.iter().find(|x| x.label == "A").unwrap().id;
    assert_ne!(member, target);
    assert!(matches!(
        a.ingest_group_commit(&new.token, &p.ticket, &r.review_ticket),
        Err(ec::IMPORT_REVIEW_EXPIRED)
    ));
    let s = a.enter(&new.token, member)?;
    assert_eq!(a.ingest_history(&s.token, None, 10)?.len(), 1);
    assert_eq!(a.ingest_receipts(&s.token, None, 10)?.len(), 1);
    Ok(())
}

#[test]
fn lost_reply_then_fresh_accounts_session_recovers_same_receipt_only_in_original_profile(
) -> Result<()> {
    let (dir, mut a, m) = setup()?;
    let first = m.members[1].id.clone();
    let second = m.members[2].id.clone();
    let package = file(&[("1", "reopen-source", "reopen-batch", "delegate", "60000")]);
    let before = a.ingest_package_preview(&m.token, package.clone())?;
    let r = a.ingest_group_prepare(
        &m.token,
        &before.ticket,
        &before.groups[0].group_id,
        &first,
        1,
    )?;
    // Deliberately discard the result at the IPC boundary, then close all native
    // connections and tickets. This models a lost reply, not an operating-system crash.
    drop(a.ingest_group_commit(&m.token, &before.ticket, &r.review_ticket)?);
    drop(a);
    let mut a = Accounts::new(dir.0.clone())?;
    let fresh = a.authenticate("R2 family", PW, false)?;
    assert_ne!(fresh.token, m.token);
    assert!(a
        .ingest_group_commit(&fresh.token, &before.ticket, &r.review_ticket)
        .is_err());
    let p = a.ingest_package_preview(&fresh.token, package)?;
    assert!(matches!(
        a.ingest_group_prepare(&fresh.token, &p.ticket, &p.groups[0].group_id, &second, 1),
        Err(ec::IMPORT_TARGET_CONFLICT)
    ));
    let r = a.ingest_group_prepare(&fresh.token, &p.ticket, &p.groups[0].group_id, &first, 1)?;
    let reply = a.ingest_group_commit(&fresh.token, &p.ticket, &r.review_ticket)?;
    let receipt = serde_json::to_value(reply).unwrap();
    assert_eq!(receipt["receipt"]["replayed"], true);
    assert_eq!(receipt["receipt"]["batchId"], "reopen-batch");
    let s = a.enter(&fresh.token, &first)?;
    assert_eq!(a.ingest_history(&s.token, None, 10)?.len(), 1);
    assert_eq!(a.ingest_receipts(&s.token, None, 10)?.len(), 1);
    let m = a.leave(&s.token)?;
    let s = a.enter(&m.token, &second)?;
    assert!(a.ingest_history(&s.token, None, 10)?.is_empty());
    assert!(a.ingest_receipts(&s.token, None, 10)?.is_empty());
    Ok(())
}
