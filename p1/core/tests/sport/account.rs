//! Exercise Accounts without accepting an externally supplied vault or profile path.
use super::*;
use serde_json::{json, Value};
use tests::bytes;
const PW: &str = "Synthetic family owner!";
const BK: &str = "Synthetic family backup!";

struct Fixture {
    root: PathBuf,
    accounts: Accounts,
    pending: HashMap<String, Held>,
}
impl Drop for Fixture {
    fn drop(&mut self) {
        self.accounts.logout();
        let _ = fs::remove_dir_all(&self.root);
    }
}
impl Fixture {
    fn new() -> Result<(Self, Family)> {
        let root = std::env::temp_dir().join(format!("sd02-accounts-{}", id()?));
        fs::create_dir(&root).storage()?;
        let mut accounts = Accounts::new(root.clone())?;
        let menu = accounts.authenticate("Sport test", PW, true)?;
        Ok((
            Self {
                root,
                accounts,
                pending: HashMap::new(),
            },
            menu,
        ))
    }
    fn run<T>(
        &mut self,
        token: &str,
        f: impl FnOnce(&mut Desk<&mut Vault>) -> Result<T>,
    ) -> Result<T> {
        self.pending
            .retain(|_, p| p.guard.check().is_ok() && p.deadline > Instant::now());
        let auth = self.accounts.capture_member(token)?;
        let vault = self.accounts.current()?;
        let profile = vault.checked(token)?.profile.clone();
        let mut desk = Desk {
            vault,
            profile,
            pass: String::new(),
            pending: std::mem::take(&mut self.pending),
            fault: Fault::None,
        };
        let result = f(&mut desk);
        let pending = desk.pending;
        self.accounts.revalidate_member(&auth)?;
        self.pending = pending;
        result
    }
    fn import(&mut self, t: &str, file: &str) -> Result<Receipt> {
        let p = self.run(t, |d| d.preview(t, &bytes(file), Some(480)))?;
        self.run(t, |d| d.commit(t, &p.ticket, &id()?, p.revision))
    }
    fn catalog(&mut self, t: &str) -> Result<Value> {
        let req = serde_json::from_value(
            json!({"schemaVersion":1,"locale":"en","from":"2026-11-30","to":"2026-12-02"}),
        )
        .storage()?;
        serde_json::to_value(self.accounts.ordinary_export_catalog(t, &req)?).storage()
    }
}

#[test]
fn authority_dies_on_switch_lock_and_logout() -> Result<()> {
    let (mut f, m) = Fixture::new()?;
    let me = m.self_member_id;
    let m = f.accounts.add_member(&m.token, "Child", "child", "", "")?;
    let other = m.members.iter().find(|v| v.id != me).unwrap().id.clone();
    let t = f.accounts.enter(&m.token, &me)?.token;
    let auth = f.accounts.capture_member(&t)?;
    let p = f.run(&t, |d| d.preview(&t, &bytes("base.fit"), Some(0)))?;
    let menu = f.accounts.leave(&t)?;
    let u = f.accounts.enter(&menu.token, &other)?.token;
    assert!(f.accounts.revalidate_member(&auth).is_err());
    assert!(f.run(&t, |_| Ok(())).is_err());
    assert!(f.run(&u, |d| d.commit(&u, &p.ticket, &id()?, 0)).is_err());
    assert!(f.accounts.current()?.refresh(&u)?.activities.is_empty());
    let p = f.run(&u, |d| d.preview(&u, &bytes("walk.gpx"), Some(480)))?;
    f.accounts.lock_current();
    assert!(f.run(&u, |_| Ok(())).is_err());
    let v = f.accounts.resume_locked(PW)?.token;
    assert!(f.run(&v, |d| d.commit(&v, &p.ticket, &id()?, 0)).is_err());
    let p = f.run(&v, |d| d.preview(&v, &bytes("run.tcx"), Some(480)))?;
    f.accounts.logout();
    let menu = f.accounts.authenticate("Sport test", PW, false)?;
    let w = f.accounts.enter(&menu.token, &other)?.token;
    assert!(f.run(&w, |d| d.commit(&w, &p.ticket, &id()?, 0)).is_err());
    assert!(f.accounts.current()?.refresh(&w)?.activities.is_empty());
    Ok(())
}

#[test]
fn export_source_and_revision() -> Result<()> {
    let (mut f, m) = Fixture::new()?;
    let t = f.accounts.enter(&m.token, &m.self_member_id)?.token;
    let r = f.import(&t, "base.fit")?;
    let a = f.catalog(&t)?;
    assert_eq!(a["rows"][0]["source"], "FIT");
    let second = f.run(&t, |d| {
        let p = d.preview(&t, &bytes("terminal.fit"), Some(480))?;
        d.attach(&t, &p.ticket, &id()?, p.revision, &r.activity, 1)
    })?;
    let b = f.catalog(&t)?;
    assert_ne!(a["stamp"], b["stamp"]);
    let stale = prepare(&mut f, &t, "json")?;
    f.run(&t, |d| d.select(&t, &id()?, &second.source, 2))?;
    assert_eq!(
        f.accounts.commit_ordinary_export(&t, &stale).err(),
        Some(ec::EXPORT_CONFIRMATION_EXPIRED)
    );
    assert_eq!(
        fs::read_dir(f.accounts.current()?.export_folder(&t)?)
            .storage()?
            .count(),
        0
    );
    let c = f.catalog(&t)?;
    assert_ne!(b["stamp"], c["stamp"]);
    assert_eq!(a["rows"], c["rows"]);
    Ok(())
}

#[test]
fn family_rejects_unsupported_member_without_publication() -> Result<()> {
    let (mut f, m) = Fixture::new()?;
    let me = m.self_member_id;
    let m = f.accounts.add_member(&m.token, "Child", "child", "", "")?;
    let child = m.members.iter().find(|v| v.id != me).unwrap().id.clone();
    let lot = id()?;
    let change=serde_json::from_value(json!({
        "id":lot,"operation":id()?,"expected":0,"action":"create","reason":"",
        "lot":{"category":"medicine","name":"Synthetic lot","owner":"Family","batch":"A-1","purchased":"2024-01-01","opened":"",
            "expires":"2030-01-01","location":"Box","unit":"box","balance":"3"}
    })).storage()?;
    f.accounts.save_household_cabinet(&m.token, change, None)?;
    let t = f.accounts.enter(&m.token, &me)?.token;
    let row = project(&SportSession::decode(&bytes("base.fit"), 480)?.0, 480)?;
    f.accounts.current()?.save_activity(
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
    let manual = f.accounts.current()?.refresh(&t)?.activities;
    assert_eq!(f.catalog(&t)?["rows"][0]["source"], "Manual entry");
    let m = f.accounts.leave(&t)?;
    let original = f
        .accounts
        .backup_family(&m.token, vec![me.clone(), child.clone()], BK)?;
    let t = f.accounts.enter(&m.token, &child)?.token;
    f.import(&t, "run.tcx")?;
    let path = f.accounts.current()?.path(&child, false)?;
    let old_backups = f.accounts.current()?.backup_ids()?;
    assert!(f.accounts.backup_member_with_receipt(&t, BK).is_err());
    assert_eq!(old_backups, f.accounts.current()?.backup_ids()?);
    let m = f.accounts.leave(&t)?;
    let before = fs::read(&path).storage()?;
    assert_eq!(
        f.accounts
            .backup_family(&m.token, vec![me.clone(), child.clone()], BK)
            .err(),
        Some(ec::RESTORE_SCHEMA_UNSUPPORTED)
    );
    assert_eq!(
        f.accounts.list_family_backups(&m.token)?,
        vec![original.clone()]
    );
    assert_eq!(
        f.accounts.enter(&m.token, &child).err(),
        Some(ec::RESTORE_SCHEMA_UNSUPPORTED)
    );
    assert_eq!(fs::read(&path).storage()?, before);
    let preview = f.accounts.preview_family_backup(&m.token, &original, BK)?;
    let target = "Synthetic different owner!";
    f.accounts.restore_family(
        &m.token,
        &original,
        BK,
        "Recovered",
        target,
        &preview.digest,
    )?;
    let recovered = f.accounts.authenticate("Recovered", target, false)?;
    assert_eq!(recovered.members.len(), 2);
    for member in &recovered.members {
        assert!(member.id != me && member.id != child);
    }
    let book =
        serde_json::to_value(f.accounts.read_household_cabinet(&recovered.token)?).storage()?;
    assert_eq!(book["items"].as_array().unwrap().len(), 1);
    assert_ne!(book["items"][0]["id"], lot);
    assert_eq!(book["items"][0]["lot"]["balance"], "3");
    let owner = f
        .accounts
        .enter(&recovered.token, &recovered.self_member_id)?;
    assert_eq!(owner.activities, manual);
    assert_eq!(
        f.catalog(&owner.token)?["rows"][0]["source"],
        "Manual entry"
    );
    let menu = f.accounts.leave(&owner.token)?;
    let second = menu
        .members
        .iter()
        .find(|v| v.id != menu.self_member_id)
        .unwrap();
    assert!(f
        .accounts
        .enter(&menu.token, &second.id)?
        .activities
        .is_empty());
    Ok(())
}

fn prepare(
    f: &mut Fixture,
    t: &str,
    format: &str,
) -> Result<crate::ordinary_export::CommitRequest> {
    let c = f.catalog(t)?;
    let req = serde_json::from_value(json!({"stamp":c["stamp"],"selection":{
        "schemaVersion":1,"locale":"en","from":"2026-11-30","to":"2026-12-02",
        "format":format,"categories":["activity"],"includeMemberName":false,
        "selected":[{"ref":c["rows"][0]["rowRef"],"optionalFields":[]}]
    }}))
    .storage()?;
    let p = f.accounts.prepare_ordinary_export(t, &req)?;
    assert_eq!(p.rows.len(), 1);
    assert!(p.rows[0].contains(&c["rows"][0]["source"].as_str().unwrap().to_owned()));
    serde_json::from_value(json!({"permit":p.permit,"digest":p.digest})).storage()
}

#[test]
fn ordinary_files_exclude_sources_and_samples() -> Result<()> {
    for (input, label) in [("base.fit", "FIT"), ("walk.gpx", "GPX"), ("run.tcx", "TCX")] {
        let (mut f, m) = Fixture::new()?;
        let t = f.accounts.enter(&m.token, &m.self_member_id)?.token;
        let r = f.import(&t, input)?;
        let dir = f.accounts.current()?.export_folder(&t)?;
        assert_eq!(f.catalog(&t)?["rows"][0]["source"], label);
        for format in ["json", "csv"] {
            let commit = prepare(&mut f, &t, format)?;
            let file = f.accounts.commit_ordinary_export(&t, &commit)?;
            let text = fs::read_to_string(dir.join(file)).storage()?;
            assert!(text.contains(label));
            for private in [
                &r.source[..],
                &r.batch,
                &r.operation,
                &t,
                input,
                "HEART_RATE",
                "ALTITUDE",
                "POWER",
                "Manual entry",
                "lat=",
                "lon=",
            ] {
                assert!(!text.contains(private));
            }
            assert_eq!(
                f.accounts.commit_ordinary_export(&t, &commit).err(),
                Some(ec::EXPORT_CONFIRMATION_EXPIRED)
            );
        }
        let commit = prepare(&mut f, &t, "json")?;
        f.accounts
            .current()?
            .db(&t)?
            .execute("UPDATE sport_stream_chunk SET sha256=zeroblob(32)", [])
            .storage()?;
        assert!(f.catalog(&t).is_err());
        assert!(f.accounts.commit_ordinary_export(&t, &commit).is_err());
        assert_eq!(fs::read_dir(dir).storage()?.count(), 2);
    }
    Ok(())
}

#[test]
fn same_activity_version_tracks_format_and_undo() -> Result<()> {
    let (mut f, m) = Fixture::new()?;
    let t = f.accounts.enter(&m.token, &m.self_member_id)?.token;
    let fit = f.import(&t, "base.fit")?;
    let before = f.catalog(&t)?;
    // 50.05 + 1184.51 m matches base.fit. A new event must not be needed
    // just to identify the source in an ordinary export.
    let biking = String::from_utf8(bytes("run.tcx"))
        .unwrap()
        .replace("Running", "Biking")
        .replace("100.10", "1184.51");
    let tcx = f.run(&t, |d| {
        let p = d.preview(&t, biking.as_bytes(), Some(480))?;
        d.attach(&t, &p.ticket, &id()?, p.revision, &fit.activity, 1)
    })?;
    assert_eq!(tcx.projection, fit.projection);
    f.run(&t, |d| d.select(&t, &id()?, &tcx.source, 2))?;
    let current = f.catalog(&t)?;
    assert_eq!(current["rows"][0]["source"], "TCX");
    assert_eq!(before["rows"][0]["rowRef"], current["rows"][0]["rowRef"]);
    let print = prepare(&mut f, &t, "print")?;
    assert_eq!(f.accounts.commit_ordinary_export(&t, &print)?, "");
    f.run(&t, |d| d.select(&t, &id()?, &fit.source, 3))?;
    let stale = prepare(&mut f, &t, "csv")?;
    f.run(&t, |d| d.undo(&t, &id()?, &tcx.batch, 4))?;
    assert_eq!(
        f.accounts.commit_ordinary_export(&t, &stale).err(),
        Some(ec::EXPORT_CONFIRMATION_EXPIRED)
    );
    let after = f.catalog(&t)?;
    assert_eq!(before["rows"], after["rows"]);
    assert_ne!(before["stamp"], after["stamp"]);
    assert_eq!(f.accounts.current()?.refresh(&t)?.activities.len(), 1);
    f.run(&t, |d| d.undo(&t, &id()?, &fit.batch, 5))?;
    assert_eq!(f.catalog(&t)?["rows"], json!([]));
    Ok(())
}

#[test]
fn mixed_family_roundtrip() -> Result<()> {
    let (mut f, m) = Fixture::new()?;
    let _scope = backup::enable(&f.root);
    let owner = m.self_member_id;
    let m = f.accounts.add_member(&m.token, "Child", "child", "", "")?;
    let child = m.members.iter().find(|v| v.id != owner).unwrap().id.clone();
    let lot = id()?;
    f.accounts.save_household_cabinet(&m.token,serde_json::from_value(json!({
        "id":lot,"operation":id()?,"expected":0,"action":"create","reason":"",
        "lot":{"category":"medicine","name":"Synthetic lot","owner":"Family","batch":"A-1","purchased":"2024-01-01","opened":"",
            "expires":"2030-01-01","location":"Box","unit":"box","balance":"3"}
    })).storage()?,None)?;
    let t = f.accounts.enter(&m.token, &child)?.token;
    pressure(&mut f, &t)?;
    night(&mut f, &t)?;
    let ordinary = f.accounts.current()?.refresh(&t)?;
    let root = f.import(&t, "base.fit")?;
    let biking = String::from_utf8(bytes("run.tcx"))
        .unwrap()
        .replace("Running", "Biking");
    let second = f.run(&t, |d| {
        let p = d.preview(&t, biking.as_bytes(), Some(480))?;
        d.attach(&t, &p.ticket, &id()?, p.revision, &root.activity, 1)
    })?;
    let switched = f.run(&t, |d| d.select(&t, &id()?, &second.source, 2))?;
    let original = f.accounts.current()?.refresh(&t)?.activities;
    let facts = f.run(&t, |d| {
        Ok(ledger::read(d.vault.db(&t)?, &child, &switched.operation)?.facts)
    })?;
    let single = f.accounts.backup_member_with_receipt(&t, BK)?;
    let menu = f.accounts.leave(&t)?;
    f.accounts
        .settings_verify_backup(&menu.token, BackupKind::Member, &single, BK)?;
    let pack = f
        .accounts
        .backup_family(&menu.token, vec![owner.clone(), child.clone()], BK)?;
    let preview = f.accounts.preview_family_backup(&menu.token, &pack, BK)?;
    f.accounts
        .settings_verify_backup(&menu.token, BackupKind::Family, &pack, BK)?;
    // The Linux legacy harness owns TMPDIR and collects this synthetic tree.
    // Leave the combined archive for a separately compiled baseline reader.
    if std::env::var("HEALTHDESK_SD02_FAMILY_PROBE").as_deref() == Ok("frozen-reader") {
        assert_eq!(
            f.root.parent().unwrap().file_name().unwrap(),
            "sd02-legacy-family"
        );
        f.accounts.logout();
        std::process::exit(83);
    }
    let target = "Synthetic different owner!";
    let restored =
        f.accounts
            .restore_family(&menu.token, &pack, BK, "Recovered", target, &preview.digest)?;
    let new_child = restored
        .members
        .iter()
        .find(|v| v.source_member_id == child)
        .unwrap()
        .target_member_id
        .clone();
    assert_ne!(new_child, child);
    let recovered = f.accounts.authenticate("Recovered", target, false)?;
    assert_ne!(recovered.self_member_id, owner);
    let book =
        serde_json::to_value(f.accounts.read_household_cabinet(&recovered.token)?).storage()?;
    assert_ne!(book["items"][0]["id"], lot);
    assert_eq!(book["items"][0]["lot"]["balance"], "3");
    let a = f
        .accounts
        .enter(&recovered.token, &recovered.self_member_id)?;
    assert!(a.activities.is_empty());
    let menu = f.accounts.leave(&a.token)?;
    let active = f.accounts.enter(&menu.token, &new_child)?;
    assert_eq!(active.entries, ordinary.entries);
    assert_eq!(active.changes, ordinary.changes);
    assert_eq!(active.sleeps, ordinary.sleeps);
    assert_eq!(active.activities, original);
    assert!(f.accounts.validate_member(&t).is_err());
    let u = active.token;
    assert_eq!(f.catalog(&u)?["rows"][0]["source"], "TCX");
    f.run(&u, |d| {
        let detail = ledger::read(d.vault.db(&u)?, &new_child, &switched.operation)?;
        assert_eq!(detail.receipt, switched);
        assert_eq!(detail.facts, facts);
        assert!(ledger::read(d.vault.db(&u)?, &child, &root.operation).is_err());
        d.select(&u, &id()?, &root.source, 3)?;
        d.undo(&u, &id()?, &second.batch, 4)?;
        Ok(())
    })?;
    assert_eq!(f.catalog(&u)?["rows"][0]["source"], "FIT");
    Ok(())
}

#[test]
fn interrupted_family_restore_does_not_publish() -> Result<()> {
    let (mut f, m) = Fixture::new()?;
    let scope = backup::enable(&f.root);
    let member = m.self_member_id;
    let t = f.accounts.enter(&m.token, &member)?.token;
    let receipt = f.import(&t, "walk.gpx")?;
    let menu = f.accounts.leave(&t)?;
    let pack = f
        .accounts
        .backup_family(&menu.token, vec![member.clone()], BK)?;
    let file = f
        .accounts
        .family_backup_folder(&menu.token)?
        .join(format!("{pack}.hdfamily"));
    let original = fs::read(&file).storage()?;
    let preview = f.accounts.preview_family_backup(&menu.token, &pack, BK)?;
    let target = "Synthetic new password!";
    let restore = |a: &mut Accounts| {
        a.restore_family(&menu.token, &pack, BK, "Retry", target, &preview.digest)
    };
    drop(scope);
    // A readable outer manifest alone cannot authorize an unknown inner version.
    assert_eq!(
        restore(&mut f.accounts).err(),
        Some(ec::RESTORE_SCHEMA_UNSUPPORTED)
    );
    assert!(f
        .accounts
        .settings_verify_backup(&menu.token, BackupKind::Family, &pack, BK)
        .is_err());
    let _scope = backup::enable(&f.root);
    assert_eq!(
        f.accounts
            .restore_family(&menu.token, &pack, BK, "Retry", target, &"0".repeat(64))
            .err(),
        Some(ec::RESTORE_CONFLICT)
    );
    Accounts::interrupt_sport_stage_for_test();
    assert!(restore(&mut f.accounts).is_err());
    assert_eq!(fs::read(&file).storage()?, original);
    let restored = restore(&mut f.accounts)?;
    assert_eq!(restored.members.len(), 1);
    let menu = f.accounts.authenticate("Retry", target, false)?;
    let u = f.accounts.enter(&menu.token, &menu.self_member_id)?.token;
    assert_eq!(f.catalog(&u)?["rows"][0]["source"], "GPX");
    assert_eq!(
        f.run(&u, |d| d.reconcile(&u, &receipt.operation))?,
        Some(receipt)
    );
    Ok(())
}

#[test]
fn unsupported_domain_rejects_before_install() -> Result<()> {
    let (mut f, m) = Fixture::new()?;
    let _scope = backup::enable(&f.root);
    let t = f.accounts.enter(&m.token, &m.self_member_id)?.token;
    let v = f.accounts.current()?;
    let mut settings = v.read_alerts(&t)?;
    settings.enabled = true;
    v.save_alerts(&t, settings)?;
    assert!(f.import(&t, "base.fit").is_err());
    let v = f.accounts.current()?;
    assert!(!installed(v.db(&t)?)?);
    assert!(v.refresh(&t)?.activities.is_empty());
    let menu = f.accounts.leave(&t)?;
    let u = f.accounts.enter(&menu.token, &m.self_member_id)?.token;
    assert!(f.accounts.current()?.read_alerts(&u)?.enabled);
    Ok(())
}

#[test]
fn damaged_sport_member_cannot_publish_family() -> Result<()> {
    let (mut f, m) = Fixture::new()?;
    let _scope = backup::enable(&f.root);
    let t = f.accounts.enter(&m.token, &m.self_member_id)?.token;
    f.import(&t, "run.tcx")?;
    let db = f.accounts.current()?.db(&t)?;
    assert!(db.execute("DELETE FROM sport_stream_chunk", []).storage()? > 0);
    let menu = f.accounts.leave(&t)?;
    assert!(f
        .accounts
        .backup_family(&menu.token, vec![m.self_member_id], BK)
        .is_err());
    assert!(f.accounts.list_family_backups(&menu.token)?.is_empty());
    Ok(())
}

fn pressure(f: &mut Fixture, t: &str) -> Result<()> {
    let mut row = Entry {
        id: id()?,
        kind: "bp".into(),
        date: "2026-12-18".into(),
        time: "07:23".into(),
        zone: "Asia/Shanghai".into(),
        offset: 480,
        values: vec!["120".into(), "78".into()],
        note: "SYNTHETIC-ONLY".into(),
        source: None,
        batch: None,
        context: "left".into(),
    };
    let v = f.accounts.current()?;
    v.add(t, row.clone())?;
    row.values[0] = "123".into();
    v.edit_daily(
        t,
        Edit {
            operation: id()?,
            expected: 1,
            action: "correct".into(),
            reason: "Synthetic correction".into(),
            row,
        },
    )?;
    Ok(())
}

#[test]
fn member_measurements_and_sport() -> Result<()> {
    let (mut f, m) = Fixture::new()?;
    let _scope = backup::enable(&f.root);
    let t = f.accounts.enter(&m.token, &m.self_member_id)?.token;
    pressure(&mut f, &t)?;
    night(&mut f, &t)?;
    let r = f.import(&t, "run.tcx")?;
    let original = f.accounts.current()?.refresh(&t)?;
    let id = f.accounts.backup_member_with_receipt(&t, BK)?;
    let m = f.accounts.leave(&t)?;
    assert!(f
        .accounts
        .add_member(&m.token, "Copy", "restore", &id, PW)
        .is_err());
    let target = f
        .accounts
        .add_member(&m.token, "Copy", "restore", &id, BK)?;
    let other = target
        .members
        .iter()
        .find(|v| v.id != target.self_member_id)
        .unwrap();
    let copy = f.accounts.enter(&target.token, &other.id)?;
    assert_eq!(copy.entries, original.entries);
    assert_eq!(copy.changes, original.changes);
    assert_eq!(copy.sleeps, original.sleeps);
    assert_eq!(copy.activities, original.activities);
    assert_eq!(
        f.run(&copy.token, |d| d.reconcile(&copy.token, &r.operation))?,
        Some(r)
    );
    Ok(())
}
#[test]
fn member_only_sport() -> Result<()> {
    let (mut f, m) = Fixture::new()?;
    let _scope = backup::enable(&f.root);
    let t = f.accounts.enter(&m.token, &m.self_member_id)?.token;
    f.import(&t, "base.fit")?;
    let id = f.accounts.backup_member_with_receipt(&t, BK)?;
    let m = f.accounts.leave(&t)?;
    f.accounts
        .add_member(&m.token, "Copy", "restore", &id, BK)?;
    Ok(())
}

use crate::p4_weather_history::{scope_v2::RestoreMode as Mode, transfer::RequestedScope as Scope};

#[test]
fn member_scope_matrix() -> Result<()> {
    let (mut f, m) = Fixture::new()?;
    let _scope = backup::enable(&f.root);
    let t = f.accounts.enter(&m.token, &m.self_member_id)?.token;
    f.import(&t, "base.fit")?;
    pressure(&mut f, &t)?;
    night(&mut f, &t)?;
    let original = f.accounts.current()?.refresh(&t)?;
    let full = f.accounts.backup_member_with_receipt(&t, BK)?;
    let limited = f.accounts.sport_backup(&t, Scope::HealthOnly, BK)?;
    f.accounts.logout();
    let mut m = f.accounts.authenticate("Sport test", PW, false)?;
    assert!(f.accounts.sport_backup(&t, Scope::HealthOnly, BK).is_err());
    f.accounts
        .settings_verify_backup(&m.token, BackupKind::Member, &limited, BK)?;
    assert!(f
        .accounts
        .add_member(&m.token, "Forbidden", "restore", &limited, BK)
        .is_err());
    assert_eq!(
        f.accounts
            .restore_member_receipt(&m.token, "Forbidden", &limited, BK, Mode::Full)
            .err(),
        Some(crate::error_codes::RESTORE_CONFLICT)
    );
    for (n, backup, mode) in [
        ("Full", &full, Mode::Full),
        ("Subset", &full, Mode::HealthOnlyRestore),
        ("Limited", &limited, Mode::HealthOnlyRestore),
    ] {
        let restored = f
            .accounts
            .restore_member_receipt(&m.token, n, backup, BK, mode)?;
        assert_eq!(restored.members.len(), m.members.len() + 1);
        let new = restored
            .members
            .iter()
            .find(|v| !m.members.iter().any(|old| old.id == v.id))
            .unwrap();
        let active = f.accounts.enter(&restored.token, &new.id)?;
        assert_eq!(active.entries, original.entries);
        assert_eq!(active.changes, original.changes);
        assert_eq!(active.sleeps, original.sleeps);
        assert_eq!(active.activities, original.activities);
        // The ordinary private reader must not interpret the isolated sentinel
        // as a supported private version. Inspect the actual rebuilt schema.
        let db = f.accounts.current()?.db(&active.token)?;
        assert!(installed(db)?);
        assert!(!db
            .prepare("SELECT 1 FROM sqlite_schema WHERE lower(name) GLOB 'private_*'")
            .storage()?
            .exists([])
            .storage()?);
        m = f.accounts.leave(&active.token)?;
    }
    Ok(())
}
#[test]
fn member_substitution_and_foreign_account() -> Result<()> {
    let (mut f, m) = Fixture::new()?;
    let _scope = backup::enable(&f.root);
    let t = f.accounts.enter(&m.token, &m.self_member_id)?.token;
    f.import(&t, "base.fit")?;
    let a = f.accounts.backup_member_with_receipt(&t, BK)?;
    let b = f.accounts.sport_backup(&t, Scope::HealthOnly, BK)?;
    let m = f.accounts.leave(&t)?;
    let v = f.accounts.current()?;
    let file = v.path(&a, true)?;
    fs::copy(v.path(&b, true)?, &file).storage()?;
    assert!(f
        .accounts
        .settings_verify_backup(&m.token, BackupKind::Member, &a, BK)
        .is_err());
    assert!(f
        .accounts
        .add_member(&m.token, "Swapped", "restore", &a, BK)
        .is_err());
    f.accounts.logout();
    let other = f.accounts.authenticate("Other owner", PW, true)?;
    fs::copy(file, f.accounts.current()?.path(&b, true)?).storage()?;
    assert!(f
        .accounts
        .restore_member_receipt(&other.token, "Foreign", &b, BK, Mode::HealthOnlyRestore)
        .is_err());
    assert!(f
        .accounts
        .add_member(&other.token, "Foreign", "restore", &b, BK)
        .is_err());
    f.accounts.logout();
    assert_eq!(
        f.accounts
            .authenticate("Sport test", PW, false)?
            .members
            .len(),
        1
    );
    Ok(())
}
#[test]
fn member_registered_recovery() -> Result<()> {
    let (mut f, m) = Fixture::new()?;
    let _scope = backup::enable(&f.root);
    let t = f.accounts.enter(&m.token, &m.self_member_id)?.token;
    let r = f.import(&t, "base.fit")?;
    let backup = f.accounts.backup_member_with_receipt(&t, BK)?;
    let m = f.accounts.leave(&t)?;
    Accounts::interrupt_sport_member();
    assert_eq!(
        f.accounts
            .add_member(&m.token, "Interrupted", "restore", &backup, BK)
            .err(),
        Some(crate::error_codes::STORAGE_FAILED)
    );
    let dir = f.accounts.current()?.root.join(".staging");
    let path = fs::read_dir(dir)
        .storage()?
        .flatten()
        .map(|v| v.path())
        .find(|p| p.extension().is_some_and(|v| v == "member"))
        .unwrap();
    let member = path.file_stem().unwrap().to_str().unwrap();
    let dest = f.accounts.current()?.path(member, false)?;
    let good = fs::read(&path).storage()?;
    f.accounts.logout();
    fs::write(&path, b"damaged").storage()?;
    let family = f.accounts.authenticate("Sport test", PW, false)?;
    assert!(!dest.exists() && path.exists());
    assert!(f.accounts.enter(&family.token, member).is_err());
    f.accounts.logout();
    fs::write(&path, good).storage()?;
    let family = f.accounts.authenticate("Sport test", PW, false)?;
    assert!(dest.exists() && !path.exists());
    let u = f.accounts.enter(&family.token, member)?.token;
    assert_eq!(f.run(&u, |d| d.reconcile(&u, &r.operation))?, Some(r));
    Ok(())
}
#[test]
fn member_private_rejects_before_install() -> Result<()> {
    let (mut f, m) = Fixture::new()?;
    let _scope = backup::enable(&f.root);
    let t = f.accounts.enter(&m.token, &m.self_member_id)?.token;
    f.accounts.current()?.create_private(
        &t,
        PrivateModule::SafetyCard,
        "Synthetic private only!",
        "Synthetic secret",
    )?;
    assert!(f.import(&t, "base.fit").is_err());
    assert!(f.accounts.sport_backup(&t, Scope::HealthOnly, BK).is_err());
    let v = f.accounts.current()?;
    assert!(v.has_private(&t)?);
    assert!(v.backup_ids()?.is_empty());
    Ok(())
}

#[test]
fn member_missing_measurement_audit_cannot_publish() -> Result<()> {
    let (mut f, m) = Fixture::new()?;
    let _scope = backup::enable(&f.root);
    let t = f.accounts.enter(&m.token, &m.self_member_id)?.token;
    pressure(&mut f, &t)?;
    night(&mut f, &t)?;
    f.import(&t, "base.fit")?;
    assert_eq!(
        f.accounts
            .current()?
            .db(&t)?
            .execute("DELETE FROM audit", [])
            .storage()?,
        1
    );
    assert!(f.accounts.backup_member_with_receipt(&t, BK).is_err());
    assert!(f.accounts.sport_backup(&t, Scope::HealthOnly, BK).is_err());
    assert!(f.accounts.current()?.backup_ids()?.is_empty());
    let menu = f.accounts.leave(&t)?;
    assert!(f
        .accounts
        .backup_family(&menu.token, vec![m.self_member_id], BK)
        .is_err());
    assert!(f.accounts.list_family_backups(&menu.token)?.is_empty());
    Ok(())
}

#[path = "continuity.rs"]
mod continuity;
use continuity::night;

#[path = "weather.rs"]
mod weather;
