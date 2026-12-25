// Synthetic W12 integration tests. The thread-local hook can only withdraw the
// authored fixture grant; it is never compiled into a shipped application.
use super::{runtime, store};
use serde_json::{json, Value};
use std::{cell::Cell, collections::BTreeSet, path::PathBuf};

thread_local! { static DENIED: Cell<bool> = const { Cell::new(false) }; }
pub(super) fn fixture_rights_withdrawn() -> bool { DENIED.with(Cell::get) }

struct Withdraw(bool);
impl Withdraw {
    fn now() -> Self { Self(DENIED.with(|v| v.replace(true))) }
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
