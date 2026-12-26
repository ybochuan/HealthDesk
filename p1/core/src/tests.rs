use super::*;
include!("account_tests.rs");
include!("recovery_tests.rs");
include!("private_tests.rs");
include!("v15_tests.rs");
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
        db.execute_batch("DROP TABLE alert_settings; DROP TABLE medication_events; DROP TABLE encounter_events; DROP TABLE episode_events; DROP TABLE routine_events; DROP TABLE activity_events; DROP TABLE sleep_events; DROP TABLE follow_events; DROP TABLE daily_changes; DROP TABLE reports; PRAGMA user_version=1;")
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
        confidence: None,
    };
    let r = v.import_pdf(
        token,
        "sample.pdf".into(),
        3,
        pdf.clone(),
        vec![row.clone()],
        [(2, "noCandidates".into()), (3, "failed".into())].into(),
    )?;
    assert_eq!(
        serde_json::to_value(&r).unwrap()["ocr_issues"],
        serde_json::json!({"2":"noCandidates","3":"failed"})
    );
    assert!(r.decisions.is_empty());
    let plan = Follow {
        plan: id()?,
        operation: id()?,
        expected: 0,
        action: "create".into(),
        due: "2027-01-01".into(),
        reason: "synthetic".into(),
        link: format!("{}:0@1", r.id),
    };
    assert!(v.follow_up(token, plan.clone()).is_err());
    assert!(v
        .import_pdf(
            token,
            "copy.pdf".into(),
            3,
            pdf.clone(),
            vec![],
            Default::default()
        )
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
    let follow_events = v.follow_up(token, plan)?;
    assert!(v.review(token, &r.id, d.clone()).is_err());
    assert_eq!(done.decisions, vec![d]);
    let backup = v.backup(token, BK)?;
    v.lock();
    assert!(v.pdf(token, &r.id).is_err());
    let other = v.unlock(None, PASS)?;
    assert!(other.reports.is_empty());
    assert!(other.follows.is_empty());
    assert!(v.pdf(&other.token, &r.id).is_err());
    v.lock();
    let restored = v.restore(&backup, BK, PASS)?;
    let s2 = v.unlock(Some(restored), PASS)?;
    assert_eq!(s2.reports, vec![done]);
    assert_eq!(s2.follows, follow_events);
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
        source: None,
        batch: None,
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
    assert_eq!(v.add(&s.token, changed), Err(crate::error_codes::RESTORE_CONFLICT));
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
    assert_eq!(v.add(&s.token, e.clone()), Err(crate::error_codes::SESSION_LOCKED));
    let old = v.unlock(Some(s.profile), PASS)?;
    assert_eq!(old.entries, vec![another, e.clone()]);
    v.lock();
    assert_eq!(v.add(&old.token, e), Err(crate::error_codes::SESSION_LOCKED));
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
    assert_eq!(write(db, &[sample(), bad]), Err(crate::error_codes::INPUT_INVALID));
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
        confidence: None,
    };
    let r = v.import_pdf(
        token,
        "sample.pdf".into(),
        3,
        pdf.clone(),
        vec![row.clone(), row.clone()],
        Default::default(),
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

#[test]
fn revision_errors_separate_state_from_input() -> Result<()> {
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
        confidence: None,
    };
    let r = v.import_pdf(
        token,
        "sample.pdf".into(),
        3,
        pdf,
        vec![row.clone(), row.clone()],
        Default::default(),
    )?;
    let change = |index: usize, expected: usize, action: &str, row: Option<LabRow>| Change {
        index,
        expected,
        operation: id().unwrap(),
        action: action.into(),
        row,
        reason: "checked source".into(),
    };
    // Unconfirmed or skipped rows are a state conflict, not malformed input.
    assert_eq!(
        v.revise(token, &r.id, change(1, 1, "correct", Some(row.clone())))
            .err(),
        Some(crate::error_codes::RECORD_STATE_CONFLICT)
    );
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
    assert_eq!(
        v.revise(token, &r.id, change(1, 1, "correct", Some(row.clone())))
            .err(),
        Some(crate::error_codes::RECORD_STATE_CONFLICT)
    );
    // Bad values, no-op corrections and moved source anchors remain input errors.
    let mut bad = row.clone();
    bad.value = "abc".into();
    assert_eq!(
        v.revise(token, &r.id, change(0, 1, "correct", Some(bad)))
            .err(),
        Some(crate::error_codes::REPORT_PDF_INPUT_INVALID)
    );
    assert_eq!(
        v.revise(token, &r.id, change(0, 1, "correct", Some(row.clone())))
            .err(),
        Some(crate::error_codes::REPORT_PDF_INPUT_INVALID)
    );
    let mut moved = row.clone();
    moved.page = 2;
    assert_eq!(
        v.revise(token, &r.id, change(0, 1, "correct", Some(moved)))
            .err(),
        Some(crate::error_codes::REPORT_PDF_INPUT_INVALID)
    );
    // A stale version or the wrong state is a conflict and never writes a revision.
    let mut edited = row.clone();
    edited.value = "5.2".into();
    assert_eq!(
        v.revise(token, &r.id, change(0, 2, "correct", Some(edited.clone())))
            .err(),
        Some(crate::error_codes::RECORD_REVISION_CONFLICT)
    );
    v.revise(token, &r.id, change(0, 1, "correct", Some(edited.clone())))?;
    assert_eq!(
        v.revise(token, &r.id, change(0, 1, "voidResult", None))
            .err(),
        Some(crate::error_codes::RECORD_REVISION_CONFLICT)
    );
    v.revise(token, &r.id, change(0, 2, "voidResult", None))?;
    assert_eq!(
        v.revise(token, &r.id, change(0, 3, "correct", Some(edited.clone())))
            .err(),
        Some(crate::error_codes::RECORD_STATE_CONFLICT)
    );
    assert_eq!(
        v.revise(token, &r.id, change(0, 3, "voidResult", None))
            .err(),
        Some(crate::error_codes::RECORD_STATE_CONFLICT)
    );
    let reinstated = v.revise(token, &r.id, change(0, 3, "reinstate", None))?;
    assert_eq!(reinstated.revisions.len(), 3);
    let mut next = edited.clone();
    next.value = "5.30".into();
    let corrected = v.revise(token, &r.id, change(0, 4, "correct", Some(next)))?;
    assert_eq!(corrected.revisions.len(), 4);
    assert_eq!(
        v.revise(token, &r.id, change(0, 1, "reinstate", None))
            .err(),
        Some(crate::error_codes::RECORD_REVISION_CONFLICT)
    );
    // The failed attempts did not alter the stored history.
    let fresh = v.refresh(token)?;
    assert_eq!(fresh.reports, vec![corrected]);
    Ok(())
}

#[test]
fn refresh_replays_latest_state_for_the_active_session() -> Result<()> {
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    let s = v.unlock(None, PASS)?;
    let mut row = sample();
    let original = row.clone();
    v.add(&s.token, row.clone())?;
    row.values[0] = "119".into();
    v.edit_daily(
        &s.token,
        Edit {
            operation: id()?,
            expected: 1,
            action: "correct".into(),
            reason: "synthetic".into(),
            row,
        },
    )?;
    let fresh = v.refresh(&s.token)?;
    assert_eq!(fresh.profile, s.profile);
    assert_eq!(fresh.token, s.token);
    assert_eq!(fresh.entries, vec![original]);
    assert_eq!(fresh.changes.len(), 1);
    assert_eq!(fresh.changes[0].edit.row.values[0], "119");
    assert!(fresh.reports.is_empty());
    v.lock();
    assert_eq!(v.refresh(&s.token).err(), Some(crate::error_codes::SESSION_LOCKED));
    let other = v.unlock(None, PASS)?;
    assert_eq!(v.refresh(&s.token).err(), Some(crate::error_codes::SESSION_LOCKED));
    assert_eq!(v.refresh(&other.token)?.entries.len(), 0);
    Ok(())
}

#[test]
fn ocr_reads_synthetic_scan_and_keeps_coordinates() -> Result<()> {
    let dir = folder();
    let mut ocr = OcrService::new(dir.0.clone());
    let lines = ocr.recognize(include_bytes!("../../../p0/fixtures/ocr-table.png"))?;
    assert!(lines.iter().any(|l| l.text.contains("采样日期")));
    assert!(lines.iter().any(|l| l.text.contains("2026-12-05")));
    assert!(lines.len() >= 40);
    for line in &lines {
        assert!((0.0..=1.0).contains(&line.confidence), "{line:?}");
        let [x, y, w, h] = line.rect;
        assert!(w > 0 && h > 0 && x + w <= 1000 && y + h <= 1000, "{line:?}");
    }
    assert!(lines.iter().any(|l| l.confidence < 0.9));
    assert!(lines
        .windows(2)
        .all(|w| (w[0].rect[1], w[0].rect[0]) <= (w[1].rect[1], w[1].rect[0])));
    assert_eq!(fs::read_dir(dir.0.join("ocr-models")).storage()?.count(), 4);
    assert!(ocr.loaded());
    ocr.self_test().expect("fixed synthetic OCR support self-test must match the known header and date");
    assert_eq!(ocr.recognize(b"not an image").err(), Some(crate::error_codes::REPORT_OCR_INPUT_INVALID));
    Ok(())
}
#[test]
fn undated_ocr_can_wait_or_skip_but_cannot_be_confirmed() -> Result<()> {
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    let s = v.unlock(None, PASS)?;
    let mut row = LabRow {
        metric: "Synthetic".into(),
        date: String::new(),
        value: "5.20".into(),
        unit: "1/n".into(),
        confidence: Some(0.7),
        rect: [50, 60, 30, 10],
        page: 1,
        flag: String::new(),
        context: String::new(),
        range: String::new(),
    };
    let report = v.import_pdf(
        &s.token,
        "sample.pdf".into(),
        1,
        include_bytes!("../../../p0/fixtures/ocr-table.pdf").to_vec(),
        vec![row.clone(), row.clone()],
        Default::default(),
    )?;
    assert!(v
        .review(
            &s.token,
            &report.id,
            Decision {
                index: 0,
                row: row.clone(),
                skip: false
            }
        )
        .is_err());
    v.review(
        &s.token,
        &report.id,
        Decision {
            index: 1,
            row: row.clone(),
            skip: true,
        },
    )?;
    row.date = "2026-12-05".into();
    row.unit = "mmol/L".into();
    let saved = v.review(
        &s.token,
        &report.id,
        Decision {
            index: 0,
            row,
            skip: false,
        },
    )?;
    assert_eq!(
        serde_json::to_value(&saved).unwrap()["candidates"][0]["unit"],
        "1/n"
    );
    assert_eq!(
        serde_json::to_value(&saved).unwrap()["candidates"][0]["date"],
        ""
    );
    let copy = v.backup(&s.token, BK)?;
    v.lock();
    let target = v.restore(&copy, BK, PASS)?;
    assert_eq!(v.unlock(Some(target), PASS)?.reports, vec![saved]);
    Ok(())
}
#[test]
fn import_is_atomic_scoped_and_idempotent() -> Result<()> {
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    let s = v.unlock(None, PASS)?;
    let mut a = sample();
    a.source = Some("CSV · test.csv · 2".into());
    a.batch=Some(id()?);
    let mut b = a.clone();
    b.id = id()?;
    b.date = "invalid".into();
    assert!(v
        .import_daily(&s.token, vec![a.clone(), b.clone()])
        .is_err());
    assert!(read(v.db(&s.token)?)?.is_empty());
    b.date = a.date.clone();
    b.source = Some("XLSX · test.xlsx · Sheet 1 · 4".into());
    for _ in 0..2 {
        v.import_daily(&s.token, vec![a.clone(), b.clone()])?
    }
    let backup = v.backup(&s.token, BK)?;
    v.lock();
    assert!(v.import_daily(&s.token, vec![a.clone()]).is_err());
    let target = v.restore(&backup, BK, PASS)?;
    assert_eq!(v.unlock(Some(target), PASS)?.entries, vec![b, a]);
    Ok(())
}

#[test]
fn follow_roundtrip() -> Result<()> {
    let dir = folder();
    let mut v = Vault::new(dir.0.clone())?;
    let s = v.unlock(None, PASS)?;
    let a = sample();
    let mut b = sample();
    b.date = "2026-12-19".into();
    v.add(&s.token, a.clone())?;
    let plan = id()?;
    let cmd = |expected, action: &str, due: &str, reason: &str, link: &str| Follow {
        plan: plan.clone(),
        expected,
        operation: id().unwrap(),
        action: action.into(),
        due: due.into(),
        reason: reason.into(),
        link: link.into(),
    };
    let start = cmd(
        0,
        "create",
        "2026-12-19",
        "synthetic",
        &format!("{}@1", a.id),
    );
    v.follow_up(&s.token, start.clone())?;
    assert_eq!(v.follow_up(&s.token, start)?.len(), 1);
    assert!(v
        .follow_up(&s.token, cmd(1, "postpone", "2026-12-18", "why", ""))
        .is_err());
    v.follow_up(&s.token, cmd(1, "postpone", "2026-12-21", "why", ""))?;
    v.follow_up(&s.token, cmd(2, "dismiss", "", "", ""))?;
    assert!(v
        .follow_up(&s.token, cmd(2, "restore", "", "", ""))
        .is_err());
    v.follow_up(&s.token, cmd(3, "restore", "", "", ""))?;
    let finish = cmd(4, "finish", "", "", &format!("{}@1", b.id));
    assert!(v.follow_up(&s.token, finish.clone()).is_err());
    assert!(v
        .follow_up(&s.token, cmd(4, "finish", "", "", &format!("{}@1", a.id)))
        .is_err());
    v.add(&s.token, b)?;
    let events = v.follow_up(&s.token, finish)?;
    let backup = v.backup(&s.token, BK)?;
    v.lock();
    assert!(v
        .follow_up(&s.token, cmd(5, "restore", "", "", ""))
        .is_err());
    let target = v.restore(&backup, BK, PASS)?;
    assert_eq!(v.unlock(Some(target), PASS)?.follows, events);
    Ok(())
}

fn ordinary_entry_request(a:&mut Accounts,token:&str,entry:&Entry,format:&str,note:bool)->Result<PrepareRequest>{
    let stamp=a.current()?.export_snapshot(token)?.stamp;
    serde_json::from_value(serde_json::json!({"stamp":stamp,"selection":{"schemaVersion":1,"locale":"en","format":format,
        "from":entry.date,"to":entry.date,"categories":[entry.kind],"selected":[{"ref":{"kind":"daily","id":entry.id,"revision":1},
            "optionalFields":if note{vec!["note"]}else{vec![]}}],"includeMemberName":false}})).storage()
}
fn ordinary_commit(p:&OrdinaryExportPreview)->CommitRequest{
    serde_json::from_value(serde_json::json!({"permit":p.permit,"digest":p.digest})).unwrap()
}
#[test]
fn scoped_export() -> Result<()> {
    let dir=folder();
    let mut a=Accounts::new(dir.0.clone())?;
    let m=a.authenticate("Synthetic scoped export",PASS,true)?;
    let t=a.enter(&m.token,&m.self_member_id)?.token;
    let mut entry=sample();
    entry.note=" =1+1".into();
    a.current()?.add(&t,entry.clone())?;
    let request=ordinary_entry_request(&mut a,&t,&entry,"csv",true)?;
    let permit=a.prepare_ordinary_export(&t,&request)?;
    let name=a.commit_ordinary_export(&t,&ordinary_commit(&permit))?;
    assert!(fs::read_to_string(a.current()?.export_folder(&t)?.join(name)).unwrap().contains("\"' =1+1\""));
    assert!(a.commit_ordinary_export(&t,&ordinary_commit(&permit)).is_err());
    let permit=a.prepare_ordinary_export(&t,&request)?;
    let json=ordinary_entry_request(&mut a,&t,&entry,"json",true)?;
    let replacement=a.prepare_ordinary_export(&t,&json)?;
    assert_ne!(permit.digest,replacement.digest);
    let bad:CommitRequest=serde_json::from_value(serde_json::json!({"permit":replacement.permit,"digest":permit.digest})).storage()?;
    assert!(a.commit_ordinary_export(&t,&bad).is_err());
    let permit=a.prepare_ordinary_export(&t,&json)?;
    a.current()?.add(&t,sample())?;
    assert!(a.commit_ordinary_export(&t,&ordinary_commit(&permit)).is_err());
    let json=ordinary_entry_request(&mut a,&t,&entry,"json",true)?;
    let permit=a.prepare_ordinary_export(&t,&json)?;
    a.lock_current();
    assert!(a.commit_ordinary_export(&t,&ordinary_commit(&permit)).is_err());
    Ok(())
}

#[cfg(windows)]
#[test]
fn windows_long_paths_keep_profile_and_backup_readable() -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    let dir = folder();
    for (label, target) in [("below", 251_usize), ("boundary", 252), ("unicode", 320), ("wide", 512)] {
        let mut root = dir.0.join(label).join("\u{732b}\u{54aa}");
        let count = |p: &Path| p.as_os_str().encode_wide().count();
        // A normal temp root reaches the precise boundaries. When TEMP is already
        // deep, keep the test valid without altering the machine or shortening TEMP.
        let suffix = Path::new("profiles").join(format!("{}.db", "0".repeat(32)));
        let required = target.max(count(&root.join(&suffix)) + 2);
        while required - count(&root.join(&suffix)) > 100 {
            root.push(if label == "wide" { "\u{732b}".repeat(80) } else { "long-path-".repeat(8) });
        }
        let left = required - count(&root.join(&suffix));
        if left > 1 { root.push("x".repeat(left - 1)); }
        let mut v = Vault::new(root.clone())?;
        let member = v.unlock(None, PASS)?;
        assert_eq!(count(&v.path(&member.profile, false)?), required);
        let entry = sample();
        v.add(&member.token, entry.clone())?;
        let archive = v.backup(&member.token, BK)?;
        drop(v);
        let mut reopened = Vault::new(root)?;
        let original = reopened.unlock(Some(member.profile), PASS)?;
        assert_eq!(original.entries, vec![entry.clone()]);
        reopened.lock();
        let restored = reopened.restore(&archive, BK, PASS)?;
        assert_eq!(reopened.unlock(Some(restored), PASS)?.entries, vec![entry]);
    }
    Ok(())
}

#[test]
fn d3_import_review_atomic_undo_and_pair_roundtrip()->Result<()> {
    use daily::GroupAction::*;
    let dir=folder();
    let mut v=Vault::new(dir.0.clone())?;
    let s=v.unlock(None,PASS)?;
    let t=&s.token;
    let manual=sample();
    v.add(t,manual.clone())?;
    let batch=id()?;
    let mut a=manual.clone();
    a.source=Some("CSV · Synthetic · 2".into());
    a.batch=Some(batch.clone());
    a.id=id()?;
    let mut b=a.clone();
    b.id=id()?;
    b.source=Some("CSV · Synthetic · 3".into());
    v.import_daily(t,vec![a.clone(),b.clone()])?;
    assert!(v.import_daily(t,vec![b.clone()]).is_err());
    let group=|action|DailyGroup{operation:id().unwrap(),reason:"Synthetic".into(),action};
    let undo=group(Undo{batch:batch.clone()});
    let merge=group(Merge{primary:manual.id.clone(),version:1,secondary:a.id.clone(),expected:1});
    let merged=v.group_daily(t,merge.clone())?;
    assert_eq!(v.group_daily(t,merge)?,merged);
    assert!(v.group_daily(t,undo.clone()).is_err());
    assert_eq!(daily::list(v.db(t)?,&[a.clone(),b.clone(),manual.clone()],None)?,merged);
    let split=group(Split{primary:manual.id.clone(),version:1,secondary:a.id.clone(),expected:2});
    v.group_daily(t,split)?;
    assert!(v.group_daily(t,undo).is_err());
    let other=id()?;
    let mut new=a.clone();
    new.batch=Some(other.clone());
    new.id=id()?;
    let mut second=new.clone();
    second.id=id()?;
    v.import_daily(t,vec![new.clone(),second.clone()])?;
    let undo=group(Undo{batch:other});
    let result=v.group_daily(t,undo.clone())?;
    assert_eq!(result.len(),4);
    assert_eq!(result,v.group_daily(t,undo.clone())?);
    assert!(v.group_daily(t,DailyGroup{reason:"Changed".into(),..undo}).is_err());
    assert!(result[2..].iter().all(|e|e.edit.row.id==new.id||e.edit.row.id==second.id));
    let pack=v.backup(t,BK)?;
    v.lock();
    let target=v.restore(&pack,BK,PASS)?;
    let after=v.unlock(Some(target),PASS)?;
    assert_eq!(after.changes,result);
    assert_eq!(after.entries.len(),5);
    Ok(())
}

#[test]
fn d3_time_validation_and_revision_conflict_preserve_originals()->Result<()> {
    let dir=folder();
    let mut v=Vault::new(dir.0.clone())?;
    let s=v.unlock(None,PASS)?;
    let mut a=sample();
    a.zone="America/New_York".into();
    a.date="2025-03-09".into();
    a.time="02:15".into();
    a.offset=-300;
    assert!(v.add(&s.token,a.clone()).is_err());
    a.date="2025-11-02".into();
    a.time="01:15".into();
    a.batch=Some(id()?);
    a.source=Some("CSV · Sample · 2".into());
    let mut b=a.clone();
    b.id=id()?;
    b.offset=-240;
    v.import_daily(&s.token,vec![a.clone(),b.clone()])?;
    let change=|action|DailyGroup{operation:id().unwrap(),reason:"Synthetic".into(),action};
    assert!(v.group_daily(&s.token,change(daily::GroupAction::Merge{
        primary:a.id.clone(),version:1,secondary:b.id.clone(),expected:1
    })).is_err());
    let mut row=b.clone();
    row.values[0]="125.00".into();
    let correct=Edit{row,operation:id()?,expected:1,action:"correct".into(),reason:"Synthetic".into()};
    let events=v.edit_daily(&s.token,correct)?;
    assert!(v.group_daily(&s.token,change(daily::GroupAction::Undo{batch:a.batch.clone().unwrap()})).is_err());
    let db=v.db(&s.token)?;
    let entries=read(db)?;
    assert_eq!(entries,vec![b,a]);
    assert_eq!(daily::list(db,&entries,None)?,events);
    Ok(())
}

mod scope_copy_tests;
