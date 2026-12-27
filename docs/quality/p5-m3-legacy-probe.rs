// Test-only appendix for 16c6bdf. Append to accounts_device_tests.rs in an
// isolated baseline archive. See P5-M3-v1.5本地验收.md for the seed procedure.
#[test]
fn m3_old_non_destructive() -> Result<()> {
    let (_d, mut a, _f) = setup()?;
    let db = &a.signed.as_ref().unwrap().db;
    let path = db.path().unwrap().to_owned();
    db.pragma_update(None, "user_version", 4).storage()?;
    a.logout();
    let before = fs::read(&path).storage()?;
    assert!(matches!(
        a.authenticate("R3 demo", PASSWORD, false),
        Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED)
    ));
    assert!(before == fs::read(&path).storage()?);
    for marker in [2811, 2911, 3011, 3115] {
        let p = _d.0.join(format!("header-{marker}.db"));
        let db = crate::open(&p, PASSWORD, true, false)?;
        db.pragma_update(None, "user_version", marker).storage()?;
        drop(db);
        let before = fs::read(&p).storage()?;
        assert!(matches!(
            crate::open(&p, PASSWORD, false, false),
            Err(ec::RESTORE_SCHEMA_UNSUPPORTED)
        ));
        assert!(before == fs::read(&p).storage()?);
    }
    Ok(())
}
#[test]
fn m3_old_actual_database() -> Result<()> {
    let run = std::env::var("HD_M3_NEW_TEST_ID").unwrap();
    assert!(run.len() == 32 && run.bytes().all(|b| b.is_ascii_hexdigit()));
    let root = std::env::temp_dir().join(format!("healthdesk-e2e-{run}"));
    assert!(root.join("m3-synthetic.json").is_file());
    let d = root.join("accounts");
    let dir = fs::read_dir(d)
        .unwrap()
        .find_map(|p| {
            let f = p.unwrap().path();
            f.join("account.db").is_file().then_some(f)
        })
        .unwrap();
    let account = dir.join("account.db");
    let pass = "Demo-only-2026!";
    let before = fs::read(&account).storage()?;
    let mut a = Accounts::new(root.clone())?;
    assert!(matches!(
        a.authenticate("M3 synthetic", pass, false),
        Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED)
    ));
    drop(a);
    assert!(before == fs::read(&account).storage()?);
    let db = crate::encrypted_db(&account, pass, false, true)?;
    let m: String = db
        .query_row("SELECT self_member_id FROM account_meta", [], |r| r.get(0))
        .storage()?;
    let (_, key, _) = active_member(&db, &m)?;
    let profile = dir.join("profiles").join(format!("{m}.db"));
    let bytes = fs::read(&profile).storage()?;
    assert!(matches!(
        crate::open(&profile, &key, false, false),
        Err(ec::RESTORE_SCHEMA_UNSUPPORTED)
    ));
    assert!(bytes == fs::read(&profile).storage()?);
    Ok(())
}
