//! Synthetic native databases only; no real accounts or health records.
use super::*;
use serde_json::{json, Value};

fn sid(n: u32) -> String {
    format!("{n:032x}")
}
#[test]
fn unknown_layout_cannot_be_silently_opened_or_backed_up() -> Result<()> {
    let db = Connection::open_in_memory().storage()?;
    db.execute_batch(
        "PRAGMA user_version=11; CREATE TABLE member_cabinet_link_events(seq INTEGER)",
    )
    .storage()?;
    assert!(check_schema(&db, 11).is_err());
    db.execute_batch("DROP TABLE member_cabinet_link_events; PRAGMA user_version=211;")
        .storage()?;
    assert!(check_schema(&db, 211).is_err());
    Ok(())
}
fn as_change(v: Value) -> CabinetLinkChange {
    serde_json::from_value(v).unwrap()
}
fn setup_lot(db: &mut Connection, guard: &OperationGuard) -> Result<()> {
    shared_cabinet::init_schema(db)?;
    let actor = shared_cabinet::SharedCabinetActor {
        principal_id: sid(1),
        member_context_id: None,
        member_context_name: None,
    };
    let ch=serde_json::from_value(json!({"operation":sid(7),"id":sid(8),"action":"create","expected":0,"reason":"","lot":{
        "name":"Synthetic","owner":"all","batch":"fixture","location":"shelf","unit":"mL","balance":"1.25",
        "category":"medicine","purchased":"2024-01-01","expires":"2028-01-01","opened":""}})).unwrap();
    shared_cabinet::save(db, guard, actor, ch, None)?;
    Ok(())
}
fn setup_dose(db: &Connection) -> Result<()> {
    db.execute_batch(medication::SQL).storage()?;
    db.pragma_update(None, "user_version", 11).storage()?;
    let dose = json!({"at":"2024-01-05T12:00:00Z","edit":{"operation":sid(5),"id":sid(6),"expected":0,"action":"create","reason":"","row":{
      "kind":"medication","name":"synthetic-dose","date":"2024-01-05","time":"12:00","zone":"UTC","offset":0,
      "utc":"2024-01-05T12:00:00Z","dose":"0.5","frequency":"","start":"","end":"","adherence":"unknown","stop":"","note":"","links":[]}}});
    db.execute(
        "INSERT INTO medication_events(payload) VALUES(?)",
        [dose.to_string()],
    )
    .storage()?;
    Ok(())
}
fn setup_void(db: &Connection) -> Result<()> {
    let e = json!({"at":"2024-01-06T12:00:00Z","edit":{"operation":sid(11),"id":sid(6),"expected":1,"action":"voidResult","reason":"test","row":null}});
    db.execute(
        "INSERT INTO medication_events(payload) VALUES(?)",
        [e.to_string()],
    )
    .storage()?;
    Ok(())
}
fn op(n: u32, expected: usize, linked: bool) -> CabinetLinkChange {
    as_change(
        json!({"operation":sid(n),"doseId":sid(6),"lotId":sid(8),"expected":expected,"linked":linked,"reason":"synthetic reason"}),
    )
}
fn guard(lease: &SessionLease, gate: &AccessBarrier) -> OperationGuard {
    lease.guard(
        gate.clone(),
        gate.generation(),
        Instant::now() + Duration::from_secs(120),
    )
}
#[test]
fn two_ends_and_native_member_boundaries_replay_and_history_restore() -> Result<()> {
    let (account, member, actor) = (sid(100), sid(101), sid(102));
    let mut family = Connection::open_in_memory().storage()?;
    let mut own = Connection::open_in_memory().storage()?;
    let lease = live_session();
    let gate = AccessBarrier::new();
    let g = guard(&lease, &gate);
    setup_lot(&mut family, &g)?;
    setup_dose(&own)?;
    let before = serde_json::to_value(shared_cabinet::read(&family, &g)?).storage()?;
    let mutate = |db: &mut Connection, c| {
        save(db, &family, &account, &member, &actor, &g, c)
            .and_then(|v| serde_json::to_value(v).storage())
    };
    let linked = mutate(&mut own, op(10, 0, true))?;
    assert_eq!(linked["links"][0]["revision"], 1);
    assert_eq!(linked, mutate(&mut own, op(10, 0, true))?);
    assert_eq!(
        mutate(&mut own, op(10, 1, false)).err(),
        Some(ec::OPERATION_CONFLICT)
    );
    assert_eq!(
        mutate(&mut own, op(12, 0, false)).err(),
        Some(ec::RECORD_REVISION_CONFLICT)
    );
    for (a, m) in [(&account, sid(103)), (&sid(104), member.clone())] {
        let foreign = read(&own, &family, a, &m, &g)?;
        assert!(foreign.links.is_empty());
    }
    assert_eq!(raw(&own)?, 211);
    // Rebuilding the encrypted member file preserves audit but never silently re-adopts
    // a foreign member's binding, even when dose + lot IDs still happen to exist.
    let mut restored = Connection::open_in_memory().storage()?;
    setup_dose(&restored)?;
    let tx = restored.transaction().storage()?;
    let hash = copy(&own, Some(&tx))?;
    tx.commit().storage()?;
    assert_eq!(copy(&restored, None)?, hash);
    assert!(read(&restored, &family, &sid(888), &sid(889), &g)?
        .links
        .is_empty());
    assert_eq!(
        mutate(&mut own, op(12, 1, false))?["links"][0]["linked"],
        false
    );
    assert_eq!(
        mutate(&mut own, op(13, 2, true))?["links"][0]["revision"],
        3
    );
    assert_eq!(
        before,
        serde_json::to_value(shared_cabinet::read(&family, &g)?).storage()?
    );
    setup_void(&own)?;
    assert!(read(&own, &family, &account, &member, &g)?.links.is_empty());
    assert!(mutate(&mut own, op(12, 1, false)).is_err()); // even a past receipt can't revive a void endpoint
    gate.invalidate();
    assert_eq!(
        read(&own, &family, &account, &member, &g).err(),
        Some(ec::SESSION_LOCKED)
    );
    Ok(())
}
#[test]
fn family_remaps_batches_not_actors_stock_or_source_and_validates_target() -> Result<()> {
    let lease = live_session();
    let gate = AccessBarrier::new();
    let g = guard(&lease, &gate);
    let mut src = Connection::open_in_memory().storage()?;
    setup_lot(&mut src, &g)?;
    use base64::{engine::general_purpose::STANDARD, Engine};
    let mut tiny = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(2, 2)
        .write_to(&mut tiny, image::ImageFormat::Png)
        .unwrap();
    let bytes = tiny.into_inner();
    let actor = shared_cabinet::SharedCabinetActor {
        principal_id: sid(30),
        member_context_id: Some(sid(31)),
        member_context_name: Some("Synthetic context".into()),
    };
    let make = |action: &str, n: u32, expected, extra: Value| {
        let mut cmd = json!({"operation":sid(n),"id":sid(8),"action":action,"expected":expected,"reason":"fixture"});
        cmd.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        serde_json::from_value(cmd).unwrap()
    };
    shared_cabinet::save(
        &mut src,
        &g,
        actor.clone(),
        make("attach", 32, 1, json!({"name":"demo.png"})),
        Some(STANDARD.encode(&bytes)),
    )?;
    shared_cabinet::save(
        &mut src,
        &g,
        actor.clone(),
        make("detach", 33, 2, json!({"target":sid(32)})),
        None,
    )?;
    shared_cabinet::save(
        &mut src,
        &g,
        actor.clone(),
        make("attach", 34, 3, json!({"name":"demo.png"})),
        Some(STANDARD.encode(&bytes)),
    )?;
    shared_cabinet::save(
        &mut src,
        &g,
        actor,
        make(
            "stock",
            35,
            4,
            json!({"movement":{"direction":"issue","amount":"0.000001","date":"2024-01-05"}}),
        ),
        None,
    )?;
    let mut dest = Connection::open_in_memory().storage()?;
    shared_cabinet::init_schema(&dest)?;
    let tx = dest.transaction().storage()?;
    shared_cabinet::restore_family_copy(&src, &tx, &g)?;
    tx.commit().storage()?;
    let a = serde_json::to_value(shared_cabinet::read(&src, &g)?).storage()?;
    let b = serde_json::to_value(shared_cabinet::read(&dest, &g)?).storage()?;
    assert_ne!(a["items"][0]["id"], b["items"][0]["id"]);
    assert_eq!(
        b["items"][0]["history"][0]["edit"]["id"],
        b["items"][0]["id"]
    );
    assert_eq!(
        a["items"][0]["history"][0]["actor"],
        b["items"][0]["history"][0]["actor"]
    );
    assert_eq!(a["items"][0]["lot"], b["items"][0]["lot"]);
    let new_id = b["items"][0]["id"].as_str().unwrap();
    assert_eq!(b["items"][0]["lot"]["balance"], "1.249999");
    assert_eq!(b["items"][0]["history"][2]["edit"]["target"], sid(32));
    assert_eq!(
        b["items"][0]["history"][4]["actor"],
        a["items"][0]["history"][4]["actor"]
    );
    assert!(shared_cabinet::original(&dest, &g, new_id, &sid(32)).is_err());
    assert_eq!(
        shared_cabinet::original(&dest, &g, new_id, &sid(34))?,
        bytes
    );
    assert!(shared_cabinet::original(&dest, &g, &sid(8), &sid(34)).is_err());
    assert_eq!(
        shared_cabinet::restore_family_copy(&src, &dest, &g).err(),
        Some(ec::RESTORE_CONFLICT)
    );
    Ok(())
}

#[test]
fn real_account_commands_hide_other_members_void_endpoints_and_detach_member_restore() -> Result<()>
{
    struct Temp(PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let temp = Temp(std::env::temp_dir().join(format!("hd-cabinet-links-{}", id()?)));
    let mut a = Accounts::new(temp.0.clone())?;
    let m = a.authenticate("IA links household", "Synthetic IA links pass!", true)?;
    let menu = a.add_member(&m.token, "Child", "child", "", "")?;
    let child = menu
        .members
        .iter()
        .find(|a| a.id != menu.self_member_id)
        .unwrap()
        .id
        .clone();
    let command = |action: &str, n, expected| {
        let mut j = json!({"operation":sid(n),"id":sid(8),"expected":expected,"action":action,"reason":"fixture"});
        if action == "create" {
            j["reason"] = json!("");
            j["lot"] = json!({"name":"Synthetic","owner":"all","batch":"B","location":"A","unit":"pcs","balance":"2","category":"medicine","purchased":"","expires":"2030-01-01","opened":""});
        }
        serde_json::from_value(j).unwrap()
    };
    a.save_household_cabinet(&menu.token, command("create", 7, 0), None)?;
    assert!(a.cabinet_links(&menu.token).is_err());
    let me = a.enter(&menu.token, &menu.self_member_id)?;
    let change:MedicationChange=serde_json::from_value(json!({"operation":sid(5),"id":sid(6),"expected":0,"action":"create","reason":"","row":{
      "kind":"medication","name":"member-one-only","date":"2024-01-05","time":"12:00","zone":"UTC","offset":0,
      "utc":"2024-01-05T12:00:00Z","dose":"0.5","frequency":"","start":"","end":"","adherence":"unknown","stop":"","note":"","links":[]}})).unwrap();
    a.current()?.save_medication(&me.token, change.clone())?;
    assert_eq!(
        a.save_cabinet_link(&me.token, op(10, 0, true))?.links.len(),
        1
    );
    a.save_household_cabinet(&me.token, command("void", 41, 1), None)?;
    assert!(a.cabinet_links(&me.token)?.links.is_empty());
    assert!(a.save_cabinet_link(&me.token, op(11, 1, false)).is_err());
    a.save_household_cabinet(&me.token, command("restore", 42, 2), None)?;
    assert_eq!(a.cabinet_links(&me.token)?.links.len(), 1);
    let archive = a.current()?.backup(&me.token, "Synthetic IA export!")?;
    let menu = a.leave(&me.token)?;
    assert!(a.save_cabinet_link(&me.token, op(11, 1, false)).is_err());
    let s = a.enter(&menu.token, &child)?;
    // Same upstream dose and lot ID in two distinct member DBs does not imply shared references.
    a.current()?.save_medication(&s.token, change)?;
    assert!(a.cabinet_links(&s.token)?.links.is_empty());
    assert_eq!(a.cabinet_links(&s.token)?.choices.len(), 1);
    let menu = a.leave(&s.token)?;
    let had: Vec<_> = menu.members.iter().map(|m| m.id.clone()).collect();
    let menu = a.add_member(
        &menu.token,
        "Recovered",
        "restore",
        &archive,
        "Synthetic IA export!",
    )?;
    let id = menu
        .members
        .iter()
        .find(|m| !had.contains(&m.id))
        .unwrap()
        .id
        .clone();
    let s = a.enter(&menu.token, &id)?;
    let actual = a.cabinet_links(&s.token)?;
    assert_eq!(
        (actual.choices.len(), actual.doses.len(), actual.links.len()),
        (1, 1, 0)
    );
    let db = a.current()?.db(&s.token)?;
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM member_cabinet_link_events", [], |r| r
            .get::<_, i64>(0))
            .storage()?,
        1
    );
    Ok(())
}

#[test]
fn cycle_private_version_flags_compose_without_resetting_links() -> Result<()> {
    let mut db = Connection::open_in_memory().storage()?;
    db.execute_batch("PRAGMA user_version=11").storage()?;
    let tx = db.transaction().storage()?;
    ensure(&tx)?;
    assert_eq!(raw(&tx)?, 211);
    // When cycle is added to a link-enabled member, the cycle schema flag is orthogonal.
    tx.execute_batch("CREATE TABLE member_records(seq INTEGER PRIMARY KEY, operation TEXT NOT NULL UNIQUE, payload TEXT NOT NULL, original BLOB)").storage()?;
    member_records::set_base(&tx, 11)?;
    assert_eq!(raw(&tx)?, 311);
    member_records::check_schema(&tx, 311)?;
    check_schema(&tx, 311)?;
    // Private migrations advance only the base version. Layout detection remains exact.
    member_records::set_base(&tx, 15)?;
    assert_eq!(raw(&tx)?, 315);
    assert_eq!(member_records::base_version(&tx)?, 15);
    tx.rollback().storage()?;
    Ok(())
}
