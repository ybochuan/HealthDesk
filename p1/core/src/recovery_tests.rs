// Run the restore in another test process so that the OS, not Drop, closes
// SQLCipher handles and releases locks at the simulated interruption.
pub(super) fn interrupt_copy(phase: &str) {
    if std::env::var("HD_TEST_COPY_PHASE").as_deref() == Ok(phase)
        && std::thread::current().name() == Some("tests::restore_worker")
    {
        std::process::exit(86);
    }
}
#[test]
fn restore_worker() -> Result<()> {
    let Some(root) = std::env::var_os("HD_TEST_COPY_ROOT") else {
        return Ok(());
    };
    let mut account = Accounts::new(root.into())?;
    let family = account.authenticate("Synthetic", PASS, false)?;
    if std::env::var("HD_TEST_COPY_PHASE").as_deref() == Ok("backup-bound") {
        let member = account.enter(&family.token, &family.self_member_id)?;
        account.backup_member_with_receipt(&member.token, BK)?;
        panic!("expected bound-backup interruption");
    }
    let backups = account.current()?.catalog()?.backups;
    account.add_member(&family.token, "Recovered", "restore", &backups[0], BK)?;
    panic!("expected interruption")
}

fn crash_restore(root: &Path, phase: &str) -> Result<()> {
    let output = std::process::Command::new(std::env::current_exe().storage()?)
        .args(["--exact", "tests::restore_worker", "--nocapture"])
        .env("HD_TEST_COPY_ROOT", root)
        .env("HD_TEST_COPY_PHASE", phase)
        .output()
        .storage()?;
    assert_eq!(
        output.status.code(),
        Some(86),
        "worker failed at {phase}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}

fn contains_marker(root: &Path, marker: &str) -> bool {
    let utf16 = marker
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect::<Vec<_>>();
    fs::read_dir(root).unwrap().any(|e| {
        let e = e.unwrap();
        if e.file_type().unwrap().is_dir() {
            return contains_marker(&e.path(), marker);
        }
        let bytes = fs::read(e.path()).unwrap();
        bytes.windows(marker.len()).any(|w| w == marker.as_bytes())
            || bytes.windows(utf16.len()).any(|w| w == utf16)
    })
}
fn seed_private_evidence(
    v: &mut Vault,
    t: &str,
    key: &[u8; 32],
    daily: &str,
) -> Result<serde_json::Value> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    use serde_json::json;
    let mut book =
        serde_json::to_value(v.private_book(t, CARD, PrivateCredential::Recovery(key), None)?)
            .storage()?;
    let png = include_bytes!("../../../p0/fixtures/ocr-table.png");
    let started = Instant::now();
    for mut input in [
        json!({"action":"attach","name":"synthetic-private-original.png","data":STANDARD.encode(png)}),
        json!({"action":"link","target":format!("daily:{daily}")}),
    ] {
        input["stamp"] = book["stamp"].clone();
        input["id"] = book["records"][0]["id"].clone();
        input["text"] = json!("");
        input["reason"] = json!("Fixture");
        let edit = serde_json::from_value(input).storage()?;
        book = serde_json::to_value(v.private_book(
            t,
            CARD,
            PrivateCredential::Recovery(key),
            Some(edit),
        )?)
        .storage()?;
    }
    eprintln!(
        "Private fixture {} bytes, attach and link {} ms",
        png.len(),
        started.elapsed().as_millis()
    );
    assert_eq!(book["links"].as_array().unwrap().len(), 1);
    Ok(book)
}

fn check_private_evidence(
    v: &mut Vault,
    t: &str,
    key: &[u8; 32],
    expected: &serde_json::Value,
) -> Result<()> {
    let book = v.private_book(t, CARD, PrivateCredential::Recovery(key), None)?;
    assert_eq!(&serde_json::to_value(book).storage()?, expected);
    let data = v.private_original(
        t,
        CARD,
        PrivateCredential::Recovery(key),
        expected["stamp"].as_str().unwrap(),
        expected["records"][0]["id"].as_str().unwrap(),
        expected["attached"][0].as_str().unwrap(),
    )?;
    assert_eq!(
        data.as_slice(),
        include_bytes!("../../../p0/fixtures/ocr-table.png")
    );
    Ok(())
}

#[test]
fn recovery_after_process_exit_at_three_boundaries() -> Result<()> {
    let dir = folder();
    let mut a = Accounts::new(dir.0.clone())?;
    let family = a.authenticate("Synthetic", PASS, true)?;
    let original = a.enter(&family.token, &family.members[0].id)?;
    let entry = sample();
    let vault = a.current()?;
    vault.add(&original.token, entry.clone())?;
    let marker = format!("SYNTHETIC-PRIVATE-{}", id()?);
    let recovery = vault.create_private(&original.token, CARD, PRIVATE_PASS, &marker)?;
    let evidence = seed_private_evidence(vault, &original.token, &recovery, &entry.id)?;
    let mut alerts = vault.read_alerts(&original.token)?;
    alerts.enabled = true;
    vault.save_alerts(&original.token, alerts)?;
    let archive = vault.backup(&original.token, BK)?;
    let root = vault.root.clone();
    let profile = vault.path(&original.profile, false)?;
    let backup = vault.path(&archive, true)?;
    a.logout();
    let before = fs::read(&profile).storage()?;
    let copy = fs::read(&backup).storage()?;
    for phase in ["writing", "verified", "registered"] {
        crash_restore(&dir.0, phase)?;
        let stage = root.join(".staging");
        let file = fs::read_dir(&stage)
            .storage()?
            .flatten()
            .map(|e| e.path())
            .find(|p| p.extension().is_some_and(|s| s == "member"))
            .unwrap();
        assert!(file.is_file());
        assert!(!contains_marker(&dir.0, &entry.note));
        assert!(!contains_marker(&dir.0, &marker));
        assert!(!contains_marker(&dir.0, PRIVATE_PASS));
        assert!(!contains_marker(&dir.0, PASS));
        assert!(!contains_marker(&dir.0, BK));
        assert!(a.authenticate("Synthetic", BK, false).is_err());
        assert!(file.exists(), "wrong password must not trigger recovery");
        let family = a.authenticate("Synthetic", PASS, false)?;
        let expected = if phase == "registered" { 2 } else { 1 };
        assert_eq!(family.members.len(), expected);
        assert_eq!(a.current()?.catalog()?.profiles.len(), expected);
        assert_eq!(fs::read_dir(&stage).storage()?.count(), 1); // writer.lock
        assert_eq!(fs::read(&profile).storage()?, before);
        assert_eq!(fs::read(&backup).storage()?, copy);
        let s = a.enter(&family.token, &family.members[0].id)?;
        assert_eq!(s.entries, vec![entry.clone()]);
        assert!(a.current()?.read_alerts(&s.token)?.enabled);
        let menu = a.leave(&s.token)?;
        if expected == 2 {
            let recovered = a.enter(&menu.token, &menu.members[1].id)?;
            assert_ne!(s.profile, recovered.profile);
            assert_eq!(s.entries, recovered.entries);
            assert!(!a.current()?.read_alerts(&recovered.token)?.enabled);
            let v = a.current()?;
            let t = &recovered.token;
            assert!(v.read_private(t, CARD, &original.token).is_err());
            let grant = v.unlock_private(t, CARD, PrivateCredential::Recovery(&recovery))?;
            assert_eq!(v.read_private(t, CARD, &grant)?.as_str(), marker);
            check_private_evidence(v, t, &recovery, &evidence)?;
        }
        a.logout();
    }
    Ok(())
}

#[test]
fn publication_never_replaces_and_live_jobs_survive_reopen() -> Result<()> {
    let dir = folder();
    let vault = Vault::new(dir.0.clone())?;
    let writer = staging::Writer::acquire(&vault)?;
    let stage = writer.stage(&id()?, false)?;
    fs::write(&stage.path, b"synthetic").storage()?;
    let dest = vault.path(&id()?, false)?;
    fs::write(&dest, b"existing").storage()?;
    let _second = Vault::new(dir.0.clone())?;
    assert!(stage.path.exists());
    assert_eq!(stage.finish(&dest), Err(crate::error_codes::FILE_ALREADY_EXISTS));
    assert_eq!(fs::read(&dest).storage()?, b"existing");
    let other = dir.0.join(".staging").join("unrelated.copy");
    fs::write(&other, b"unrelated").storage()?;
    let pending = writer.stage(&id()?, false)?;
    fs::write(&pending.path, b"abandoned").storage()?;
    let path = pending.path.clone();
    std::mem::forget(pending);
    drop(writer);
    Vault::new(dir.0.clone())?;
    assert!(!path.exists());
    assert!(other.is_file());
    Ok(())
}

#[test]
fn portable_restore_and_private_exports_are_isolated() -> Result<()> {
    let destination = folder();
    let mut account = Accounts::new(destination.0.clone())?;
    let family = account.authenticate("New household", "Destination-only-pass", true)?;
    let original = account.enter(&family.token, &family.members[0].id)?;
    let mut local = sample();
    local.note = "SECOND-PRIVATE".into();
    account.current()?.add(&original.token, local.clone())?;
    let menu = account.leave(&original.token)?;
    let backup_dir = account.current()?.backups()?;
    let source = folder();
    let mut entry = sample();
    entry.note = "FIRST-PRIVATE".into();
    let mut old = Accounts::new(source.0.clone())?;
    let first = old.authenticate("First household", PASS, true)?;
    let profile = old.enter(&first.token, &first.members[0].id)?;
    old.current()?.add(&profile.token, entry.clone())?;
    let marker = format!("SEALED-{}", id()?);
    let v = old.current()?;
    let before = v.export_snapshot(&profile.token)?.stamp;
    let recovery = v.create_private(&profile.token, CARD, PRIVATE_PASS, &marker)?;
    let evidence = seed_private_evidence(v, &profile.token, &recovery, &entry.id)?;
    let grant = v.unlock_private(
        &profile.token,
        CARD,
        PrivateCredential::Password(PRIVATE_PASS),
    )?;
    assert_eq!(v.export_snapshot(&profile.token)?.stamp, before);
    let start = Instant::now();
    let archive = old.current()?.backup(&profile.token, BK)?;
    let file = old.current()?.path(&archive, true)?;
    eprintln!(
        "Private portable backup {} bytes in {} ms",
        fs::metadata(&file).storage()?.len(),
        start.elapsed().as_millis()
    );
    let portable = backup_dir.join(file.file_name().unwrap());
    fs::copy(&file, &portable).storage()?;
    drop(old);
    drop(source); // no original account.db, profiles or stored credentials remain
    let bytes = fs::read(&portable).storage()?;
    assert!(account
        .add_member(&menu.token, "Copy", "restore", &id()?, BK)
        .is_err());
    assert!(account
        .add_member(&menu.token, "Copy", "restore", &archive, PASS)
        .is_err());
    fs::write(&portable, &bytes[..bytes.len() / 2]).storage()?;
    assert!(account
        .add_member(&menu.token, "Copy", "restore", &archive, BK)
        .is_err());
    fs::write(&portable, &bytes).storage()?;
    let future = open(&portable, BK, false, false)?;
    future.pragma_update(None, "user_version", 999).storage()?;
    drop(future);
    assert!(account
        .add_member(&menu.token, "Copy", "restore", &archive, BK)
        .is_err());
    fs::write(&portable, &bytes).storage()?;
    assert!(account
        .add_member(&menu.token, "New household", "restore", &archive, BK)
        .is_err());
    assert_eq!(account.current()?.catalog()?.profiles.len(), 1);
    let start = Instant::now();
    let family = account.add_member(&menu.token, "Copy", "restore", &archive, BK)?;
    eprintln!(
        "Private portable restore {} ms",
        start.elapsed().as_millis()
    );
    assert_eq!(family.members.len(), 2);
    let copy = account.enter(&family.token, &family.members[1].id)?;
    assert_eq!(copy.entries, vec![entry.clone()]);
    let v = account.current()?;
    assert!(v.read_private(&copy.token, CARD, &grant).is_err());
    assert!(v.read_private(&profile.token, CARD, &grant).is_err());
    check_private_evidence(v, &copy.token, &recovery, &evidence)?;
    assert!(v
        .unlock_private(&copy.token, CARD, PrivateCredential::Password(BK))
        .is_err());
    let new_grant = v.unlock_private(&copy.token, CARD, PrivateCredential::Recovery(&recovery))?;
    assert_eq!(
        v.read_private(&copy.token, CARD, &new_grant)?.as_str(),
        marker
    );
    let public = serde_json::to_string(&v.export_snapshot(&copy.token)?).storage()?;
    assert!(public.contains(&entry.note) && !public.contains(&marker));
    let data = ExportData {
        format: "json".into(),
        headers: vec!["Note".into()],
        rows: vec![vec![entry.note.clone()]],
        scope: "synthetic".into(),
    };
    let vault = account.current()?;
    let temp: i64 = vault
        .db(&copy.token)?
        .query_row("PRAGMA temp_store", [], |r| r.get(0))
        .storage()?;
    assert_eq!(temp, 2);
    let stamp = vault.export_snapshot(&copy.token)?.stamp;
    let permit = vault.prepare_export(&copy.token, &stamp, &data)?;
    let menu = account.leave(&copy.token)?;
    let self_session = account.enter(&menu.token, &menu.members[0].id)?;
    assert_eq!(self_session.entries, vec![local.clone()]);
    let vault = account.current()?;
    assert_eq!(
        vault.commit_export(&copy.token, &permit, &data),
        Err(crate::error_codes::SESSION_LOCKED)
    );
    assert_eq!(
        vault.commit_export(&self_session.token, &permit, &data),
        Err(crate::error_codes::EXPORT_CONFIRMATION_EXPIRED)
    );
    assert!(!vault.root.join("exports").exists());
    assert!(!contains_marker(&destination.0, &entry.note));
    assert!(!contains_marker(&destination.0, &local.note));
    let menu = account.leave(&self_session.token)?;
    let copy = account.enter(&menu.token, &menu.members[1].id)?;
    let vault = account.current()?;
    let stamp = vault.export_snapshot(&copy.token)?.stamp;
    let permit = vault.prepare_export(&copy.token, &stamp, &data)?;
    let file = vault.commit_export(&copy.token, &permit, &data)?;
    let export = vault.export_folder(&copy.token)?.join(file);
    let output = fs::read_to_string(export).storage()?;
    assert!(output.contains(&entry.note) && !output.contains(&local.note));
    assert!(!contains_marker(&destination.0, &marker));
    assert!(!vault.root.join("exports").join(original.profile).exists());
    assert_eq!(fs::read(&portable).storage()?, bytes);
    Ok(())
}

#[test]
fn damaged_pending_member_cannot_block_original_or_publish() -> Result<()> {
    let dir = folder();
    let mut account = Accounts::new(dir.0.clone())?;
    let family = account.authenticate("Synthetic", PASS, true)?;
    let original = account.enter(&family.token, &family.members[0].id)?;
    let row = sample();
    let vault = account.current()?;
    vault.add(&original.token, row.clone())?;
    let _recovery =
        vault.create_private(&original.token, CARD, PRIVATE_PASS, "Synthetic staged note")?;
    vault.backup(&original.token, BK)?;
    let root = vault.root.clone();
    account.logout();
    crash_restore(&dir.0, "registered")?;
    let path = fs::read_dir(root.join(".staging"))
        .storage()?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|s| s == "member"))
        .unwrap();
    let bytes = fs::read(&path).storage()?;
    // Simulate a structurally valid SQLite file with a damaged private payload.
    let registry = encrypted_db(&root.join("account.db"), PASS, false, true)?;
    let key: String = registry
        .query_row(
            "SELECT secret FROM members WHERE id=?",
            [path.file_stem().unwrap().to_str().unwrap()],
            |r| r.get(0),
        )
        .storage()?;
    drop(registry);
    let staged = open(&path, &key, false, false)?;
    staged
        .execute(
            "UPDATE private_space SET record=zeroblob(length(record))",
            [],
        )
        .storage()?;
    verify(&staged)?;
    assert!(private_space::snapshot(&staged).is_err());
    drop(staged);
    let menu = account.authenticate("Synthetic", PASS, false)?;
    assert_eq!(menu.members.len(),2,"registered names remain visible");
    assert_eq!(account.current()?.catalog()?.profiles.len(),1,"damaged private envelope published");
    let pending=menu.members.iter().find(|m|m.id!=original.profile).unwrap();
    assert_eq!(serde_json::to_value(pending).storage()?["profileAvailable"],false);
    assert!(account.enter(&menu.token,&pending.id).is_err());
    assert!(path.exists());
    account.logout();
    fs::write(&path, &bytes[..bytes.len() / 2]).storage()?;
    let menu = account.authenticate("Synthetic", PASS, false)?;
    assert_eq!(menu.members.len(),2);
    assert_eq!(account.current()?.catalog()?.profiles.len(),1);
    assert_eq!(
        account.enter(&menu.token, &original.profile)?.entries,
        vec![row]
    );
    assert!(path.exists());
    account.logout();
    fs::write(&path, bytes).storage()?;
    let menu = account.authenticate("Synthetic", PASS, false)?;
    assert_eq!(menu.members.len(), 2);
    assert!(!path.exists());
    Ok(())
}

#[test]
fn w12_registered_stage_recovery_verifies_intent_and_digest()->Result<()>{
    let dir=folder();
    let mut a=Accounts::new(dir.0.clone())?;
    let family=a.authenticate("Synthetic",PASS,true)?;
    let t=a.enter(&family.token,&family.self_member_id)?.token;
    let mut owner=crate::p4_weather::runtime::Owner::default();
    owner.dispatch(&mut a,&t,serde_json::json!({"Set":{"expected":0,"enabled":true}}))?;
    let root=a.current()?.root.clone();
    a.backup_member_with_receipt(&t,BK)?;
    a.logout();
    for phase in ["writing","verified","registered"]{
        crash_restore(&dir.0,phase)?;
        if phase!="registered"{
            assert_eq!(a.authenticate("Synthetic",PASS,false)?.members.len(),1);
            a.logout();
            continue
        }
        let path=fs::read_dir(root.join(".staging")).storage()?.flatten().map(|e|e.path()).find(|p|p.extension().is_some_and(|s|s=="member")).unwrap();
        let bytes=fs::read(&path).storage()?;
        let registry=encrypted_db(&root.join("account.db"),PASS,false,true)?;
        let id=path.file_stem().unwrap().to_str().unwrap().to_string();
        let key:String=registry.query_row("SELECT secret FROM members WHERE id=?",[&id],|r|r.get(0)).storage()?;
        drop(registry);
        let altered=open(&path,&key,false,false)?;
        altered.execute_batch("DROP TABLE weather_history_event_v1;DROP TABLE weather_context_link_v1;DROP TABLE weather_history_v1;DROP TABLE weather_history_settings_v1;").storage()?;
        drop(altered);
        let failed=a.authenticate("Synthetic",PASS,false)?;
        assert!(a.enter(&failed.token,&id).is_err());
        assert!(path.exists());
        a.logout();
        fs::write(&path,bytes).storage()?;
        let ok=a.authenticate("Synthetic",PASS,false)?;
        let restored=a.enter(&ok.token,&id)?;
        let settings=owner.dispatch(&mut a,&restored.token,serde_json::json!("Settings"))?;
        assert_eq!(settings["enabled"],false);
        assert_eq!(settings["revision"],3);
        assert!(!path.exists());
    }
    Ok(())
}


#[test]
fn w12_bound_backup_interruption_never_publishes_unbound_file()->Result<()>{
    let dir=folder();
    let mut a=Accounts::new(dir.0.clone())?;
    let family=a.authenticate("Synthetic",PASS,true)?;
    let t=a.enter(&family.token,&family.self_member_id)?.token;
    let mut owner=crate::p4_weather::runtime::Owner::default();
    owner.dispatch(&mut a,&t,serde_json::json!({"Set":{"expected":0,"enabled":true}}))?;
    let root=a.current()?.root.clone();
    let first=a.backup_member_with_receipt(&t,BK)?;
    let first_path=a.current()?.path(&first,true)?;
    let first_bytes=fs::read(&first_path).storage()?;
    a.logout();
    crash_restore(&dir.0,"backup-bound")?;
    assert_eq!(fs::read(&first_path).storage()?,first_bytes);
    assert_eq!(fs::read_dir(root.join("backups")).storage()?.filter_map(|e|e.ok()).filter(|e|e.path().extension().is_some_and(|x|x=="hdb")).count(),1);
    let pending=fs::read_dir(root.join(".staging")).storage()?.filter_map(|e|e.ok()).find(|e|e.path().extension().is_some_and(|x|x=="copy")).unwrap().path();
    let registry=encrypted_db(&root.join("account.db"),PASS,false,true)?;
    assert_eq!(registry.query_row("SELECT count(*) FROM events WHERE action='member.w12-backup'",[],|r|r.get::<_,i64>(0)).storage()?,2);
    assert_eq!(registry.query_row("SELECT count(*) FROM events WHERE action='member.backup'",[],|r|r.get::<_,i64>(0)).storage()?,1);
    drop(registry);
    let family=a.authenticate("Synthetic",PASS,false)?;
    assert!(!pending.exists());
    assert_eq!(a.current()?.catalog()?.backups,vec![first.clone()]);
    let t=a.enter(&family.token,&family.self_member_id)?.token;
    let second=a.backup_member_with_receipt(&t,BK)?;
    assert_ne!(first,second);
    assert_eq!(a.current()?.catalog()?.backups.len(),2);
    assert_eq!(fs::read(&first_path).storage()?,first_bytes);
    Ok(())
}
