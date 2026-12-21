use super::ledger::*;
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    io::Cursor,
    time::{Duration, Instant},
};
use tempfile::TempDir;

fn gold() -> BTreeMap<String, Value> {
    let rows: Vec<Value> =
        serde_json::from_str(include_str!("../../fixtures/mobile-ingest-r0/golden.json")).unwrap();
    rows.into_iter()
        .map(|v| (v["id"].as_str().unwrap().into(), v))
        .collect()
}
fn cases() -> Value {
    serde_json::from_str(include_str!(
        "../../fixtures/mobile-ingest-r0/scenarios.json"
    ))
    .unwrap()
}
fn edited(case: &Value) -> Value {
    let mut batch = gold()[case["base"].as_str().unwrap()]["batch"].clone();
    for (path, value) in case["set"].as_object().unwrap() {
        let path = format!("/{}", path.replace('.', "/"));
        if let Some(field) = batch.pointer_mut(&path) {
            *field = value.clone();
        } else {
            let (base, field) = path.rsplit_once('/').unwrap();
            batch.pointer_mut(base).unwrap()[field] = value.clone();
        }
    }
    if let Some(remove) = case["remove"].as_array() {
        for k in remove {
            let path = k.as_str().unwrap().replace('.', "/");
            let (base, field) = path.rsplit_once('/').unwrap();
            batch
                .pointer_mut(&format!("/{base}"))
                .unwrap()
                .as_object_mut()
                .unwrap()
                .remove(field);
        }
    }
    batch
}
fn batch() -> Value {
    gold()["weight"]["batch"].clone()
}
fn scratch() -> TempDir {
    tempfile::Builder::new()
        .prefix("hd-r1-fixture-")
        .tempdir()
        .unwrap()
}
fn runtime(d: &TempDir) -> Runtime {
    Runtime::open_fixture(d.path()).unwrap()
}
fn preview(h: &mut Runtime, s: &Lease, b: &Value) -> Result<Ticket, &'static str> {
    h.preview(s, Cursor::new(b.to_string()), || false)
}
fn submit(h: &mut Runtime, s: &Lease, b: &Value) -> Result<Outcome, &'static str> {
    let t = preview(h, s, b)?;
    h.confirm(s, t)
}

#[test]
fn all_r0_state_sequences_via_confirmed_offline_entry() {
    for seq in cases()["sequences"].as_array().unwrap() {
        let dir = scratch();
        let mut h = runtime(&dir);
        let mut saved = BTreeMap::new();
        for a in seq["attempts"].as_array().unwrap() {
            let b = edited(a);
            let member = if a["context"] == "A" {
                Member::A
            } else {
                Member::B
            };
            let s = h.enter(member);
            let key = (
                member,
                b["source"]["namespace"].to_string(),
                b["source"]["instance"].to_string(),
                b["batch_id"].to_string(),
            );
            let actual = match submit(&mut h, &s, &b) {
                Ok(o) if o.replayed => {
                    assert_eq!(Some(&o.receipt), saved.get(&key));
                    "replayed".to_string()
                }
                Ok(o) => {
                    let t = o.receipt["items"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|v| v.as_str().unwrap())
                        .collect::<Vec<_>>()
                        .join(",");
                    saved.insert(key, o.receipt);
                    t
                }
                Err(e) => e.to_string(),
            };
            assert_eq!(actual, a["expect"].as_str().unwrap(), "{}", seq["id"]);
        }
        let (mut entities, mut versions, mut receipts) = (0, 0, 0);
        for m in [Member::A, Member::B] {
            let s = h.enter(m);
            let c = h.counts(&s).unwrap();
            entities += c.0;
            versions += c.1;
            receipts += c.2;
        }
        assert_eq!(
            json!({"entities":entities,"versions":versions,"receipts":receipts}),
            seq["expected_counts"],
            "{}",
            seq["id"]
        );
    }
}

#[test]
fn preview_cancel_or_read_never_writes_or_leaks_across_a_switch() {
    let d = scratch();
    let mut h = runtime(&d);
    let a = h.enter(Member::A);
    let t = preview(&mut h, &a, &batch()).unwrap();
    assert_eq!(
        h.review(&a, &t).unwrap().projections[0],
        gold()["weight"]["projection"]
    );
    assert_eq!(h.counts(&a).unwrap(), (0, 0, 0));
    h.cancel(&a, t).unwrap();
    let t = preview(&mut h, &a, &batch()).unwrap();
    let b = h.enter(Member::B);
    assert_eq!(h.review(&a, &t).unwrap_err(), "locked");
    assert_eq!(h.confirm(&b, t).unwrap_err(), "invalid_preview");
    assert_eq!(h.counts(&b).unwrap(), (0, 0, 0));
}

#[test]
fn new_session_cannot_reuse_old_lease_or_preview_even_same_member() {
    let d = scratch();
    let mut h = runtime(&d);
    let s = h.enter(Member::A);
    let t = preview(&mut h, &s, &batch()).unwrap();
    h.revoke();
    assert_eq!(h.review(&s, &t).unwrap_err(), "locked");
    let again = h.enter(Member::A);
    assert_eq!(h.counts(&s).unwrap_err(), "locked");
    assert_eq!(h.confirm(&again, t).unwrap_err(), "invalid_preview");
    assert_eq!(h.counts(&again).unwrap(), (0, 0, 0));
}

#[test]
fn bounded_cancelled_and_malformed_input_has_no_side_effect() {
    let d = scratch();
    let mut h = runtime(&d);
    let a = h.enter(Member::A);
    assert!(h
        .preview(&a, Cursor::new(vec![b' '; 2 * 1024 * 1024 + 1]), || false)
        .is_err());
    assert_eq!(
        h.preview(&a, Cursor::new(batch().to_string()), || true)
            .unwrap_err(),
        "cancelled"
    );
    assert!(h
        .preview(
            &a,
            Cursor::new(br#"{"batch_id":"x","batch_id":"x"}"#),
            || false
        )
        .is_err());
    for c in cases()["invalid"].as_array().unwrap() {
        assert_eq!(
            preview(&mut h, &a, &edited(c)).unwrap_err(),
            c["expect"].as_str().unwrap(),
            "{}",
            c["id"]
        );
    }
    assert_eq!(h.counts(&a).unwrap(), (0, 0, 0));
}

#[test]
fn genuine_expiry_during_review_does_not_extend_foreground_activity() {
    let d = scratch();
    let mut h = runtime(&d);
    let s = h.enter(Member::A);
    let t = preview(&mut h, &s, &batch()).unwrap();
    let last = h.gate.last;
    for _ in 0..6 {
        assert!(h.review(&s, &t).is_ok());
        assert!(h.counts(&s).is_ok());
    }
    assert_eq!(h.gate.last, last);
    h.gate.last = Instant::now() - Duration::from_secs(901);
    assert_eq!(h.confirm(&s, t).unwrap_err(), "locked");
    let again = h.enter(Member::A);
    assert_eq!(h.counts(&again).unwrap(), (0, 0, 0));
}
#[test]
fn revoked_or_expired_at_commit_rolls_back_versions_and_receipt() {
    for revoke in [true, false] {
        let d = scratch();
        let mut h = runtime(&d);
        let s = h.enter(Member::A);
        let t = preview(&mut h, &s, &batch()).unwrap();
        let res = h.confirm_boundary(&s, t, |stage, g| {
            if stage == Boundary::BeforeCommit {
                if revoke {
                    g.revoke()
                } else {
                    g.last = Instant::now() - Duration::from_secs(901)
                }
            }
            Ok(())
        });
        assert_eq!(res.unwrap_err(), "locked");
        let s = h.enter(Member::A);
        assert_eq!(h.counts(&s).unwrap(), (0, 0, 0));
    }
}
#[test]
fn persisted_history_and_reads_are_member_scoped_and_exact() {
    let d = scratch();
    let mut h = runtime(&d);
    let a = h.enter(Member::A);
    let original = batch();
    let mut changed = original.clone();
    changed["events"][0]["revision"] = json!(2);
    changed["events"][0]["payload"]["value"] = json!("60125.100");
    changed["batch_id"] = json!("second");
    let first = submit(&mut h, &a, &original).unwrap().receipt;
    submit(&mut h, &a, &changed).unwrap();
    drop(h);
    let mut h = runtime(&d);
    assert_eq!(h.counts(&a).unwrap_err(), "locked");
    let b = h.enter(Member::B);
    assert!(h
        .history(&b, &original["source"], &original["events"][0]["identity"])
        .unwrap()
        .is_empty());
    let a = h.enter(Member::A);
    assert_eq!(
        h.history(&a, &original["source"], &original["events"][0]["identity"])
            .unwrap(),
        vec![
            (
                original["events"][0].clone(),
                gold()["weight"]["projection"].clone()
            ),
            (
                changed["events"][0].clone(),
                json!({"date":"2026-02-12","kilograms":"60.1251"})
            )
        ]
    );
    let replay = submit(&mut h, &a, &original).unwrap();
    assert!(replay.replayed);
    assert_eq!(replay.receipt, first);
}

#[test]
fn stale_preview_handle_cannot_replace_new_preview() {
    let d = scratch();
    let mut h = runtime(&d);
    let a = h.enter(Member::A);
    let old = preview(&mut h, &a, &batch()).unwrap();
    let new = preview(&mut h, &a, &gold()["sleep"]["batch"]).unwrap();
    assert_eq!(h.confirm(&a, old).unwrap_err(), "invalid_preview");
    assert!(h.confirm(&a, new).is_ok());
}

#[test]
#[ignore = "child-only interruption point; driven by abrupt_exit_before_and_after_commit"]
fn crash_child() {
    let Ok(tag) = std::env::var("HD_R1_CRASH_POINT") else {
        return;
    };
    let base = std::env::temp_dir().join(std::env::var("HD_R1_FIXTURE_NAME").unwrap());
    assert!(base
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .starts_with("hd-r1-fixture-"));
    assert_eq!(base.parent(), Some(std::env::temp_dir().as_path()));
    let mut h = Runtime::open_fixture(&base).unwrap();
    let s = h.enter(Member::A);
    let t = preview(&mut h, &s, &batch()).unwrap();
    let _ = h.confirm_boundary(&s, t, |stage, _| {
        if (tag == "uncommitted" && stage == Boundary::BeforeCommit)
            || (tag == "committed" && stage == Boundary::AfterCommit)
        {
            std::process::exit(76)
        }
        Ok(())
    });
    panic!("no interruption");
}
#[test]
fn abrupt_exit_before_and_after_commit_reopens_atomically_and_replays() {
    for (tag, expected) in [("uncommitted", (0, 0, 0)), ("committed", (1, 1, 1))] {
        let d = scratch();
        let mut h = runtime(&d);
        let a = h.enter(Member::A);
        assert!(!h.cipher_version().is_empty());
        assert_eq!(h.counts(&a).unwrap(), (0, 0, 0));
        drop(h);
        let code = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "tests::crash_child", "--ignored"])
            .env("HD_R1_CRASH_POINT", tag)
            .env("HD_R1_FIXTURE_NAME", d.path().file_name().unwrap())
            .status()
            .unwrap()
            .code();
        assert_eq!(code, Some(76));
        let mut h = runtime(&d);
        let a = h.enter(Member::A);
        assert_eq!(h.counts(&a).unwrap(), expected);
        let outcome = submit(&mut h, &a, &batch()).unwrap();
        assert_eq!(outcome.replayed, tag == "committed");
        assert_eq!(h.counts(&a).unwrap(), (1, 1, 1));
    }
}
#[test]
fn local_source_registration_is_not_controlled_by_json() {
    let d = scratch();
    let mut h = runtime(&d);
    let s = h.enter(Member::A);
    let mut b = batch();
    b["source"]["instance"] = json!("not-registered");
    assert_eq!(preview(&mut h, &s, &b).unwrap_err(), "unregistered_source");
    let t = preview(&mut h, &s, &batch()).unwrap();
    assert_eq!(
        h.confirm_boundary(&s, t, |p, g| {
            if p == Boundary::BeforeCommit {
                g.remove_source(Member::A, "fixture.scale", "demo-01");
            }
            Ok(())
        })
        .unwrap_err(),
        "unregistered_source"
    );
    assert_eq!(h.counts(&s).unwrap(), (0, 0, 0));
}
#[test]
fn revoked_after_commit_does_not_deliver_old_sessions_result() {
    let d = scratch();
    let mut h = runtime(&d);
    let s = h.enter(Member::A);
    let t = preview(&mut h, &s, &batch()).unwrap();
    assert_eq!(
        h.confirm_boundary(&s, t, |p, g| {
            if p == Boundary::AfterCommit {
                g.revoke()
            }
            Ok(())
        })
        .unwrap_err(),
        "locked"
    );
    let b = h.enter(Member::B);
    assert_eq!(h.counts(&b).unwrap(), (0, 0, 0));
    let a = h.enter(Member::A);
    assert!(submit(&mut h, &a, &batch()).unwrap().replayed);
}

#[test]
fn staged_job_checks_session_and_latest_request_on_delivery() {
    let d = scratch();
    let mut h = runtime(&d);
    let a = h.enter(Member::A);
    let job = h.begin(&a).unwrap();
    let worker = std::thread::spawn(move || job.read(Cursor::new(batch().to_string()), || false));
    let _b = h.enter(Member::B);
    assert_eq!(
        h.finish(worker.join().unwrap().unwrap()).unwrap_err(),
        "locked"
    );
    let a = h.enter(Member::A);
    let late = h
        .begin(&a)
        .unwrap()
        .read(Cursor::new(batch().to_string()), || false)
        .unwrap();
    let latest = preview(&mut h, &a, &gold()["sleep"]["batch"]).unwrap();
    assert_eq!(h.finish(late).unwrap_err(), "superseded");
    assert_eq!(
        h.review(&a, &latest).unwrap().batch,
        &gold()["sleep"]["batch"]
    );
    let ready = h
        .begin(&a)
        .unwrap()
        .read(Cursor::new(batch().to_string()), || false)
        .unwrap();
    h.discard(&a).unwrap();
    assert_eq!(h.finish(ready).unwrap_err(), "superseded");
    assert_eq!(h.counts(&a).unwrap(), (0, 0, 0));
}
#[test]
fn review_preserves_exact_values_origin_units_and_time_windows_for_all_kinds() {
    let d = scratch();
    let mut h = runtime(&d);
    let a = h.enter(Member::A);
    for row in gold().values() {
        let t = preview(&mut h, &a, &row["batch"]).unwrap();
        let r = h.review(&a, &t).unwrap();
        assert_eq!(r.batch, &row["batch"]);
        assert_eq!(r.projections, std::slice::from_ref(&row["projection"]));
    }
    assert_eq!(h.counts(&a).unwrap(), (0, 0, 0));
}
#[test]
fn each_fact_revision_keeps_its_original_batch_and_transport() {
    let d = scratch();
    let mut h = runtime(&d);
    let s = h.enter(Member::A);
    let b = batch();
    submit(&mut h, &s, &b).unwrap();
    let mut next = b.clone();
    next["batch_id"] = json!("bridge-update");
    next["source"]["channel"] = json!("device_bridge");
    next["events"][0]["revision"] = json!(2);
    submit(&mut h, &s, &next).unwrap();
    let mut replay = next.clone();
    replay["batch_id"] = json!("file-copy");
    replay["source"]["channel"] = json!("file");
    assert_eq!(
        submit(&mut h, &s, &replay).unwrap().receipt["items"],
        json!(["unchanged"])
    );
    drop(h);
    let mut h = runtime(&d);
    let s = h.enter(Member::A);
    assert_eq!(
        h.provenance(&s, &b["source"], &b["events"][0]["identity"])
            .unwrap(),
        vec![
            ("weight-01".into(), "fixture".into()),
            ("bridge-update".into(), "device_bridge".into())
        ]
    );
}
#[test]
fn temporary_encrypted_database_requires_the_fixture_key_on_reopen() {
    let d = scratch();
    let mut h = runtime(&d);
    let s = h.enter(Member::A);
    submit(&mut h, &s, &batch()).unwrap();
    drop(h);
    let path = d.path().join("offline-r1.fixture.db");
    let not_keyed =
        rusqlite::Connection::open_with_flags(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap();
    assert!(not_keyed
        .query_row("SELECT count(*) FROM sqlite_schema", [], |r| r
            .get::<_, i64>(0))
        .is_err());
    drop(not_keyed);
    let mut h = runtime(&d);
    let s = h.enter(Member::A);
    assert_eq!(h.counts(&s).unwrap(), (1, 1, 1));
}

#[test]
fn non_integer_minutes_keep_the_same_preview_and_persisted_value_after_reopen() {
    let dir = scratch();
    let mut h = runtime(&dir);
    let a = h.enter(Member::A);
    let mut b = gold()["sleep"]["batch"].clone();
    let p = &mut b["events"][0]["payload"];
    p["start"]["utc"] = json!("2026-11-01T04:00:00.000Z");
    p["end"]["utc"] = json!("2026-11-01T04:01:04.000Z");
    p["start"]["zone"] = Value::Null;
    p["end"]["zone"] = Value::Null;
    p["start"]["offset_min"] = json!(-240);
    p["end"]["offset_min"] = json!(-240);
    p["stages"] = json!([
        {"kind":"light","start":"2026-11-01T04:00:00.000Z","end":"2026-11-01T04:00:06.000Z"},
        {"kind":"rem","start":"2026-11-01T04:00:12.000Z","end":"2026-11-01T04:00:24.000Z"}
    ]);
    let t = preview(&mut h, &a, &b).unwrap();
    let original = h.review(&a, &t).unwrap().projections[0].clone();
    assert_eq!(original["elapsed_minutes"], json!(64000f64 / 60000f64));
    assert_eq!(original["staged_minutes"], json!(0.3));
    h.confirm(&a, t).unwrap();
    drop(h);
    let db = rusqlite::Connection::open(dir.path().join("offline-r1.fixture.db")).unwrap();
    db.pragma_update(None, "key", "synthetic R1 fixture only")
        .unwrap();
    let stored: String = db
        .query_row("SELECT projection FROM facts", [], |r| r.get(0))
        .unwrap();
    let exact: Value = serde_json::from_str(&stored).unwrap();
    assert_eq!(exact["elapsed_ms"], 64000);
    assert_eq!(exact["staged_ms"], 18000);
    assert_eq!(exact["iana_tzdb"], "2026f");
    drop(db);
    let mut h = runtime(&dir);
    let a = h.enter(Member::A);
    let facts = h
        .history(&a, &b["source"], &b["events"][0]["identity"])
        .unwrap();
    assert_eq!(facts, vec![(b["events"][0].clone(), original)]);
}

#[test]
fn a_kind_change_for_the_same_source_observation_needs_review_and_rolls_back() {
    let dir = scratch();
    let mut h = runtime(&dir);
    let a = h.enter(Member::A);
    let original = batch();
    submit(&mut h, &a, &original).unwrap();
    let mut update = original.clone();
    update["batch_id"] = json!("cross-kind");
    let mut incompatible = original["events"][0].clone();
    incompatible["revision"] = json!(23);
    incompatible["payload"] = gold()["sleep"]["batch"]["events"][0]["payload"].clone();
    let mut other = original["events"][0].clone();
    other["identity"]["external_id"] = json!("new-independent-weight");
    update["events"] = json!([other, incompatible]);
    assert_eq!(submit(&mut h, &a, &update).unwrap_err(), "needs_review");
    assert_eq!(h.counts(&a).unwrap(), (1, 1, 1));
    let old = h
        .history(&a, &original["source"], &original["events"][0]["identity"])
        .unwrap();
    assert_eq!(old.len(), 1);
    assert_eq!(old[0].0, original["events"][0]);
}

#[test]
fn a_legacy_timezone_receipt_replays_without_reprojecting_or_accepting_new_invalid_data() {
    let dir = scratch();
    let mut h = runtime(&dir);
    let a = h.enter(Member::A);
    let mut old = batch();
    old["events"][0]["payload"]["at"] = json!({
        "utc":"2026-11-15T07:30:00.000Z","zone":"America/Vancouver","offset_min":-480
    });
    // Existing v2025b fixture data, in the originally shipped R1 shape. Seed it
    // directly to exercise reopening without a new validator rewriting history.
    drop(h);
    let path = dir.path().join("offline-r1.fixture.db");
    let connection = rusqlite::Connection::open(path).unwrap();
    connection
        .pragma_update(None, "key", "synthetic R1 fixture only")
        .unwrap();
    let saved_view = json!({"date":"2026-11-14","kilograms":"60.125"});
    let saved_receipt = json!({"batch_id":old["batch_id"],"items":["inserted"]});
    let source = &old["source"];
    let event = &old["events"][0];
    connection
        .execute(
            "INSERT INTO receipts(member,ns,instance,batch_id,body,result) VALUES(1,?,?,?,?,?)",
            rusqlite::params![
                source["namespace"].as_str(),
                source["instance"].as_str(),
                old["batch_id"].as_str(),
                old.to_string(),
                saved_receipt.to_string()
            ],
        )
        .unwrap();
    connection.execute("INSERT INTO facts(member,ns,instance,ident,version,event,projection,first_batch) VALUES(1,?,?,?,1,?,?,?)",
        rusqlite::params![source["namespace"].as_str(),source["instance"].as_str(),event["identity"].to_string(),event.to_string(),saved_view.to_string(),old["batch_id"].as_str()]).unwrap();
    drop(connection);
    let mut h = runtime(&dir);
    assert_eq!(h.counts(&a).unwrap_err(), "locked");
    let b = h.enter(Member::B);
    assert_eq!(submit(&mut h, &b, &old).unwrap_err(), "TIME");
    assert_eq!(h.counts(&b).unwrap(), (0, 0, 0));
    let a = h.enter(Member::A);
    let t = preview(&mut h, &a, &old).unwrap();
    assert_eq!(
        h.review(&a, &t).unwrap().projections,
        std::slice::from_ref(&saved_view)
    );
    let o = h.confirm(&a, t).unwrap();
    assert!(o.replayed);
    assert_eq!(o.receipt, saved_receipt);
    let mut other = old.clone();
    other["events"][0]["payload"]["value"] = json!("60126");
    assert_eq!(submit(&mut h, &a, &other).unwrap_err(), "batch_conflict");
    other["batch_id"] = json!("old-offset-new-id");
    assert_eq!(submit(&mut h, &a, &other).unwrap_err(), "TIME");
    assert_eq!(h.counts(&a).unwrap(), (1, 1, 1));
    assert_eq!(
        h.history(&a, source, &event["identity"]).unwrap(),
        vec![(event.clone(), saved_view)]
    );
}

#[test]
#[ignore = "run after integrating the R0 raw vectors: cargo test ... shared_r0_vectors -- --ignored"]
fn shared_r0_vectors_and_independent_observations() {
    let inputs = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../fixtures/mobile-ingest-r0/raw-cases.json");
    let raw: Vec<Value> =
        serde_json::from_slice(&std::fs::read(inputs).expect("integrate the R0 fixtures first"))
            .unwrap();
    assert!(!raw.is_empty());
    for case in raw {
        let actual = match super::contract::decode(case["source"].as_str().unwrap().as_bytes()) {
            Ok(_) => "accepted",
            Err(code) => code,
        };
        assert_eq!(actual, case["expect"], "{}", case["id"]);
    }
    let dir = scratch();
    let mut h = runtime(&dir);
    let a = h.enter(Member::A);
    let all = gold();
    for row in all.values() {
        let t = preview(&mut h, &a, &row["batch"]).expect(row["id"].as_str().unwrap());
        assert_eq!(
            h.review(&a, &t).unwrap().projections,
            std::slice::from_ref(&row["projection"])
        );
        assert_eq!(
            h.confirm(&a, t).expect(row["id"].as_str().unwrap()).receipt["items"],
            json!(["inserted"])
        );
    }
    let n = all.len() as i64;
    assert_eq!(h.counts(&a).unwrap(), (n, n, n));
}
