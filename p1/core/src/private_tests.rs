const PRIVATE_PASS: &str = "Synthetic-private-only!";
const CARD: PrivateModule = PrivateModule::SafetyCard;

#[test]
fn private_scope_lock_and_member_switch() -> Result<()> {
    use PrivateCredential::*;
    let dir = folder();
    let mut accounts = Accounts::new(dir.0.clone())?;
    let menu = accounts.authenticate("Synthetic", PASS, true)?;
    let menu = accounts.add_member(&menu.token, "Other", "child", "", "")?;
    let first = accounts.enter(&menu.token, &menu.members[0].id)?;
    let v = accounts.current()?;
    let t = &first.token;
    let marker = format!("Synthetic-私密-{}", id()?);
    let before = serde_json::to_string(&v.refresh(t)?).storage()?;
    let recovery = v.create_private(t, CARD, PRIVATE_PASS, &marker)?;
    assert_eq!(serde_json::to_string(&v.refresh(t)?).storage()?, before);
    assert!(v.read_private(t, CARD, t).is_err());
    assert!(v.unlock_private(t, CARD, Password(PASS)).is_err());
    assert!(v.unlock_private(t, CARD, Recovery(&[0; 32])).is_err());
    assert!(v
        .unlock_private(t, PrivateModule::LinkTest, Recovery(&recovery))
        .is_err());
    let grant = v.unlock_private(t, CARD, Password(PRIVATE_PASS))?;
    assert_eq!(v.read_private(t, CARD, &grant)?.as_str(), marker);
    assert!(v
        .read_private(t, PrivateModule::LinkTest, &grant)
        .is_err());
    assert!(!serde_json::to_string(&v.export_snapshot(t)?)
        .storage()?
        .contains(&marker));
    v.lock_private(t)?;
    assert!(v.read_private(t, CARD, &grant).is_err());
    let grant = v.unlock_private(t, CARD, Recovery(&recovery))?;
    let data = ExportData {
        format: "print".into(),
        headers: vec!["Field".into()],
        rows: vec![vec!["Synthetic".into()]],
        scope: "ordinary".into(),
    };
    let stamp = v.export_snapshot(t)?.stamp;
    let permit = v.prepare_export(t, &stamp, &data)?;
    v.active.as_mut().unwrap().private.as_mut().unwrap().issued -= Duration::from_secs(301);
    assert_eq!(v.commit_export(t, &permit, &data), Err(crate::error_codes::EXPORT_CONFIRMATION_EXPIRED));
    assert!(v.read_private(t, CARD, &grant).is_err());
    assert!(v.active.as_ref().unwrap().private.is_none());
    let grant = v.unlock_private(t, CARD, Recovery(&recovery))?;
    assert!(v.unlock_private(t, CARD, Recovery(&[0; 32])).is_err());
    assert!(v.read_private(t, CARD, &grant).is_err());
    let grant = v.unlock_private(t, CARD, Recovery(&recovery))?;
    accounts.lock_current();
    let resumed = accounts.resume_locked(PASS)?;
    assert!(accounts
        .current()?
        .read_private(&resumed.token, CARD, &grant)
        .is_err());
    let grant = accounts
        .current()?
        .unlock_private(&resumed.token, CARD, Recovery(&recovery))?;
    let menu = accounts.leave(&resumed.token)?;
    let other = accounts.enter(&menu.token, &menu.members[1].id)?;
    let v = accounts.current()?;
    assert!(v.read_private(&resumed.token, CARD, &grant).is_err());
    assert!(v.read_private(&other.token, CARD, &grant).is_err());
    let _other_key = v.create_private(&other.token, CARD, PRIVATE_PASS, "Other synthetic note")?;
    assert!(v
        .unlock_private(&other.token, CARD, Recovery(&recovery))
        .is_err());
    accounts.logout();
    assert!(!contains_marker(&dir.0, &marker));
    Ok(())
}

#[test]
fn private_locked_backup_and_independent_restore() -> Result<()> {
    use PrivateCredential::*;
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    let s = v.unlock(None, PASS)?;
    let t = &s.token;
    let marker = format!("Synthetic-card-{}", id()?);
    v.add(t, sample())?;
    assert!(v.create_private(t, CARD, "weak", &marker).is_err());
    assert!(private_space::snapshot(v.db(t)?)?.is_none());
    let recovery = v.create_private(t, CARD, PRIVATE_PASS, &marker)?;
    assert!(v
        .create_private(t, CARD, PRIVATE_PASS, "replacement")
        .is_err());
    let old = v.unlock_private(t, CARD, Recovery(&recovery))?;
    v.lock_private(t)?;
    let archive = v.backup(t, BK)?;
    v.lock();
    drop(v);
    let mut v = Vault::new(dir.0.clone())?;
    let restored = v.restore(&archive, BK, PASS)?;
    assert_ne!(restored, s.profile);
    let copy = v.unlock(Some(restored), PASS)?;
    let t = &copy.token;
    assert_eq!(copy.entries.len(), 1);
    assert!(v.read_private(t, CARD, &old).is_err());
    assert!(v.unlock_private(t, CARD, Password(BK)).is_err());
    for method in [Password(PRIVATE_PASS), Recovery(&recovery)] {
        let grant = v.unlock_private(t, CARD, method)?;
        assert_eq!(v.read_private(t, CARD, &grant)?.as_str(), marker);
    }
    v.lock();
    let db = open(&v.path(&archive, true)?, BK, false, false)?;
    db.execute(
        "UPDATE private_space SET record=zeroblob(length(record))",
        [],
    )
    .storage()?;
    drop(db);
    assert!(v.restore(&archive, BK, PASS).is_err());
    assert_eq!(v.catalog()?.profiles.len(), 2);
    let original = v.unlock(Some(s.profile), PASS)?;
    let grant = v.unlock_private(&original.token, CARD, Recovery(&recovery))?;
    assert_eq!(
        v.read_private(&original.token, CARD, &grant)?.as_str(),
        marker
    );
    Ok(())
}
#[test]
fn private_setup_requires_proof_before_migration() -> Result<()> {
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    let s = v.unlock(None, PASS)?;
    let t = &s.token;
    let key = v.prepare_private(t, CARD, PRIVATE_PASS, "Synthetic draft")?;
    assert!(!v.has_private(t)?);
    assert!(v.confirm_private(t, &[0; 32]).is_err());
    assert!(v.confirm_private(t, &key).is_err());
    let key = v.prepare_private(t, CARD, PRIVATE_PASS, "Synthetic draft")?;
    v.lock_private(t)?;
    assert!(v.confirm_private(t, &key).is_err());
    let key = v.prepare_private(t, CARD, PRIVATE_PASS, "Synthetic draft")?;
    v.lock();
    let next = v.unlock(Some(s.profile), PASS)?;
    assert!(v.confirm_private(&next.token, &key).is_err());
    assert!(!v.has_private(&next.token)?);
    let version: i64 = v
        .db(&next.token)?
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .storage()?;
    assert_eq!(version, 11);
    Ok(())
}

#[test]
fn private_v12_migrates_only_on_success_and_keeps_history() -> Result<()> {
    use serde_json::{json, Value};
    use PrivateCredential::*;
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    let s = v.unlock(None, PASS)?;
    let t = &s.token;
    let marker = format!("Synthetic legacy 🧩 {}", id()?);
    let recovery = private_space::legacy_fixture(v.db(t)?, CARD, PRIVATE_PASS, &marker)?;
    let version = |v: &mut Vault| -> Result<i64> {
        v.db(t)?
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .storage()
    };
    let read = |v: &mut Vault| -> Result<Value> {
        serde_json::to_value(v.private_book(t, CARD, Recovery(&recovery), None)?).storage()
    };
    let change =
        |b: &Value, action: &str, target: &str, text: &str, reason: &str| -> PrivateChange {
            serde_json::from_value(
                json!({"stamp":b["stamp"],"action":action,"id":target,"text":text,"reason":reason}),
            )
            .unwrap()
        };
    let apply = |v: &mut Vault, c: PrivateChange| -> Result<Value> {
        serde_json::to_value(v.private_book(t, CARD, Recovery(&recovery), Some(c))?).storage()
    };
    let before = read(&mut v)?;
    assert_eq!(before["legacy"], true);
    let first = before["records"][0]["id"].as_str().unwrap();
    assert_eq!(before["records"][0]["revisions"][0]["text"], marker);
    assert!(before["records"][0]["revisions"][0]["at"].is_null());
    let backup12 = v.backup(t, BK)?;
    assert!(v
        .private_book(t, PrivateModule::LinkTest, Recovery(&recovery), None)
        .is_err());
    assert!(v
        .private_book(
            t,
            CARD,
            Password(BK),
            Some(change(&before, "edit", first, "bad", "attempt"))
        )
        .is_err());
    assert!(apply(&mut v, change(&before, "restore", first, "", "wrong state")).is_err());
    assert_eq!(version(&mut v)?, 12);
    assert_eq!(read(&mut v)?, before);
    let edited = apply(
        &mut v,
        change(&before, "edit", first, "Revised", "Correction"),
    )?;
    assert_eq!(version(&mut v)?, 13);
    assert_eq!(edited["legacy"], false);
    assert_eq!(edited["records"][0]["id"], first);
    assert_eq!(
        edited["records"][0]["revisions"][0],
        before["records"][0]["revisions"][0]
    );
    assert!(matches!(
        apply(&mut v, change(&before, "edit", first, "Stale", "collision")),
        Err(crate::error_codes::RECORD_REVISION_CONFLICT)
    ));
    let second = apply(&mut v, change(&edited, "create", "", "Revised", ""))?;
    assert_ne!(second["records"][1]["id"], first);
    let voided = apply(&mut v, change(&second, "void", first, "", "Duplicate"))?;
    for (action, text, reason) in [
        ("edit", "Invalid", "reason"),
        ("void", "", "again"),
        ("restore", "altered", "attempt"),
        ("restore", "", ""),
    ] {
        assert!(apply(&mut v, change(&voided, action, first, text, reason)).is_err());
    }
    assert_eq!(read(&mut v)?, voided);
    let final_book = apply(&mut v, change(&voided, "restore", first, "", "Verified"))?;
    assert_eq!(
        final_book["records"][0]["revisions"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
    assert_eq!(final_book["records"][1], second["records"][1]);
    assert!(!serde_json::to_string(&v.export_snapshot(t)?)
        .storage()?
        .contains(&marker));
    let backup13 = v.backup(t, BK)?;
    v.lock();
    for (archive, expected) in [(backup12, before), (backup13, final_book)] {
        let restored = v.restore(&archive, BK, PASS)?;
        let copy = v.unlock(Some(restored), PASS)?;
        assert!(v
            .private_book(&copy.token, CARD, Password(PASS), None)
            .is_err());
        let data = v.private_book(&copy.token, CARD, Password(PRIVATE_PASS), None)?;
        assert_eq!(serde_json::to_value(data).storage()?, expected);
        v.lock();
    }
    assert!(!contains_marker(&dir.0, &marker));
    Ok(())
}

fn synthetic_png(color: u8) -> Vec<u8> {
    use image::ImageEncoder;
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(&[color, 42, 88], 1, 1, image::ExtendedColorType::Rgb8)
        .unwrap();
    bytes
}

#[test]
fn private_originals_links_and_restore() -> Result<()> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    use serde_json::{json, Value};
    use PrivateCredential::*;
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    let other = v.unlock(None, PASS)?;
    let foreign = sample();
    v.add(&other.token, foreign.clone())?;
    let _other_key = v.create_private(
        &other.token,
        PrivateModule::LinkTest,
        PRIVATE_PASS,
        "Other",
    )?;
    let s = v.unlock(None, PASS)?;
    let t = &s.token;
    let row = sample();
    v.add(t, row.clone())?;
    let public = v.export_snapshot(t)?.stamp;
    let key = v.create_private(t, CARD, PRIVATE_PASS, "First")?;
    let read = |v: &mut Vault| -> Result<Value> {
        serde_json::to_value(v.private_book(t, CARD, Recovery(&key), None)?).storage()
    };
    let before = read(&mut v)?;
    let owner = before["records"][0]["id"].as_str().unwrap();
    let input = |book: &Value,
                 action: &str,
                 target: &str,
                 name: &str,
                 data: &[u8]|
     -> PrivateChange {
        serde_json::from_value(json!({"action":action,"stamp":book["stamp"],"id":owner,"text":"","reason":"Synthetic change","target":target,"name":name,"data":STANDARD.encode(data)})).unwrap()
    };
    let apply = |v: &mut Vault, c: PrivateChange| -> Result<Value> {
        serde_json::to_value(v.private_book(t, CARD, Recovery(&key), Some(c))?).storage()
    };
    let name = "synthetic-private-file.png";
    let png = synthetic_png(1);
    for (n, bytes) in [
        (name, vec![]),
        (name, vec![1, 2]),
        ("../test.png", png.clone()),
        (name, vec![1; 1048577]),
    ] {
        assert!(apply(&mut v, input(&before, "attach", "", n, &bytes)).is_err());
    }
    // Force SQLITE_FULL on this disposable connection only. No disk filling.
    let pages: i64 = v
        .db(t)?
        .query_row("PRAGMA page_count", [], |r| r.get(0))
        .storage()?;
    let set_limit = |v: &mut Vault, limit: i64| -> Result<()> {
        let actual: i64 = v
            .db(t)?
            .pragma_update_and_check(None, "max_page_count", limit, |r| r.get(0))
            .storage()?;
        assert_eq!(actual, limit);
        Ok(())
    };
    set_limit(&mut v, pages)?;
    let large = include_bytes!("../../../p0/fixtures/ocr-table.png");
    assert!(matches!(
        apply(&mut v, input(&before, "attach", "", name, large)),
        Err(crate::error_codes::STORAGE_FAILED)
    ));
    set_limit(&mut v, pages + 4096)?;
    assert_eq!(read(&mut v)?, before);
    assert_eq!(before["format"], 13);
    let attached = apply(&mut v, input(&before, "attach", "", name, &png))?;
    assert_eq!(attached["format"], 14);
    let file = attached["attached"][0].as_str().unwrap();
    assert!(apply(&mut v, input(&before, "attach", "", name, &png)).is_err());
    assert!(matches!(
        apply(&mut v, input(&attached, "attach", "", "renamed.png", &png)),
        Err(crate::error_codes::PRIVATE_DUPLICATE)
    ));
    assert_eq!(read(&mut v)?, attached);
    let second = apply(
        &mut v,
        input(&attached, "attach", "", name, &synthetic_png(2)),
    )?;
    assert_eq!(second["attached"].as_array().unwrap().len(), 2);
    let second_file = second["attached"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .find(|id| *id != file)
        .unwrap();
    let stamp = second["stamp"].as_str().unwrap();
    assert_eq!(
        *v.private_original(t, CARD, Recovery(&key), stamp, owner, file)?,
        png
    );
    assert!(v
        .private_original(t, CARD, Password(PASS), stamp, owner, file)
        .is_err());
    assert!(v
        .private_original(
            t,
            PrivateModule::LinkTest,
            Recovery(&key),
            stamp,
            owner,
            file
        )
        .is_err());
    assert!(v
        .private_original(t, CARD, Recovery(&key), stamp, &id()?, file)
        .is_err());
    assert!(v
        .private_original(&other.token, CARD, Recovery(&key), stamp, owner, file)
        .is_err());
    let target = format!("daily:{}", row.id);
    for bad in [format!("daily:{}", foreign.id), format!("private:{owner}")] {
        assert!(apply(&mut v, input(&second, "link", &bad, "", &[])).is_err());
    }
    let linked = apply(&mut v, input(&second, "link", &target, "", &[]))?;
    assert_eq!(linked["links"], json!([[owner, target]]));
    assert!(v
        .private_original(t, CARD, Recovery(&key), stamp, owner, file)
        .is_err());
    assert_eq!(v.export_snapshot(t)?.stamp, public);
    let edit = |expected, action: &str| Edit {
        expected,
        action: action.into(),
        operation: id().unwrap(),
        reason: "Test".into(),
        row: row.clone(),
    };
    v.edit_daily(t, edit(1, "voidResult"))?;
    assert_eq!(read(&mut v)?["links"], json!([]));
    v.edit_daily(t, edit(2, "reinstate"))?;
    assert_eq!(read(&mut v)?, linked);
    let voided = apply(&mut v, input(&linked, "void", "", "", &[]))?;
    assert_eq!(voided["links"], json!([]));
    assert!(v
        .private_original(
            t,
            CARD,
            Recovery(&key),
            voided["stamp"].as_str().unwrap(),
            owner,
            file
        )
        .is_err());
    let restored = apply(&mut v, input(&voided, "restore", "", "", &[]))?;
    let archive = v.backup(t, BK)?;
    let unlinked = apply(&mut v, input(&restored, "unlink", &target, "", &[]))?;
    assert_eq!(unlinked["links"], json!([]));
    let detached = apply(&mut v, input(&unlinked, "detach", file, "", &[]))?;
    assert_eq!(detached["attached"].as_array().unwrap().len(), 1);
    assert_eq!(
        *v.private_original(
            t,
            CARD,
            Recovery(&key),
            detached["stamp"].as_str().unwrap(),
            owner,
            file
        )?,
        png
    );
    let db = v.db(t)?;
    let raw: Vec<u8> = db
        .query_row(
            "SELECT payload FROM private_files WHERE id=?",
            [file],
            |r| r.get(0),
        )
        .storage()?;
    assert!(!raw.windows(8).any(|p| p == &png[..8]));
    assert!(!contains_marker(&dir.0, name));
    v.lock();
    let copy = v.restore(&archive, BK, PASS)?;
    let opened = v.unlock(Some(copy), PASS)?;
    assert!(v
        .private_book(&opened.token, CARD, Password(BK), None)
        .is_err());
    let book = v.private_book(&opened.token, CARD, Password(PRIVATE_PASS), None)?;
    assert_eq!(serde_json::to_value(book).storage()?, restored);
    assert_eq!(
        *v.private_original(
            &opened.token,
            CARD,
            Recovery(&key),
            restored["stamp"].as_str().unwrap(),
            owner,
            second_file
        )?,
        synthetic_png(2)
    );
    assert_eq!(
        *v.private_original(
            &opened.token,
            CARD,
            Recovery(&key),
            restored["stamp"].as_str().unwrap(),
            owner,
            file
        )?,
        png
    );
    v.lock();
    let path = v.path(&archive, true)?;
    let saved = fs::read(&path).storage()?;
    for sql in [
        "DELETE FROM private_files",
        "UPDATE private_files SET payload=zeroblob(length(payload))",
    ] {
        let backup = open(&path, BK, false, false)?;
        backup.execute(sql, []).storage()?;
        drop(backup);
        assert!(v.restore(&archive, BK, PASS).is_err());
        assert_eq!(v.catalog()?.profiles.len(), 3);
        fs::write(&path, &saved).storage()?;
    }
    Ok(())
}
