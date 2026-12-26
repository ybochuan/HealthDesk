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
