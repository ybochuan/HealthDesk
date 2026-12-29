// Synthetic W12 integration tests. The thread-local hook can only withdraw the
// authored fixture grant; it is never compiled into a shipped application.
use super::{runtime, store};
use serde_json::{json, Value};
use std::{cell::Cell, collections::BTreeSet, path::PathBuf};

// Test-only negative hook. Each permit has a separate bit; AND gates are
// deliberately conservative for the legacy transfer without recipient proof.
const DISPLAY: u8 = 1;
const ARCHIVE: u8 = 2;
const RETAIN: u8 = 4;
const BACKUP_RIGHT: u8 = 8;
const FAMILY_RESTORE: u8 = 16;
const ALL_RIGHTS: u8 = DISPLAY | ARCHIVE | RETAIN | BACKUP_RIGHT | FAMILY_RESTORE;
thread_local! { static DENIED: Cell<u8> = const { Cell::new(0) }; }
pub(super) fn fixture_access_withdrawn(access: super::journal::HistoryAccess) -> bool {
    use super::journal::HistoryAccess::*;
    let required = match access {
        Read => DISPLAY | RETAIN,
        // The only legacy producer issues a native displayed receipt.
        Archive => DISPLAY | ARCHIVE | RETAIN,
        PrivateBackup => RETAIN | BACKUP_RIGHT,
        // Legacy Restore cannot prove same-account vs another recipient.
        LegacyRestore => RETAIN | BACKUP_RIGHT | FAMILY_RESTORE,
    };
    DENIED.with(|v| v.get() & required != 0)
}

struct Withdraw(u8);
impl Withdraw {
    fn only(bits: u8) -> Self { Self(DENIED.with(|v| v.replace(v.get() | bits))) }
    fn now() -> Self { Self::only(ALL_RIGHTS) }
}
impl Drop for Withdraw {
    fn drop(&mut self) { DENIED.with(|v| v.set(self.0)); }
}

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        Self(std::env::temp_dir().join(format!("hd-w12-closeout-{}", crate::id().unwrap())))
    }
}
impl Drop for Scratch {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}
const PASS: &str = "Synthetic local owner!";
const BACKUP: &str = "Synthetic archive only!";
const TARGET: &str = "Synthetic target owner!";
const WHEN: i64 = 1798041609;

fn seed(a: &mut crate::Accounts, token: &str, member_label: &str, n: usize) -> Vec<String> {
    let actor = crate::id().unwrap();
    let mut fact = runtime::authored(WHEN).unwrap();
    let tx = a.current().unwrap().db(token).unwrap().transaction().unwrap();
    store::enable(&tx, &actor, WHEN * 1000).unwrap();
    let mut ids = Vec::new();
    for i in 0..n {
        fact.revision = format!("h42-{member_label}-{i}");
        let (id, added) = store::save(&tx, &fact, &actor, WHEN * 1000, || true).unwrap();
        assert!(added);
        ids.push(id);
    }
    tx.commit().unwrap();
    ids
}

fn page(cities: &[&str], cursor: &Value) -> Value {
    json!({"Page":{"query":{"History":{"from":"2026-12-24","to":"2026-12-24","cities":cities,
           "provider":null,"basis":null}},"cursor":cursor,"limit":50}})
}

#[test]
fn w12_h42_selected_family_members_keep_own_same_day_revision_pages() {
    let root = Scratch::new();
    let mut a = crate::Accounts::new(root.0.clone()).unwrap();
    let menu = a.authenticate("Family revision fixture", PASS, true).unwrap();
    let first = menu.self_member_id.clone();
    let mut menu = a.add_member(&menu.token, "Second fixture", "child", "", "").unwrap();
    let second = menu.members.iter().find(|v| v.id != first).unwrap().id.clone();
    let mut sets = Vec::new();
    for (member, tag) in [(&first, "first"), (&second, "second")] {
        let token = a.enter(&menu.token, member).unwrap().token;
        sets.push(seed(&mut a, &token, tag, 51));
        menu = a.leave(&token).unwrap();
    }
    let pack = a.backup_family(&menu.token, vec![first.clone(), second.clone()], BACKUP).unwrap();
    let p = a.preview_family_backup(&menu.token, &pack, BACKUP).unwrap();
    assert_eq!(p.members.len(), 2);
    let result = a.restore_family(&menu.token, &pack, BACKUP, "Restored revisions", TARGET, &p.digest).unwrap();
    let mut menu = a.authenticate("Restored revisions", TARGET, false).unwrap();
    for (n, (src, tag)) in [(&first, "first"), (&second, "second")].into_iter().enumerate() {
        let dst = &result.members.iter().find(|v| &v.source_member_id == src).unwrap().target_member_id;
        assert_ne!(src, dst);
        let token = a.enter(&menu.token, dst).unwrap().token;
        let mut owner = runtime::Owner::default();
        assert_eq!(owner.dispatch(&mut a, &token, json!("Settings")).unwrap()["enabled"], false);
        let p = owner.dispatch(&mut a, &token, page(&["101"], &Value::Null)).unwrap();
        assert_eq!(p[0].as_array().unwrap().len(), 50);
        assert!(p[1].is_string());
        let q = owner.dispatch(&mut a, &token, page(&["101"], &p[1])).unwrap();
        assert_eq!(q[0].as_array().unwrap().len(), 1);
        assert!(q[1].is_null());
        let ids = p[0].as_array().unwrap().iter().chain(q[0].as_array().unwrap())
            .map(|v| v["Snapshot"]["id"].as_str().unwrap().to_owned()).collect::<BTreeSet<_>>();
        assert_eq!(ids, sets[n].iter().cloned().collect());
        let other = owner.dispatch(&mut a, &token, page(&["102"], &Value::Null)).unwrap();
        assert!(other[0].as_array().unwrap().is_empty()); // no authored second city in this candidate
        let own = owner.dispatch(&mut a, &token, json!({"Detail":sets[n][50]})).unwrap();
        assert_eq!(own[0]["sourceRevision"], format!("h42-{tag}-50"));
        assert!(owner.dispatch(&mut a, &token, json!({"Detail":sets[1-n][50]})).is_err());
        menu = a.leave(&token).unwrap();
    }
}

#[test]
fn w12_h43_lapsed_fixture_denies_transfer_but_preserves_health_and_ordinary_backup() {
    let root = Scratch::new();
    let mut a = crate::Accounts::new(root.0.clone()).unwrap();
    let m = a.authenticate("Rights fixture", PASS, true).unwrap();
    let src = m.self_member_id.clone();
    let t = a.enter(&m.token, &src).unwrap().token;
    let entry = crate::id().unwrap();
    a.current().unwrap().add(&t, serde_json::from_value(json!({
        "id":entry,"kind":"weight","date":"2026-12-24","time":"08:00","zone":"Asia/Shanghai",
        "offset":480,"values":["61.20"],"context":"","note":""
    })).unwrap()).unwrap();
    let ordinary = a.backup_member_with_receipt(&t, BACKUP).unwrap();
    let ids = seed(&mut a, &t, "rights", 1);
    let member_pack = a.backup_member_with_receipt(&t, BACKUP).unwrap();
    let member_path = a.current().unwrap().path(&member_pack, true).unwrap();
    let before = std::fs::read(&member_path).unwrap();
    let m = a.leave(&t).unwrap();
    let family = a.backup_family(&m.token, vec![src.clone()], BACKUP).unwrap();
    let preview = a.preview_family_backup(&m.token, &family, BACKUP).unwrap();
    let family_path = a.family_backup_folder(&m.token).unwrap().join(format!("{family}.hdfamily"));
    let family_before = std::fs::read(&family_path).unwrap();
    let blocked = Withdraw::now(); // no DB tampering; only the policy decision changes
    let opened = a.enter(&m.token, &src).unwrap();
    assert!(opened.entries.iter().any(|r| r.id == entry));
    let t = opened.token;
    let mut owner = runtime::Owner::default();
    assert!(owner.dispatch(&mut a, &t, json!({"Detail":ids[0]})).is_err());
    assert!(runtime::authored(WHEN).is_none());
    let backups = a.current().unwrap().backup_ids().unwrap().into_iter().collect::<BTreeSet<_>>();
    assert!(a.backup_member_with_receipt(&t, BACKUP).is_err());
    assert_eq!(a.current().unwrap().backup_ids().unwrap().into_iter().collect::<BTreeSet<_>>(), backups);
    let m = a.leave(&t).unwrap();
    assert!(a.backup_family(&m.token, vec![src.clone()], BACKUP).is_err());
    assert_eq!(a.list_family_backups(&m.token).unwrap(), vec![family.clone()]);
    assert!(a.restore_family(&m.token, &family, BACKUP, "Blocked copy", TARGET, &preview.digest).is_err());
    let mut independent = crate::Accounts::new(root.0.clone()).unwrap();
    assert!(independent.authenticate("Blocked copy", TARGET, false).is_err());
    assert_eq!(std::fs::read(&family_path).unwrap(), family_before);
    assert!(a.add_member(&m.token, "No copy", "restore", &member_pack, BACKUP).is_err());
    let m = a.refresh(&m.token).unwrap(); // refreshing rotates the menu ticket
    assert_eq!(m.members.len(), 1);
    assert_eq!(std::fs::read(&member_path).unwrap(), before);
    // A normal, pre-W12 backup remains independently recoverable. This is not a
    // fallback export of the *current* restricted domain, which is not implemented.
    let m = a.add_member(&m.token, "Ordinary recovery", "restore", &ordinary, BACKUP).unwrap();
    let id = m.members.iter().find(|r| r.id != src).unwrap().id.clone();
    let ordinary_member = a.enter(&m.token, &id).unwrap();
    assert!(ordinary_member.entries.iter().any(|r| r.id == entry));
    assert!(!crate::p4_weather_history::layout(a.current().unwrap().db(&ordinary_member.token).unwrap()).unwrap());
    let m = a.leave(&ordinary_member.token).unwrap();
    drop(blocked);
    let source = a.enter(&m.token, &src).unwrap();
    let historic = owner.dispatch(&mut a, &source.token, json!({"Detail":ids[0]})).unwrap();
    assert_eq!(historic[0]["sourceRevision"], "h42-rights-0");
    assert!(source.entries.iter().any(|r| r.id == entry));
}


// A change in current permission is not corruption of a historically verified row.
// These assertions exercise the real store/journal, owner and member backup paths.
#[test]
fn w12_s3_revoked_history_integrity_without_read_or_mutation_authority() {
    use super::journal::{self, Kind, Target};
    let root = Scratch::new();
    let mut a = crate::Accounts::new(root.0.clone()).unwrap();
    let menu = a.authenticate("History integrity fixture", PASS, true).unwrap();
    let token = a.enter(&menu.token, &menu.self_member_id).unwrap().token;
    let record = crate::id().unwrap();
    a.current().unwrap().add(&token, serde_json::from_value(json!({
        "id":record,"kind":"weight","date":"2026-12-24","time":"08:00","zone":"Asia/Shanghai",
        "offset":480,"values":["61.20"],"context":"","note":""
    })).unwrap()).unwrap();
    let ids = seed(&mut a, &token, "integrity", 3);
    let actor = crate::id().unwrap();
    let target = Target { kind: Kind::Measurement, id:record, revision:1, day:"2026-12-24".into() };
    let link = {
        let tx = a.current().unwrap().db(&token).unwrap().transaction().unwrap();
        let link = journal::attach(&tx, &ids[0], &[target.clone()], &actor, WHEN * 1000).unwrap().remove(0);
        journal::retire(&tx, &ids[1], false, 1, &actor, WHEN * 1000).unwrap();
        tx.commit().unwrap();
        link
    };
    let counts = |db: &rusqlite::Connection| -> (i64, i64, i64) {
        db.query_row("SELECT (SELECT count(*) FROM weather_history_v1),
                 (SELECT count(*) FROM weather_context_link_v1),(SELECT count(*) FROM weather_history_event_v1)",
            [], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?))).unwrap()
    };
    let contents = |db: &rusqlite::Connection| -> Vec<(String,String)> {
        let mut q = db.prepare("SELECT snapshot_id,payload FROM weather_history_v1 ORDER BY snapshot_id").unwrap();
        let values = q.query_map([], |r| Ok((r.get(0)?,r.get(1)?))).unwrap().collect::<rusqlite::Result<Vec<_>>>().unwrap();
        values
    };
    let (before_counts, before_content) = {
        let db = a.current().unwrap().db(&token).unwrap();
        (counts(db), contents(db))
    };
    let mut owner = runtime::Owner::default();
    let detail = json!({"Detail":ids[0]});
    let reverse = json!({"Page":{"query":{"Reverse":target},"cursor":null,"limit":50}});
    let resolve = json!({"Resolve":{"id":link,"revision":1}});
    assert!(owner.dispatch(&mut a, &token, detail.clone()).is_ok());
    assert_eq!(owner.dispatch(&mut a, &token, reverse.clone()).unwrap()[0].as_array().unwrap().len(), 1);
    assert!(!owner.dispatch(&mut a, &token, resolve.clone()).unwrap().is_null());
    let mut prior_page = page(&["101"], &Value::Null);
    prior_page["Page"]["limit"] = json!(1);
    let cursor = owner.dispatch(&mut a, &token, prior_page.clone()).unwrap()[1].clone();
    assert!(cursor.is_string());
    prior_page["Page"]["cursor"] = cursor;
    let mut fact = runtime::authored(WHEN).unwrap();
    fact.revision = "new-unapproved-revision".into();

    let blocked = Withdraw::now();
    // Baseline fails this assertion even though not a single stored byte changed.
    assert_eq!(store::verify(a.current().unwrap().db(&token).unwrap()).unwrap(), 3);
    assert!(runtime::authored(WHEN).is_none());
    for request in [detail, page(&["101"], &Value::Null), reverse, resolve] {
        assert!(owner.dispatch(&mut a, &token, request).is_err());
    }
    {
        let tx = a.current().unwrap().db(&token).unwrap().transaction().unwrap();
        assert!(store::save(&tx, &fact, &actor, WHEN * 1000, || true).is_err());
        assert!(journal::revive(&tx, &ids[1], 2, &actor, WHEN * 1000).is_err());
        assert!(journal::attach(&tx, &ids[2], &[target], &actor, WHEN * 1000).is_err());
        assert_eq!(counts(&tx), before_counts);
        assert_eq!(contents(&tx), before_content);
        tx.rollback().unwrap();
    }
    drop(blocked);
    assert!(owner.dispatch(&mut a, &token, prior_page).is_err());
    assert_eq!(store::verify(a.current().unwrap().db(&token).unwrap()).unwrap(), 3);
    assert_eq!(contents(a.current().unwrap().db(&token).unwrap()), before_content);
}

#[test]
fn w12_s3_revoked_old_backup_can_be_verified_without_copy_permission() {
    let root = Scratch::new();
    let mut a = crate::Accounts::new(root.0.clone()).unwrap();
    let menu = a.authenticate("Backup integrity fixture", PASS, true).unwrap();
    let member = menu.self_member_id.clone();
    let token = a.enter(&menu.token, &member).unwrap().token;
    seed(&mut a, &token, "backup-integrity", 1);
    let backup = a.backup_member_with_receipt(&token, BACKUP).unwrap();
    let backup_path = a.current().unwrap().path(&backup, true).unwrap();
    let before = std::fs::read(&backup_path).unwrap();
    let menu = a.leave(&token).unwrap();
    let family = a.backup_family(&menu.token, vec![member.clone()], BACKUP).unwrap();
    let preview = a.preview_family_backup(&menu.token, &family, BACKUP).unwrap();
    let family_path = a.family_backup_folder(&menu.token).unwrap().join(format!("{family}.hdfamily"));
    let family_before = std::fs::read(&family_path).unwrap();
    a.settings_verify_backup(&menu.token, crate::BackupKind::Member, &backup, BACKUP).unwrap();
    a.settings_verify_backup(&menu.token, crate::BackupKind::Family, &family, BACKUP).unwrap();

    let _blocked = Withdraw::now();
    // An integrity-only check is not an admission or transfer grant.
    a.settings_verify_backup(&menu.token, crate::BackupKind::Member, &backup, BACKUP).unwrap();
    a.settings_verify_backup(&menu.token, crate::BackupKind::Family, &family, BACKUP).unwrap();
    assert!(a.add_member(&menu.token, "Denied copy", "restore", &backup, BACKUP).is_err());
    let menu = a.refresh(&menu.token).unwrap();
    assert_eq!(menu.members.len(), 1);
    assert!(a.restore_family(&menu.token, &family, BACKUP, "Denied family", TARGET, &preview.digest).is_err());
    let menu = a.refresh(&menu.token).unwrap();
    assert!(a.backup_family(&menu.token, vec![member.clone()], BACKUP).is_err());
    let token = a.enter(&menu.token, &member).unwrap().token;
    assert!(a.backup_member_with_receipt(&token, BACKUP).is_err());
    assert_eq!(std::fs::read(&backup_path).unwrap(), before);
    assert_eq!(std::fs::read(&family_path).unwrap(), family_before);
}

#[test]
fn w12_s3_recomputed_digest_cannot_mint_historical_source_evidence() {
    let root = Scratch::new();
    let mut a = crate::Accounts::new(root.0.clone()).unwrap();
    let menu = a.authenticate("Historical source fixture", PASS, true).unwrap();
    let token = a.enter(&menu.token, &menu.self_member_id).unwrap().token;
    let ids = seed(&mut a, &token, "source", 1);
    let tx = a.current().unwrap().db(&token).unwrap().transaction().unwrap();
    let raw: String = tx.query_row("SELECT payload FROM weather_history_v1 WHERE snapshot_id=?",
                                   [&ids[0]], |r| r.get(0)).unwrap();
    for (policy, terms, attribution) in [
        ("invented-policy", "fixture-unrestricted-v1", "HealthDesk synthetic fixture; no real weather"),
        ("fixture-current-v1", "invented-terms", "HealthDesk synthetic fixture; no real weather"),
        ("fixture-current-v1", "fixture-unrestricted-v1", "invented-credit"),
    ] {
        let mut p: super::WeatherHistoryPayloadV1 = serde_json::from_str(&raw).unwrap();
        p.policy_id = policy;
        p.terms_version = terms;
        p.attributions = [attribution];
        let key = p.keys().unwrap();
        tx.execute("UPDATE weather_history_v1 SET payload=?,digest=? WHERE snapshot_id=?",
            rusqlite::params![serde_json::to_string(&p).unwrap(), store::hex(key.digest), ids[0]]).unwrap();
        assert!(store::verify(&tx).is_err());
    }
    tx.rollback().unwrap();
    assert_eq!(store::verify(a.current().unwrap().db(&token).unwrap()).unwrap(), 1);
}

#[test]
fn w12_s3_independent_fixture_rights_do_not_substitute_for_one_another() {
    use super::journal::{self, HistoryAccess};
    let root = Scratch::new();
    let mut a = crate::Accounts::new(root.0.clone()).unwrap();
    let menu = a.authenticate("Separate rights fixture", PASS, true).unwrap();
    let member = menu.self_member_id.clone();
    let token = a.enter(&menu.token, &member).unwrap().token;
    let ids = seed(&mut a, &token, "rights-matrix", 1);
    let check = |db: &rusqlite::Connection, expected: [bool;4]| {
        for (access, allowed) in [HistoryAccess::Read, HistoryAccess::Archive,
            HistoryAccess::PrivateBackup, HistoryAccess::LegacyRestore].into_iter().zip(expected) {
            let actual = journal::verify_for_action(db, access);
            assert_eq!(actual.is_ok(), allowed);
            if !allowed {
                assert_eq!(actual.unwrap_err(), crate::error_codes::INTERNAL_UNAVAILABLE);
            }
        }
        assert_eq!(journal::verify_all(db).unwrap(), 1);
    };
    {
        let db = a.current().unwrap().db(&token).unwrap();
        check(db, [true, true, true, true]);
        for (revoked, expected) in [
            (DISPLAY, [false, false, true, true]),
            (ARCHIVE, [true, false, true, true]),
            (RETAIN, [false, false, false, false]),
            (BACKUP_RIGHT, [true, true, false, false]),
            (FAMILY_RESTORE, [true, true, true, false]),
        ] {
            let _blocked = Withdraw::only(revoked);
            check(db, expected);
        }
        check(db, [true, true, true, true]);
    }
    let backup = a.backup_member_with_receipt(&token, BACKUP).unwrap();
    let mut owner = runtime::Owner::default();
    {
        // Location/source permission to archive is not permission to display
        // existing history. With only new archive revoked, old legal history
        // remains readable, new facts are denied, and full backup stays allowed.
        let _blocked = Withdraw::only(ARCHIVE);
        assert!(runtime::authored(WHEN).is_none());
        assert!(owner.dispatch(&mut a, &token, json!({"Detail":ids[0]})).is_ok());
        assert!(a.backup_member_with_receipt(&token, BACKUP).is_ok());
    }
    {
        let _blocked = Withdraw::only(BACKUP_RIGHT);
        assert!(runtime::authored(WHEN).is_some());
        assert!(owner.dispatch(&mut a, &token, json!({"Detail":ids[0]})).is_ok());
        assert_eq!(a.backup_member_with_receipt(&token, BACKUP).unwrap_err(), crate::error_codes::INTERNAL_UNAVAILABLE);
    }
    {
        let _blocked = Withdraw::only(DISPLAY);
        // No ID-existence or reverse-link count oracle while read is denied,
        // including a missing ID and a known snapshot with no links.
        for id in [ids[0].clone(), crate::id().unwrap()] {
            assert_eq!(owner.dispatch(&mut a, &token, json!({"Detail":id})).unwrap_err(), crate::error_codes::INTERNAL_UNAVAILABLE);
            assert_eq!(owner.dispatch(&mut a, &token, json!({"Page":{"query":{"Links":id},"cursor":null,"limit":50}})).unwrap_err(), crate::error_codes::INTERNAL_UNAVAILABLE);
        }
    }
    let mut menu = a.leave(&token).unwrap();
    let family = a.backup_family(&menu.token, vec![member.clone()], BACKUP).unwrap();
    let preview = a.preview_family_backup(&menu.token, &family, BACKUP).unwrap();
    {
        let _blocked = Withdraw::only(FAMILY_RESTORE);
        a.settings_verify_backup(&menu.token, crate::BackupKind::Member, &backup, BACKUP).unwrap();
        a.settings_verify_backup(&menu.token, crate::BackupKind::Family, &family, BACKUP).unwrap();
        assert!(a.backup_family(&menu.token, vec![member.clone()], BACKUP).is_ok());
        assert_eq!(a.add_member(&menu.token, "No proved receiver", "restore", &backup, BACKUP).err(), Some(crate::error_codes::INTERNAL_UNAVAILABLE));
        menu = a.refresh(&menu.token).unwrap();
        assert_eq!(a.restore_family(&menu.token, &family, BACKUP, "Denied receiver", TARGET, &preview.digest).err(), Some(crate::error_codes::INTERNAL_UNAVAILABLE));
        menu = a.refresh(&menu.token).unwrap();
        assert_eq!(menu.members.len(), 1);
    }
    {
        // No new archive permit is minted by restoration. However revoking only
        // archiveNew does not invalidate the previously accepted, unrestricted
        // fixture transfer. Existing locked/disabled restoration is retained.
        let _blocked = Withdraw::only(ARCHIVE);
        let restored = a.restore_family(&menu.token, &family, BACKUP, "Archive grant absent", TARGET, &preview.digest).unwrap();
        let target = &restored.members[0].target_member_id;
        let mut independent = crate::Accounts::new(root.0.clone()).unwrap();
        let menu = independent.authenticate("Archive grant absent", TARGET, false).unwrap();
        assert_eq!(&menu.self_member_id, target);
        let token = independent.enter(&menu.token, target).unwrap().token;
        let mut owner = runtime::Owner::default();
        assert_eq!(owner.dispatch(&mut independent, &token, json!("Settings")).unwrap()["enabled"], false);
        assert!(owner.dispatch(&mut independent, &token, json!({"Detail":ids[0]})).is_ok());
        assert!(runtime::authored(WHEN).is_none());
    }
}


#[test]
fn w12_s3_revoked_prepared_receipt_zero_writes_and_no_replay() {
    let root = Scratch::new();
    let mut a = crate::Accounts::new(root.0.clone()).unwrap();
    crate::network_policy::installation::initialize(&root.0).unwrap();
    let menu = a.authenticate("Receipt rights fixture", PASS, true).unwrap();
    let token = a.enter(&menu.token, &menu.self_member_id).unwrap().token;
    a.p4_device_settings(&token, Some(serde_json::from_value(json!({
        "expectedRevision":0,"weatherEnabled":true,"autoLocate":false,
        "notifyAlerts":false,"networkPaused":false,"city":"shenzhen",
        "favorites":["shenzhen"],"refresh":"manual"
    })).unwrap())).unwrap();
    let mut owner = runtime::Owner::default();
    let mut call = |r| owner.dispatch(&mut a, &token, r);
    call(json!({"Set":{"expected":0,"enabled":true}})).unwrap();
    call(json!({"Activate":{"expected":2}})).unwrap();
    let receipt = call(json!("Receive")).unwrap()[0].clone();
    let prepare = json!({"Prepare":{"receipt":receipt,"targets":[]}});
    let permit = call(prepare.clone()).unwrap()[0].clone();
    {
        let _blocked = Withdraw::only(ARCHIVE);
        assert!(call(json!({"Confirm":permit})).is_err());
    }
    assert!(call(json!({"Confirm":permit})).is_err());
    assert!(call(prepare).is_err());
    drop(call);
    assert_eq!(store::verify(a.current().unwrap().db(&token).unwrap()).unwrap(), 0);
    let mut call = |r| owner.dispatch(&mut a, &token, r);
    let fresh = call(json!("Receive")).unwrap()[0].clone();
    let next = call(json!({"Prepare":{"receipt":fresh,"targets":[]}})).unwrap()[0].clone();
    assert_eq!(call(json!({"Confirm":next})).unwrap()[1], true);
    assert_eq!(store::verify(a.current().unwrap().db(&token).unwrap()).unwrap(), 1);
}

#[test]
fn w12_s3b_wrong_intent_on_an_ordinary_member_never_creates_target() {
    let root = Scratch::new();
    let mut a = crate::Accounts::new(root.0.clone()).unwrap();
    let menu = a.authenticate("Scope mode fixture", PASS, true).unwrap();
    let member = menu.self_member_id.clone();
    let token = a.enter(&menu.token, &member).unwrap().token;
    let account = crate::id().unwrap();
    let backup = crate::id().unwrap();
    let actor = crate::id().unwrap();
    let target = crate::id().unwrap();
    let db = a.current().unwrap().db(&token).unwrap();
    assert!(!crate::p4_weather_history::layout(db).unwrap());
    let path = root.0.join("wrong-typed-copy.hdb");
    assert!(!path.exists());
    let result = crate::copy_verified_with_policy(db, &path, BACKUP, false, false,
        Some(crate::CopyIntent::Restore { scope:crate::RequestedScope::Full, backup:&backup, family_source:None, target:&target, actor:&actor }),
        || Ok(()));
    assert_eq!(result.err(), Some(crate::error_codes::RESTORE_SCHEMA_UNSUPPORTED));
    assert!(!path.exists(), "wrong restore intent cannot publish or create a backup");
    let result = crate::copy_verified_with_policy(db, &path, BACKUP, true, false,
        Some(crate::CopyIntent::Backup { scope:crate::RequestedScope::Full, account:&account, member:&member, backup:&backup, family:false }),
        || Ok(()));
    assert_eq!(result.err(), Some(crate::error_codes::RESTORE_SCHEMA_UNSUPPORTED));
    assert!(!path.exists(), "wrong backup intent cannot create a restored member");
}

#[test]
fn w12_s3b_full_backup_denial_is_preflight_not_an_empty_staged_copy() {
    let root = Scratch::new();
    let mut a = crate::Accounts::new(root.0.clone()).unwrap();
    let menu = a.authenticate("Scope blocked fixture", PASS, true).unwrap();
    let member = menu.self_member_id.clone();
    let token = a.enter(&menu.token, &member).unwrap().token;
    let ids = seed(&mut a, &token, "preflight", 1);
    let db = a.current().unwrap().db(&token).unwrap();
    let original = db.path().unwrap().to_owned();
    let old_bytes = std::fs::read(&original).unwrap();
    let account = crate::id().unwrap();
    let backup = crate::id().unwrap();
    let path = root.0.join("blocked-full-copy.hdb");
    let _blocked = Withdraw::only(BACKUP_RIGHT);
    let result = crate::copy_verified_with_policy(db, &path, BACKUP, false, false,
        Some(crate::CopyIntent::Backup { scope:crate::RequestedScope::Full, account:&account, member:&member, backup:&backup, family:false }),
        || Ok(()));
    assert_eq!(result.err(), Some(crate::error_codes::INTERNAL_UNAVAILABLE));
    assert!(!path.exists(), "denied Full authorization must be detected before creating target bytes");
    assert_eq!(std::fs::read(&original).unwrap(), old_bytes);
    assert_eq!(store::verify(db).unwrap(), 1);
    let id:String = db.query_row("SELECT snapshot_id FROM weather_history_v1", [], |r|r.get(0)).unwrap();
    assert_eq!(id, ids[0]);
}

#[test]
fn w12_s3b_full_restore_live_source_is_rejected_before_target_creation() {
    let root = Scratch::new();
    let mut a = crate::Accounts::new(root.0.clone()).unwrap();
    let menu = a.authenticate("Scope source fixture", PASS, true).unwrap();
    let token = a.enter(&menu.token, &menu.self_member_id).unwrap().token;
    seed(&mut a, &token, "not-a-backup", 1);
    let db = a.current().unwrap().db(&token).unwrap();
    let original = db.path().unwrap().to_owned();
    let old_bytes = std::fs::read(&original).unwrap();
    let backup = crate::id().unwrap();
    let actor = crate::id().unwrap();
    let target = crate::id().unwrap();
    let path = root.0.join("restore-from-live.hdb");
    let result = crate::copy_verified_with_policy(db, &path, BACKUP, true,false,
        Some(crate::CopyIntent::Restore { scope:crate::RequestedScope::Full, backup:&backup, family_source:None,target:&target,actor:&actor }),
        || Ok(()));
    assert_eq!(result.err(), Some(crate::error_codes::RESTORE_SCHEMA_UNSUPPORTED));
    assert!(!path.exists(), "a live archive cannot be transformed into a Full restore");
    assert_eq!(std::fs::read(&original).unwrap(), old_bytes);
    assert_eq!(store::verify(db).unwrap(), 1);
}

#[test]
fn w12_s3b_scope_request_v2_has_no_missing_default_or_claimed_authority() {
    use crate::p4_weather_history::transfer::{parse_scope_intent, RequestedScope};
    assert_eq!(parse_scope_intent(r#"{"schemaVersion":2,"requestedScope":"full"}"#).unwrap(),
               RequestedScope::Full);
    assert_eq!(parse_scope_intent(r#"{"schemaVersion":2,"requestedScope":"healthOnly"}"#).unwrap(),
               RequestedScope::HealthOnly);
    assert_eq!(parse_scope_intent(r#"{"schemaVersion":1,"requestedScope":"full"}"#),
               Err(crate::error_codes::RESTORE_SCHEMA_UNSUPPORTED));
    for raw in [
        "{}",
        r#"{"schemaVersion":2}"#,
        r#"{"requestedScope":"full"}"#,
        r#"{"schemaVersion":2,"requestedScope":null}"#,
        r#"{"schemaVersion":2,"requestedScope":"Full"}"#,
        r#"{"schemaVersion":2,"requestedScope":"automatic"}"#,
        r#"{"schemaVersion":2,"requestedScope":"full","requestedScope":"healthOnly"}"#,
        r#"{"schemaVersion":2,"schemaVersion":2,"requestedScope":"full"}"#,
        r#"{"schemaVersion":2,"requestedScope":"healthOnly","recipientAuthorized":true}"#,
        r#"{"schemaVersion":2,"requestedScope":"healthOnly","includeWeather":false}"#,
        r#"{"schemaVersion":2,"requestedScope":"healthOnly","targetAccount":"self"}"#,
    ] {
        assert_eq!(parse_scope_intent(raw), Err(crate::error_codes::INPUT_INVALID), "{raw}");
    }
    assert_eq!(parse_scope_intent(&" ".repeat(257)), Err(crate::error_codes::INPUT_INVALID));
}

#[test]
fn w12_s3b_explicit_health_only_and_health_only_restore_remain_closed() {
    use crate::p4_weather_history::transfer::{parse_scope_intent, RequestedScope};
    let root = Scratch::new();
    let mut a = crate::Accounts::new(root.0.clone()).unwrap();
    let menu = a.authenticate("Scope explicit fixture", PASS, true).unwrap();
    let member = menu.self_member_id.clone();
    let token = a.enter(&menu.token, &member).unwrap().token;
    let account = crate::id().unwrap();
    let backup = crate::id().unwrap();
    let actor = crate::id().unwrap();
    let target = crate::id().unwrap();
    let partial = parse_scope_intent(r#"{"schemaVersion":2,"requestedScope":"healthOnly"}"#).unwrap();
    let attempt = |db:&rusqlite::Connection, label:&str| {
        let source_path = db.path().unwrap();
        let source_before = std::fs::read(source_path).unwrap();
        for (kind, mode) in [
            (false, crate::CopyIntent::Backup { scope:partial, account:&account, member:&member, backup:&backup, family:false }),
            (true, crate::CopyIntent::Restore { scope:partial, backup:&backup, family_source:None, target:&target, actor:&actor }),
            (false, crate::CopyIntent::Backup { scope:partial, account:&account, member:&member, backup:&backup, family:true }),
            (true, crate::CopyIntent::Restore { scope:partial, backup:&backup, family_source:Some((&account,&member)), target:&target, actor:&actor }),
        ] {
            let path = root.0.join(format!("scope-denied-{label}-{}.hdb",crate::id().unwrap()));
            assert_eq!(crate::copy_verified_with_policy(db,&path,BACKUP,kind,false,Some(mode),||Ok(())).err(),
                Some(crate::error_codes::INTERNAL_UNAVAILABLE));
            assert!(!path.exists(), "No Full fallback or empty partial publication");
        }
        assert_eq!(std::fs::read(source_path).unwrap(), source_before);
    };
    {
        let db = a.current().unwrap().db(&token).unwrap();
        assert!(!crate::p4_weather_history::layout(db).unwrap());
        attempt(db, "ordinary");
        let path = root.0.join("explicit-full-ordinary.hdb");
        let full = crate::CopyIntent::Backup { scope:RequestedScope::Full, account:&account, member:&member,
            backup:&backup, family:false };
        assert_eq!(crate::copy_verified_with_policy(db,&path,BACKUP,false,false,Some(full),||Ok(())).unwrap(), None);
        let copied = crate::open(&path,BACKUP,false,true).unwrap();
        assert!(!crate::p4_weather_history::layout(&copied).unwrap());
    }
    seed(&mut a,&token,"partial-not-ready",1);
    {
        let db = a.current().unwrap().db(&token).unwrap();
        assert!(crate::p4_weather_history::layout(db).unwrap());
        attempt(db, "weather");
        assert_eq!(store::verify(db).unwrap(),1);
    }
    // Old Full compatibility: authenticated real v1 encrypted member archive.
    // HealthOnlyRestore still fails even when the source is known valid Full.
    let exported = a.backup_member_with_receipt(&token,BACKUP).unwrap();
    let old_path = a.current().unwrap().path(&exported,true).unwrap();
    let before=std::fs::read(&old_path).unwrap();
    let archived = crate::open(&old_path,BACKUP,false,true).unwrap();
    crate::w12_copy::verify_backup(&archived,&exported,None,&||Ok(())).unwrap();
    assert_eq!(archived.query_row("SELECT json_extract(backup_manifest,'$.version') FROM weather_history_settings_v1",[],|r|r.get::<_,i64>(0)).unwrap(),1);
    assert_eq!(archived.query_row("SELECT json_type(backup_manifest,'$.requestedScope') IS NULL FROM weather_history_settings_v1",[],|r|r.get::<_,bool>(0)).unwrap(),true);
    attempt(&archived, "authenticated-full");
    let invalid = root.0.join("backup-of-already-archived-w12.hdb");
    let full=crate::CopyIntent::Backup { scope:RequestedScope::Full, account:&account,member:&member,backup:&backup,family:false };
    assert_eq!(crate::copy_verified_with_policy(&archived,&invalid,BACKUP,false,false,Some(full),||Ok(())).err(),
               Some(crate::error_codes::RESTORE_SCHEMA_UNSUPPORTED));
    assert!(!invalid.exists());
    // A v1 payload cannot acquire a v2 scope by stuffing an extra field into
    // its existing encrypted manifest. Preserve the original backup bytes.
    let tampered = root.0.join("tampered-scope-v1.hdb");
    std::fs::copy(&old_path,&tampered).unwrap();
    let copy = crate::open(&tampered,BACKUP,false,false).unwrap();
    copy.execute("UPDATE weather_history_settings_v1 SET backup_manifest=json_set(backup_manifest,'$.requestedScope','healthOnly')",[]).unwrap();
    assert!(crate::w12_copy::verify_backup(&copy,&exported,None,&||Ok(())).is_err());
    let refused = root.0.join("restore-tampered-old-scope.hdb");
    let restore = crate::CopyIntent::Restore { scope:RequestedScope::Full, backup:&exported,
        family_source:None,target:&target,actor:&actor };
    assert!(crate::copy_verified_with_policy(&copy,&refused,BACKUP,true,false,Some(restore),||Ok(())).is_err());
    assert!(!refused.exists());
    assert_eq!(std::fs::read(&old_path).unwrap(),before);
}

// B3 uses the existing withdrawn-only fixture policy switch; no new grant or
// producer. Select Full before revocation, then explicitly choose HealthOnly.
#[test]
fn w12_s3b3_withdrawn_full_permission_still_allows_explicit_health_only() {
    use crate::p4_weather_history::transfer::RequestedScope;
    let root = Scratch::new();
    let mut a = crate::Accounts::new(root.0.clone()).unwrap();
    let menu = a.authenticate("Scoped rights B3 fixture", PASS, true).unwrap();
    let member = a.enter(&menu.token, &menu.self_member_id).unwrap();
    let entry=crate::id().unwrap();
    a.current().unwrap().add(&member.token,serde_json::from_value(json!({
        "id":entry,"kind":"weight","date":"2026-12-24","time":"08:00","zone":"Asia/Shanghai",
        "offset":480,"values":["61.20"],"context":"","note":"Synthetic scoped-rights fixture"
    })).unwrap()).unwrap();
    let snapshots=seed(&mut a,&member.token,"b3-rights",1);
    let full=a.backup_member_with_receipt(&member.token,BACKUP).unwrap();
    let old_path=a.current().unwrap().path(&full,true).unwrap();
    let old_bytes=std::fs::read(&old_path).unwrap();
    let profile=a.current().unwrap().path(&member.profile,false).unwrap();
    let old_source=std::fs::read(&profile).unwrap();
    let full_plan=a.prepare_scope_fixture(&member.token,RequestedScope::Full).unwrap();
    let blocked_backup=full_plan.backup_id().to_owned();
    let withdrawal=Withdraw::now();
    assert_eq!(a.confirm_scope_fixture(full_plan,RequestedScope::Full,BACKUP,&|_|Ok(())).err(),
        Some(crate::error_codes::INTERNAL_UNAVAILABLE));
    assert!(a.prepare_scope_fixture(&member.token,RequestedScope::Full).is_err());
    assert!(!a.current().unwrap().path(&blocked_backup,true).unwrap().exists());
    assert_eq!(a.current().unwrap().backup_ids().unwrap(),vec![full.clone()]);

    let plan=a.prepare_scope_fixture(&member.token,RequestedScope::HealthOnly).unwrap();
    let receipt=a.confirm_scope_fixture(plan,RequestedScope::HealthOnly,BACKUP,&|_|Ok(())).unwrap();
    let path=a.current().unwrap().path(&receipt.backup_id,true).unwrap();
    receipt.verify(&path,BACKUP,&||Ok(())).unwrap();
    let db=crate::encrypted_db(&path,BACKUP,false,true).unwrap();
    assert!(crate::read(&db).unwrap().iter().any(|e|e.id==entry));
    let raw:String=db.query_row("SELECT payload FROM member_archive_scope_v2 WHERE slot=1",[],|r|r.get(0)).unwrap();
    let metadata:Value=serde_json::from_str(&raw).unwrap();
    assert_eq!(metadata["requestedScope"],"healthOnly");
    assert_eq!(metadata["includedWeather"]["kind"],"omittedByExplicitScope");
    assert!(!raw.contains(&snapshots[0]) && !raw.contains("healthdesk-owned-fixture"));
    let counts:(i64,i64,i64)=db.query_row("SELECT (SELECT count(*) FROM weather_history_v1),(SELECT count(*) FROM weather_context_link_v1),(SELECT count(*) FROM weather_history_event_v1)",[],
        |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).unwrap();
    assert_eq!(counts,(0,0,0));
    assert_eq!(std::fs::read(&profile).unwrap(),old_source);
    assert_eq!(std::fs::read(&old_path).unwrap(),old_bytes);
    drop(withdrawal);
}

#[cfg(feature = "sport-workbench-candidate")]
pub(crate) fn without_transfer<T>(restore: bool, check: impl FnOnce() -> T) -> T {
    let _withdraw = Withdraw::only(if restore { FAMILY_RESTORE } else { BACKUP_RIGHT });
    check()
}
