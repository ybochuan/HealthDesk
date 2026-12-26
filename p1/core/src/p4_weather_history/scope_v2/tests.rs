use super::*;
use crate::p4_weather_history::transfer::{self, CopyIntent, RequestedScope};
use rusqlite::params;
use serde_json::json;

const PASS: &str = "Scope metadata fixture!";
const ARCHIVE_PASS: &str = "Separate encrypted archive!";
const CORE_MARKER: &str = "synthetic-core-note";
struct Scratch(std::path::PathBuf);
impl Scratch {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!("w12-b2-meta-{}", crate::id().unwrap()));
        std::fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn path(&self, name: &str) -> std::path::PathBuf {
        self.0.join(name)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn gate() -> Result<()> {
    Ok(())
}

fn core(path: &std::path::Path) -> Connection {
    let mut db = crate::open(path, PASS, true, false).unwrap();
    let entry: crate::Entry = serde_json::from_value(json!({
        "id":crate::id().unwrap(),"kind":"weight","date":"2026-12-24","time":"08:00",
        "zone":"Asia/Shanghai","offset":480,"values":["61.20"],"context":"","note":CORE_MARKER
    }))
    .unwrap();
    crate::write(&mut db, &[entry]).unwrap();
    db
}

fn input(scope: RequestedScope, source: SourceWeather) -> FixtureInput {
    FixtureInput {
        account: crate::id().unwrap(),
        member: crate::id().unwrap(),
        backup: crate::id().unwrap(),
        family: false,
        created_ms: 1798041609000,
        scope,
        source,
    }
}

fn seal_db(db: &mut Connection, evidence: &CoreEvidence, input: FixtureInput) {
    let tx = db.transaction().unwrap();
    seal_fixture(&tx, evidence, input, &gate).unwrap();
    tx.commit().unwrap();
}
fn raw(db: &Connection) -> String {
    db.query_row(
        "SELECT payload FROM main.member_archive_scope_v2 WHERE slot=1",
        [],
        |r| r.get(0),
    )
    .unwrap()
}
fn replace_raw(db: &Connection, raw: &str, update_pointer: bool) {
    let digest = manifest_hash(raw);
    db.execute(
        "UPDATE main.member_archive_scope_v2 SET payload=?,digest=? WHERE slot=1",
        params![raw, digest],
    )
    .unwrap();
    if update_pointer {
        db.execute(
            "UPDATE main.weather_history_settings_v1 SET backup_manifest=? WHERE slot=1",
            [pointer(&digest).unwrap()],
        )
        .unwrap();
    }
}
fn assert_encrypted(path: &std::path::Path, marker: &str) {
    let bytes = std::fs::read(path).unwrap();
    assert!(!bytes.starts_with(b"SQLite format 3\0"));
    for needle in [
        b"member_archive_scope_v2".as_slice(),
        marker.as_bytes(),
        CORE_MARKER.as_bytes(),
    ] {
        assert!(!bytes.windows(needle.len()).any(|w| w == needle));
    }
}

#[test]
fn w12_s3b2_scope_header_no_weather_explicit_full_and_health_only() {
    let scratch = Scratch::new();
    for scope in [RequestedScope::Full, RequestedScope::HealthOnly] {
        let path = scratch.path(&format!("ordinary-{:?}.hdb", scope));
        let mut db = core(&path);
        let intent = input(scope, SourceWeather::NoWeatherPresent);
        let evidence = CoreEvidence::capture_fixture(&db, &intent, &gate).unwrap();
        seal_db(&mut db, &evidence, intent);
        let m = read_metadata(&db, &evidence, &gate).unwrap();
        assert_eq!(m.requested_scope, scope);
        assert_eq!(m.included_weather, IncludedWeather::NoWeatherPresent);
        let marker = m.source_member.clone();
        drop(db);
        assert_encrypted(&path, &marker);
        let reopened = crate::encrypted_db(&path, PASS, false, true).unwrap();
        assert_eq!(read_metadata(&reopened, &evidence, &gate).unwrap(), m);
        assert!(!super::super::layout(&reopened).unwrap());
        assert_eq!(crate::read(&reopened).unwrap().len(), 1);
        // Same bytes cannot be accepted by any unchanged v1/live route.
        assert_eq!(crate::open(&path, PASS, false, true).err(), Some(BAD));
        assert_eq!(crate::open(&path, PASS, false, false).err(), Some(BAD));
        assert!(transfer::verify_backup(&reopened, &m.backup_id, None, &gate).is_err());
    }
}

fn source_full(scratch: &Scratch) -> (std::path::PathBuf, String, Vec<u8>) {
    let mut a = crate::Accounts::new(scratch.path("owned-full-source")).unwrap();
    let menu = a
        .authenticate("V2 synthetic full source", PASS, true)
        .unwrap();
    let token = a.enter(&menu.token, &menu.self_member_id).unwrap().token;
    crate::h41_egress_tests::W12Sentinel::seed(&mut a, &token).unwrap();
    let backup = a.backup_member_with_receipt(&token, ARCHIVE_PASS).unwrap();
    let path = a.current().unwrap().path(&backup, true).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    drop(a);
    (path, backup, bytes)
}

#[test]
fn w12_s3b2_scope_omission_contains_no_source_weather_and_full_fixture_stays() {
    let scratch = Scratch::new();
    let (source_path, source_id, source_bytes) = source_full(&scratch);
    let source = crate::open(&source_path, ARCHIVE_PASS, false, true).unwrap();
    transfer::verify_backup(&source, &source_id, None, &gate).unwrap();
    let source_snapshot: String = source
        .query_row("SELECT snapshot_id FROM weather_history_v1", [], |r| {
            r.get(0)
        })
        .unwrap();
    let source_digest: String = source
        .query_row("SELECT digest FROM weather_history_v1", [], |r| r.get(0))
        .unwrap();
    // This is a fresh synthetic metadata target, NOT an implemented partial
    // core copy of the Full source; no permission or source facts are inferred.
    let path = scratch.path("empty-skeleton.hdb");
    let mut db = core(&path);
    let intent = input(RequestedScope::HealthOnly, SourceWeather::CompleteHistory);
    let evidence = CoreEvidence::capture_fixture(&db, &intent, &gate).unwrap();
    let tx = db.transaction().unwrap();
    super::super::create(&tx).unwrap();
    seal_fixture(&tx, &evidence, intent, &gate).unwrap();
    tx.commit().unwrap();
    let m = read_metadata(&db, &evidence, &gate).unwrap();
    assert_eq!(m.requested_scope, RequestedScope::HealthOnly);
    assert_eq!(
        m.included_weather,
        IncludedWeather::OmittedByExplicitScope {
            reason: OmissionReason::ExplicitHealthOnly
        }
    );
    let raw = raw(&db);
    for marker in [
        source_snapshot.as_str(),
        source_digest.as_str(),
        "healthdesk-owned-fixture",
        "temperatureC",
        "humidityPct",
        "sourceAtMs",
        "weatherDomains",
        "weatherDigest",
    ] {
        assert!(
            !raw.contains(marker),
            "{marker} must not enter omission metadata"
        );
    }
    let (enabled,revision,kind,count,links,events):(i64,i64,i64,i64,i64,i64)=db.query_row(
        "SELECT enabled,revision,archive_kind,(SELECT count(*) FROM weather_history_v1),
         (SELECT count(*) FROM weather_context_link_v1),(SELECT count(*) FROM weather_history_event_v1)
         FROM weather_history_settings_v1 WHERE slot=1",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?))).unwrap();
    assert_eq!(
        (enabled, revision, kind, count, links, events),
        (0, 1, 1, 0, 0, 0)
    );
    assert_eq!(std::fs::read(&source_path).unwrap(), source_bytes);
    {
        let tx = db.transaction().unwrap();
        assert_eq!(read_metadata(&tx, &evidence, &gate).unwrap(), m);
        let forged = raw.replacen(
            "\"reason\":\"explicitHealthOnly\"",
            "\"reason\":\"explicitHealthOnly\",\"weatherDigest\":\"forbidden\"",
            1,
        );
        assert_ne!(forged, raw);
        replace_raw(&tx, &forged, true);
        assert!(read_metadata(&tx, &evidence, &gate).is_err());
        tx.rollback().unwrap();
    }
    drop(db);
    assert_encrypted(&path, &m.source_member);
    let reader = crate::encrypted_db(&path, PASS, false, true).unwrap();
    assert_eq!(read_metadata(&reader, &evidence, &gate).unwrap(), m);
    assert_eq!(crate::read(&reader).unwrap().len(), 1);
    assert_eq!(std::fs::read(&source_path).unwrap(), source_bytes);
}

#[test]
fn w12_s3b2_scope_complete_binds_actual_w12_domain_and_pointer_but_not_authority() {
    let scratch = Scratch::new();
    let (old_path, old_id, old_bytes) = source_full(&scratch);
    let old = crate::open(&old_path, ARCHIVE_PASS, false, true).unwrap();
    let target = crate::id().unwrap();
    let actor = crate::id().unwrap();
    let path = scratch.path("complete-fixture.hdb");
    // Real pre-existing full restoration into a brand new synthetic archive
    // fixture; the new metadata helper is not part of that legacy copier.
    let intent = CopyIntent::Restore {
        scope: RequestedScope::Full,
        backup: &old_id,
        family_source: None,
        target: &target,
        actor: &actor,
    };
    assert!(
        crate::copy_verified_with_policy(&old, &path, PASS, true, false, Some(intent), gate)
            .unwrap()
            .is_some()
    );
    let mut db = crate::open(&path, PASS, false, false).unwrap();
    let wrong_intent = input(RequestedScope::HealthOnly, SourceWeather::CompleteHistory);
    let wrong_evidence = CoreEvidence::capture_fixture(&db, &wrong_intent, &gate).unwrap();
    let complete_intent = input(RequestedScope::Full, SourceWeather::CompleteHistory);
    let evidence = CoreEvidence::capture_fixture(&db, &complete_intent, &gate).unwrap();
    {
        let tx = db.transaction().unwrap();
        assert!(seal_fixture(&tx, &wrong_evidence, wrong_intent, &gate).is_err());
        assert!(!main_reserved(&tx).unwrap());
        tx.rollback().unwrap();
    }
    seal_db(&mut db, &evidence, complete_intent);
    let manifest = read_metadata(&db, &evidence, &gate).unwrap();
    let IncludedWeather::Complete {
        weather_domains, ..
    } = &manifest.included_weather
    else {
        panic!("expected complete fixture")
    };
    assert_eq!(weather_domains.len(), 4);
    assert_eq!(weather_domains["weather_history_v1"].0, 1);
    assert_eq!(weather_domains["weather_context_link_v1"].0, 1);
    let original_raw = raw(&db);
    let original_pointer: String = db
        .query_row(
            "SELECT backup_manifest FROM weather_history_settings_v1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let tx = db.transaction().unwrap();
    assert_eq!(read_metadata(&tx, &evidence, &gate).unwrap(), manifest);
    tx.execute(
        "UPDATE weather_history_settings_v1 SET backup_manifest=?",
        [pointer(&"f".repeat(64)).unwrap()],
    )
    .unwrap();
    assert!(read_metadata(&tx, &evidence, &gate).is_err());
    tx.execute(
        "UPDATE weather_history_settings_v1 SET backup_manifest=?",
        [original_pointer],
    )
    .unwrap();
    // Recompute scope header and pointer with a self-reported wrong scope.
    let mut forged = manifest.clone();
    forged.requested_scope = RequestedScope::HealthOnly;
    replace_raw(&tx, &serde_json::to_string(&forged).unwrap(), true);
    assert!(read_metadata(&tx, &evidence, &gate).is_err());
    tx.rollback().unwrap();
    assert_eq!(raw(&db), original_raw);
    assert_eq!(std::fs::read(&old_path).unwrap(), old_bytes);
}

#[test]
fn w12_s3b2_scope_header_schema_canonical_digest_and_core_binding_fail_closed() {
    assert_eq!(
        manifest_hash("{}"),
        "9f24a242cafda2d4ec18a0b141ca0b9a0a00e54f9d5a18d3eee16ffd2c6dec4f"
    );
    let scratch = Scratch::new();
    let path = scratch.path("tamper-metadata.hdb");
    let mut db = core(&path);
    let intent = input(RequestedScope::Full, SourceWeather::NoWeatherPresent);
    let evidence = CoreEvidence::capture_fixture(&db, &intent, &gate).unwrap();
    seal_db(&mut db, &evidence, intent);
    let manifest = read_metadata(&db, &evidence, &gate).unwrap();
    let original = raw(&db);
    let mut forged_id = manifest.clone();
    forged_id.source_member = crate::id().unwrap();
    {
        let tx = db.transaction().unwrap();
        replace_raw(&tx, &serde_json::to_string(&forged_id).unwrap(), false);
        assert!(read_metadata(&tx, &evidence, &gate).is_err());
        tx.rollback().unwrap();
    }
    let digest = manifest_hash(&original);
    assert!(db
        .execute(
            "INSERT INTO member_archive_scope_v2 VALUES(2,?,?)",
            params![original, digest]
        )
        .is_err());
    for sql in [
        "DELETE FROM member_archive_scope_v2",
        "ALTER TABLE member_archive_scope_v2 ADD COLUMN extra TEXT",
        "CREATE INDEX scope_extra ON member_archive_scope_v2(digest)",
        "CREATE TRIGGER scope_trig AFTER DELETE ON member_archive_scope_v2 BEGIN SELECT 1; END",
        "CREATE TABLE Member_Archive_Scope_V3(x TEXT)",
        "CREATE TABLE unknown_core_extra(x INTEGER)",
        "CREATE TEMP TABLE member_archive_scope_v2(slot INTEGER,payload TEXT,digest TEXT)",
    ] {
        let tx = db.transaction().unwrap();
        assert_eq!(read_metadata(&tx, &evidence, &gate).unwrap(), manifest);
        tx.execute_batch(sql).unwrap();
        assert!(read_metadata(&tx, &evidence, &gate).is_err(), "{sql}");
        tx.rollback().unwrap();
    }
    {
        let tx = db.transaction().unwrap();
        // A digest mismatch is independent of syntax.
        tx.execute(
            "UPDATE member_archive_scope_v2 SET digest=?",
            ["f".repeat(64)],
        )
        .unwrap();
        assert!(read_metadata(&tx, &evidence, &gate).is_err());
        tx.rollback().unwrap();
    }
    for forged in [
        original.replacen("\"version\":2", "\"version\":3", 1),
        original.replacen("\"version\":2", "\"version\":2,\"version\":2", 1),
        original.replacen("\"requestedScope\":\"full\",", "", 1),
        original.replacen("\"requestedScope\":\"full\"", "\"requestedScope\":null", 1),
        original.replacen(
            "\"requestedScope\":\"full\"",
            "\"requestedScope\":\"full\",\"recipientAuthorized\":true",
            1,
        ),
        format!(" {original}"),
    ] {
        let tx = db.transaction().unwrap();
        replace_raw(&tx, &forged, false);
        assert!(read_metadata(&tx, &evidence, &gate).is_err());
        tx.rollback().unwrap();
    }
    {
        let tx = db.transaction().unwrap();
        tx.execute(
            "UPDATE measurements SET payload=json_set(payload,'$.values[0]','62.10')",
            [],
        )
        .unwrap();
        let actual = transfer::scoped_domains(&tx, &gate).unwrap();
        let mut forged = manifest.clone();
        forged.core_domains = actual.clone();
        forged.core_digest = hash_domains(CORE_DIGEST_DOMAIN, &actual).unwrap();
        forged.included_member_digest = hash_domains(MEMBER_DIGEST_DOMAIN, &actual).unwrap();
        replace_raw(&tx, &serde_json::to_string(&forged).unwrap(), false);
        // Rehashed, well-formed metadata cannot change a trusted source/target
        // core binding. No caller-provided "verified" flag is accepted.
        assert!(read_metadata(&tx, &evidence, &gate).is_err());
        tx.rollback().unwrap();
    }
    assert_eq!(read_metadata(&db, &evidence, &gate).unwrap(), manifest);
}

#[test]
fn w12_s3b2_scope_previous_omission_cannot_claim_full_and_gate_rollback() {
    let scratch = Scratch::new();
    let path = scratch.path("previously-omitted.hdb");
    let mut db = core(&path);
    let wrong = input(RequestedScope::Full, SourceWeather::PreviouslyOmitted);
    assert!(CoreEvidence::capture_fixture(&db, &wrong, &gate).is_err());

    let intent = input(RequestedScope::HealthOnly, SourceWeather::PreviouslyOmitted);
    let evidence = CoreEvidence::capture_fixture(&db, &intent, &gate).unwrap();
    {
        let tx = db.transaction().unwrap();
        super::super::create(&tx).unwrap();
        let revoked = || Err(ec::INTERNAL_UNAVAILABLE);
        assert!(seal_fixture(&tx, &evidence, intent.clone(), &revoked).is_err());
        assert!(!main_reserved(&tx).unwrap());
        tx.rollback().unwrap();
    }
    assert!(!super::super::layout(&db).unwrap());
    let tx = db.transaction().unwrap();
    super::super::create(&tx).unwrap();
    seal_fixture(&tx, &evidence, intent, &gate).unwrap();
    tx.commit().unwrap();
    let m = read_metadata(&db, &evidence, &gate).unwrap();
    assert_eq!(
        m.included_weather,
        IncludedWeather::OmittedByExplicitScope {
            reason: OmissionReason::ExplicitHealthOnly
        }
    );
    assert_eq!(m.source_weather, SourceWeather::PreviouslyOmitted);
    assert!(read_metadata(&db, &evidence, &|| Err(ec::INTERNAL_UNAVAILABLE)).is_err());
}

#[test]
fn w12_s3b2_scope_requires_encrypted_owned_file_and_isolated_connection() {
    let scratch = Scratch::new();
    let plain = Connection::open(scratch.path("not-encrypted.db")).unwrap();
    plain
        .execute_batch("CREATE TABLE not_cipher(x INTEGER); INSERT INTO not_cipher VALUES(1)")
        .unwrap();
    assert!(check_encrypted_file(&plain).is_err());
    assert!(check_encrypted_file(&Connection::open_in_memory().unwrap()).is_err());

    let path = scratch.path("isolated.hdb");
    let mut db = core(&path);
    let intent = input(RequestedScope::Full, SourceWeather::NoWeatherPresent);
    let evidence = CoreEvidence::capture_fixture(&db, &intent, &gate).unwrap();
    seal_db(&mut db, &evidence, intent);
    let m = read_metadata(&db, &evidence, &gate).unwrap();
    db.execute_batch("ATTACH DATABASE ':memory:' AS extra")
        .unwrap();
    assert!(read_metadata(&db, &evidence, &gate).is_err());
    db.execute_batch("DETACH DATABASE extra").unwrap();
    db.execute_batch("CREATE TEMP TABLE measurements(payload TEXT)")
        .unwrap();
    assert!(read_metadata(&db, &evidence, &gate).is_err());
    db.execute_batch("DROP TABLE temp.measurements").unwrap();
    assert_eq!(read_metadata(&db, &evidence, &gate).unwrap(), m);
}
