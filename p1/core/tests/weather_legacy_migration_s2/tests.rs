use super::{legacy_store::*, service_legacy::*};
use crate::{
    access_context::{live_session, AccessBarrier, SessionLease},
    error_codes as ec,
};
use rusqlite::{params, Connection};
use serde_json::json;
use std::{
    collections::BTreeSet,
    time::{Duration, Instant},
};
const Q: LegacyProvider = LegacyProvider::Qweather;
const W: LegacyProvider = LegacyProvider::Weatherapi;
const QH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const WH: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const AI: &str = "cccccccccccccccccccccccccccccccc";
const QHOST: &str = "fixture9.qweatherapi.com";
fn hex(s: u128) -> String {
    format!("{s:032x}")
}
struct Native {
    barrier: AccessBarrier,
    lease: SessionLease,
}
impl Native {
    fn new() -> Self {
        Self {
            barrier: AccessBarrier::new(),
            lease: live_session(),
        }
    }
    fn guard(&self) -> crate::OperationGuard {
        self.lease.guard(
            self.barrier.clone(),
            self.barrier.generation(),
            Instant::now() + Duration::from_secs(60),
        )
    }
    fn scope(&self) -> Scope {
        Scope {
            account: 1,
            installation: 2,
            member: 3,
            principal: 4,
            generation: self.guard().network_stamp().unwrap().0,
        }
    }
}
#[derive(Default)]
struct Fake {
    handles: BTreeSet<String>,
    deletions: Vec<String>,
    fail: bool,
    unknown: bool,
    sticky: bool,
    barrier: Option<AccessBarrier>,
}
impl Delete for Fake {
    fn delete(&mut self, h: &str) -> crate::Result<()> {
        self.deletions.push(h.to_owned());
        if self.fail {
            return Err(ec::STORAGE_FAILED);
        }
        if !self.sticky {
            self.handles.remove(h);
        }
        if let Some(b) = &self.barrier {
            b.invalidate();
        }
        Ok(())
    }
    fn contains(&mut self, h: &str) -> crate::Result<bool> {
        if self.unknown {
            return Err(ec::STORAGE_FAILED);
        }
        Ok(self.handles.contains(h))
    }
}
fn fixture() -> (Native, Connection, Fake) {
    fixture_on(Connection::open_in_memory().unwrap())
}
fn fixture_on(db: Connection) -> (Native, Connection, Fake) {
    let n = Native::new();
    let s = n.scope();
    db.execute_batch("CREATE TABLE account_meta(singleton INTEGER PRIMARY KEY,account_id TEXT); CREATE TABLE p4_ai_profiles(id TEXT PRIMARY KEY);CREATE TABLE city_favorites(v TEXT);INSERT INTO city_favorites VALUES('fixture-city');CREATE TABLE weather_history(v TEXT);INSERT INTO weather_history VALUES('fixture-history');").unwrap();
    db.execute("INSERT INTO account_meta VALUES(1,?1)", [hex(s.account)])
        .unwrap();
    for ddl in [WEATHER, SLOTS, GC] {
        db.execute_batch(ddl).unwrap();
    }
    for (p, host, h) in [(Q, QHOST, QH), (W, "api.weatherapi.com", WH)] {
        let pid = serde_json::to_value(p)
            .unwrap()
            .as_str()
            .unwrap()
            .to_owned();
        db.execute(
            "INSERT INTO p4_weather_credentials VALUES(?1,?2,?3,1,?4)",
            params![pid, hex(s.account), hex(s.installation), host],
        )
        .unwrap();
        db.execute(
            "INSERT INTO p4_credential_slots VALUES(?1,?2,?3,1,?4,?5,?6)",
            params![
                hex(s.account),
                hex(s.installation),
                service(p),
                format!("https://{host}"),
                serde_json::to_string(&("weather-config-v1", pid, 1)).unwrap(),
                h
            ],
        )
        .unwrap();
    }
    db.execute("INSERT INTO p4_ai_profiles VALUES(?1)", [hex(7)])
        .unwrap();
    db.execute("INSERT INTO p4_credential_slots VALUES(?1,?2,?3,1,'https://ai.fixture.invalid','fake-ai',?4)",params![hex(s.account),hex(s.installation),hex(7),AI]).unwrap();
    (
        n,
        db,
        Fake {
            handles: [QH, WH, AI].into_iter().map(str::to_owned).collect(),
            ..Default::default()
        },
    )
}
fn row(db: &Connection, p: LegacyProvider) -> (i64, Option<String>) {
    db.query_row(
        "SELECT revision,handle FROM p4_credential_slots WHERE service=?1",
        [service(p)],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .unwrap()
}
fn gc(db: &Connection) -> Vec<String> {
    let mut q = db
        .prepare("SELECT handle FROM p4_credential_gc ORDER BY handle")
        .unwrap();
    q.query_map([], |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap()
}
#[test]
fn closed_contract_and_existing_mode_gate() {
    let s = serde_json::to_value(LegacyStatus::unavailable()).unwrap();
    assert_eq!(s["schemaVersion"], 1);
    assert_eq!(s["cleanupAvailable"], false);
    assert_eq!(
        s["providers"],
        json!([{"providerId":"qweather","state":"unavailable"},{"providerId":"weatherapi","state":"unavailable"}])
    );
    assert!(WeatherAccessMode::Compatibility.old_send_allowed());
    assert!(WeatherAccessMode::Compatibility.old_write_allowed());
    assert!(!WeatherAccessMode::SharedService.old_send_allowed());
    assert!(!WeatherAccessMode::SharedService.old_write_allowed());
    assert!(!WeatherAccessMode::SharedService.fallback_allowed());
    for k in [
        "host",
        "handle",
        "key",
        "account",
        "installation",
        "memberId",
        "fixture",
        "provider",
    ] {
        let mut x = json!({"providerId":"qweather"});
        x[k] = json!("x");
        assert!(serde_json::from_value::<CleanupPrepare>(x).is_err(), "{k}");
    }
    assert!(serde_json::from_value::<CleanupPrepare>(json!({"providerId":"open-meteo"})).is_err());
    assert!(serde_json::from_value::<CleanupConfirm>(
        json!({"ticket":"x","confirmed":true,"providerId":"weatherapi"})
    )
    .is_err());
    let a = Native::new();
    assert!(prepare_closed(
        &a.guard(),
        serde_json::from_value(json!({"providerId":"qweather"})).unwrap()
    )
    .is_err());
}
#[test]
fn metadata_and_exact_one_shot_removes_only_one_weather_binding() {
    let (n, mut db, mut os) = fixture();
    let s = n.scope();
    let mut m = Migration::default();
    assert_eq!(metadata(&db, s, Q).unwrap(), LegacyState::BoundMetadata);
    let p = m.prepare(&mut db, s, n.guard(), Q, 1000).unwrap();
    assert_eq!(p.provider_id, Q);
    assert_ne!(p.ticket, QH);
    assert_eq!(
        m.confirm(&mut db, s, &p.ticket, true, 1001, &mut os)
            .unwrap(),
        Outcome::Removed
    );
    assert_eq!(os.deletions, [QH]);
    assert_eq!(row(&db, Q), (2, None));
    assert_eq!(row(&db, W), (1, Some(WH.to_owned())));
    assert!(gc(&db).is_empty());
    assert!(os.handles.contains(WH) && os.handles.contains(AI));
    assert_eq!(
        db.query_row("SELECT v FROM city_favorites", [], |r| r
            .get::<_, String>(0))
            .unwrap(),
        "fixture-city"
    );
    assert_eq!(
        db.query_row("SELECT v FROM weather_history", [], |r| r
            .get::<_, String>(0))
            .unwrap(),
        "fixture-history"
    );
    assert_eq!(metadata(&db, s, Q).unwrap(), LegacyState::Configured);
    assert!(m
        .confirm(&mut db, s, &p.ticket, true, 1002, &mut os)
        .is_err());
    assert_eq!(os.deletions.len(), 1);
}
#[test]
fn failed_or_uncertain_os_cleanup_preserves_tombstone_and_exact_journal() {
    for (fail, unknown, sticky) in [
        (true, false, false),
        (false, true, false),
        (false, false, true),
    ] {
        let (n, mut db, mut os) = fixture();
        let s = n.scope();
        let mut m = Migration::default();
        os.fail = fail;
        os.unknown = unknown;
        os.sticky = sticky;
        let p = m.prepare(&mut db, s, n.guard(), Q, 1000).unwrap();
        assert_eq!(
            m.confirm(&mut db, s, &p.ticket, true, 1001, &mut os)
                .unwrap(),
            Outcome::CleanupPending
        );
        assert_eq!(row(&db, Q), (2, None));
        assert_eq!(gc(&db), vec![QH]);
        assert_eq!(metadata(&db, s, Q).unwrap(), LegacyState::CleanupPending);
        assert_eq!(row(&db, W), (1, Some(WH.to_owned())));
        assert!(os.handles.contains(AI) && os.handles.contains(WH));
        assert!(m.prepare(&mut db, s, n.guard(), Q, 1002).is_err());
        assert_eq!(os.deletions, [QH]);
    }
}
#[test]
fn stale_member_revoke_decline_expiry_and_revisions_do_not_delete() {
    for i in 0..6 {
        let (n, mut db, mut os) = fixture();
        let s = n.scope();
        let mut m = Migration::default();
        let p = m.prepare(&mut db, s, n.guard(), Q, 1000).unwrap();
        let mut fresh = s;
        let mut now = 1001;
        let mut yes = true;
        match i {
            0 => fresh.member += 1,
            1 => {
                n.barrier.invalidate();
            }
            2 => now = 61000,
            3 => yes = false,
            4 => {
                db.execute(
                    "UPDATE p4_weather_credentials SET revision=2 WHERE provider='qweather'",
                    [],
                )
                .unwrap();
            }
            _ => {
                db.execute(
                    "UPDATE p4_credential_slots SET revision=2 WHERE service=?1",
                    [service(Q)],
                )
                .unwrap();
            }
        }
        assert!(m
            .confirm(&mut db, fresh, &p.ticket, yes, now, &mut os)
            .is_err());
        assert!(os.deletions.is_empty());
        assert!(row(&db, Q).1.is_some());
        assert!(gc(&db).is_empty());
        assert!(m
            .confirm(&mut db, s, &p.ticket, true, 1002, &mut os)
            .is_err());
    }
}
#[test]
fn unknown_binding_scope_and_gc_fail_closed() {
    for i in 0..5 {
        let (n, mut db, os) = fixture();
        let s = n.scope();
        let mut m = Migration::default();
        match i {
            0 => {
                db.execute(
                    "UPDATE p4_credential_slots SET protocol='foreign-protocol' WHERE service=?1",
                    [service(Q)],
                )
                .unwrap();
            }
            1 => {
                db.execute(
                    "UPDATE p4_weather_credentials SET installation=?1 WHERE provider='qweather'",
                    [hex(999)],
                )
                .unwrap();
            }
            2 => {
                db.execute(
                    "INSERT INTO p4_credential_gc VALUES(?1,?2,?3,?4,0)",
                    params![
                        "11111111111111111111111111111111",
                        hex(s.account),
                        hex(s.installation),
                        service(Q)
                    ],
                )
                .unwrap();
            }
            3 => {
                db.execute("INSERT INTO p4_ai_profiles VALUES(?1)", [service(Q)])
                    .unwrap();
            }
            _ => {
                db.execute_batch("CREATE TRIGGER surprise AFTER UPDATE ON p4_credential_slots BEGIN SELECT 1; END;").unwrap();
            }
        }
        assert!(m.prepare(&mut db, s, n.guard(), Q, 1000).is_err());
        assert!(os.deletions.is_empty());
    }
}
#[test]
fn cancellation_and_a_b_a_old_handle_never_travels() {
    let (a, mut db, mut os) = fixture();
    let mut m = Migration::default();
    let s = a.scope();
    let p = m.prepare(&mut db, s, a.guard(), Q, 1000).unwrap();
    m.cancel(&p.ticket).unwrap();
    assert!(m
        .confirm(&mut db, s, &p.ticket, true, 1001, &mut os)
        .is_err());
    let p = m.prepare(&mut db, s, a.guard(), Q, 1002).unwrap();
    m.invalidate();
    let b = Native::new();
    let n = m.prepare(&mut db, b.scope(), b.guard(), W, 1003).unwrap();
    assert!(m
        .confirm(&mut db, s, &p.ticket, true, 1004, &mut os)
        .is_err());
    assert!(os.deletions.is_empty());
    assert_eq!(
        m.confirm(&mut db, b.scope(), &n.ticket, true, 1005, &mut os)
            .unwrap(),
        Outcome::Removed
    );
    assert_eq!(os.deletions, [WH]);
}
#[test]
fn revoked_after_deleting_key_reports_no_success_and_journal_remains() {
    let (n, mut db, mut os) = fixture();
    let s = n.scope();
    let mut m = Migration::default();
    os.barrier = Some(n.barrier.clone());
    let p = m.prepare(&mut db, s, n.guard(), Q, 1000).unwrap();
    assert!(m
        .confirm(&mut db, s, &p.ticket, true, 1001, &mut os)
        .is_err());
    assert_eq!(row(&db, Q), (2, None));
    assert_eq!(gc(&db), vec![QH]);
    assert_eq!(os.deletions, [QH]);
    assert!(os.handles.contains(WH) && os.handles.contains(AI));
}

#[test]
fn tombstone_is_committed_on_separate_connection_before_any_delete() {
    use std::{
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };
    static NEXT: AtomicU64 = AtomicU64::new(1);
    struct Dir {
        path: PathBuf,
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(self.path.join("fixture.sqlite"));
            let _ = std::fs::remove_dir(&self.path);
        }
    }
    let owner = Dir {
        path: std::env::temp_dir().join(format!(
            "healthdesk-legacy-s2-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        )),
    };
    std::fs::create_dir(&owner.path).unwrap();
    let path = owner.path.join("fixture.sqlite");
    let (n, mut db, os) = fixture_on(Connection::open(&path).unwrap());
    struct Observer {
        path: PathBuf,
        os: Fake,
    }
    impl Delete for Observer {
        fn delete(&mut self, handle: &str) -> crate::Result<()> {
            let peer =
                Connection::open_with_flags(&self.path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                    .unwrap();
            assert_eq!(row(&peer, Q), (2, None));
            assert_eq!(gc(&peer), vec![QH]);
            assert_eq!(row(&peer, W), (1, Some(WH.to_owned())));
            self.os.delete(handle)
        }
        fn contains(&mut self, h: &str) -> crate::Result<bool> {
            self.os.contains(h)
        }
    }
    let mut observer = Observer {
        path: path.clone(),
        os,
    };
    let mut migration = Migration::default();
    let s = n.scope();
    let preview = migration.prepare(&mut db, s, n.guard(), Q, 1000).unwrap();
    assert_eq!(
        migration
            .confirm(&mut db, s, &preview.ticket, true, 1001, &mut observer)
            .unwrap(),
        Outcome::Removed
    );
    drop(db);
    let reopened =
        Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    assert_eq!(row(&reopened, Q), (2, None));
    assert!(gc(&reopened).is_empty());
    assert_eq!(observer.os.deletions, [QH]);
}
#[test]
fn failed_precommit_preserves_existing_key_and_exact_scope() {
    let (n, mut db, mut os) = fixture();
    let s = n.scope();
    let mut migration = Migration::default();
    let p = migration.prepare(&mut db, s, n.guard(), Q, 1000).unwrap();
    db.execute_batch("PRAGMA query_only=ON").unwrap();
    assert!(migration
        .confirm(&mut db, s, &p.ticket, true, 1001, &mut os)
        .is_err());
    assert_eq!(row(&db, Q), (1, Some(QH.to_owned())));
    assert!(gc(&db).is_empty());
    assert!(os.deletions.is_empty());
    assert!(os.handles.contains(QH));
}
#[test]
fn same_revision_changed_handle_and_monotonic_rollback_reject() {
    for rollback in [false, true] {
        let (n, mut db, mut os) = fixture();
        let s = n.scope();
        let mut m = Migration::default();
        let p = m.prepare(&mut db, s, n.guard(), Q, 1000).unwrap();
        if !rollback {
            db.execute(
                "UPDATE p4_credential_slots SET handle=?1 WHERE service=?2",
                params!["dddddddddddddddddddddddddddddddd", service(Q)],
            )
            .unwrap();
        }
        assert!(m
            .confirm(
                &mut db,
                s,
                &p.ticket,
                true,
                if rollback { 999 } else { 1001 },
                &mut os
            )
            .is_err());
        assert!(os.deletions.is_empty());
        assert!(gc(&db).is_empty());
    }
}
