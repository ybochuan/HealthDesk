// File-backed SQLCipher, synthetic R0 fixture only. Public authority never comes from the wire.
use super::*;
fn g(i: usize) -> Group {
    let sample: Value = serde_json::from_str(include_str!(
        "../../../../p0/fixtures/mobile-ingest-r0/golden.json"
    ))
    .unwrap();
    let raw = serde_json::to_vec(&sample[i]["batch"]).unwrap();
    group(&raw)
}
fn group(raw: &[u8]) -> Group {
    let (batch, projections, digest) = crate::ingest_contract::validate_batch(raw).unwrap();
    Group {
        slot_id: "a".repeat(32),
        slot_label: "Synthetic".into(),
        claimed_mode: "delegate".into(),
        wire_digest: hex(raw),
        package_id: "b".repeat(32),
        batch,
        projections,
        digest,
    }
}
fn revised(g: &Group, batch: &str, r: i64, weight: &str) -> Group {
    let mut v = g.batch.clone();
    v["batch_id"] = serde_json::json!(batch);
    v["events"][0]["revision"] = serde_json::json!(r);
    v["events"][0]["payload"]["value"] = serde_json::json!(weight);
    group(&serde_json::to_vec(&v).unwrap())
}
struct Temp(std::path::PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!("healthdesk-r2-ledger-{}", crate::id().unwrap()));
        std::fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn setup(t: &Temp) -> (crate::Vault, String, String, crate::OperationGuard) {
    let mut v = crate::Vault::new(t.0.clone()).unwrap();
    let s = v.unlock(None, "Synthetic member secret!").unwrap();
    let check = v.operation_guard(&s.token).unwrap();
    (v, s.token, s.profile, check)
}
#[test]
fn group_atomicity_revision_source_identity_and_exact_replay() -> Result<()> {
    let tmp = Temp::new();
    let (mut vault, t, m, check) = setup(&tmp);
    let db = vault.db(&t)?;
    let actor = "c".repeat(32);
    let x = g(0);
    let r = commit(db, &check, &x, &actor, &m)?;
    assert_eq!(r.inserted, 1);
    let mut reordered = x.batch.clone();
    let ns = reordered.as_object_mut().unwrap().remove("source").unwrap();
    reordered["source"] = ns;
    // Same parsed content, a different byte stream / outer file identity.
    let mut same = group(&serde_json::to_vec_pretty(&reordered).unwrap());
    same.slot_label = "Renamed".into();
    assert_ne!(same.wire_digest, x.wire_digest);
    assert!(commit(db, &check, &same, &actor, &m)?.replayed);
    let stale = revised(&x, "batch-later", 1, "61000");
    assert!(commit(db, &check, &stale, &actor, &m).is_err());
    let rev = revised(&x, "batch-later", 2, "60125.000");
    assert_eq!(commit(db, &check, &rev, &actor, &m)?.revised, 1);
    let stale_batch = revised(&x, "batch-stale", 1, "50000");
    assert!(commit(db, &check, &stale_batch, &actor, &m).is_err());
    let mut mixed = rev.batch.clone();
    mixed["batch_id"] = json!("broken");
    mixed["events"][0]["identity"]["external_id"] = json!("unused");
    mixed["events"]
        .as_array_mut()
        .unwrap()
        .push(stale.batch["events"][0].clone());
    assert!(commit(
        db,
        &check,
        &group(&serde_json::to_vec(&mixed).unwrap()),
        &actor,
        &m
    )
    .is_err());
    let mut different = x.batch.clone();
    different["source"]["instance"] = json!("other-device");
    assert_eq!(
        commit(
            db,
            &check,
            &group(&serde_json::to_vec(&different).unwrap()),
            &actor,
            &m
        )?
        .inserted,
        1
    );
    let items = history(db, &check, None, 10)?;
    assert_eq!(items.len(), 3);
    assert_eq!(items[1].version, 2);
    assert_eq!(items[2].event["payload"]["value"], "60125.00");
    assert_eq!(items[2].slot_label, "Synthetic");
    assert!(!items[2].submitter_verified);
    assert_eq!(history(db, &check, Some(items[1].seq), 10)?.len(), 1);
    assert!(commit(
        db,
        &check,
        &revised(&x, "weight-01", 3, "77777"),
        &actor,
        &m
    )
    .is_err());
    assert!(commit(db, &check, &x, &actor, &m)?.replayed);
    Ok(())
}
#[test]
fn ledger_backup_rebuild_truncation_and_member_authority() -> Result<()> {
    let tmp = Temp::new();
    let (mut v, t, m, check) = setup(&tmp);
    commit(v.db(&t)?, &check, &g(0), &"c".repeat(32), &m)?;
    let expected = copy(v.db(&t)?, None)?;
    let arc = v.backup(&t, "Synthetic archive pass!")?;
    v.lock();
    assert!(check.check().is_err());
    let other = v.unlock(None, "Synthetic member secret!")?;
    let g2 = v.operation_guard(&other.token)?;
    assert!(history(v.db(&other.token)?, &g2, None, 10)?.is_empty());
    assert!(history(v.db(&other.token)?, &check, None, 10).is_err());
    v.lock();
    let restored = v.restore(&arc, "Synthetic archive pass!", "Synthetic restored pass!")?;
    let new = v.unlock(Some(restored), "Synthetic restored pass!")?;
    let g3 = v.operation_guard(&new.token)?;
    assert_eq!(copy(v.db(&new.token)?, None)?, expected);
    assert_eq!(history(v.db(&new.token)?, &g3, None, 10)?.len(), 1);
    v.db(&new.token)?
        .execute("DELETE FROM r2_fact", [])
        .storage()?;
    assert!(copy(v.db(&new.token)?, None).is_err());
    assert!(v.backup(&new.token, "Synthetic archive pass!").is_err());
    Ok(())
}

#[test]
fn all_golden_frozen_data_receipts_copies_and_corruption() -> Result<()> {
    let tmp = Temp::new();
    let (mut v, t, m, check) = setup(&tmp);
    let actor = "c".repeat(32);
    let db = v.db(&t)?;
    let golden: Vec<Value> = serde_json::from_str(include_str!(
        "../../../../p0/fixtures/mobile-ingest-r0/golden.json"
    ))
    .unwrap();
    assert_eq!(golden.len(), 10);
    assert!(db.execute("CREATE TABLE R2_UNRECOGNIZED(x)", []).is_ok());
    assert!(check_schema(db, raw(db)?).is_err());
    db.execute("DROP TABLE R2_UNRECOGNIZED", []).storage()?;
    for (i, expected) in golden.iter().enumerate() {
        let grp = g(i);
        assert_eq!(commit(db, &check, &grp, &actor, &m)?.inserted, 1);
        assert_eq!(
            frozen(db, &grp.batch)?.unwrap()[0]["view"],
            expected["projection"]
        );
    }
    let mut new = g(0).batch;
    new["batch_id"] = json!("reconfirm-only");
    let mut grp = group(&serde_json::to_vec(&new).unwrap());
    let r = commit(db, &check, &grp, &actor, &m)?;
    assert_eq!((r.inserted, r.revised, r.unchanged), (0, 0, 1));
    // Current TZ rules are not needed to reuse an exact, approved stored batch.
    grp.projections.clear();
    assert!(commit(db, &check, &grp, &actor, &m)?.replayed);
    let rs = receipts(db, &check, None, 2)?;
    assert_eq!(rs[0].unchanged, 1);
    assert_eq!(rs[0].seq, 11);
    assert_eq!(history(db, &check, None, 20)?.len(), 10);
    let dt0 = copy(db, None)?;
    let b = v.backup(&t, "Synthetic backup password")?;
    v.lock();
    let other = v.restore(
        &b,
        "Synthetic backup password",
        "Synthetic restored password",
    )?;
    let out = v.unlock(Some(other), "Synthetic restored password")?;
    let ok = v.operation_guard(&out.token)?;
    let db = v.db(&out.token)?;
    assert_eq!(copy(db, None)?, dt0);
    assert_eq!(receipts(db, &ok, None, 20)?.len(), 11);
    // Remove a middle fact: the final index stays unchanged, but exact replay cannot pass.
    let bad_tx = db.transaction().storage()?;
    bad_tx
        .execute("DELETE FROM r2_fact WHERE seq=3", [])
        .storage()?;
    assert!(frozen(&bad_tx, &g(0).batch).is_err());
    bad_tx.rollback().storage()?;
    let bad_tx = db.transaction().storage()?;
    bad_tx
        .execute(
            "UPDATE r2_receipt SET payload=replace(payload,'Synthetic','altered') WHERE seq=1",
            [],
        )
        .storage()?;
    assert!(frozen(&bad_tx, &g(0).batch).is_err());
    assert!(copy(&bad_tx, None).is_err());
    bad_tx.rollback().storage()?;
    Ok(())
}

#[test]
fn combined_profile_markers_survive_ledger_private_cycle_link_and_restore() -> Result<()> {
    let tmp = Temp::new();
    let (mut v, t, m, check) = setup(&tmp);
    commit(v.db(&t)?, &check, &g(0), &"c".repeat(32), &m)?;
    assert_eq!(raw(v.db(&t)?)?, 411);
    let cycle=serde_json::from_value(json!({"collection":"cycle","operation":crate::id()?,"id":crate::id()?,"expected":0,
        "action":"create","reason":"","period":{"start":"2001-01-01","end":"2001-01-04","confirmed":true,"gap":"complete","notes":"synthetic","summary":""}})).unwrap();
    v.save_member_record(&t, cycle, None)?;
    assert_eq!(raw(v.db(&t)?)?, 511);
    v.private_init(
        &t,
        crate::PrivateModule::SafetyCard,
        "Synthetic independent private password",
        "",
    )?;
    assert_eq!(raw(v.db(&t)?)?, 515);
    // Existing v211 fixture represents an initialized optional link index. Its normal
    // backup-copy hook initializes the real destination using ensure(), preserving all flags.
    let old = Connection::open_in_memory().storage()?;
    old.execute_batch("CREATE TABLE member_cabinet_link_events(seq INTEGER PRIMARY KEY,operation TEXT NOT NULL UNIQUE,payload TEXT NOT NULL); PRAGMA user_version=211").storage()?;
    let tx = v.db(&t)?.transaction().storage()?;
    crate::cabinet_links::copy(&old, Some(&tx))?;
    tx.commit().storage()?;
    assert_eq!(raw(v.db(&t)?)?, 715);
    let digest = copy(v.db(&t)?, None)?;
    let archived = v.backup(&t, "Synthetic archive password")?;
    v.lock();
    let member = v.restore(
        &archived,
        "Synthetic archive password",
        "Synthetic new archive secret",
    )?;
    let session = v.unlock(Some(member), "Synthetic new archive secret")?;
    let db = v.db(&session.token)?;
    assert_eq!(raw(db)?, 715);
    assert_eq!(copy(db, None)?, digest);
    // Layout marker without complete physical tables refuses to open.
    db.execute("DROP TABLE r2_head", []).storage()?;
    assert!(check_schema(db, 715).is_err());
    Ok(())
}

#[test]
fn frozen_daily_steps_reject_non_midnight_or_cross_zone_even_with_consistent_duration() -> Result<()>
{
    let good = g(5);
    let v = &good.projections[0];
    let mut e = good.batch["events"][0].clone();
    check_projection(&e, v)?;
    for k in ["start", "end"] {
        let s = &mut e["payload"][k]["utc"];
        let later = chrono::DateTime::parse_from_rfc3339(s.as_str().unwrap()).unwrap()
            + chrono::TimeDelta::hours(1);
        *s = json!(later
            .to_utc()
            .to_rfc3339_opts(chrono::SecondsFormat::Millis, true));
    }
    assert!(check_projection(&e, v).is_err());
    let mut e = good.batch["events"][0].clone();
    e["payload"]["end"]["zone"] = json!("UTC");
    assert!(check_projection(&e, v).is_err());
    Ok(())
}

#[test]
fn ia4_combined_1515_device_private_cycle_link_roundtrip() -> Result<()> {
    let tmp = Temp::new();
    let (mut v, t, m, check) = setup(&tmp);
    commit(v.db(&t)?, &check, &g(0), &"c".repeat(32), &m)?;
    assert_eq!(raw(v.db(&t)?)?, 411);
    let cycle=serde_json::from_value(json!({"collection":"cycle","operation":crate::id()?,"id":crate::id()?,"expected":0,
        "action":"create","reason":"","period":{"start":"2001-01-01","end":"2001-01-04","confirmed":true,"gap":"complete","notes":"synthetic","summary":""}})).unwrap();
    v.save_member_record(&t, cycle, None)?;
    assert_eq!(raw(v.db(&t)?)?, 511);
    v.private_init(
        &t,
        crate::PrivateModule::SafetyCard,
        "Synthetic independent private password",
        "",
    )?;
    assert_eq!(raw(v.db(&t)?)?, 515);
    // Existing v211 fixture represents an initialized optional link index. Its normal
    // backup-copy hook initializes the real destination using ensure(), preserving all flags.
    let old = Connection::open_in_memory().storage()?;
    old.execute_batch("CREATE TABLE member_cabinet_link_events(seq INTEGER PRIMARY KEY,operation TEXT NOT NULL UNIQUE,payload TEXT NOT NULL); PRAGMA user_version=211").storage()?;
    let tx = v.db(&t)?.transaction().storage()?;
    crate::cabinet_links::copy(&old, Some(&tx))?;
    tx.commit().storage()?;
    assert_eq!(raw(v.db(&t)?)?, 715);
    let tx = v.db(&t)?.transaction().storage()?;
    let mut b = g(1).batch; b["source"]["channel"] = json!("device_bridge");
    let bridge = group(&serde_json::to_vec(&b).unwrap());
    commit_tx(&tx,&check,&bridge,&"c".repeat(32),&m,Some(DeviceOrigin{partition:"e".repeat(64),generation:1}))?;
    tx.commit().storage()?;
    assert_eq!(raw(v.db(&t)?)?,1515);
    let digest = copy(v.db(&t)?, None)?;
    let archived = v.backup(&t, "Synthetic archive password")?;
    v.lock();
    let member = v.restore(
        &archived,
        "Synthetic archive password",
        "Synthetic new archive secret",
    )?;
    let session = v.unlock(Some(member), "Synthetic new archive secret")?;
    let db = v.db(&session.token)?;
    assert_eq!(raw(db)?, 1515);
    assert_eq!(copy(db, None)?, digest);
    // Layout marker without complete physical tables refuses to open.
    db.execute("DROP TABLE r2_head", []).storage()?;
    assert!(check_schema(db, 1515).is_err());
    Ok(())
}
