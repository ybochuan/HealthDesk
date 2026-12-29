//! Synthetic sleep and W12 boundaries, including fresh processes for restore failures.
use super::*;

pub(super) fn night(f: &mut Fixture, t: &str) -> Result<()> {
    let record = id()?;
    for (expected, action, end, reason) in [
        (0, "create", "06:20", ""),
        (1, "correct", "06:30", "Synthetic wake time"),
    ] {
        let change = json!({"id":record,"operation":id()?,"expected":expected,"action":action,"reason":reason,
            "row":{"kind":"night","note":"Synthetic overnight",
                "start":{"date":"2026-10-31","time":"22:45","zone":"America/New_York","offset":-240},
                "end":{"date":"2026-11-01","time":end,"zone":"America/New_York","offset":-300}}});
        let events = f
            .accounts
            .current()?
            .save_sleep(t, serde_json::from_value(change).storage()?)?;
        assert_eq!(events.len(), expected + 1);
    }
    Ok(())
}

#[test]
fn invalid_sleep_history_blocks_install_and_backup() -> Result<()> {
    for installed_first in [false, true] {
        let (mut f, m) = Fixture::new()?;
        let _scope = backup::enable(&f.root);
        let t = f.accounts.enter(&m.token, &m.self_member_id)?.token;
        night(&mut f, &t)?;
        if installed_first {
            f.import(&t, "base.fit")?;
        }
        // Leave the correction without its original event.
        assert_eq!(
            f.accounts
                .current()?
                .db(&t)?
                .execute("DELETE FROM sleep_events WHERE seq=1", [])
                .storage()?,
            1
        );
        if installed_first {
            assert!(f.accounts.backup_member_with_receipt(&t, BK).is_err());
            assert!(f.accounts.sport_backup(&t, Scope::HealthOnly, BK).is_err());
            assert!(f.accounts.current()?.backup_ids()?.is_empty());
        } else {
            assert!(f.import(&t, "base.fit").is_err());
            assert!(!installed(f.accounts.current()?.db(&t)?)?);
        }
    }
    Ok(())
}

#[test]
fn w12_selection_cannot_silently_drop_sport() -> Result<()> {
    let (mut f, m) = Fixture::new()?;
    let _scope = backup::enable(&f.root);
    let t = f.accounts.enter(&m.token, &m.self_member_id)?.token;
    night(&mut f, &t)?;
    let pending = f.accounts.prepare_scope_fixture(&t, Scope::HealthOnly)?;
    let r = f.import(&t, "base.fit")?;
    assert!(f
        .accounts
        .publish_scoped_member(pending, Scope::HealthOnly, BK)
        .is_err());
    for scope in [Scope::Full, Scope::HealthOnly] {
        let result = f
            .accounts
            .prepare_scope_fixture(&t, scope)
            .and_then(|selection| f.accounts.publish_scoped_member(selection, scope, BK));
        assert!(result.is_err());
    }
    assert!(f.accounts.current()?.backup_ids()?.is_empty());
    assert_eq!(f.run(&t, |d| d.reconcile(&t, &r.operation))?, Some(r));
    Ok(())
}

#[test]
fn w12_existing_layout_keeps_original_scope_path() -> Result<()> {
    let (mut f, m) = Fixture::new()?;
    let _scope = backup::enable(&f.root);
    let t = f.accounts.enter(&m.token, &m.self_member_id)?.token;
    night(&mut f, &t)?;
    let original = f.accounts.current()?.refresh(&t)?.sleeps;
    let tx = f.accounts.current()?.db(&t)?.transaction().storage()?;
    crate::p4_weather_history::create(&tx)?;
    tx.commit().storage()?;
    assert!(f.import(&t, "base.fit").is_err());
    assert!(crate::p4_weather_history::layout(
        f.accounts.current()?.db(&t)?
    )?);
    assert!(f.accounts.sport_backup(&t, Scope::HealthOnly, BK).is_err());
    let selection = f.accounts.prepare_scope_fixture(&t, Scope::HealthOnly)?;
    let pack = f
        .accounts
        .publish_scoped_member(selection, Scope::HealthOnly, BK)?;
    let m = f.accounts.leave(&t)?;
    assert!(f
        .accounts
        .restore_member_receipt(&m.token, "Expanded", &pack, BK, Mode::Full)
        .is_err());
    let restored = f.accounts.restore_member_receipt(
        &m.token,
        "Subset",
        &pack,
        BK,
        Mode::HealthOnlyRestore,
    )?;
    assert_eq!(restored.members.len(), 2);
    let new = restored
        .members
        .iter()
        .find(|v| v.id != m.self_member_id)
        .unwrap();
    let active = f.accounts.enter(&restored.token, &new.id)?;
    assert_eq!(active.sleeps, original);
    assert!(active.activities.is_empty());
    Ok(())
}

// Only the child creates the account. No caller-supplied vault, key or backup path.
#[test]
fn member_process_exit_at_restore_boundaries() -> Result<()> {
    use crate::accounts::sport_member::Stop;
    use std::process::Command;
    const PHASE: &str = "HEALTHDESK_SD02_MEMBER_EXIT";
    if let Ok(phase) = std::env::var(PHASE) {
        let phase = match phase.as_str() {
            "before" => Stop::BeforeCommit,
            "registered" => Stop::Registered,
            "published" => Stop::Published,
            _ => return Err(BAD),
        };
        let (mut f, m) = Fixture::new()?;
        let _scope = backup::enable(&f.root);
        let t = f.accounts.enter(&m.token, &m.self_member_id)?.token;
        pressure(&mut f, &t)?;
        night(&mut f, &t)?;
        f.import(&t, "base.fit")?;
        let pack = f.accounts.sport_backup(&t, Scope::HealthOnly, BK)?;
        let m = f.accounts.leave(&t)?;
        Accounts::exit_sport_member(phase);
        f.accounts.restore_member_receipt(
            &m.token,
            "Recovered",
            &pack,
            BK,
            Mode::HealthOnlyRestore,
        )?;
        return Err(BAD);
    }
    struct Temp(PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    for (phase, code) in [("before", 84), ("registered", 85), ("published", 86)] {
        let sandbox = Temp(std::env::temp_dir().join(format!("sd02-interrupt-{}", id()?)));
        fs::create_dir(&sandbox.0).storage()?;
        let output = Command::new(std::env::current_exe().storage()?)
            .args([
                "--exact",
                "activity::sport_slice::account::continuity::member_process_exit_at_restore_boundaries",
                "--nocapture",
            ])
            .env(PHASE, phase)
            .env("TMPDIR", &sandbox.0)
            .env("TEMP", &sandbox.0)
            .env("TMP", &sandbox.0)
            .output()
            .storage()?;
        assert_eq!(
            output.status.code(),
            Some(code),
            "{phase}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let mut roots = fs::read_dir(&sandbox.0).storage()?.flatten().filter(|v| {
            v.file_type().is_ok_and(|k| k.is_dir())
                && v.file_name()
                    .to_str()
                    .is_some_and(|n| n.strip_prefix("sd02-accounts-").is_some_and(is_id))
        });
        let child = roots.next().ok_or(BAD)?;
        assert!(roots.next().is_none());
        // Move the stopped fixture into this process's ordinary opt-in namespace.
        let root = std::env::temp_dir().join(format!("sd02-accounts-{}", id()?));
        fs::rename(child.path(), &root).storage()?;
        let root = Temp(root);
        let _scope = backup::enable(&root.0);
        let mut accounts = Accounts::new(root.0.clone())?;
        let count = if phase == "before" { 1 } else { 2 };
        for _ in 0..2 {
            let m = accounts.authenticate("Sport test", PW, false)?;
            assert_eq!(m.members.len(), count);
            let vault = accounts.current()?;
            let profiles = fs::read_dir(vault.root.join("profiles"))
                .storage()?
                .flatten()
                .filter(|v| v.path().extension().is_some_and(|e| e == "db"))
                .count();
            assert_eq!(profiles, count);
            assert!(!fs::read_dir(vault.root.join(".staging"))
                .storage()?
                .flatten()
                .any(|v| v.path().extension().is_some_and(|e| e == "member")));
            let backups = vault.backup_ids()?;
            assert_eq!(backups.len(), 1);
            accounts.settings_verify_backup(&m.token, BackupKind::Member, &backups[0], BK)?;
            let source = accounts.enter(&m.token, &m.self_member_id)?;
            assert_eq!(
                (
                    source.entries.len(),
                    source.changes.len(),
                    source.sleeps.len(),
                    source.activities.len()
                ),
                (1, 1, 2, 1)
            );
            let menu = accounts.leave(&source.token)?;
            if let Some(new) = menu.members.iter().find(|v| v.id != menu.self_member_id) {
                let restored = accounts.enter(&menu.token, &new.id)?;
                assert_eq!(source.entries, restored.entries);
                assert_eq!(source.changes, restored.changes);
                assert_eq!(source.sleeps, restored.sleeps);
                assert_eq!(source.activities, restored.activities);
                sources::audit(accounts.current()?.db(&restored.token)?, &new.id)?;
            }
            accounts.logout();
        }
    }
    Ok(())
}

#[test]
fn linked_sleep_survives_member_rebuild_and_undo_is_local() -> Result<()> {
    let (mut f, m) = Fixture::new()?;
    let _scope = backup::enable(&f.root);
    let t = f.accounts.enter(&m.token, &m.self_member_id)?.token;
    let target = id()?;
    let choice = |attach: bool, algorithm: &str, end: &str| {
        json!({"target":target,"attach":attach,"source":{
        "file":"synthetic.csv","index":2,"device":"Synthetic","algorithm":algorithm,"id":"night-1",
        "kind":"night","start":"2026-03-07T23:00:00-05:00","end":end,
        "start_zone":"America/New_York","end_zone":"America/New_York"}})
    };
    let import = json!({"action":"Import","choices":[choice(false,"v1","2026-03-08T07:00:00-04:00"),choice(true,"v2","2026-03-08T06:30:00-04:00")]});
    let v = f.accounts.current()?;
    let events = v.change_sleep_sources(&t, 0, serde_json::from_value(import).storage()?)?;
    let history = serde_json::to_value(&events).storage()?;
    let select =
        json!({"action":"Select","target":target,"operation":history[1]["edit"]["operation"]});
    let selected = v.change_sleep_sources(&t, 2, serde_json::from_value(select).storage()?)?;
    // Exercise non-contiguous sequence numbers, not only dense fixture inserts.
    v.db(&t)?
        .execute("UPDATE sleep_events SET seq=7 WHERE seq=3", [])
        .storage()?;
    let r = f.import(&t, "base.fit")?;
    let pack = f.accounts.backup_member_with_receipt(&t, BK)?;
    let m = f.accounts.leave(&t)?;
    let restored = f
        .accounts
        .add_member(&m.token, "Second", "restore", &pack, BK)?;
    let new = restored
        .members
        .iter()
        .find(|v| v.id != m.self_member_id)
        .unwrap();
    let active = f.accounts.enter(&restored.token, &new.id)?;
    assert_eq!(active.sleeps, selected);
    let u = active.token;
    let v = f.accounts.current()?;
    assert_eq!(
        v.db(&u)?
            .query_row("SELECT max(seq) FROM sleep_events", [], |r| r
                .get::<_, i64>(0))
            .storage()?,
        7
    );
    let undo = json!({"action":"Undo","batch":history[0]["edit"]["reason"]});
    assert!(v
        .change_sleep_sources(&u, 2, serde_json::from_value(undo.clone()).storage()?)
        .is_err());
    assert_eq!(
        v.change_sleep_sources(&u, 3, serde_json::from_value(undo).storage()?)?
            .len(),
        4
    );
    assert_eq!(f.run(&u, |d| d.reconcile(&u, &r.operation))?, Some(r));
    let menu = f.accounts.leave(&u)?;
    let source = f.accounts.enter(&menu.token, &menu.self_member_id)?;
    assert_eq!(source.sleeps, selected);
    Ok(())
}
