//! Optional W12 schema. The SQL below is a closed contract, never supplied by a backup.
use crate::{error_codes as ec, Result, Storage};
use rusqlite::Connection;
pub(crate) mod transfer;

const DDL: &str = r#"
CREATE TABLE weather_history_settings_v1(
 slot INTEGER PRIMARY KEY CHECK(slot=1),
 enabled INTEGER NOT NULL CHECK(enabled IN(0,1)),
 revision INTEGER NOT NULL CHECK(revision>=1),
 archive_kind INTEGER NOT NULL CHECK(archive_kind IN(0,1)),
 backup_manifest TEXT,
 CHECK((archive_kind=0 AND backup_manifest IS NULL) OR
 (archive_kind=1 AND backup_manifest IS NOT NULL AND length(CAST(backup_manifest AS BLOB)) BETWEEN 1 AND 131072))
) STRICT;
CREATE TABLE weather_history_v1(
 snapshot_id TEXT PRIMARY KEY CHECK(length(snapshot_id)=32 AND snapshot_id NOT GLOB '*[^a-f0-9]*'),
 provider_id TEXT NOT NULL, product_id TEXT NOT NULL CHECK(product_id='current'),
 basis INTEGER NOT NULL CHECK(basis IN(0,1)), city_id TEXT NOT NULL, zone TEXT NOT NULL, city_day TEXT NOT NULL,
 applicable_at_ms INTEGER NOT NULL CHECK(applicable_at_ms>0), source_at_ms INTEGER NOT NULL CHECK(source_at_ms>0),
 saved_at_ms INTEGER NOT NULL CHECK(saved_at_ms>0),
 source_key TEXT NOT NULL UNIQUE CHECK(length(source_key)=64 AND source_key NOT GLOB '*[^a-f0-9]*'),
 digest TEXT NOT NULL CHECK(length(digest)=64 AND digest NOT GLOB '*[^a-f0-9]*'),
 payload TEXT NOT NULL CHECK(length(CAST(payload AS BLOB)) BETWEEN 1 AND 8192),
 state INTEGER NOT NULL CHECK(state IN(0,1)), revision INTEGER NOT NULL CHECK(revision>=1)
) STRICT;
CREATE INDEX weather_history_page_v1 ON weather_history_v1(city_day DESC,applicable_at_ms DESC,snapshot_id DESC);
CREATE INDEX weather_history_source_v1 ON weather_history_v1(provider_id,city_id,basis,city_day,applicable_at_ms,snapshot_id);
CREATE TABLE weather_context_link_v1(
 link_id TEXT PRIMARY KEY CHECK(length(link_id)=32 AND link_id NOT GLOB '*[^a-f0-9]*'),
 snapshot_id TEXT NOT NULL REFERENCES weather_history_v1(snapshot_id) ON DELETE RESTRICT,
 record_kind TEXT NOT NULL CHECK(record_kind IN('measurement','sleep','activity')),
 record_id TEXT NOT NULL, expected_source_revision TEXT NOT NULL, record_day TEXT NOT NULL,
 state INTEGER NOT NULL CHECK(state IN(0,1)), revision INTEGER NOT NULL CHECK(revision>=1),
 created_at_ms INTEGER NOT NULL CHECK(created_at_ms>0), changed_at_ms INTEGER NOT NULL CHECK(changed_at_ms>=created_at_ms),
 changed_actor TEXT NOT NULL, reason_code TEXT NOT NULL,
 UNIQUE(snapshot_id,record_kind,record_id,expected_source_revision)
) STRICT;
CREATE INDEX weather_context_reverse_v1 ON weather_context_link_v1(record_kind,record_id,state);
CREATE TABLE weather_history_event_v1(
 seq INTEGER PRIMARY KEY CHECK(seq>0), op_id TEXT NOT NULL, event_index INTEGER NOT NULL CHECK(event_index>=0),
 op_event_count INTEGER NOT NULL CHECK(op_event_count BETWEEN 1 AND 17 AND event_index<op_event_count),
 object_kind TEXT NOT NULL CHECK(object_kind IN('settings','snapshot','link')),
 action_code TEXT NOT NULL CHECK(action_code IN('enable','disable','restoreDisable','save','void','revive','link','unlink')),
 object_id TEXT NOT NULL, before_revision INTEGER NOT NULL CHECK(before_revision>=0),
 after_revision INTEGER NOT NULL CHECK(after_revision=before_revision+1),
 happened_at_ms INTEGER NOT NULL CHECK(happened_at_ms>0), actor_ref TEXT NOT NULL, reason_code TEXT NOT NULL,
 UNIQUE(op_id,event_index)
) STRICT;
CREATE INDEX weather_history_audit_v1 ON weather_history_event_v1(object_kind,object_id,seq);
"#;

const BAD: &str = ec::RESTORE_SCHEMA_UNSUPPORTED;

pub(crate) fn layout(db: &Connection) -> Result<bool> {
    // Avoid rebuilding a reference schema on ordinary profiles without this domain.
    let scope = "SELECT 1 FROM sqlite_schema WHERE lower(name) GLOB 'weather_history_*'
       OR lower(name) GLOB 'weather_context_*' OR lower(tbl_name) GLOB 'weather_history_*'
       OR lower(tbl_name) GLOB 'weather_context_*'";
    if !db.prepare(scope).storage()?.exists([]).storage()? {
        return Ok(false);
    }
    if !(11..=15).contains(&crate::member_records::base_version(db)?) {
        return Err(BAD);
    }
    let reference = Connection::open_in_memory().storage()?;
    reference.execute_batch(DDL).storage()?;
    let reserved = |s: &str| {
        let lower = s.to_ascii_lowercase();
        lower.starts_with("weather_history_") || lower.starts_with("weather_context_")
    };
    let actual: Vec<_> = crate::schema_objects(db)?
        .into_iter()
        .filter(|(_, name, table, _)| reserved(name) || reserved(table))
        .collect();
    if actual != crate::schema_objects(&reference)? {
        return Err(BAD);
    }
    let count: i64 = db
        .query_row(
            "SELECT count(*) FROM weather_history_settings_v1",
            [],
            |r| r.get(0),
        )
        .storage()?;
    if count != 1 {
        return Err(BAD);
    }
    Ok(true)
}

pub(crate) fn create(tx: &rusqlite::Transaction<'_>) -> Result<()> {
    if layout(tx)? {
        return Err(BAD);
    }
    tx.execute_batch(DDL).storage()?;
    tx.execute(
        "INSERT INTO weather_history_settings_v1 VALUES(1,0,1,0,NULL)",
        [],
    )
    .storage()?;
    layout(tx)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn w12_optional_bundle_exact_layout_and_old_versions() {
        let path = std::env::temp_dir().join(format!("w12-layout-{}", crate::id().unwrap()));
        let pass = "W12 synthetic only!";
        let mut db = crate::open(&path, pass, true, false).unwrap();
        let version = |db: &Connection| {
            db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                .unwrap()
        };
        let before = version(&db);
        assert!(!layout(&db).unwrap());
        let tx = db.transaction().unwrap();
        create(&tx).unwrap();
        assert!(layout(&tx).unwrap());
        tx.rollback().unwrap();
        assert!(!layout(&db).unwrap());
        let tx = db.transaction().unwrap();
        create(&tx).unwrap();
        tx.commit().unwrap();
        assert_eq!(before, version(&db));
        drop(db);
        let db = crate::open(&path, pass, false, false).unwrap();
        assert!(layout(&db).unwrap());
        for bad in [
            "CREATE INDEX extra ON weather_history_v1(zone)",
            "CREATE TRIGGER surprise AFTER DELETE ON weather_history_v1 BEGIN SELECT 1; END",
            "DROP INDEX weather_history_page_v1",
            "ALTER TABLE weather_history_v1 ADD COLUMN unexpected TEXT",
            "DROP TABLE weather_context_link_v1",
            "PRAGMA user_version=10",
        ] {
            let tx = db.unchecked_transaction().unwrap();
            tx.execute_batch(bad).unwrap();
            assert!(layout(&tx).is_err(), "{bad}");
            tx.rollback().unwrap();
        }
        db.execute_batch("DROP TABLE weather_context_link_v1")
            .unwrap();
        drop(db);
        assert!(crate::open(&path, pass, false, true).is_err());
        std::fs::remove_file(path).unwrap();
    }
}
