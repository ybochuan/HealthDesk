use super::*;

fn observation(f: &mut Fixture, t: &str) -> Result<String> {
    let measurement = id()?;
    let row = json!({"id":measurement,"kind":"weight","date":"2026-12-24","time":"08:00","zone":"Asia/Shanghai","offset":480,"values":["61.20"],"context":"","note":""});
    let v = f.accounts.current()?;
    v.add(t, serde_json::from_value(row).storage()?)?;
    let db = v.db(t)?;
    crate::p4_weather::sport_observation(db, &measurement)?;
    db.query_row("SELECT payload FROM weather_history_v1", [], |r| r.get(0))
        .storage()
}

#[test]
fn w12_sport_member() -> Result<()> {
    let (mut f, m) = Fixture::new()?;
    let _scope = backup::enable(&f.root);
    let t = f.accounts.enter(&m.token, &m.self_member_id)?.token;
    let payload = observation(&mut f, &t)?;
    let op = f.import(&t, "base.fit")?;
    let full = f.accounts.backup_member_with_receipt(&t, BK)?;
    let limited = f.accounts.sport_backup(&t, Scope::HealthOnly, BK)?;
    let mut m = f.accounts.leave(&t)?;
    assert!(f
        .accounts
        .restore_member_receipt(&m.token, "Upgrade", &limited, BK, Mode::Full)
        .is_err());
    for (name, pack, mode) in [
        ("All", &full, Mode::Full),
        ("Reduced", &full, Mode::HealthOnlyRestore),
        ("Subset", &limited, Mode::HealthOnlyRestore),
    ] {
        let restored = f
            .accounts
            .restore_member_receipt(&m.token, name, pack, BK, mode)?;
        let new = restored
            .members
            .iter()
            .find(|v| !m.members.iter().any(|old| old.id == v.id))
            .unwrap();
        let a = f.accounts.enter(&restored.token, &new.id)?;
        assert_eq!(a.entries.len(), 1);
        let db = f.accounts.current()?.db(&a.token)?;
        assert_eq!(ledger::read(db, &new.id, &op.operation)?.receipt, op);
        assert_eq!(has_history(db)?, mode == Mode::Full);
        if mode == Mode::Full {
            check_history(db, &payload)?;
        }
        m = f.accounts.leave(&a.token)?;
    }
    Ok(())
}
fn has_history(db: &Connection) -> Result<bool> {
    db.prepare("SELECT 1 FROM sqlite_schema WHERE name='weather_history_v1'")
        .storage()?
        .exists([])
        .storage()
}
fn check_history(db: &Connection, payload: &str) -> Result<()> {
    let row:(String,bool,i64,i64)=db.query_row("SELECT payload,enabled,(SELECT count(*) FROM weather_context_link_v1),(SELECT count(*) FROM weather_history_event_v1 WHERE action_code='restoreDisable') FROM weather_history_v1,weather_history_settings_v1",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).storage()?;
    assert_eq!(row, (payload.to_owned(), false, 1, 1));
    Ok(())
}
#[test]
fn scoped_family_sport() -> Result<()> {
    let (mut f, m) = Fixture::new()?;
    let _scope = backup::enable(&f.root);
    let t = f.accounts.enter(&m.token, &m.self_member_id)?.token;
    f.import(&t, "walk.gpx")?;
    let m = f.accounts.leave(&t)?;
    let pack = f.accounts.backup_scoped_family(
        &m.token,
        vec![(m.self_member_id.clone(), Scope::HealthOnly)],
        BK,
    )?;
    let p = f.accounts.preview_family_backup(&m.token, &pack, BK)?;
    f.accounts.restore_scoped_family(
        &m.token,
        &pack,
        BK,
        "Restored",
        PW,
        &p.digest,
        vec![(m.self_member_id, Mode::HealthOnlyRestore)],
    )?;
    Ok(())
}

#[test]
fn w12_scoped_mixed_family() -> Result<()> {
    let (mut f, mut m) = Fixture::new()?;
    let _scope = backup::enable(&f.root);
    let owner = m.self_member_id.clone();
    let mut ids = vec![owner.clone()];
    for name in ["Walker", "Runner", "Other"] {
        m = f.accounts.add_member(&m.token, name, "child", "", "")?;
        ids.push(
            m.members
                .iter()
                .find(|x| !ids.contains(&x.id))
                .unwrap()
                .id
                .clone(),
        );
    }
    let lot = id()?;
    f.accounts.save_household_cabinet(&m.token,serde_json::from_value(json!({
        "id":lot,"operation":id()?,"expected":0,"action":"create","reason":"",
        "lot":{"category":"medicine","name":"Synthetic lot","owner":"Family","batch":"A-1","purchased":"2024-01-01","opened":"",
            "expires":"2030-01-01","location":"Box","unit":"box","balance":"3"}
    })).storage()?,None)?;
    let mut records = vec![];
    let mut receipts = vec![];
    let mut single = String::new();
    for (i, id) in ids.iter().enumerate() {
        let t = f.accounts.enter(&m.token, id)?.token;
        pressure(&mut f, &t)?;
        night(&mut f, &t)?;
        let payload = observation(&mut f, &t)?;
        if i == 1 || i == 2 {
            receipts.push(f.import(&t, if i == 1 { "walk.gpx" } else { "base.fit" })?);
            if i == 1 {
                single = f.accounts.backup_member_with_receipt(&t, BK)?;
            }
        }
        records.push((f.accounts.current()?.refresh(&t)?, payload));
        m = f.accounts.leave(&t)?;
    }
    let choices: Vec<_> = ids
        .iter()
        .enumerate()
        .map(|(i, id)| {
            (
                id.clone(),
                if i < 2 {
                    Scope::Full
                } else {
                    Scope::HealthOnly
                },
            )
        })
        .collect();
    let pack = f.accounts.backup_scoped_family(&m.token, choices, BK)?;
    let preview = f.accounts.preview_family_backup(&m.token, &pack, BK)?;
    assert!(preview.includes_household_cabinet);
    let data = serde_json::to_value(&preview).storage()?;
    assert_eq!(data["scopes"][&ids[2]], json!(Scope::HealthOnly));
    f.accounts
        .settings_verify_backup(&m.token, BackupKind::Family, &pack, BK)?;
    f.accounts
        .settings_verify_backup(&m.token, BackupKind::Member, &single, BK)?;
    if std::env::var("HEALTHDESK_SD02_FAMILY_PROBE").as_deref() == Ok("frozen-reader") {
        assert_eq!(
            f.root.parent().unwrap().file_name().unwrap(),
            "sd02-legacy-family"
        );
        f.accounts.logout();
        std::process::exit(83);
    }
    let file = f
        .accounts
        .family_backup_folder(&m.token)?
        .join(format!("{pack}.hdfamily"));
    let original = fs::read(&file).storage()?;
    let modes: Vec<_> = ids
        .iter()
        .enumerate()
        .map(|(i, id)| {
            (
                id.clone(),
                if i < 2 {
                    Mode::Full
                } else {
                    Mode::HealthOnlyRestore
                },
            )
        })
        .collect();
    let restore = |a: &mut Accounts, choices| {
        a.restore_scoped_family(&m.token, &pack, BK, "Mixed", PW, &preview.digest, choices)
    };
    let mut upgrade = modes.clone();
    upgrade[2].1 = Mode::Full;
    assert!(restore(&mut f.accounts, upgrade).is_err());
    let mut duplicate = modes.clone();
    duplicate[2] = duplicate[1].clone();
    assert!(restore(&mut f.accounts, duplicate).is_err());
    assert!(f
        .accounts
        .restore_family(&m.token, &pack, BK, "Mixed", PW, &preview.digest)
        .is_err());
    Accounts::interrupt_sport_stage_for_test();
    assert!(restore(&mut f.accounts, modes.clone()).is_err());
    assert_eq!(fs::read(&file).storage()?, original);
    let work = f.accounts.current()?.root.join(".family-restore-work");
    assert_eq!(fs::read_dir(work).storage()?.count(), 0);
    let result = restore(&mut f.accounts, modes)?;
    assert_ne!(result.account_id, m.account_id);
    assert_eq!(result.members.len(), 4);
    let mut other = f.accounts.authenticate("Mixed", PW, false)?;
    assert_eq!(result.account_id, other.account_id);
    let book = serde_json::to_value(f.accounts.read_household_cabinet(&other.token)?).storage()?;
    assert_eq!(book["items"].as_array().unwrap().len(), 1);
    assert_ne!(book["items"][0]["id"], lot);
    assert_eq!(book["items"][0]["lot"]["balance"], "3");
    assert!(f.accounts.enter(&other.token, &owner).is_err());
    for (i, old) in ids.iter().enumerate() {
        let new = &result
            .members
            .iter()
            .find(|v| v.source_member_id == *old)
            .unwrap()
            .target_member_id;
        assert!(!ids.contains(new));
        let a = f.accounts.enter(&other.token, new)?;
        let (before, payload) = &records[i];
        assert!(f.accounts.validate_member(&before.token).is_err());
        assert_eq!(a.entries, before.entries);
        assert_eq!(a.changes, before.changes);
        assert_eq!(a.sleeps, before.sleeps);
        assert_eq!(a.activities, before.activities);
        let db = f.accounts.current()?.db(&a.token)?;
        assert_eq!(has_history(db)?, i < 2);
        if i < 2 {
            check_history(db, payload)?;
        }
        for (j, op) in receipts.iter().enumerate() {
            if i == j + 1 {
                assert_eq!(ledger::read(db, new, &op.operation)?.receipt, *op);
                assert!(ledger::read(db, old, &op.operation).is_err());
            } else {
                assert!(ledger::read(db, new, &op.operation).is_err());
            }
        }
        other = f.accounts.leave(&a.token)?;
    }
    Ok(())
}

#[test]
fn scoped_family_rejects_selected_unsupported_layout() -> Result<()> {
    for private in [false, true] {
        let (mut f, m) = Fixture::new()?;
        let _scope = backup::enable(&f.root);
        let owner = m.self_member_id.clone();
        let t = f.accounts.enter(&m.token, &owner)?.token;
        f.import(&t, "base.fit")?;
        let m = f.accounts.leave(&t)?;
        let m = f.accounts.add_member(&m.token, "Other", "child", "", "")?;
        let other = m.members.iter().find(|v| v.id != owner).unwrap().id.clone();
        let t = f.accounts.enter(&m.token, &other)?.token;
        if private {
            f.accounts.current()?.create_private(
                &t,
                PrivateModule::SafetyCard,
                "Synthetic private only!",
                "Synthetic secret",
            )?;
        } else {
            f.accounts
                .current()?
                .db(&t)?
                .execute_batch("CREATE TABLE unsupported_extra(value TEXT)")
                .storage()?;
        }
        let m = f.accounts.leave(&t)?;
        for scope in [Scope::Full, Scope::HealthOnly] {
            assert!(f
                .accounts
                .backup_scoped_family(
                    &m.token,
                    vec![(owner.clone(), Scope::Full), (other.clone(), scope)],
                    BK
                )
                .is_err());
        }
        assert!(f.accounts.list_family_backups(&m.token)?.is_empty());
        let pack =
            f.accounts
                .backup_scoped_family(&m.token, vec![(owner, Scope::HealthOnly)], BK)?;
        assert_eq!(
            f.accounts
                .preview_family_backup(&m.token, &pack, BK)?
                .members
                .len(),
            1
        );
    }
    Ok(())
}

#[test]
fn w12_damaged_history_cannot_be_omitted() -> Result<()> {
    let (mut f, m) = Fixture::new()?;
    let _scope = backup::enable(&f.root);
    let t = f.accounts.enter(&m.token, &m.self_member_id)?.token;
    observation(&mut f, &t)?;
    f.import(&t, "base.fit")?;
    let v = f.accounts.current()?;
    v.db(&t)?
        .execute_batch("DELETE FROM weather_history_event_v1 WHERE action_code='link'")
        .storage()?;
    for s in [Scope::Full, Scope::HealthOnly] {
        assert!(f.accounts.sport_backup(&t, s, BK).is_err());
    }
    assert!(f.accounts.current()?.backup_ids()?.is_empty());
    Ok(())
}

#[test]
fn w12_sport_withdrawn_transfer_rights() -> Result<()> {
    let (mut f, m) = Fixture::new()?;
    let _scope = backup::enable(&f.root);
    let t = f.accounts.enter(&m.token, &m.self_member_id)?.token;
    f.import(&t, "base.fit")?;
    observation(&mut f, &t)?;
    let limited = crate::p4_weather::without_transfer(false, || {
        assert!(f.accounts.backup_member_with_receipt(&t, BK).is_err());
        assert!(f.accounts.current()?.backup_ids()?.is_empty());
        f.accounts.sport_backup(&t, Scope::HealthOnly, BK)
    })?;
    let full = f.accounts.backup_member_with_receipt(&t, BK)?;
    let m = f.accounts.leave(&t)?;
    crate::p4_weather::without_transfer(true, || {
        assert!(f
            .accounts
            .restore_member_receipt(&m.token, "Refused", &full, BK, Mode::Full)
            .is_err());
        let m = f.accounts.refresh(&m.token)?;
        assert_eq!(m.members.len(), 1);
        let menu = f.accounts.restore_member_receipt(
            &m.token,
            "Allowed",
            &limited,
            BK,
            Mode::HealthOnlyRestore,
        )?;
        let other = menu
            .members
            .iter()
            .find(|v| v.id != menu.self_member_id)
            .unwrap();
        let active = f.accounts.enter(&menu.token, &other.id)?;
        assert_eq!(active.activities.len(), 1);
        assert!(!has_history(f.accounts.current()?.db(&active.token)?)?);
        Ok(())
    })
}

#[test]
fn scoped_family_exit() -> Result<()> {
    const TEST: &str = "activity::sport_slice::account::weather::scoped_family_exit";
    const PHASE: &str = "HEALTHDESK_SD02_SCOPED_EXIT";
    if std::env::var_os(PHASE).is_some() {
        let (mut f, m) = Fixture::new()?;
        let _scope = backup::enable(&f.root);
        let t = f.accounts.enter(&m.token, &m.self_member_id)?.token;
        observation(&mut f, &t)?;
        f.import(&t, "base.fit")?;
        let menu = f.accounts.leave(&t)?;
        let pack = f.accounts.backup_scoped_family(
            &menu.token,
            vec![(m.self_member_id.clone(), Scope::Full)],
            BK,
        )?;
        let p = f.accounts.preview_family_backup(&menu.token, &pack, BK)?;
        f.accounts.restore_scoped_family(
            &menu.token,
            &pack,
            BK,
            "Interrupted",
            PW,
            &p.digest,
            vec![(m.self_member_id, Mode::Full)],
        )?;
        return Err(BAD);
    }
    struct Temp(PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    for phase in ["member-staged", "ready", "published"] {
        let sandbox = Temp(std::env::temp_dir().join(format!("sd02-family-{}", id()?)));
        fs::create_dir(&sandbox.0).storage()?;
        let result = std::process::Command::new(std::env::current_exe().storage()?)
            .args(["--exact", TEST, "--nocapture"])
            .env(PHASE, phase)
            .env("TMPDIR", &sandbox.0)
            .env("TEMP", &sandbox.0)
            .env("TMP", &sandbox.0)
            .output()
            .storage()?;
        assert_eq!(
            result.status.code(),
            Some(88),
            "{phase}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        let mut children = fs::read_dir(&sandbox.0).storage()?.flatten().filter(|e| {
            e.file_name()
                .to_str()
                .is_some_and(|s| s.strip_prefix("sd02-accounts-").is_some_and(is_id))
        });
        let child = children.next().ok_or(BAD)?;
        assert!(children.next().is_none());
        let root = Temp(std::env::temp_dir().join(format!("sd02-accounts-{}", id()?)));
        fs::rename(child.path(), &root.0).storage()?;
        let _scope = backup::enable(&root.0);
        let mut a = Accounts::new(root.0.clone())?;
        for _ in 0..2 {
            let source = a.authenticate("Sport test", PW, false)?;
            let pack = a.list_family_backups(&source.token)?.pop().ok_or(BAD)?;
            a.settings_verify_backup(&source.token, BackupKind::Family, &pack, BK)?;
            assert_eq!(
                fs::read_dir(a.current()?.root.join(".family-restore-work"))
                    .storage()?
                    .count(),
                0
            );
            let original = a.enter(&source.token, &source.self_member_id)?;
            let payload: String = a
                .current()?
                .db(&original.token)?
                .query_row("SELECT payload FROM weather_history_v1", [], |r| r.get(0))
                .storage()?;
            a.logout();
            let target = a.authenticate("Interrupted", PW, false);
            if phase == "published" {
                let target = target?;
                assert_ne!(target.account_id, source.account_id);
                let restored = a.enter(&target.token, &target.self_member_id)?;
                assert_eq!(original.activities, restored.activities);
                assert_eq!(original.entries, restored.entries);
                check_history(a.current()?.db(&restored.token)?, &payload)?;
            } else {
                assert!(target.is_err());
            }
            a.logout();
        }
    }
    Ok(())
}
