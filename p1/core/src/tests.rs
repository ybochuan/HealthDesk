use super::*;
include!("account_tests.rs");
struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn folder() -> Temp {
    Temp(std::env::temp_dir().join(format!("hd-test-{}", id().unwrap())))
}
const PASS: &str = "Demo'profile 🧩";
const BK: &str = "Other-pass-123";
#[test]
fn version_one_profile_and_backup_keep_measurements() -> Result<()> {
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    let entry = sample();
    let legacy = |backup| -> Result<String> {
        let name = id()?;
        let mut db = open(&v.path(&name, backup)?, PASS, true, false)?;
        write(&mut db, std::slice::from_ref(&entry))?;
        db.execute_batch("DROP TABLE daily_changes; DROP TABLE reports; PRAGMA user_version=1;")
            .storage()?;
        Ok(name)
    };
    let name = legacy(false)?;
    let archive = legacy(true)?;
    let s = v.unlock(Some(name), PASS)?;
    assert!(s.reports.is_empty());
    assert_eq!(s.entries, vec![entry.clone()]);
    v.lock();
    let restored = v.restore(&archive, PASS, BK)?;
    let s2 = v.unlock(Some(restored), BK)?;
    assert_eq!(s2.entries, vec![entry]);
    assert!(s2.reports.is_empty());
    Ok(())
}
#[test]
fn report_review_roundtrip() -> Result<()> {
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    let s = v.unlock(None, PASS)?;
    let token = &s.token;
    let pdf = include_bytes!("../../../p0/fixtures/sample.pdf").to_vec();
    let row = LabRow {
        page: 1,
        rect: [300, 605, 46, 40],
        metric: "血糖".into(),
        date: "2026-12-01".into(),
        value: "5.20".into(),
        unit: "mmol/L".into(),
        context: String::new(),
        range: String::new(),
        flag: String::new(),
    };
    let r = v.import_pdf(
        token,
        "sample.pdf".into(),
        3,
        pdf.clone(),
        vec![row.clone()],
    )?;
    assert!(r.decisions.is_empty());
    assert!(v
        .import_pdf(token, "copy.pdf".into(), 3, pdf.clone(), vec![])
        .is_err());
    let mut d = Decision {
        index: 0,
        row,
        skip: false,
    };
    d.row.rect[0] = 999;
    assert!(v.review(token, &r.id, d.clone()).is_err());
    d.row.rect[0] = 300;
    d.row.date = "2026-02-29".into();
    assert!(v.review(token, &r.id, d.clone()).is_err());
    d.row.date = "2026-12-01".into();
    let done = v.review(token, &r.id, d.clone())?;
    assert!(v.review(token, &r.id, d.clone()).is_err());
    assert_eq!(done.decisions, vec![d]);
    let backup = v.backup(token, BK)?;
    v.lock();
    assert!(v.pdf(token, &r.id).is_err());
    let other = v.unlock(None, PASS)?;
    assert!(other.reports.is_empty());
    assert!(v.pdf(&other.token, &r.id).is_err());
    v.lock();
    let restored = v.restore(&backup, BK, PASS)?;
    let s2 = v.unlock(Some(restored), PASS)?;
    assert_eq!(s2.reports, vec![done]);
    assert_eq!(v.pdf(&s2.token, &r.id)?, pdf);
    Ok(())
}
fn sample() -> Entry {
    Entry {
        id: id().unwrap(),
        kind: "bp".into(),
        date: "2026-12-18".into(),
        time: "07:23".into(),
        zone: "Asia/Shanghai".into(),
        offset: 480,
        values: vec!["120".into(), "78".into()],
        note: "SYNTHETIC-ONLY".into(),
        context: "left".into(),
    }
}
#[test]
fn restart_isolation_and_replay() -> Result<()> {
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    let s = v.unlock(None, PASS)?;
    assert!(s.entries.is_empty());
    let e = sample();
    v.add(&s.token, e.clone())?;
    v.add(&s.token, e.clone())?;
    let mut changed = e.clone();
    changed.values[0] = "119".into();
    assert_eq!(v.add(&s.token, changed), Err("conflict"));
    let mut another = e.clone();
    another.id = id()?;
    v.add(&s.token, another.clone())?;
    let db = v.path(&s.profile, false)?;
    drop(v);
    let bytes = fs::read(db).unwrap();
    assert!(!bytes.starts_with(b"SQLite format"));
    assert!(!bytes.windows(e.note.len()).any(|x| x == e.note.as_bytes()));
    let mut v = Vault::new(dir.0.clone())?;
    assert!(v.unlock(Some(s.profile.clone()), BK).is_err());
    let other = v.unlock(None, PASS)?;
    assert!(other.entries.is_empty());
    assert_eq!(v.add(&s.token, e.clone()), Err("locked"));
    let old = v.unlock(Some(s.profile), PASS)?;
    assert_eq!(old.entries, vec![another, e.clone()]);
    v.lock();
    assert_eq!(v.add(&old.token, e), Err("locked"));
    Ok(())
}
#[test]
fn validate_and_rollback() -> Result<()> {
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    assert!(v.unlock(Some("../other".into()), PASS).is_err());
    assert!(v.unlock(None, "short").is_err());
    let s = v.unlock(None, PASS)?;
    let db = v.db(&s.token)?;
    let mut bad = sample();
    bad.date = "2026-02-29".into();
    assert_eq!(write(db, &[sample(), bad]), Err("input"));
    assert!(read(db)?.is_empty());
    for raw in ["-1", "1e5", "NaN", "", "1.22.3", "1,234"] {
        let mut e = sample();
        e.values[0] = raw.into();
        assert!(!valid(&e))
    }
    let mut e = sample();
    e.kind = "glucose".into();
    e.context = "fasting".into();
    e.values = vec!["5.30".into()];
    write(db, &[e.clone()])?;
    assert_eq!(read(db)?, vec![e]);
    Ok(())
}
#[test]
fn restore_new_profile_and_reject_damage() -> Result<()> {
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    let s = v.unlock(None, PASS)?;
    let e = sample();
    v.add(&s.token, e.clone())?;
    let copy = v.backup(&s.token, BK)?;
    v.lock();
    assert!(v.restore(&copy, PASS, PASS).is_err());
    let target = v.restore(&copy, BK, PASS)?;
    assert_ne!(target, s.profile);
    assert_eq!(v.unlock(Some(target), PASS)?.entries, vec![e.clone()]);
    v.lock();
    let file = v.path(&copy, true)?;
    let mut data = fs::read(&file).unwrap();
    let i = data.len() / 2;
    data[i] ^= 1;
    fs::write(&file, &data).unwrap();
    assert!(v.restore(&copy, BK, PASS).is_err());
    fs::write(file, &data[..i]).unwrap();
    assert!(v.restore(&copy, BK, PASS).is_err());
    assert_eq!(v.catalog()?.profiles.len(), 2);
    assert_eq!(v.unlock(Some(s.profile), PASS)?.entries, vec![e]);
    Ok(())
}

#[test]
fn revisions_require_current_version_and_roundtrip() -> Result<()> {
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    let s = v.unlock(None, PASS)?;
    let token = &s.token;
    let pdf = include_bytes!("../../../p0/fixtures/sample.pdf").to_vec();
    let row = LabRow {
        page: 1,
        rect: [300, 605, 46, 40],
        metric: "glucose".into(),
        date: "2026-12-01".into(),
        value: "5.20".into(),
        unit: "mmol/L".into(),
        context: String::new(),
        range: String::new(),
        flag: String::new(),
    };
    let r = v.import_pdf(
        token,
        "sample.pdf".into(),
        3,
        pdf.clone(),
        vec![row.clone(), row.clone()],
    )?;
    let change = |expected, action: &str, row| Change {
        index: 0,
        expected,
        operation: id().unwrap(),
        action: action.into(),
        row,
        reason: "checked source".into(),
    };
    let mut edited = row.clone();
    edited.value = "5.2".into();
    let correction = change(1, "correct", Some(edited.clone()));
    assert!(v.revise(token, &r.id, correction.clone()).is_err());
    v.review(
        token,
        &r.id,
        Decision {
            index: 0,
            row: row.clone(),
            skip: false,
        },
    )?;
    v.review(
        token,
        &r.id,
        Decision {
            index: 1,
            row: row.clone(),
            skip: true,
        },
    )?;
    let mut skipped = correction.clone();
    skipped.index = 1;
    assert!(v.revise(token, &r.id, skipped).is_err());
    let mut invalid = correction.clone();
    invalid.reason.clear();
    assert!(v.revise(token, &r.id, invalid).is_err());
    edited.page = 2;
    assert!(v
        .revise(token, &r.id, change(1, "correct", Some(edited)))
        .is_err());
    let c = v.revise(token, &r.id, correction.clone())?;
    assert_eq!(c.decisions[0].row, row);
    assert_eq!(v.revise(token, &r.id, correction.clone())?, c);
    let mut collision = correction.clone();
    collision.reason = "changed".into();
    assert!(v.revise(token, &r.id, collision).is_err());
    assert!(v
        .revise(token, &r.id, change(1, "voidResult", None))
        .is_err());
    assert!(v
        .revise(token, &r.id, change(2, "reinstate", None))
        .is_err());
    v.revise(token, &r.id, change(2, "voidResult", None))?;
    assert!(v
        .revise(token, &r.id, change(3, "voidResult", None))
        .is_err());
    let restored = v.revise(token, &r.id, change(3, "reinstate", None))?;
    assert_eq!(restored.revisions.len(), 3);
    assert_eq!(v.revise(token, &r.id, correction.clone())?, restored);
    let backup = v.backup(token, BK)?;
    v.lock();
    assert!(v.revise(token, &r.id, correction).is_err());
    let target = v.restore(&backup, BK, PASS)?;
    let reopened = v.unlock(Some(target), PASS)?;
    assert_eq!(reopened.reports, vec![restored]);
    assert_eq!(v.pdf(&reopened.token, &r.id)?, pdf);
    Ok(())
}
#[test]
fn daily_edit_history() -> Result<()> {
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    let s = v.unlock(None, PASS)?;
    for (kind, context, value) in [
        ("bp", "left", "123"),
        ("weight", "", "65.20"),
        ("pulse", "", "78"),
        ("temp", "", "36.50"),
        ("glucose", "fasting", "5.20"),
    ] {
        let mut row = sample();
        row.kind = kind.into();
        row.context = context.into();
        if kind != "bp" {
            row.values = vec!["60".into()]
        }
        v.add(&s.token, row.clone())?;
        row.values[0] = value.into();
        let cmd = |expected, action: &str| Edit {
            row: row.clone(),
            expected,
            action: action.into(),
            operation: id().unwrap(),
            reason: "synthetic".into(),
        };
        let change = cmd(1, "correct");
        let result = v.edit_daily(&s.token, change.clone())?;
        assert_eq!(v.edit_daily(&s.token, change)?, result);
        assert!(v.edit_daily(&s.token, cmd(1, "voidResult")).is_err());
        v.edit_daily(&s.token, cmd(2, "voidResult"))?;
        assert!(v.edit_daily(&s.token, cmd(3, "correct")).is_err());
        v.edit_daily(&s.token, cmd(3, "reinstate"))?;
    }
    let b = v.backup(&s.token, BK)?;
    v.lock();
    let profile = v.restore(&b, BK, PASS)?;
    let restored = v.unlock(Some(profile), PASS)?;
    assert_eq!(restored.changes.len(), 15);
    assert_eq!(restored.changes.last().unwrap().edit.row.values[0], "5.20");
    Ok(())
}
