use super::accounts_device::{DeviceScopeInput, PhoneCredential};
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
    let newer = a.device_renew(&p, &c.binding_id, c.generation + 2)?;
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
    let renewed = a.device_renew(&p, &c.binding_id, c.generation)?;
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
