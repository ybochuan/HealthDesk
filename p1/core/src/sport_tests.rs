//! SD01 regression: even a synthetic future layout may never be written by the old opener.
use super::*;

const PROPOSAL: &str = include_str!("../../../docs/sport/candidate.sql");

#[test]
fn sport_unrecognized_encrypted_layout_refuses_open_without_writes() -> Result<()> {
    let path = std::env::temp_dir().join(format!("healthdesk-sport-{}", id()?));
    let pass = "synthetic-sport-password";
    let mut db = open(&path, pass, true, false)?;
    let result = (|| {
        let raw = |db: &Connection| {
            db.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
                .storage()
        };
        assert_eq!(raw(&db)?, 11);
        let before = schema_objects(&db)?;
        {
            let tx = db
                .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
                .storage()?;
            tx.execute_batch(PROPOSAL).storage()?;
            tx.pragma_update(None, "user_version", 3211).storage()?;
            tx.execute("INSERT INTO sport_import_batch VALUES('batch',1,1,'FIT',zeroblob(32),'confirmed','missing',zeroblob(32))",[]).storage()?;
            assert!(tx.commit().is_err());
        }
        assert_eq!(raw(&db)?, 11);
        assert_eq!(schema_objects(&db)?, before);
        let tx = db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .storage()?;
        tx.execute_batch(PROPOSAL).storage()?;
        tx.pragma_update(None, "user_version", 3211).storage()?;
        tx.commit().storage()?;
        let expected = schema_objects(&db)?;
        drop(db);
        let original = fs::read(&path).storage()?;
        for readonly in [false, true] {
            assert_eq!(
                open(&path, pass, false, readonly).err(),
                Some(error_codes::RESTORE_SCHEMA_UNSUPPORTED)
            );
            assert_eq!(fs::read(&path).storage()?, original);
        }
        let check = encrypted_db(&path, pass, false, true)?;
        assert_eq!(raw(&check)?, 3211);
        assert_eq!(schema_objects(&check)?, expected);
        Ok(())
    })();
    discard_created(&path);
    result
}

#[test]
fn sport_legacy_migrations_and_incomplete_markers() -> Result<()> {
    let chain = [
        reports::MIGRATE,
        daily::SQL,
        follow::SQL,
        sleep::SQL,
        activity::SQL,
        routine::SQL,
        episode::SQL,
        encounter::SQL,
        medication::SQL,
        alerts::SQL,
    ];
    let fresh = || profile_schema(Connection::open_in_memory().storage()?, true, false);
    let current = fresh()?;
    for version in 1..=11 {
        let db = Connection::open_in_memory().storage()?;
        db.execute_batch(SCHEMA).storage()?;
        for migration in chain.iter().take(version - 1) {
            db.execute_batch(migration).storage()?;
        }
        let original = schema_objects(&db)?;
        let readonly = profile_schema(db, false, true)?;
        assert_eq!(schema_objects(&readonly)?, original);
        assert_eq!(member_records::base_version(&readonly)?, version as i64);
        let upgraded = profile_schema(readonly, false, false)?;
        same_layout(&upgraded, &current)?;
    }
    for ingest in [0, 400, 1200, 2800] {
        for flags in [0, 100, 200, 300] {
            for base in 11..=15 {
                let raw = base + flags + ingest;
                let db = fresh()?;
                db.pragma_update(None, "user_version", raw + 3200)
                    .storage()?;
                assert_eq!(
                    profile_schema(db, false, false).err(),
                    Some(error_codes::RESTORE_SCHEMA_UNSUPPORTED)
                );
                if flags + ingest != 0 {
                    let missing = fresh()?;
                    missing.pragma_update(None, "user_version", raw).storage()?;
                    assert!(profile_schema(missing, false, false).is_err());
                }
            }
        }
    }
    Ok(())
}

#[cfg(feature = "sport-workbench-candidate")]
#[path = "sport/real_boundary_tests.rs"]
mod real_boundary_tests;

#[cfg(feature = "sport-workbench-candidate")]
#[path = "sport/b4_layout_tests.rs"]
mod b4_layout_tests;
