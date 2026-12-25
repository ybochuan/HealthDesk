//! Explicit, synthetic SQLCipher pressure run. Never reachable from a command.
use super::{
    runtime,
    store::{self, journal::*},
};
use rusqlite::params;
use std::time::Instant;

#[test]
#[ignore = "explicit local W12 SQLCipher capacity and latency run"]
fn w12_capacity_pressure() {
    let seed = std::env::var("HD_W12_PRESSURE_SEED").ok();
    let root = if let Some(id) = &seed {
        assert!(crate::is_id(id));
        let root = std::env::temp_dir().join(format!("healthdesk-e2e-{id}"));
        std::fs::create_dir(&root).unwrap();
        root
    } else {
        std::env::temp_dir().join(format!("w12-pressure-{}", crate::id().unwrap()))
    };
    let mut a = crate::Accounts::new(root.clone()).unwrap();
    let pass = "Demo-only-2026!";
    let m = a.authenticate("W12 capacity", pass, true).unwrap();
    let member = m.self_member_id.clone();
    let token = a.enter(&m.token, &member).unwrap().token;
    let db = a.current().unwrap().db(&token).unwrap();
    let mut measurements = vec![];
    let actor = crate::id().unwrap();
    let mut f = runtime::authored(chrono::Utc::now().timestamp()).unwrap();
    let day = f.city_day.clone();
    let time = f.fetched_at * 1000;

    let sid = |i: usize| format!("{i:032x}");
    let mut ids = vec![];
    for i in 0..2048 {
        let id = crate::id().unwrap();
        let row = serde_json::json!({"id":id,"kind":"weight","date":day,"time":format!("{:02}:{:02}",i/60%24,i%60),"zone":"Asia/Shanghai","offset":480,"values":["61.20"],"context":"","note":""});
        measurements.push(serde_json::from_value::<crate::Entry>(row).unwrap());
        ids.push(id);
    }
    crate::write(db, &measurements).unwrap();
    let tx = db.transaction().unwrap();
    store::enable(&tx, &actor, time).unwrap();
    for i in 0..4096 {
        f.revision = format!("fixture-{i}");
        let p = f.payload().unwrap();
        let keys = p.keys().unwrap();
        tx.prepare_cached("INSERT INTO weather_history_v1 VALUES(?,?,?,0,?,?,?,?,?,?,?,?,?,1,2)")
            .unwrap()
            .execute(params![
                sid(i),
                p.provider_id,
                p.product_id,
                p.city_id,
                p.zone,
                p.city_day,
                p.applicable_at_ms,
                p.source_at_ms,
                time,
                store::hex(keys.source),
                store::hex(keys.digest),
                serde_json::to_string(&p).unwrap()
            ])
            .unwrap();
    }
    for i in 0..20480 {
        let s = if i < 2048 { 0 } else { 1 + (i - 2048) % 4095 };
        let t = if i < 2048 { i } else { (i - 2048) / 4095 };
        tx.prepare_cached("INSERT INTO weather_context_link_v1 VALUES(?,?,'measurement',?,'1',?,1,2,?,?,?,'manual')").unwrap()
   .execute(params![sid(i+5000),sid(s),ids[t],day,time,time,actor]).unwrap();
    }
    for (table, col, kind, action, rev) in [
        ("weather_history_v1", "snapshot_id", "snapshot", "save", 0),
        ("weather_context_link_v1", "link_id", "link", "link", 0),
        ("weather_context_link_v1", "link_id", "link", "unlink", 1),
        ("weather_history_v1", "snapshot_id", "snapshot", "void", 1),
    ] {
        tx.execute(&format!("INSERT INTO weather_history_event_v1 SELECT NULL,lower(hex(randomblob(16))),0,1,?,?,{col},?,?,?,?,'manual' FROM {table}"),params![kind,action,rev,rev+1,time,actor]).unwrap();
    }
    tx.execute("WITH RECURSIVE n(i) AS (SELECT 2 UNION ALL SELECT i+1 FROM n WHERE i<16384) INSERT INTO weather_history_event_v1 SELECT NULL,lower(hex(randomblob(16))),0,1,'settings',CASE i%2 WHEN 0 THEN 'disable' ELSE 'enable' END,'1',i,i+1,?,?,'manual' FROM n",params![time,actor]).unwrap();
    tx.execute(
        "UPDATE weather_history_settings_v1 SET enabled=0,revision=16385",
        [],
    )
    .unwrap();
    tx.commit().unwrap();
    let start = Instant::now();
    assert_eq!(store::verify(db).unwrap(), 4096);
    println!(
        "full verification {:?}, bytes {}",
        start.elapsed(),
        std::fs::metadata(db.path().unwrap()).unwrap().len()
    );
    if seed.is_some() {
        return;
    }
    let mut owner = runtime::Owner::default();
    let history = serde_json::json!({"Page":{"query":{"History":{"from":day,"to":day,"cities":[],"basis":null,"provider":null}},"cursor":null,"limit":50}});
    let target = Target {
        day: day.clone(),
        kind: Kind::Measurement,
        id: ids[0].clone(),
        revision: 1,
    };
    let mut t = token;
    for cold in [false, true] {
        let mut samples = [vec![], vec![], vec![], vec![]];
        for i in 0..30 {
            if cold {
                let m = a.leave(&t).unwrap();
                t = a.enter(&m.token, &member).unwrap().token;
                owner.invalidate();
            }
            for (k, q) in [
                history.clone(),
                serde_json::json!({"Detail":sid(0)}),
                serde_json::json!({"Page":{"query":{"Links":sid(0)},"cursor":null,"limit":50}}),
                serde_json::json!({"Page":{"query":{"Reverse":target},"cursor":null,"limit":50}}),
            ]
            .into_iter()
            .enumerate()
            {
                let start = Instant::now();
                let out = owner.dispatch(&mut a, &t, q).unwrap();
                if k != 1 {
                    assert_eq!(out[0].as_array().unwrap().len(), 50)
                }
                let _ = serde_json::to_vec(&out).unwrap();
                let ms = start.elapsed().as_millis();
                println!("cold={cold} sample={i} query={k} ms={ms}");
                samples[k].push(ms);
            }
        }
        for (k, v) in samples.iter_mut().enumerate() {
            v.sort();
            println!(
                "cold={cold} query={k} p50={} p95={} max={}",
                v[14], v[28], v[29]
            );
            assert!(v[28] <= 300)
        }
    }
    let mut query = history.clone();
    let mut total = 0;
    let start = Instant::now();
    loop {
        let out = owner.dispatch(&mut a, &t, query.clone()).unwrap();
        total += out[0].as_array().unwrap().len();
        if out[1].is_null() {
            break;
        }
        query["Page"]["cursor"] = out[1].clone();
    }
    assert_eq!(total, 4096);
    println!("82 pages {:?}", start.elapsed());
    let start = Instant::now();
    let backup = a.backup_member_with_receipt(&t, pass).unwrap();
    println!("backup {:?}", start.elapsed());
    let m = a.leave(&t).unwrap();
    let start = Instant::now();
    let after = a
        .add_member(&m.token, "Capacity restore", "restore", &backup, pass)
        .unwrap();
    assert_eq!(after.members.len(), 2);
    println!("restore {:?}", start.elapsed());
    drop(a);
    std::fs::remove_dir_all(root).unwrap();
}
