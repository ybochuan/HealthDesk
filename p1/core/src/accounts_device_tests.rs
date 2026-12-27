use super::accounts_device::{DeviceScopeInput, PhoneCredential, PhoneRenewal};
fn issued(v: PhoneRenewal) -> PhoneCredential {
    match v {
        PhoneRenewal::Issued(c) => c,
        _ => panic!("expected an issued credential"),
    }
}

use super::*;
use crate::device_transport::VerifiedPeer;
struct Tmp(PathBuf);
impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
const PASSWORD: &str = "Synthetic R3 household";
fn setup() -> Result<(Tmp, Accounts, Family)> {
    let d = Tmp(std::env::temp_dir().join(format!("hd-r3-{}", id()?)));
    let mut a = Accounts::new(d.0.clone())?;
    let f = a.authenticate("R3 demo", PASSWORD, true)?;
    let f = a.add_member_labeled(&f.token, "Twin", "child", "", "", "A")?;
    let f = a.add_member_labeled(&f.token, "Twin", "child", "", "", "B")?;
    Ok((d, a, f))
}
fn scope(member: &str, src: &str) -> DeviceScopeInput {
    DeviceScopeInput {
        member_id: member.into(),
        expected_revision: 1,
        mode: "delegate".into(),
        capture: "manual".into(),
        source_namespace: "fixture.scale".into(),
        source_instance: src.into(),
        metrics: vec!["weight".into()],
        from_utc: "2026-01-01T00:00:00.000Z".into(),
        to_utc: "2026-12-31T23:59:59.999Z".into(),
        one_time: false,
        valid_days: 80,
        consent_confirmed: true,
    }
}
fn peer(ch: char) -> VerifiedPeer {
    VerifiedPeer::synthetic(&ch.to_string().repeat(64))
}
fn grant(
    a: &mut Accounts,
    t: &str,
    p: &VerifiedPeer,
    s: DeviceScopeInput,
    slot: &str,
) -> Result<PhoneCredential> {
    let b = a.device_pair_begin(t, s)?;
    let q = a.device_pair_start(p, &b.challenge, slot)?;
    a.device_pair_approve(t, &q.pairing_id, p.fingerprint())?;
    a.device_pair_complete(p, &q.pairing_id)?
        .ok_or(ec::DEVICE_BINDING_DENIED)
}
#[test]
fn menu_and_phone_both_confirm_exact_peer_then_revoke_only_one_binding() -> Result<()> {
    let (_dir, mut a, f) = setup()?;
    let t = &f.token;
    let one = &f.members[1].id;
    let two = &f.members[2].id;
    assert!(!a.device_registry(t)?.window_open);
    assert!(a.device_pair_begin(t, scope(one, "family-a")).is_err());
    a.device_agent_open(t)?;
    let p = peer('a');
    let wrong = peer('b');
    let offer = a.device_pair_begin(t, scope(one, "family-a"))?;
    let first = a.device_pair_start(&p, &offer.challenge, &"1".repeat(32))?;
    for _ in 0..6 {
        assert!(a.device_pair_complete(&p, &first.pairing_id)?.is_none());
    }
    assert!(a
        .device_pair_approve(t, &first.pairing_id, wrong.fingerprint())
        .is_err());
    a.device_pair_approve(t, &first.pairing_id, p.fingerprint())?;
    assert!(a.device_pair_complete(&wrong, &first.pairing_id).is_err());
    let c = a
        .device_pair_complete(&p, &first.pairing_id)?
        .ok_or(ec::DEVICE_BINDING_DENIED)?;
    // A retry by the same holder recovers, but cannot enroll a second binding.
    assert!(a.device_pair_complete(&wrong, &first.pairing_id).is_err());
    let retry = a.device_pair_complete(&p, &first.pairing_id)?.unwrap();
    assert_eq!(retry.binding_id, c.binding_id);
    assert_eq!(retry.generation, c.generation);
    assert_ne!(retry.credential, c.credential);
    assert!(a.device_pair_complete(&p, &first.pairing_id).is_err());
    let d = grant(&mut a, t, &p, scope(two, "family-b"), &"2".repeat(32))?;
    let book = a.device_registry(t)?;
    assert_eq!(book.bindings.len(), 2);
    assert_eq!(book.bindings[0].device_id, book.bindings[1].device_id);
    assert!(a.device_renew(&wrong, &c.binding_id, c.generation).is_err());
    let mut s = scope(two, "family-a");
    s.capture = "system".into();
    assert!(a.device_pair_begin(t, s).is_err());
    assert!(grant(&mut a, t, &p, scope(two, "family-a"), &"3".repeat(32)).is_err());
    a.device_binding_change(t, &c.binding_id, c.generation, "pause")?;
    assert!(a.device_renew(&p, &c.binding_id, c.generation).is_err());
    a.device_binding_change(t, &c.binding_id, c.generation + 1, "resume")?;
    assert!(
        matches!(a.device_renew(&p,&c.binding_id,c.generation)?,PhoneRenewal::CurrentGeneration(n) if n==c.generation+2)
    );
    let newer = issued(a.device_renew(&p, &c.binding_id, c.generation + 2)?);
    assert!(a
        .device_binding_change(t, &c.binding_id, c.generation, "revoke")
        .is_err());
    a.device_binding_change(t, &c.binding_id, newer.generation, "revoke")?;
    assert!(a
        .device_binding_change(t, &c.binding_id, newer.generation + 1, "resume")
        .is_err());
    assert!(a.device_renew(&p, &d.binding_id, d.generation).is_ok());
    Ok(())
}
#[test]
fn pair_and_credential_do_not_survive_lock_and_archive_or_new_family_restore() -> Result<()> {
    let (_d, mut a, f) = setup()?;
    let t = &f.token;
    let m = f.members[1].id.clone();
    let p = peer('c');
    a.device_agent_open(t)?;
    let c = grant(&mut a, t, &p, scope(&m, "original"), &"3".repeat(32))?;
    let g = a.r3_window_guard()?;
    a.device_agent_close();
    assert!(g.check().is_err());
    assert!(a.device_renew(&p, &c.binding_id, c.generation).is_err());
    a.device_agent_open(t)?;
    let f = a.change_member_state(t, &m, 1, true)?;
    assert!(a.device_renew(&p, &c.binding_id, c.generation).is_err());
    let f = a.change_member_state(&f.token, &m, 2, false)?;
    assert!(a.device_renew(&p, &c.binding_id, c.generation).is_err());
    let b = a.backup_family(
        &f.token,
        vec![f.self_member_id.clone(), m],
        "Synthetic family pack",
    )?;
    let v = a.preview_family_backup(&f.token, &b, "Synthetic family pack")?;
    a.restore_family(
        &f.token,
        &b,
        "Synthetic family pack",
        "R3 clean",
        "Synthetic clean login",
        &v.digest,
    )?;
    let g = a.authenticate("R3 clean", "Synthetic clean login", false)?;
    assert!(a.device_registry(&g.token)?.bindings.is_empty());
    a.device_agent_open(&g.token)?;
    assert!(a.device_renew(&p, &c.binding_id, c.generation).is_err());
    a.lock_current();
    assert!(a.r3_window_guard().is_err());
    Ok(())
}

#[test]
fn challenge_cancellation_failed_attempts_and_duplicate_enrollment_are_bounded() -> Result<()> {
    let (_d, mut a, m) = setup()?;
    let t = &m.token;
    let target = &m.members[1].id;
    let p = peer('e');
    let q = a
        .signed
        .as_ref()
        .unwrap()
        .db
        .query_row("PRAGMA user_version", [], |r| r.get::<_, u32>(0))
        .storage()?;
    assert_eq!(q, 2);
    a.device_agent_open(t)?;
    assert_eq!(
        a.signed
            .as_ref()
            .unwrap()
            .db
            .query_row("PRAGMA user_version", [], |r| r.get::<_, u32>(0))
            .storage()?,
        3
    );
    let old = a.device_pair_begin(t, scope(target, "instrument"))?;
    let fresh = a.device_pair_begin(t, scope(target, "instrument"))?;
    a.device_pair_cancel(t, &old.request_id)?;
    for _ in 0..4 {
        assert!(matches!(
            a.device_pair_start(&p, &"f".repeat(32), &"1".repeat(32)),
            Err(ec::DEVICE_BINDING_DENIED)
        ));
    }
    assert!(matches!(
        a.device_pair_start(&p, &"f".repeat(32), &"1".repeat(32)),
        Err(ec::DEVICE_PAIR_RATE_LIMITED)
    ));
    assert!(matches!(
        a.device_pair_start(&p, &fresh.challenge, &"1".repeat(32)),
        Err(ec::DEVICE_PAIR_RATE_LIMITED)
    ));
    let c = grant(&mut a, t, &p, scope(target, "instrument"), &"1".repeat(32))?;
    assert!(matches!(
        grant(&mut a, t, &p, scope(target, "instrument"), &"1".repeat(32)),
        Err(ec::RECORD_STATE_CONFLICT)
    ));
    let renewed = issued(a.device_renew(&p, &c.binding_id, c.generation)?);
    assert_ne!(c.credential, renewed.credential);
    let s = a.signed.as_ref().unwrap();
    assert!(accounts_device::authorized(
        &s.db,
        &s.device,
        &m.account_id,
        &p,
        &c.credential,
        &c.binding_id,
        c.generation
    )
    .is_err());
    assert!(accounts_device::authorized(
        &s.db,
        &s.device,
        &m.account_id,
        &peer('f'),
        &renewed.credential,
        &c.binding_id,
        c.generation
    )
    .is_err());
    assert!(accounts_device::authorized(
        &s.db,
        &s.device,
        &m.account_id,
        &p,
        &renewed.credential,
        &c.binding_id,
        c.generation
    )
    .is_ok());
    let stored: String =
        s.db.query_row(
            "SELECT scope_json FROM r3_bindings WHERE id=?",
            [&c.binding_id],
            |r| r.get(0),
        )
        .storage()?;
    assert!(!stored.contains(&renewed.credential));
    Ok(())
}

#[test]
fn account_v2_with_mixed_case_reserved_r3_schema_refuses_login_without_rewriting_it() -> Result<()>
{
    let (_d, mut a, _m) = setup()?;
    a.signed
        .as_ref()
        .unwrap()
        .db
        .execute("CREATE TABLE R3_receiver(unexpected TEXT)", [])
        .storage()?;
    a.logout();
    assert!(matches!(
        a.authenticate("R3 demo", PASSWORD, false),
        Err(ec::ACCOUNT_SCHEMA_UNSUPPORTED)
    ));
    Ok(())
}

#[test]
fn pairing_and_renew_require_an_existing_member_file() -> Result<()> {
    let (_dir, mut a, f) = setup()?;
    let m = f.members[1].id.clone();
    let token = &f.token;
    let peer = peer('d');
    let path = a.signed.as_ref().unwrap().vault.path(&m, false)?;
    let moved = path.with_extension("kept-fixture");
    let hide = || fs::rename(&path, &moved).unwrap();
    let restore = || fs::rename(&moved, &path).unwrap();
    a.device_agent_open(token)?;
    hide();
    assert!(a
        .device_pair_begin(token, scope(&m, "local-scale"))
        .is_err());
    restore();
    let offer = a.device_pair_begin(token, scope(&m, "local-scale"))?;
    hide();
    assert!(a
        .device_pair_start(&peer, &offer.challenge, &"a".repeat(32))
        .is_err());
    restore();
    let req = a.device_pair_start(&peer, &offer.challenge, &"a".repeat(32))?;
    hide();
    assert!(a
        .device_pair_approve(token, &req.pairing_id, peer.fingerprint())
        .is_err());
    restore();
    a.device_pair_approve(token, &req.pairing_id, peer.fingerprint())?;
    hide();
    assert!(a.device_pair_complete(&peer, &req.pairing_id).is_err());
    restore();
    assert!(a.device_registry(token)?.bindings.is_empty());
    let c = grant(
        &mut a,
        token,
        &peer,
        scope(&m, "local-scale"),
        &"a".repeat(32),
    )?;
    hide();
    assert!(a.device_renew(&peer, &c.binding_id, c.generation).is_err());
    a.device_binding_change(token, &c.binding_id, c.generation, "pause")?;
    assert!(a
        .device_binding_change(token, &c.binding_id, c.generation + 1, "resume")
        .is_err());
    a.device_binding_change(token, &c.binding_id, c.generation + 1, "revoke")?;
    assert!(!path.exists());
    restore();
    Ok(())
}

#[test]
fn same_peer_can_renew_lost_completion_locator_but_not_recreate_trust() -> Result<()> {
    let (_dir, mut a, f) = setup()?;
    let member = f.members[1].id.clone();
    let p = peer('9');
    a.device_agent_open(&f.token)?;
    let offer = a.device_pair_begin(&f.token, scope(&member, "sensor"))?;
    let start = a.device_pair_start(&p, &offer.challenge, &"2".repeat(32))?;
    let id = &start.binding_id;
    assert!(a.device_renew(&p, id, 1).is_err());
    a.device_pair_approve(&f.token, &start.pairing_id, p.fingerprint())?;
    assert!(a.device_renew(&p, id, 1).is_err()); // approval without completed commit is not a grant
    a.device_pair_complete(&p, &start.pairing_id)?;
    // Advancing only the native purge clock retires the receipt, never a stored credential.
    a.signed
        .as_mut()
        .unwrap()
        .device
        .purge_at(Instant::now() + Duration::from_secs(61));
    assert!(a.device_pair_complete(&p, &start.pairing_id).is_err());
    a.device_agent_close();
    assert!(a.device_renew(&p, id, 1).is_err());
    a.device_agent_open(&f.token)?;
    assert!(a.device_pair_complete(&p, &start.pairing_id).is_err());
    assert!(a.device_renew(&peer('e'), id, 1).is_err());
    assert_eq!(issued(a.device_renew(&p, id, 1)?).binding_id, *id);
    for n in [1, 3] {
        a.device_binding_change(&f.token, id, n, "pause")?;
        assert!(a.device_renew(&p, id, 1).is_err());
        a.device_binding_change(&f.token, id, n + 1, "resume")?;
    }
    assert!(matches!(
        a.device_renew(&p, id, 1)?,
        PhoneRenewal::CurrentGeneration(5)
    ));
    assert!(a.device_renew(&p, id, 2).is_err());
    assert!(a.device_renew(&p, id, 7).is_err());
    assert!(a.device_renew(&peer('e'), id, 1).is_err());
    let other = a.enter(&f.token, &f.members[2].id)?;
    assert!(a.device_renew(&p, id, 1).is_err());
    assert!(a.device_renew(&p, id, 5).is_err());
    let f = a.leave(&other.token)?;
    assert_eq!(issued(a.device_renew(&p, id, 5)?).generation, 5);
    // Expiry with generation unchanged still fails both hint and credential paths.
    let db = &a.signed.as_ref().unwrap().db;
    db.execute("UPDATE r3_bindings SET valid_from=valid_from-7776000,valid_until=valid_until-7776000 WHERE id=?",[id]).storage()?;
    assert!(a.device_renew(&p, id, 1).is_err());
    assert!(a.device_renew(&p, id, 5).is_err());
    a.device_binding_change(&f.token, id, 5, "revoke")?;
    assert!(a.device_renew(&p, id, 1).is_err());
    assert!(a.device_pair_complete(&p, &start.pairing_id).is_err());
    Ok(())
}

#[test]
fn retry_lost_start_is_scoped_and_preserves_pending_approval() -> Result<()> {
    let (_dir, mut a, f) = setup()?;
    let t = &f.token;
    let p = peer('a');
    let slot = "1".repeat(32);
    a.device_agent_open(t)?;
    let offer = a.device_pair_begin(t, scope(&f.members[1].id, "instrument"))?;
    let first = a.device_pair_start(&p, &offer.challenge, &slot)?;
    let device = a.device_registry(t)?.pending.unwrap().device_id;
    for _ in 0..6 {
        let retry = a.device_pair_start(&p, &offer.challenge, &slot)?;
        assert_eq!(
            (&retry.pairing_id, &retry.binding_id, retry.generation),
            (&first.pairing_id, &first.binding_id, first.generation)
        );
        assert!(retry.expires_in_seconds <= first.expires_in_seconds);
    }
    assert!(a
        .device_pair_start(&peer('b'), &offer.challenge, &slot)
        .is_err());
    assert!(a
        .device_pair_start(&p, &offer.challenge, &"2".repeat(32))
        .is_err());
    assert!(a.device_pair_start(&p, &"f".repeat(32), &slot).is_err());
    assert_eq!(a.device_registry(t)?.pending.unwrap().device_id, device);
    assert!(a.device_pair_complete(&p, &first.pairing_id)?.is_none());
    a.device_pair_approve(t, &first.pairing_id, p.fingerprint())?;
    assert_eq!(
        a.device_pair_start(&p, &offer.challenge, &slot)?.binding_id,
        first.binding_id
    );
    assert_eq!(
        a.device_pair_complete(&p, &first.pairing_id)?
            .unwrap()
            .binding_id,
        first.binding_id
    );
    assert!(a.device_pair_start(&p, &offer.challenge, &slot).is_err());
    assert_eq!(a.device_registry(t)?.bindings.len(), 1);
    Ok(())
}

#[test]
fn m3_scoped_manual_roundtrip() -> Result<()> {
    let (_d, mut a, f) = setup()?;
    let m = &f.self_member_id;
    let p = peer('a');
    a.device_agent_open(&f.token)?;
    let mut s = scope(m, "demo-01");
    s.source_namespace = crate::ingest_contract::MANUAL_WEIGHT.into();
    s.capture = "file".into();
    assert!(a.device_pair_begin(&f.token, s.clone()).is_err());
    s.capture = "manual".into();
    let c = grant(&mut a, &f.token, &p, s, &"4".repeat(32))?;
    let t = a.enter(&f.token, m)?.token;
    let upload =
        |a: &mut Accounts, b: &[u8]| a.r3_upload(&p, &c.credential, &c.binding_id, c.generation, b);
    let wire = include_bytes!("ingest_contract/m3.json");
    let wrong_source = String::from_utf8_lossy(wire).replace("demo-01", "demo-02");
    assert!(upload(&mut a, wrong_source.as_bytes()).is_err());
    let pending = upload(&mut a, wire)?;
    assert_eq!(pending.status, "pending");
    assert!(a.ingest_history(&t, None, 10)?.is_empty());
    let id = a.r3_inbox_list(&t)?[0].pending_id.clone();
    assert!(a.r3_inbox_review("wrong", &id).is_err());
    let preview = a.r3_inbox_review(&t, &id)?;
    assert_eq!(preview.events.len(), 2);
    let result = a.r3_inbox_confirm(&t, &id, &preview.ticket)?;
    assert_eq!(result.status, "committed");
    assert_eq!(upload(&mut a, wire)?, result);
    let changed = String::from_utf8_lossy(wire).replace("62.4007", "62.4008");
    assert!(upload(&mut a, changed.as_bytes()).is_err());
    let rows = a.ingest_history(&t, None, 10)?;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].event["payload"]["value"], "62700.1");
    assert_eq!(rows[0].event["payload"]["unit"], "g");
    assert_eq!(rows[1].event["payload"]["value"], "62.4007");
    let query = ReceiptCheck {
        binding_id: c.binding_id.clone(),
        generation: c.generation,
        batch_id: result.batch_id.clone(),
        digest: result.digest.clone(),
        source_instance: "demo-01".into(),
    };
    let hit = a.r3_local_receipt(&t, query.clone())?.unwrap();
    assert_eq!((hit.inserted, hit.revised, hit.unchanged), (2, 0, 0));
    for miss in [
        ReceiptCheck {
            binding_id: "f".repeat(32),
            ..query.clone()
        },
        ReceiptCheck {
            generation: 2,
            ..query.clone()
        },
        ReceiptCheck {
            batch_id: "other".into(),
            ..query.clone()
        },
        ReceiptCheck {
            digest: "0".repeat(64),
            ..query.clone()
        },
        ReceiptCheck {
            source_instance: "wrong".into(),
            ..query.clone()
        },
    ] {
        assert!(a.r3_local_receipt(&t, miss)?.is_none());
    }
    let mut batch: serde_json::Value = serde_json::from_slice(wire).unwrap();
    for (bid, counts) in [("same", (0, 0, 2)), ("updated", (0, 1, 1))] {
        batch["batch_id"] = bid.into();
        if bid == "updated" {
            batch["events"][0]["revision"] = 2.into();
            batch["events"][0]["payload"]["value"] = "62.4100".into();
        }
        let staged = upload(&mut a, &crate::ingest_contract::canonical_bytes(&batch))?;
        let q = ReceiptCheck {
            batch_id: bid.into(),
            digest: staged.digest,
            ..query.clone()
        };
        assert!(a.r3_local_receipt(&t, q.clone())?.is_none());
        let id = a.r3_inbox_list(&t)?[0].pending_id.clone();
        let preview = a.r3_inbox_review(&t, &id)?;
        a.r3_inbox_confirm(&t, &id, &preview.ticket)?;
        let hit = a.r3_local_receipt(&t, q)?.unwrap();
        assert_eq!((hit.inserted, hit.revised, hit.unchanged), counts);
    }
    let menu = a.leave(&t)?;
    let other = f.members.iter().find(|r| &r.id != m).unwrap();
    let wrong = a.enter(&menu.token, &other.id)?.token;
    assert!(a.r3_local_receipt(&t, query.clone()).is_err());
    assert!(a.r3_local_receipt(&wrong, query.clone())?.is_none());
    assert!(upload(&mut a, wire).is_err());
    assert!(a.ingest_history(&wrong, None, 10)?.is_empty());
    let menu = a.leave(&wrong)?;
    a.device_binding_change(&menu.token, &c.binding_id, c.generation, "revoke")?;
    let active = a.enter(&menu.token, m)?;
    assert!(upload(&mut a, wire).is_err());
    assert_eq!(a.ingest_history(&active.token, None, 10)?.len(), 3);
    a.device_agent_close();
    assert_eq!(
        a.r3_local_receipt(&active.token, query.clone())?
            .unwrap()
            .inserted,
        2
    );
    a.logout();
    assert!(a.r3_local_receipt(&active.token, query.clone()).is_err());
    let reopened = a.authenticate("R3 demo", PASSWORD, false)?;
    let active = a.enter(&reopened.token, m)?;
    assert_eq!(
        a.r3_local_receipt(&active.token, query.clone())?
            .unwrap()
            .inserted,
        2
    );
    let version = |db: &Connection| {
        db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
            .storage()
    };
    assert_eq!(version(&a.signed.as_ref().unwrap().db)?, 4);
    let db = a.current()?.db(&active.token)?;
    let v = version(db)?;
    assert!(v == 2811);
    let tail = crate::ingest_ledger::copy(db, None)?;
    {
        let tx = db.transaction().storage()?;
        tx.pragma_update(None, "user_version", v - 1600).storage()?;
        assert!(crate::ingest_ledger::copy(&tx, None).is_err());
    }
    let backup = a
        .current()?
        .backup(&active.token, "Synthetic archive password!")?;
    let menu = a.leave(&active.token)?;
    let family = a.add_member(
        &menu.token,
        "restored",
        "restore",
        &backup,
        "Synthetic archive password!",
    )?;
    let copy = &family
        .members
        .iter()
        .find(|r| r.name == "restored")
        .unwrap()
        .id;
    assert_ne!(copy, m);
    let restored = a.enter(&family.token, copy)?;
    assert_eq!(
        crate::ingest_ledger::copy(a.current()?.db(&restored.token)?, None)?,
        tail
    );
    assert!(a.r3_inbox_list(&restored.token)?.is_empty());
    assert!(a
        .r3_local_receipt(&restored.token, query.clone())?
        .is_none());
    let menu = a.leave(&restored.token)?;
    let pack = a.backup_family(&menu.token, vec![m.clone()], "Synthetic household pack")?;
    let preview = a.preview_family_backup(&menu.token, &pack, "Synthetic household pack")?;
    a.restore_family(
        &menu.token,
        &pack,
        "Synthetic household pack",
        "Fresh M3",
        "Synthetic clean login",
        &preview.digest,
    )?;
    let fresh = a.authenticate("Fresh M3", "Synthetic clean login", false)?;
    assert_ne!(fresh.account_id, f.account_id);
    assert_ne!(&fresh.self_member_id, m);
    assert!(a.device_registry(&fresh.token)?.bindings.is_empty());
    a.device_agent_open(&fresh.token)?;
    assert!(a.device_renew(&p, &c.binding_id, c.generation).is_err());
    let fresh = a.enter(&fresh.token, &fresh.self_member_id)?;
    assert_eq!(
        crate::ingest_ledger::copy(a.current()?.db(&fresh.token)?, None)?,
        tail
    );
    assert!(a.r3_inbox_list(&fresh.token)?.is_empty());
    assert!(a.r3_local_receipt(&fresh.token, query)?.is_none());
    assert_eq!(a.ingest_receipts(&fresh.token, None, 10)?.len(), 3);
    Ok(())
}

// The WebView2 runner can request a fresh synthetic root before the app starts.
// Never open an existing directory. No seeding command is linked into the app.
#[test]
fn m3_synthetic_desktop_seed() -> Result<()> {
    let requested = std::env::var("HD_M3_NEW_TEST_ID").ok();
    let run = requested.clone().unwrap_or(id()?);
    assert!(run.len() == 32 && run.bytes().all(|b| b.is_ascii_hexdigit()));
    let root = std::env::temp_dir().join(format!("healthdesk-e2e-{run}"));
    fs::create_dir(&root).storage()?;
    let _cleanup = requested.is_none().then(|| Tmp(root.clone()));
    let mut a = Accounts::new(root.clone())?;
    let f = a.authenticate("M3 synthetic", "Demo-only-2026!", true)?;
    let p = peer('c');
    a.device_agent_open(&f.token)?;
    let mut s = scope(&f.self_member_id, "demo-01");
    s.mode = "self".into();
    s.source_namespace = crate::ingest_contract::MANUAL_WEIGHT.into();
    let c = grant(&mut a, &f.token, &p, s, &"2".repeat(32))?;
    let t = a.enter(&f.token, &f.self_member_id)?.token;
    let wire = include_bytes!("ingest_contract/m3.json");
    a.r3_upload(&p, &c.credential, &c.binding_id, c.generation, wire)?;
    let pending = a.r3_inbox_list(&t)?[0].pending_id.clone();
    let preview = a.r3_inbox_review(&t, &pending)?;
    let result = a.r3_inbox_confirm(&t, &pending, &preview.ticket)?;
    assert!(a.ingest_history(&t, None, 10)?.len() == 2);
    a.logout();
    if requested.is_some() {
        let locator = serde_json::json!({"bindingId":c.binding_id,"generation":c.generation,
            "sourceInstance":"demo-01","batchId":result.batch_id,"digest":result.digest});
        fs::write(root.join("m3-synthetic.json"), locator.to_string()).storage()?;
    }
    Ok(())
}
