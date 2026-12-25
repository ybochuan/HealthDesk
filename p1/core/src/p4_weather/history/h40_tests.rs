//! H40: use the same import, member and backup owners as the desktop.
//! No direct SQL edits, real input files, external providers or OS privileges.
use super::store::{
    self,
    journal::{self, Item, Kind, Pages, Query, Target},
};
use super::tests::{fixture_at, T};
use crate::{error_codes as ec, Accounts, Vault};
use rusqlite::Connection;
use serde_json::{json, Value};

const DAY: &str = "2026-12-24";
const PREV: &str = "2026-12-23";
const PASS: &str = "H40 synthetic only!";
const NOW: i64 = (T + 10) * 1000;

struct Temp(std::path::PathBuf);
impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("healthdesk-h40-{}", id()));
        std::fs::create_dir(&path).expect("reserve a fresh H40 fixture root");
        Self(path)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        if self.0.exists() {
            if let Err(err) = std::fs::remove_dir_all(&self.0) {
                if !std::thread::panicking() {
                    panic!("remove disposable H40 fixture: {err}");
                }
            }
        }
    }
}
fn id() -> String {
    crate::id().unwrap()
}
fn target(kind: Kind, id: &str, revision: usize, day: &str) -> Target {
    Target {
        kind,
        id: id.into(),
        revision,
        day: day.into(),
    }
}
fn sleep_source(key: &str, start: &str, end: &str, kind: &str) -> Value {
    json!({"file":"synthetic.csv","index":2,"device":"Synthetic Watch","algorithm":"v1",
        "id":key,"kind":kind,"start":start,"end":end,"start_zone":"Asia/Shanghai","end_zone":"Asia/Shanghai"})
}
fn tcx_source(key: &str, start: &str) -> Value {
    json!({"file":"synthetic.tcx","index":1,"hash":key.repeat(64),"device":"Synthetic Watch",
        "id":start,"sport":"Running","laps":[{"start":start,"seconds":"1800","metres":"2200.03","steps":""}]})
}
fn choice(id: &str, attach: bool, source: &Value) -> Value {
    json!({"target":id,"attach":attach,"source":source})
}
fn sleep(v: &mut Vault, token: &str, expected: usize, request: Value) -> Value {
    serde_json::to_value(
        v.change_sleep_sources(token, expected, serde_json::from_value(request).unwrap())
            .unwrap(),
    )
    .unwrap()
}
fn tcx(v: &mut Vault, token: &str, expected: usize, request: Value) -> Value {
    serde_json::to_value(
        v.change_tcx(token, expected, serde_json::from_value(request).unwrap())
            .unwrap(),
    )
    .unwrap()
}
fn seed(db: &mut Connection, actor: &str, targets: &[Target]) -> Vec<String> {
    let tx = db.transaction().unwrap();
    store::enable(&tx, actor, NOW).unwrap();
    let fact = fixture_at(T + 10).unwrap();
    assert_eq!(fact.city_day, DAY);
    let (snapshot, _) = store::save(&tx, &fact, actor, NOW, || true).unwrap();
    let links = journal::attach(&tx, &snapshot, targets, actor, NOW).unwrap();
    tx.commit().unwrap();
    links
}
fn targets(db: &Connection, token: &str, day: &str) -> Vec<Target> {
    Pages::default()
        .page(db, token, &Query::Targets(day.into()), None, 50)
        .unwrap()
        .0
        .into_iter()
        .map(|item| match item {
            Item::Target(t) => t,
            _ => panic!("target projection expected"),
        })
        .collect()
}
fn link_status(
    db: &Connection,
    token: &str,
    t: &Target,
    link: &str,
    is_stale: bool,
    removed: bool,
) {
    let (items, next) = Pages::default()
        .page(db, token, &Query::Reverse(t.clone()), None, 50)
        .unwrap();
    assert!(next.is_none());
    assert!(
        matches!(items.as_slice(),[Item::Link{id,target,stale,unlinked,revision,..}]
        if id==link && target==t && *stale==is_stale && *unlinked==removed && *revision==1+i64::from(removed))
    );
}

#[test]
fn h40_sleep_multisource_batch_undo_cross_day_isolation_and_restored_history() {
    let tmp = Temp::new();
    let mut a = Accounts::new(tmp.0.clone()).unwrap();
    let menu = a.authenticate("H40 synthetic", PASS, true).unwrap();
    let self_id = menu.self_member_id.clone();
    let menu = a
        .add_member(&menu.token, "Sibling", "child", "", "")
        .unwrap();
    let sibling = menu
        .members
        .iter()
        .find(|m| m.id != self_id)
        .unwrap()
        .id
        .clone();
    let foreign = id();
    let original = sleep_source(
        "night",
        "2026-12-23T22:00:00+08:00",
        "2026-12-24T07:00:00+08:00",
        "night",
    );
    let alternate = sleep_source(
        "alternate",
        "2026-12-23T21:00:00+08:00",
        "2026-12-23T23:30:00+08:00",
        "night",
    );
    let nap = sleep_source(
        "nap",
        "2026-12-24T12:00:00+08:00",
        "2026-12-24T12:30:00+08:00",
        "nap",
    );
    let s = a.enter(&menu.token, &sibling).unwrap();
    let peer = a.current().unwrap();
    sleep(
        peer,
        &s.token,
        0,
        json!({"action":"Import","choices":[choice(&foreign,false,&original)]}),
    );
    let peer_target = target(Kind::Sleep, &foreign, 1, DAY);
    assert_eq!(
        targets(peer.db(&s.token).unwrap(), &s.token, DAY),
        [peer_target.clone()]
    );
    let menu = a.leave(&s.token).unwrap();
    let token = a.enter(&menu.token, &self_id).unwrap().token;
    let v = a.current().unwrap();
    let actor = id();
    let night = id();
    let nap_id = id();
    sleep(
        v,
        &token,
        0,
        json!({"action":"Import","choices":[choice(&night,false,&original)]}),
    );
    let imported = sleep(
        v,
        &token,
        1,
        json!({"action":"Import","choices":[
        choice(&night,true,&alternate),choice(&nap_id,false,&nap)]}),
    );
    let n = target(Kind::Sleep, &night, 2, DAY);
    let p = target(Kind::Sleep, &nap_id, 1, DAY);
    let db = v.db(&token).unwrap();
    let links = seed(db, &actor, &[n.clone(), p.clone()]);
    assert_eq!(journal::resolve(db, &links[0]).unwrap(), Some(n.clone()));
    assert!(targets(db, &token, PREV).is_empty()); // end day, not start or unselected source
    let mut pages = Pages::default();
    let query = Query::Targets(DAY.into());
    let cursor = pages.page(db, &token, &query, None, 1).unwrap().1.unwrap();
    sleep(
        v,
        &token,
        3,
        json!({"action":"Select","target":night,"operation":imported[2]["edit"]["operation"]}),
    );
    let db = v.db(&token).unwrap();
    assert_eq!(
        pages
            .page(db, &token, &query, Some(&cursor), 1)
            .unwrap_err(),
        ec::RECORD_REVISION_CONFLICT
    );
    assert_eq!(
        targets(db, &token, PREV),
        [target(Kind::Sleep, &night, 3, PREV)]
    );
    assert_eq!(targets(db, &token, DAY), [p.clone()]);
    link_status(db, &token, &n, &links[0], true, false);
    assert_eq!(journal::resolve(db, &links[1]).unwrap(), Some(p.clone()));
    sleep(
        v,
        &token,
        4,
        json!({"action":"Undo","batch":imported[2]["edit"]["reason"]}),
    );
    let db = v.db(&token).unwrap();
    assert_eq!(
        targets(db, &token, DAY),
        [target(Kind::Sleep, &night, 4, DAY)]
    );
    assert!(targets(db, &token, PREV).is_empty());
    for (t, k) in [(&n, 0), (&p, 1)] {
        link_status(db, &token, t, &links[k], true, false); // real historical revision remains viewable
        assert_eq!(journal::resolve(db, &links[k]).unwrap(), None);
        assert!(journal::validate_targets(db, DAY, std::slice::from_ref(t)).is_err());
    }
    for wrong in [
        target(Kind::Sleep, &night, 99, DAY),
        target(Kind::Sleep, &night, 2, PREV),
        peer_target,
    ] {
        assert!(Pages::default()
            .page(db, &token, &Query::Reverse(wrong.clone()), None, 50)
            .is_err());
        assert!(journal::validate_targets(db, &wrong.day, std::slice::from_ref(&wrong)).is_err());
    }
    let new_nap = id();
    sleep(
        v,
        &token,
        6,
        json!({"action":"Import","choices":[choice(&new_nap,false,&nap)]}),
    );
    let db = v.db(&token).unwrap();
    assert!(targets(db, &token, DAY).contains(&target(Kind::Sleep, &new_nap, 1, DAY)));
    assert_eq!(journal::resolve(db, &links[1]).unwrap(), None); // same fact, new identity
    let tx = db.transaction().unwrap();
    assert!(journal::retire(&tx, &links[1], true, 2, &actor, NOW).is_err());
    journal::retire(&tx, &links[1], true, 1, &actor, NOW).unwrap();
    tx.commit().unwrap();
    assert_eq!(store::verify(db).unwrap(), 1);
    let backup = a.backup_member_with_receipt(&token, PASS).unwrap();
    let m = a.leave(&token).unwrap();
    let m = a
        .add_member(&m.token, "Restored", "restore", &backup, PASS)
        .unwrap();
    let rid = &m
        .members
        .iter()
        .find(|m| m.id != self_id && m.id != sibling)
        .unwrap()
        .id;
    let t = a.enter(&m.token, rid).unwrap().token;
    let db = a.current().unwrap().db(&t).unwrap();
    assert!(!journal::enabled(db).unwrap());
    assert_eq!(store::verify(db).unwrap(), 1);
    link_status(db, &t, &n, &links[0], true, false);
    link_status(db, &t, &p, &links[1], true, true);
    assert_eq!(journal::resolve(db, &links[0]).unwrap(), None);
    assert_eq!(journal::resolve(db, &links[1]).unwrap(), None);
}

#[test]
fn h40_tcx_start_day_correction_conflicted_undo_and_reinstate_never_retarget() {
    let tmp = Temp::new();
    let mut v = Vault::new(tmp.0.clone()).unwrap();
    let token = v.unlock(None, PASS).unwrap().token;
    let actor = id();
    let run = id();
    let second = id();
    let first = tcx_source("a", "2026-12-24T00:05:00+08:00");
    let alternate = tcx_source("b", "2026-12-23T23:55:00+08:00");
    let separate = tcx_source("c", "2026-12-24T12:00:00+08:00");
    let sources = tcx(
        &mut v,
        &token,
        0,
        json!({"action":"Import","choices":[choice(&run,false,&first)]}),
    );
    let batch = tcx(
        &mut v,
        &token,
        1,
        json!({"action":"Import","choices":[choice(&second,false,&separate),choice(&run,true,&alternate)]}),
    );
    let initial = target(Kind::Activity, &run, 2, DAY);
    let other = target(Kind::Activity, &second, 1, DAY);
    let db = v.db(&token).unwrap();
    let links = seed(db, &actor, &[initial.clone(), other.clone()]);
    tcx(
        &mut v,
        &token,
        3,
        json!({"action":"Select","target":run,"operation":batch[2]["edit"]["operation"]}),
    );
    let db = v.db(&token).unwrap();
    assert_eq!(
        targets(db, &token, PREV),
        [target(Kind::Activity, &run, 3, PREV)]
    );
    assert_eq!(targets(db, &token, DAY), [other.clone()]); // no second link on continuation day
    let selected = tcx(
        &mut v,
        &token,
        4,
        json!({"action":"Select","target":run,"operation":sources[0]["edit"]["operation"]}),
    );
    let mut row = selected[4]["edit"]["row"].clone();
    row["note"] = json!("synthetic correction");
    v.save_activity(&token,serde_json::from_value(json!({"id":run,"operation":id(),"expected":4,"action":"correct","row":row,"reason":"synthetic correction"})).unwrap()).unwrap();
    let db = v.db(&token).unwrap();
    let before = crate::activity::list(db, None).unwrap();
    assert_eq!(
        v.change_tcx(
            &token,
            6,
            serde_json::from_value(json!({"action":"Undo","batch":batch[1]["edit"]["reason"]}))
                .unwrap()
        )
        .unwrap_err(),
        ec::IMPORT_TCX_UNDO_CONFLICT
    );
    let db = v.db(&token).unwrap();
    assert_eq!(crate::activity::list(db, None).unwrap(), before); // entire batch, including second ID
    assert_eq!(
        journal::resolve(db, &links[1]).unwrap(),
        Some(other.clone())
    );
    for (expected, action) in [(5, "voidResult"), (6, "reinstate")] {
        v.save_activity(&token,serde_json::from_value(json!({"id":run,"operation":id(),"expected":expected,"action":action,"row":null,"reason":"synthetic review"})).unwrap()).unwrap();
        let db = v.db(&token).unwrap();
        let active = targets(db, &token, DAY);
        assert_eq!(
            active.iter().find(|x| x.id == run).cloned(),
            (expected == 6).then(|| target(Kind::Activity, &run, 7, DAY))
        );
        assert_eq!(journal::resolve(db, &links[0]).unwrap(), None);
        assert_eq!(
            journal::resolve(db, &links[1]).unwrap(),
            Some(other.clone())
        );
        link_status(db, &token, &initial, &links[0], true, false);
    }
    // A later, clean batch can be undone without overwriting that manual correction.
    let added = id();
    let midnight = tcx_source("d", "2026-12-23T23:58:00+08:00");
    let third = tcx_source("e", "2026-12-24T18:30:00+08:00");
    let last = tcx(
        &mut v,
        &token,
        8,
        json!({"action":"Import","choices":[choice(&run,true,&midnight),choice(&added,false,&third)]}),
    );
    tcx(
        &mut v,
        &token,
        10,
        json!({"action":"Select","target":run,"operation":last[9]["edit"]["operation"]}),
    );
    assert_eq!(
        targets(v.db(&token).unwrap(), &token, PREV),
        [target(Kind::Activity, &run, 9, PREV)]
    );
    tcx(
        &mut v,
        &token,
        11,
        json!({"action":"Undo","batch":last[9]["edit"]["reason"]}),
    );
    let db = v.db(&token).unwrap();
    let today = targets(db, &token, DAY);
    assert_eq!(today.len(), 2);
    assert!(today.contains(&target(Kind::Activity, &run, 10, DAY)) && today.contains(&other));
    assert!(targets(db, &token, PREV).is_empty());
    let after = serde_json::to_value(crate::activity::list(db, None).unwrap()).unwrap();
    let rollback = after
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["edit"]["action"] == "tcxUndo" && e["edit"]["id"] == run)
        .unwrap();
    assert_eq!(rollback["edit"]["row"], row);
    assert_eq!(journal::resolve(db, &links[0]).unwrap(), None);
    assert_eq!(journal::resolve(db, &links[1]).unwrap(), Some(other));
    assert_eq!(store::verify(v.db(&token).unwrap()).unwrap(), 1);
}
