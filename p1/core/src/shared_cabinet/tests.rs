//! Synthetic SQLCipher fixtures only.
use super::*;
use serde_json::{json, Value};
struct Temp(PathBuf);
impl Temp {
    fn path(&self) -> &Path {
        &self.0
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn tempdir() -> Result<Temp> {
    let p = std::env::temp_dir().join(format!("hd-shared-cabinet-{}", id()?));
    fs::create_dir(&p).storage()?;
    Ok(Temp(p))
}

const LOT: &str = "000000000000000000000000000000aa";
fn sid(n: usize) -> String {
    format!("{n:032x}")
}
fn actor(context: usize) -> SharedCabinetActor {
    SharedCabinetActor {
        principal_id: sid(1),
        member_context_id: Some(sid(context)),
        member_context_name: Some(format!("Synthetic {context}")),
    }
}
fn change(op: usize, expected: usize, kind: &str) -> Value {
    json!({"id":LOT,"operation":sid(op),"expected":expected,"action":kind,"reason":if kind=="create"{""}else{"synthetic reason"}})
}
fn create() -> Value {
    let mut c = change(10, 0, "create");
    c["lot"] = json!({"category":"medicine","name":"Synthetic","owner":"all","batch":"fixture","purchased":"2024-01-01","opened":"","expires":"2028-01-01","location":"shelf","unit":"mL","balance":"1.25"});
    c
}
fn stock(op: usize, expected: usize, amount: &str) -> Value {
    let mut c = change(op, expected, "stock");
    c["movement"] = json!({"direction":"issue","date":"2025-01-01","amount":amount});
    c
}
fn cmd(v: Value) -> SharedCabinetChange {
    serde_json::from_value(v).unwrap()
}
fn guard() -> (SessionLease, AccessBarrier, OperationGuard) {
    let l = live_session();
    let b = AccessBarrier::new();
    let g = l.guard(b.clone(), b.generation(), Instant::now() + IDLE_LIMIT);
    (l, b, g)
}
fn content(book: SharedCabinetBook) -> Value {
    serde_json::to_value(book).unwrap()
}
fn db(p: &Path) -> Connection {
    let db = encrypted_db(p, "test-only-password", true, false).unwrap();
    init_schema(&db).unwrap();
    db
}
#[test]
fn exact_balance_audit_and_replay_are_independent_of_member_selection() {
    let temp = tempdir().unwrap();
    let mut db = db(&temp.path().join("cabinet.db"));
    let (_lease, b, g) = guard();
    save(&mut db, &g, actor(2), cmd(create()), None).unwrap();
    let c = stock(11, 1, "0.000001");
    let b1 = content(save(&mut db, &g, actor(3), cmd(c.clone()), None).unwrap());
    let e = &b1["items"][0]["history"][1];
    assert_eq!(e["before"], "1.25");
    assert_eq!(e["delta"], "-0.000001");
    assert_eq!(e["after"], "1.249999");
    assert_eq!(e["actor"]["principalId"], sid(1));
    assert_eq!(e["actor"]["memberContextId"], sid(3));
    assert_eq!(
        content(save(&mut db, &g, actor(3), cmd(c.clone()), None).unwrap()),
        b1
    );
    assert_eq!(
        save(&mut db, &g, actor(2), cmd(c), None).err(),
        Some(ec::OPERATION_CONFLICT)
    );
    assert_eq!(
        save(&mut db, &g, actor(3), cmd(stock(11, 1, "0.1")), None).err(),
        Some(ec::OPERATION_CONFLICT)
    );
    assert_eq!(
        save(&mut db, &g, actor(3), cmd(stock(12, 1, "0.1")), None).err(),
        Some(ec::RECORD_REVISION_CONFLICT)
    );
    assert!(save(&mut db, &g, actor(3), cmd(stock(13, 2, "2")), None).is_err());
    assert_eq!(content(read(&db, &g).unwrap()), b1);
    b.invalidate();
    assert_eq!(read(&db, &g).err(), Some(ec::SESSION_LOCKED));
    assert_eq!(
        save(&mut db, &g, actor(3), cmd(stock(14, 2, "1.1")), None).err(),
        Some(ec::SESSION_LOCKED)
    );
}
#[test]
fn unknown_private_fields_and_impossible_dates_fail_closed() {
    let temp = tempdir().unwrap();
    let mut db = db(&temp.path().join("cabinet.db"));
    let (_lease, _b, g) = guard();
    for k in ["collection", "period", "principalId", "memberContextId"] {
        let mut c = create();
        c[k] = json!("unexpected");
        assert!(serde_json::from_value::<SharedCabinetChange>(c).is_err());
    }
    let mut c = create();
    c["lot"]["expires"] = json!("2023-12-31");
    assert!(save(&mut db, &g, actor(1), cmd(c), None).is_err());
    let mut c = create();
    c["target"] = json!("dose:test");
    assert!(save(&mut db, &g, actor(1), cmd(c), None).is_err());
    assert_eq!(content(read(&db, &g).unwrap())["items"], json!([]));
}
#[test]
fn attachments_current_scope_only_and_complete_restore_validation() {
    use image::ImageFormat;
    let temp = tempdir().unwrap();
    let mut src = db(&temp.path().join("one.db"));
    let mut dest = db(&temp.path().join("two.db"));
    let (_lease, _b, g) = guard();
    save(&mut src, &g, actor(2), cmd(create()), None).unwrap();
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(4, 4)
        .write_to(&mut bytes, ImageFormat::Jpeg)
        .unwrap();
    let raw = bytes.into_inner();
    let mut c = change(11, 1, "attach");
    c["name"] = json!("fixture.jpeg");
    save(
        &mut src,
        &g,
        actor(3),
        cmd(c.clone()),
        Some(STANDARD.encode(&raw)),
    )
    .unwrap();
    assert_eq!(original(&src, &g, LOT, &sid(11)).unwrap(), raw);
    let selection = |v, h, files| {
        serde_json::from_value(json!({"id":LOT,"version":v,"history":h,"files":files})).unwrap()
    };
    let output = export(&src, &g, selection(2, true, vec![])).unwrap();
    assert!(!std::str::from_utf8(&output)
        .unwrap()
        .contains("fixture.jpeg"));
    let mut d = change(12, 2, "detach");
    d["target"] = json!(sid(11));
    save(&mut src, &g, actor(3), cmd(d), None).unwrap();
    assert!(original(&src, &g, LOT, &sid(11)).is_err());
    c["operation"] = json!(sid(13));
    c["expected"] = json!(3);
    save(&mut src, &g, actor(3), cmd(c), Some(STANDARD.encode(&raw))).unwrap();
    save(&mut src, &g, actor(2), cmd(change(14, 4, "void")), None).unwrap();
    assert!(original(&src, &g, LOT, &sid(13)).is_err());
    save(&mut src, &g, actor(2), cmd(change(15, 5, "restore")), None).unwrap();
    assert_eq!(original(&src, &g, LOT, &sid(13)).unwrap(), raw);
    assert!(export(&src, &g, selection(6, false, vec![sid(11)])).is_err());
    let tx = dest.transaction().unwrap();
    let fingerprint = copy(&src, Some(&tx), &g).unwrap();
    assert_eq!(fingerprint, copy(&tx, None, &g).unwrap());
    tx.commit().unwrap();
    assert_eq!(
        content(read(&src, &g).unwrap()),
        content(read(&dest, &g).unwrap())
    );
    assert_eq!(original(&dest, &g, LOT, &sid(13)).unwrap(), raw);
    src.execute(
        "UPDATE household_cabinet_events SET original=zeroblob(length(original)) WHERE operation=?",
        [sid(11)],
    )
    .unwrap();
    assert!(copy(&src, None, &g).is_err()); // detached data is checked too
}

#[test]
fn simultaneous_writers_cannot_both_debit_the_same_revision() {
    use std::sync::{Arc, Barrier};
    let temp = tempdir().unwrap();
    let path = temp.path().join("concurrent.db");
    let mut created = db(&path);
    let (_lease, _barrier, g) = guard();
    save(&mut created, &g, actor(2), cmd(create()), None).unwrap();
    let gate = Arc::new(Barrier::new(2));
    let jobs: Vec<_> = (0..2)
        .map(|n| {
            let gate = gate.clone();
            let path = path.clone();
            std::thread::spawn(move || {
                let mut conn = encrypted_db(&path, "test-only-password", false, false).unwrap();
                conn.busy_timeout(Duration::from_secs(5)).unwrap();
                let (_lease, _barrier, g) = guard();
                gate.wait();
                save(
                    &mut conn,
                    &g,
                    actor(2 + n),
                    cmd(stock(20 + n, 1, "0.75")),
                    None,
                )
                .map(|_| ())
            })
        })
        .collect();
    let results: Vec<_> = jobs.into_iter().map(|j| j.join().unwrap()).collect();
    assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
    assert_eq!(
        results
            .iter()
            .filter(|r| r.as_ref().err() == Some(&ec::RECORD_REVISION_CONFLICT))
            .count(),
        1
    );
    let final_book = content(read(&created, &g).unwrap());
    assert_eq!(final_book["items"][0]["lot"]["balance"], "0.5");
    assert_eq!(
        final_book["items"][0]["history"].as_array().unwrap().len(),
        2
    );
}
#[test]
fn png_verbatim_and_backup_scope_cannot_read_another_lot_or_private_fields() {
    let temp = tempdir().unwrap();
    let mut db = db(&temp.path().join("png.db"));
    let (_lease, _b, g) = guard();
    save(&mut db, &g, actor(2), cmd(create()), None).unwrap();
    let c = change(11, 1, "attach");
    let mut invalid = c.clone();
    invalid["name"] = json!("../photo.png");
    assert!(save(&mut db, &g, actor(2), cmd(invalid), Some("AAAA".into())).is_err());
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(2, 2)
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    let mut pic = c;
    pic["name"] = json!("Synthetic.png");
    let raw = bytes.into_inner();
    save(&mut db, &g, actor(2), cmd(pic), Some(STANDARD.encode(&raw))).unwrap();
    assert_eq!(original(&db, &g, LOT, &sid(11)).unwrap(), raw);
    assert!(original(&db, &g, &sid(78), &sid(11)).is_err());
    let scope =
        serde_json::from_value(json!({"id":LOT,"version":2,"history":false,"files":[sid(11)]}))
            .unwrap();
    let exported: Value = serde_json::from_slice(&export(&db, &g, scope).unwrap()).unwrap();
    assert_eq!(exported["entries"][0][1], STANDARD.encode(&raw));
    assert!(exported["history"].as_array().unwrap().is_empty());
}
