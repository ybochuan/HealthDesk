use super::*;
use crate::p4_weather_history::{
    scope_v2::scope_copy::{fixture_domains, Checkpoint},
    transfer::RequestedScope,
};
use serde_json::{json, Value};

fn continue_copy(_: Checkpoint<'_>) -> Result<()> {
    Ok(())
}

fn scoped_payload(db: &Connection) -> Value {
    let raw: String = db
        .query_row(
            "SELECT payload FROM member_archive_scope_v2 WHERE slot=1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    serde_json::from_str(&raw).unwrap()
}
fn check_no_archive(a: &mut Accounts, backup: &str) -> Result<()> {
    let v = a.current()?;
    assert!(!v.path(backup, true)?.exists());
    let stage = v.root.join(".staging").join(backup).with_extension("copy");
    assert!(!stage.exists());
    Ok(())
}

#[test]
fn legacy_recovery_distinguishes_invalid_ciphertext_from_missing_or_scoped_archive() -> Result<()> {
    let dir = folder();
    let mut a = Accounts::new(dir.0.clone())?;
    let menu = a.authenticate("Synthetic archive classification", PASS, true)?;
    let member = a.enter(&menu.token, &menu.self_member_id)?;
    a.current()?.add(&member.token, sample())?;
    let normal = a.backup_member_with_receipt(&member.token, BK)?;
    let normal_path = a.current()?.path(&normal, true)?;
    let original = fs::read(&normal_path).storage()?;
    let damaged = id()?;
    let damaged_path = a.current()?.path(&damaged, true)?;
    let mut bytes = original.clone();
    bytes[0] ^= 255;
    fs::write(&damaged_path, &bytes).storage()?;
    let scope = RequestedScope::HealthOnly;
    let intent = a.prepare_scope_fixture(&member.token, scope)?;
    let scoped = intent.backup_id().to_owned();
    a.confirm_scope_fixture(intent, scope, BK, &continue_copy)?;
    let scoped_path = a.current()?.path(&scoped, true)?;
    let scoped_bytes = fs::read(&scoped_path).storage()?;
    let profile = a.current()?.path(&member.profile, false)?;
    let profile_bytes = fs::read(&profile).storage()?;
    let mut menu = a.leave(&member.token)?;
    let missing = id()?;
    for (archive, secret, error) in [
        (&missing, BK, error_codes::STORAGE_FAILED),
        (&damaged, BK, error_codes::INPUT_INVALID),
        (&normal, PASS, error_codes::INPUT_INVALID),
        (&scoped, BK, error_codes::RESTORE_SCHEMA_UNSUPPORTED),
    ] {
        assert_eq!(
            a.add_member(&menu.token, "Rejected restore", "restore", archive, secret).err(),
            Some(error)
        );
        menu = a.refresh(&menu.token)?;
        assert_eq!(menu.members.len(), 1);
        assert_eq!(fs::read(&normal_path).storage()?, original);
        assert_eq!(fs::read(&damaged_path).storage()?, bytes);
        assert_eq!(fs::read(&scoped_path).storage()?, scoped_bytes);
        assert_eq!(fs::read(&profile).storage()?, profile_bytes);
    }
    let restored = a.add_member(&menu.token, "Restored", "restore", &normal, BK)?;
    assert_eq!(restored.members.len(), 2);
    Ok(())
}

#[test]
fn w12_s3b3_ordinary_both_explicit_scopes_rebuild_real_core() -> Result<()> {
    let dir = folder();
    let mut a = Accounts::new(dir.0.clone())?;
    let menu = a.authenticate("S3B3 ordinary", PASS, true)?;
    let member = a.enter(&menu.token, &menu.self_member_id)?;
    let row = sample();
    a.current()?.add(&member.token, row.clone())?;
    let profile = a.current()?.path(&member.profile, false)?;
    let original = fs::read(&profile).storage()?;
    for scope in [RequestedScope::Full, RequestedScope::HealthOnly] {
        let intent = a.prepare_scope_fixture(&member.token, scope)?;
        let name = intent.backup_id().to_owned();
        let proof = a.confirm_scope_fixture(intent, scope, BK, &continue_copy)?;
        assert_eq!(name, proof.backup_id);
        let path = a.current()?.path(&name, true)?;
        proof.verify(&path, BK, &|| Ok(()))?;
        let db = encrypted_db(&path, BK, false, true)?;
        assert_eq!(read(&db)?, vec![row.clone()]);
        let meta = scoped_payload(&db);
        assert_eq!(meta["sourceAccount"], menu.account_id);
        assert_eq!(meta["sourceMember"], member.profile);
        assert_eq!(meta["backupId"], name);
        assert_eq!(
            meta["requestedScope"],
            serde_json::to_value(scope).storage()?
        );
        assert_eq!(meta["includedWeather"]["kind"], "noWeatherPresent");
        assert!(!crate::p4_weather_history::layout(&db)?);
        assert!(open(&path, BK, false, true).is_err()); // legacy not reinterpreted
        assert_eq!(fs::read(&profile).storage()?, original);
    }
    Ok(())
}

#[test]
fn w12_s3b3_full_and_health_only_rebuild_private_originals_reports_and_preserve_source(
) -> Result<()> {
    let dir = folder();
    let mut a = Accounts::new(dir.0.clone())?;
    let menu = a.authenticate("S3B3 family", PASS, true)?;
    let lot = id()?;
    let cabinet=serde_json::from_value(json!({
      "id":lot,"operation":id()?,"expected":0,"action":"create","reason":"",
      "lot":{"category":"medicine","name":"Synthetic shared cabinet","owner":"Family","batch":"B-1",
             "purchased":"2024-01-01","opened":"","expires":"2030-01-01","location":"Box","unit":"box","balance":"2.5"}
    })).storage()?;
    a.save_household_cabinet(&menu.token, cabinet, None)?;
    let member = a.enter(&menu.token, &menu.self_member_id)?;
    let sentinel = crate::h41_egress_tests::W12Sentinel::seed(&mut a, &member.token)?;
    let row = sample();
    a.current()?.add(&member.token, row.clone())?;
    let recovery = a.current()?.create_private(
        &member.token,
        CARD,
        PRIVATE_PASS,
        "Synthetic B3 private original",
    )?;
    let private_book = seed_private_evidence(a.current()?, &member.token, &recovery, &row.id)?;
    let pdf = include_bytes!("../../../../p0/fixtures/sample.pdf").to_vec();
    let report = a.current()?.import_pdf(
        &member.token,
        "scope-b3.pdf".into(),
        3,
        pdf.clone(),
        vec![],
        Default::default(),
    )?;
    let original_book = serde_json::to_value(a.read_household_cabinet(&member.token)?).storage()?;
    let old_backup = a.backup_member_with_receipt(&member.token, BK)?;
    let original_path = a.current()?.path(&old_backup, true)?;
    let original_backup_bytes = fs::read(&original_path).storage()?;
    let profile = a.current()?.path(&member.profile, false)?;
    let original = fs::read(&profile).storage()?;
    let (source_entries, source_private, source_core, source_snapshot, source_digest, source_link) = {
        let db = a.current()?.db(&member.token)?;
        let source_core = fixture_domains(db)?;
        let snapshot = db
            .query_row(
                "SELECT snapshot_id,digest FROM weather_history_v1",
                [],
                |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
            )
            .storage()?;
        let link = db
            .query_row("SELECT link_id FROM weather_context_link_v1", [], |r| {
                r.get::<_, String>(0)
            })
            .storage()?;
        (
            read(db)?,
            private_space::snapshot_any(db)?,
            source_core,
            snapshot.0,
            snapshot.1,
            link,
        )
    };
    for scope in [RequestedScope::Full, RequestedScope::HealthOnly] {
        let intent = a.prepare_scope_fixture(&member.token, scope)?;
        let proof = a.confirm_scope_fixture(intent, scope, BK, &continue_copy)?;
        let path = a.current()?.path(&proof.backup_id, true)?;
        proof.verify(&path, BK, &|| Ok(()))?;
        let db = encrypted_db(&path, BK, false, true)?;
        assert_eq!(read(&db)?, source_entries);
        assert!(private_space::snapshot_any(&db)? == source_private);
        let copied_pdf: Vec<u8> = db
            .query_row("SELECT pdf FROM reports WHERE id=?", [&report.id], |r| {
                r.get(0)
            })
            .storage()?;
        assert_eq!(copied_pdf, pdf);
        let meta = scoped_payload(&db);
        for (name, digest) in source_core
            .iter()
            .filter(|(name, _)| !name.starts_with("weather_"))
        {
            assert_eq!(
                meta["coreDomains"][name],
                serde_json::to_value(digest).storage()?
            );
        }
        assert_eq!(
            meta["requestedScope"],
            serde_json::to_value(scope).storage()?
        );
        let snap_count: i64 = db
            .query_row("SELECT count(*) FROM weather_history_v1", [], |r| r.get(0))
            .storage()?;
        let link_count: i64 = db
            .query_row("SELECT count(*) FROM weather_context_link_v1", [], |r| {
                r.get(0)
            })
            .storage()?;
        let event_count: i64 = db
            .query_row("SELECT count(*) FROM weather_history_event_v1", [], |r| {
                r.get(0)
            })
            .storage()?;
        if scope == RequestedScope::Full {
            assert_eq!(meta["includedWeather"]["kind"], "complete");
            assert_eq!((snap_count, link_count), (1, 1));
            assert!(event_count > 0);
        } else {
            assert_eq!(meta["includedWeather"]["kind"], "omittedByExplicitScope");
            assert_eq!((snap_count, link_count, event_count), (0, 0, 0));
            let settings: (i64, i64, i64) = db
                .query_row(
                    "SELECT enabled,revision,archive_kind FROM weather_history_settings_v1",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .storage()?;
            assert_eq!(settings, (0, 1, 1));
            let raw = serde_json::to_string(&meta).storage()?;
            for marker in [&source_snapshot, &source_digest, &source_link] {
                assert!(!raw.contains(marker));
            }
            for marker in [
                "healthdesk-owned-fixture",
                "temperatureC",
                "weatherDomains",
                "weatherDigest",
            ] {
                assert!(!raw.contains(marker));
            }
        }
        // Authenticated member data includes account-level links but not the cabinet inventory itself.
        assert!(
            db.prepare("SELECT 1 FROM sqlite_schema WHERE name LIKE 'shared_cabinet%'")
                .storage()?
                .exists([])
                .storage()?
                == false
        );
        assert_eq!(
            serde_json::to_value(a.read_household_cabinet(&member.token)?).storage()?,
            original_book
        );
        assert_eq!(fs::read(&profile).storage()?, original);
        assert_eq!(fs::read(&original_path).storage()?, original_backup_bytes);
        sentinel.absent_from(&fs::read(&path).storage()?); // encrypted bytes, never a plaintext sidecar
    }
    check_private_evidence(a.current()?, &member.token, &recovery, &private_book)?;
    Ok(())
}

#[test]
fn w12_s3b3_wrong_scope_stale_source_and_member_revocation_never_publish() -> Result<()> {
    let dir = folder();
    let barrier = AccessBarrier::new();
    let mut a = Accounts::new_with_barrier(dir.0.clone(), barrier.clone())?;
    let menu = a.authenticate("S3B3 scoped rejects", PASS, true)?;
    let member = a.enter(&menu.token, &menu.self_member_id)?;
    a.current()?.add(&member.token, sample())?;
    let intent = a.prepare_scope_fixture(&member.token, RequestedScope::HealthOnly)?;
    let name = intent.backup_id().to_owned();
    assert!(a
        .confirm_scope_fixture(intent, RequestedScope::Full, BK, &continue_copy)
        .is_err());
    check_no_archive(&mut a, &name)?;
    let intent = a.prepare_scope_fixture(&member.token, RequestedScope::Full)?;
    let name = intent.backup_id().to_owned();
    a.current()?.add(&member.token, sample())?;
    assert!(a
        .confirm_scope_fixture(intent, RequestedScope::Full, BK, &continue_copy)
        .is_err());
    check_no_archive(&mut a, &name)?;
    let intent = a.prepare_scope_fixture(&member.token, RequestedScope::HealthOnly)?;
    let name = intent.backup_id().to_owned();
    barrier.invalidate();
    assert!(a
        .confirm_scope_fixture(intent, RequestedScope::HealthOnly, BK, &continue_copy)
        .is_err());
    // Guard invalidation can lock the Accounts session; raw owned fixture paths
    // are inspected only in the tests rather than calling a stale token.
    assert!(!dir.0.exists() || !find_fixture_backup(&dir.0, &name));
    Ok(())
}

fn find_fixture_backup(root: &Path, name: &str) -> bool {
    fs::read_dir(root).into_iter().flatten().flatten().any(|p| {
        if p.file_type().is_ok_and(|t| t.is_dir()) {
            find_fixture_backup(&p.path(), name)
        } else {
            p.path().file_stem().and_then(|n| n.to_str()) == Some(name)
        }
    })
}

#[test]
fn w12_s3b3_proof_rejects_identical_ciphertext_outside_its_owned_paths() -> Result<()> {
    let dir = folder();
    let mut a = Accounts::new(dir.0.clone())?;
    let menu = a.authenticate("S3B3 proof path", PASS, true)?;
    let member = a.enter(&menu.token, &menu.self_member_id)?;
    a.current()?.add(&member.token, sample())?;
    let selection = a.prepare_scope_fixture(&member.token, RequestedScope::Full)?;
    let proof = a.confirm_scope_fixture(selection, RequestedScope::Full, BK, &continue_copy)?;
    let path = a.current()?.path(&proof.backup_id, true)?;
    let clone = dir.0.join(format!("{}.hdb", proof.backup_id));
    fs::copy(&path, &clone).storage()?;
    assert_eq!(fs::read(&path).storage()?, fs::read(&clone).storage()?);
    assert!(
        proof.verify(&clone, BK, &|| Ok(())).is_err(),
        "same bytes at an unowned target path must not reuse stage proof"
    );
    proof.verify(&path, BK, &|| Ok(()))?;
    Ok(())
}

#[test]
fn w12_s3b3_actual_staged_cipher_and_header_tamper_cannot_publish() -> Result<()> {
    use std::io::{Read, Seek, SeekFrom, Write};
    let dir = folder();
    let mut a = Accounts::new(dir.0.clone())?;
    let menu = a.authenticate("S3B3 tamper stage", PASS, true)?;
    let member = a.enter(&menu.token, &menu.self_member_id)?;
    crate::h41_egress_tests::W12Sentinel::seed(&mut a, &member.token)?;
    let old = a.backup_member_with_receipt(&member.token, BK)?;
    let root = a.current()?.root.clone();
    let source = a.current()?.path(&member.profile, false)?;
    let original = fs::read(&source).storage()?;
    let old_path = a.current()?.path(&old, true)?;
    let old_bytes = fs::read(&old_path).storage()?;
    for mutate_header in [true, false] {
        let selection = a.prepare_scope_fixture(&member.token, RequestedScope::HealthOnly)?;
        let name = selection.backup_id().to_owned();
        let saw = std::cell::Cell::new(false);
        let result = a.confirm_scope_fixture(selection, RequestedScope::HealthOnly, BK, &|phase| {
            match phase {
                Checkpoint::Verified(path) if mutate_header => {
                    let db = encrypted_db(path, BK, false, false)?;
                    db.execute(
                        "UPDATE member_archive_scope_v2 SET digest=? WHERE slot=1",
                        ["f".repeat(64)],
                    )
                    .storage()?;
                    saw.set(true);
                }
                Checkpoint::Ready(path) if !mutate_header => {
                    let mut file = fs::OpenOptions::new()
                        .read(true)
                        .write(true)
                        .open(path)
                        .storage()?;
                    file.seek(SeekFrom::Start(128)).storage()?;
                    let mut byte = [0];
                    file.read_exact(&mut byte).storage()?;
                    file.seek(SeekFrom::Start(128)).storage()?;
                    file.write_all(&[byte[0] ^ 0x80]).storage()?;
                    file.sync_all().storage()?;
                    saw.set(true);
                }
                _ => {}
            }
            Ok(())
        });
        assert!(saw.get());
        assert!(result.is_err());
        check_no_archive(&mut a, &name)?;
        assert_eq!(fs::read(&source).storage()?, original);
        assert_eq!(fs::read(&old_path).storage()?, old_bytes);
        assert!(root.join("backups").exists());
    }
    // A destination that already exists (created by the synthetic adversary)
    // must not be deleted or overwritten, even after a valid staged copy.
    let selection = a.prepare_scope_fixture(&member.token, RequestedScope::HealthOnly)?;
    let name = selection.backup_id().to_owned();
    let existing = a.current()?.path(&name, true)?;
    let marker = b"preexisting-synthetic-bytes";
    fs::write(&existing, marker).storage()?;
    assert!(a
        .confirm_scope_fixture(selection, RequestedScope::HealthOnly, BK, &continue_copy)
        .is_err());
    assert_eq!(fs::read(&existing).storage()?, marker);
    assert!(!root
        .join(".staging")
        .join(&name)
        .with_extension("copy")
        .exists());
    assert_eq!(fs::read(&source).storage()?, original);
    assert_eq!(fs::read(&old_path).storage()?, old_bytes);
    Ok(())
}

#[test]
fn w12_s3b3_sqlcipher_disk_full_real_page_quota_leaves_no_target() -> Result<()> {
    let dir = folder();
    let mut a = Accounts::new(dir.0.clone())?;
    let menu = a.authenticate("S3B3 disk limit", PASS, true)?;
    let member = a.enter(&menu.token, &menu.self_member_id)?;
    crate::h41_egress_tests::W12Sentinel::seed(&mut a, &member.token)?;
    let pdf = include_bytes!("../../../../p0/fixtures/sample.pdf").to_vec();
    a.current()?.import_pdf(
        &member.token,
        "scope-full.pdf".into(),
        3,
        pdf,
        vec![],
        Default::default(),
    )?;
    let source = a.current()?.path(&member.profile, false)?;
    let original = fs::read(&source).storage()?;
    let selection = a.prepare_scope_fixture(&member.token, RequestedScope::HealthOnly)?;
    let name = selection.backup_id().to_owned();
    let set = std::cell::Cell::new(false);
    let reaching_writing = std::cell::Cell::new(false);
    let result = a.confirm_scope_fixture(selection, RequestedScope::HealthOnly, BK, &|phase| {
        if let Checkpoint::Destination(db) = phase {
            let pages: i64 = db
                .query_row("PRAGMA page_count", [], |r| r.get(0))
                .storage()?;
            let actual: i64 = db
                .pragma_update_and_check(None, "max_page_count", pages, |r| r.get(0))
                .storage()?;
            assert_eq!(actual, pages);
            set.set(true);
        } else if matches!(phase, Checkpoint::Writing) {
            reaching_writing.set(true);
        }
        Ok(())
    });
    assert!(set.get() && !reaching_writing.get());
    assert_eq!(result.err(), Some(error_codes::STORAGE_FAILED));
    check_no_archive(&mut a, &name)?;
    assert_eq!(fs::read(&source).storage()?, original);
    // Same actual source without page limit must succeed.
    let retry = a.prepare_scope_fixture(&member.token, RequestedScope::HealthOnly)?;
    let proof = a.confirm_scope_fixture(retry, RequestedScope::HealthOnly, BK, &continue_copy)?;
    proof.verify(&a.current()?.path(&proof.backup_id, true)?, BK, &|| Ok(()))?;
    assert_eq!(fs::read(&source).storage()?, original);
    Ok(())
}

#[test]
fn w12_s3b3_actual_inflight_revocation_before_owned_stage_publish() -> Result<()> {
    for phase in ["writing", "verified", "ready"] {
        let dir = folder();
        let barrier = AccessBarrier::new();
        let mut a = Accounts::new_with_barrier(dir.0.clone(), barrier.clone())?;
        let menu = a.authenticate("S3B3 inflight revoke", PASS, true)?;
        let member = a.enter(&menu.token, &menu.self_member_id)?;
        crate::h41_egress_tests::W12Sentinel::seed(&mut a, &member.token)?;
        let root = a.current()?.root.clone();
        let profile = a.current()?.path(&member.profile, false)?;
        let original = fs::read(&profile).storage()?;
        let selection = a.prepare_scope_fixture(&member.token, RequestedScope::HealthOnly)?;
        let name = selection.backup_id().to_owned();
        let saw = std::cell::Cell::new(false);
        let result = a.confirm_scope_fixture(selection, RequestedScope::HealthOnly, BK, &|state| {
            if matches!(
                (phase, state),
                ("writing", Checkpoint::Writing)
                    | ("verified", Checkpoint::Verified(_))
                    | ("ready", Checkpoint::Ready(_))
            ) {
                saw.set(true);
                barrier.invalidate();
            }
            Ok(())
        });
        assert!(saw.get());
        assert_eq!(result.err(), Some(error_codes::SESSION_LOCKED));
        assert!(!root.join("backups").join(format!("{name}.hdb")).exists());
        assert!(!root.join(".staging").join(format!("{name}.copy")).exists());
        assert_eq!(fs::read(&profile).storage()?, original);
    }
    Ok(())
}

// Independent native child process exits without Rust Drop at one of three
// verified test-only copy phases; real OS handle release / later staging cleanup.
#[test]
fn w12_s3b3_interruption_worker() -> Result<()> {
    let Some(root) = std::env::var_os("HD_S3B3_COPY_ROOT") else {
        return Ok(());
    };
    assert_eq!(
        std::thread::current().name(),
        Some("tests::scope_copy_tests::w12_s3b3_interruption_worker")
    );
    let wanted = std::env::var("HD_S3B3_COPY_PHASE").map_err(|_| error_codes::INPUT_INVALID)?;
    let mut a = Accounts::new(root.into())?;
    let menu = a.authenticate("S3B3 crash fixture", PASS, false)?;
    let member = a.enter(&menu.token, &menu.self_member_id)?;
    let selection = a.prepare_scope_fixture(&member.token, RequestedScope::HealthOnly)?;
    a.confirm_scope_fixture(selection, RequestedScope::HealthOnly, BK, &|state| {
        if matches!(
            (wanted.as_str(), state),
            ("writing", Checkpoint::Writing)
                | ("verified", Checkpoint::Verified(_))
                | ("ready", Checkpoint::Ready(_))
        ) {
            std::process::exit(89);
        }
        Ok(())
    })?;
    panic!("expected interruption");
}

#[test]
fn w12_s3b3_three_process_interruptions_only_discard_owned_partial_archives() -> Result<()> {
    let dir = folder();
    let mut a = Accounts::new(dir.0.clone())?;
    let menu = a.authenticate("S3B3 crash fixture", PASS, true)?;
    let member = a.enter(&menu.token, &menu.self_member_id)?;
    crate::h41_egress_tests::W12Sentinel::seed(&mut a, &member.token)?;
    let row = sample();
    a.current()?.add(&member.token, row)?;
    let old = a.backup_member_with_receipt(&member.token, BK)?;
    let root = a.current()?.root.clone();
    let profile = a.current()?.path(&member.profile, false)?;
    let old_path = a.current()?.path(&old, true)?;
    a.logout();
    let original = fs::read(&profile).storage()?;
    let old_bytes = fs::read(&old_path).storage()?;
    for phase in ["writing", "verified", "ready"] {
        let status = std::process::Command::new(std::env::current_exe().storage()?)
            .args([
                "--exact",
                "tests::scope_copy_tests::w12_s3b3_interruption_worker",
                "--nocapture",
            ])
            .env("HD_S3B3_COPY_ROOT", &dir.0)
            .env("HD_S3B3_COPY_PHASE", phase)
            .output()
            .storage()?;
        assert_eq!(
            status.status.code(),
            Some(89),
            "phase {phase}: {}",
            String::from_utf8_lossy(&status.stderr)
        );
        let stages: Vec<_> = fs::read_dir(root.join(".staging"))
            .storage()?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|v| v.to_str()) == Some("copy"))
            .collect();
        assert_eq!(stages.len(), 1);
        let name = stages[0].file_stem().unwrap().to_str().unwrap();
        assert!(!root.join("backups").join(format!("{name}.hdb")).exists());
        let bytes = fs::read(&stages[0]).storage()?;
        assert!(!bytes.starts_with(b"SQLite format"));
        assert!(!bytes
            .windows(b"SYNTHETIC-ONLY".len())
            .any(|w| w == b"SYNTHETIC-ONLY"));
        assert!(a.authenticate("S3B3 crash fixture", BK, false).is_err());
        assert!(stages[0].exists());
        let _menu = a.authenticate("S3B3 crash fixture", PASS, false)?;
        assert_eq!(a.current()?.catalog()?.backups, vec![old.clone()]);
        assert!(!stages[0].exists());
        a.logout();
        assert_eq!(fs::read(&profile).storage()?, original);
        assert_eq!(fs::read(&old_path).storage()?, old_bytes);
    }
    Ok(())
}

#[test]
fn s3c_member_explicit_health_only_restore_keeps_original_and_rejects_full() -> Result<()> {
    use crate::p4_weather_history::scope_v2::RestoreMode::*;
    let dir = folder();
    let mut a = Accounts::new(dir.0.clone())?;
    let m = a.authenticate("Scoped owner", PASS, true)?;
    let session = a.enter(&m.token, &m.self_member_id)?;
    let _marker = crate::h41_egress_tests::W12Sentinel::seed(&mut a, &session.token)?;
    let row = sample();
    a.current()?.add(&session.token, row.clone())?;
    let rows = read(a.current()?.db(&session.token)?)?;
    let selection = a.prepare_scope_fixture(&session.token, RequestedScope::HealthOnly)?;
    let proof =
        a.confirm_scope_fixture(selection, RequestedScope::HealthOnly, BK, &continue_copy)?;
    let path = a.current()?.path(&proof.backup_id, true)?;
    let bytes = fs::read(&path).storage()?;
    let menu = a.leave(&session.token)?;
    assert!(a
        .restore_scoped_member(&menu.token, "Wrong", &proof, BK, Full)
        .is_err());
    let restored =
        a.restore_scoped_member(&menu.token, "Restored", &proof, BK, HealthOnlyRestore)?;
    let target = restored
        .members
        .iter()
        .find(|m| m.id != menu.self_member_id)
        .unwrap();
    let target = a.enter(&restored.token, &target.id)?;
    let db = a.current()?.db(&target.token)?;
    assert_eq!(read(db)?, rows);
    assert!(!crate::p4_weather_history::layout(db)?);
    assert_eq!(bytes, fs::read(path).storage()?);
    Ok(())
}
#[test]
fn s3c_family_mixed_scope_no_silent_fallback_and_isolated_members() -> Result<()> {
    use crate::p4_weather_history::scope_v2::RestoreMode::*;
    let dir = folder();
    let mut a = Accounts::new(dir.0.clone())?;
    let m = a.authenticate("Scoped family", PASS, true)?;
    let mut m = a.add_member(&m.token, "Other", "child", "", "")?;
    let me = m.self_member_id.clone();
    let other = m.members.iter().find(|r| r.id != me).unwrap().id.clone();
    let mut expected = vec![];
    for id in [&me, &other] {
        let s = a.enter(&m.token, id)?;
        let _marker = if id == &me {
            crate::h41_egress_tests::W12Sentinel::seed(&mut a, &s.token)?
        } else {
            crate::h41_egress_tests::W12Sentinel::seed_configured(&mut a, &s.token)?
        };
        a.current()?.add(&s.token, sample())?;
        expected.push(read(a.current()?.db(&s.token)?)?);
        m = a.leave(&s.token)?;
    }
    let pack = a.backup_scoped_family(
        &m.token,
        vec![
            (me.clone(), RequestedScope::Full),
            (other.clone(), RequestedScope::HealthOnly),
        ],
        BK,
    )?;
    let preview = a.preview_family_backup(&m.token, &pack, BK)?;
    let run = |a: &mut Accounts, mode| {
        a.restore_scoped_family(
            &m.token,
            &pack,
            BK,
            "Scoped target",
            "Separate synthetic pass!",
            &preview.digest,
            vec![(me.clone(), Full), (other.clone(), mode)],
        )
    };
    assert!(run(&mut a, Full).is_err());
    let receipt = run(&mut a, HealthOnlyRestore)?;
    let mut target = a.authenticate("Scoped target", "Separate synthetic pass!", false)?;
    assert_ne!(target.account_id, m.account_id);
    for (i, src) in [me, other].iter().enumerate() {
        let id = &receipt
            .members
            .iter()
            .find(|r| r.source_member_id == *src)
            .unwrap()
            .target_member_id;
        assert_ne!(src, id);
        let s = a.enter(&target.token, id)?;
        let db = a.current()?.db(&s.token)?;
        assert_eq!(read(db)?, expected[i]);
        assert_eq!(crate::p4_weather_history::layout(db)?, i == 0);
        target = a.leave(&s.token)?;
    }
    Ok(())
}
#[test]
fn s3c_durable_receipt_full_archive_can_explicitly_restore_health_after_relogin() -> Result<()> {
    use crate::p4_weather_history::scope_v2::RestoreMode::*;
    let dir = folder();
    let mut a = Accounts::new(dir.0.clone())?;
    let m = a.authenticate("Durable owner", PASS, true)?;
    let s = a.enter(&m.token, &m.self_member_id)?;
    let _marker = crate::h41_egress_tests::W12Sentinel::seed(&mut a, &s.token)?;
    let rows = read(a.current()?.db(&s.token)?)?;
    let selection = a.prepare_scope_fixture(&s.token, RequestedScope::Full)?;
    let backup = a.publish_scoped_member(selection, RequestedScope::Full, BK)?;
    drop(a);
    let mut a = Accounts::new(dir.0.clone())?;
    let m = a.authenticate("Durable owner", PASS, false)?;
    assert!(a
        .restore_member_receipt(&m.token, "Bad", &backup, PASS, HealthOnlyRestore)
        .is_err());
    let m = a.restore_member_receipt(&m.token, "New", &backup, BK, HealthOnlyRestore)?;
    let tgt = m.members.iter().find(|m| m.id != s.profile).unwrap();
    let t = a.enter(&m.token, &tgt.id)?;
    let db = a.current()?.db(&t.token)?;
    assert_eq!(read(db)?, rows);
    assert!(!crate::p4_weather_history::layout(db)?);
    Ok(())
}
