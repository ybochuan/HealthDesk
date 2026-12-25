use super::*;
use crate::P4DeviceSettingsChange;
use serde_json::json;
struct Temp(std::path::PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn save(a: &mut Accounts, token: &str, revision: u64, locate: bool) -> Result<()> {
    let change: P4DeviceSettingsChange = serde_json::from_value(json!({
        "expectedRevision":revision,"weatherEnabled":true,"autoLocate":locate,"notifyAlerts":false,
        "networkPaused":false,"city":"beijing","favorites":[],"refresh":"manual"
    }))
    .unwrap();
    a.p4_device_settings(token, Some(change))?;
    Ok(())
}
fn setup() -> Result<(Temp, Mutex<Accounts>, String)> {
    let p = Temp(std::env::temp_dir().join(format!("hd-location-synthetic-{}", crate::id()?)));
    let mut a = Accounts::new(p.0.clone())?;
    let f = a.authenticate(
        "Synthetic location owner",
        "Synthetic location password!",
        true,
    )?;
    save(&mut a, &f.token, 0, true)?;
    Ok((p, Mutex::new(a), f.token))
}
fn ticket(rt: &P4LocationRuntime, a: &Mutex<Accounts>, token: &str) -> Result<String> {
    Ok(rt.prepare(a, token, 1, 1, &|| Ok(()))?.ticket)
}
fn permitted(rt: &P4LocationRuntime, a: &Mutex<Accounts>, token: &str, t: &str) -> Result<()> {
    assert!(matches!(
        rt.advance(a, token, t, 1, &|| Ok(()), Step::Begin(true))?,
        Progress::Pending(_)
    ));
    assert!(matches!(
        rt.advance(a, token, t, 1, &|| Ok(()), Step::Access(OsAccess::Allowed))?,
        Progress::Pending(_)
    ));
    Ok(())
}
fn sample() -> PositionFix {
    PositionFix {
        latitude: 22.55,
        longitude: 114.07,
        accuracy_m: 50.,
        observed_at: SystemTime::now(),
        source: crate::p4_weather::location::FixSource::Wifi,
    }
}
#[test]
fn saved_independent_intent_and_actual_os_decision_required() -> Result<()> {
    let (_p, a, token) = setup()?;
    let rt = P4LocationRuntime::default();
    let t = ticket(&rt, &a, &token)?;
    assert!(rt
        .advance(&a, &token, &t, 1, &|| Ok(()), Step::Begin(false))
        .is_err());
    let t = ticket(&rt, &a, &token)?;
    rt.advance(&a, &token, &t, 1, &|| Ok(()), Step::Begin(true))?;
    let Progress::Complete(result) = rt.advance(
        &a,
        &token,
        &t,
        1,
        &|| Ok(()),
        Step::Access(OsAccess::Denied),
    )?
    else {
        panic!("denial is terminal")
    };
    assert_eq!(result.status, Status::PermissionDenied);
    assert_eq!(result.city, None);
    rt.validate_delivery(&a, &token, &t, 1, &result, &|| Ok(()))?;
    save(&mut a.lock().unwrap(), &token, 1, false)?;
    assert!(rt.prepare(&a, &token, 2, 1, &|| Ok(())).is_err());
    Ok(())
}
#[test]
fn proposal_does_not_change_manual_city_and_delivery_is_single_use() -> Result<()> {
    let (_p, a, token) = setup()?;
    let rt = P4LocationRuntime::default();
    let t = ticket(&rt, &a, &token)?;
    permitted(&rt, &a, &token, &t)?;
    let fix = sample();
    let Progress::Complete(result) = rt.advance(
        &a,
        &token,
        &t,
        1,
        &|| Ok(()),
        Step::Position(OsAccess::Allowed, fix, SystemTime::now()),
    )?
    else {
        panic!("expected proposal")
    };
    assert_eq!(
        serde_json::to_value(&result).unwrap(),
        json!({"status":"proposed","city":"shenzhen","revision":1})
    );
    assert_eq!(
        serde_json::to_value(a.lock().unwrap().p4_device_settings(&token, None)?).unwrap()["city"],
        "beijing"
    );
    rt.validate_delivery(&a, &token, &t, 1, &result, &|| Ok(()))?;
    assert!(rt
        .validate_delivery(&a, &token, &t, 1, &result, &|| Ok(()))
        .is_err());
    Ok(())
}
#[test]
fn revision_and_os_barrier_changes_withhold_late_fix() -> Result<()> {
    let (_p, a, token) = setup()?;
    let rt = P4LocationRuntime::default();
    let t = ticket(&rt, &a, &token)?;
    permitted(&rt, &a, &token, &t)?;
    assert!(rt
        .advance(&a, &token, &t, 2, &|| Ok(()), Step::Fix(OsAccess::Allowed))
        .is_err());
    let t = ticket(&rt, &a, &token)?;
    permitted(&rt, &a, &token, &t)?;
    save(&mut a.lock().unwrap(), &token, 1, true)?;
    assert!(rt
        .advance(
            &a,
            &token,
            &t,
            1,
            &|| Ok(()),
            Step::Position(OsAccess::Allowed, sample(), SystemTime::now())
        )
        .is_err());
    Ok(())
}
#[test]
fn cancellation_and_session_change_cannot_retire_a_newer_task() -> Result<()> {
    let (_p, a, token) = setup()?;
    let rt = P4LocationRuntime::default();
    let old = ticket(&rt, &a, &token)?;
    permitted(&rt, &a, &token, &old)?;
    rt.cancel(&a, &token, &old, 1)?;
    let new = ticket(&rt, &a, &token)?;
    rt.abort_matching(&old);
    permitted(&rt, &a, &token, &new)?;
    a.lock().unwrap().lock_current();
    assert!(rt
        .advance(
            &a,
            &token,
            &new,
            1,
            &|| Ok(()),
            Step::Fix(OsAccess::Allowed)
        )
        .is_err());
    Ok(())
}

#[test]
fn location_prepare_does_not_recreate_a_missing_bound_installation() -> Result<()> {
    use crate::network_policy::credentials::{self, CredentialTarget, Protocol, SecretsProvider};
    use std::collections::BTreeSet;
    // This fake store tracks only temporary handle identities, not Key bytes.
    #[derive(Default)]
    struct SyntheticStore(BTreeSet<String>);
    impl SecretsProvider for SyntheticStore {
        fn write(&mut self, handle: &str, _: &[u8]) -> Result<()> {
            if self.0.insert(handle.into()) {
                Ok(())
            } else {
                Err(ec::OPERATION_CONFLICT)
            }
        }
        fn delete(&mut self, handle: &str) -> Result<()> {
            self.0.remove(handle);
            Ok(())
        }
        fn contains(&mut self, handle: &str) -> Result<bool> {
            Ok(self.0.contains(handle))
        }
    }

    let (p, a, token) = setup()?;
    let mut store = SyntheticStore::default();
    let installation_marker = p.0.join("network-installation-v1");
    {
        let mut accounts = a.lock().unwrap();
        let auth = accounts.capture_account(&token)?;
        let target = CredentialTarget::new("https://synthetic.invalid", Protocol::ChatCompletions)?;
        accounts.with_credential_scope(&auth, 22, true, |db, scope, guard| {
            credentials::save(
                db,
                &scope.ok_or(ec::INTERNAL_UNAVAILABLE)?,
                &target,
                0,
                zeroize::Zeroizing::new(b"test-only".to_vec()),
                &mut store,
                || guard.check(),
            )
        })?;
    }
    assert_eq!(store.0.len(), 1);
    assert!(installation_marker.is_file());
    std::fs::remove_file(&installation_marker).unwrap(); // isolated test marker only
    let rt = P4LocationRuntime::default();
    assert!(matches!(
        rt.prepare(&a, &token, 1, 1, &|| Ok(())),
        Err(ec::AI_AUTHORIZATION_CHANGED)
    ));
    assert!(!installation_marker.exists());
    assert_eq!(store.0.len(), 1);
    Ok(())
}

#[test]
fn delivered_proposal_has_a_hard_five_second_receipt_deadline() -> Result<()> {
    let (_p, a, token) = setup()?;
    let rt = P4LocationRuntime::default();
    let t = ticket(&rt, &a, &token)?;
    permitted(&rt, &a, &token, &t)?;
    let Progress::Complete(result) = rt.advance(
        &a,
        &token,
        &t,
        1,
        &|| Ok(()),
        Step::Position(OsAccess::Allowed, sample(), SystemTime::now()),
    )?
    else {
        panic!("expected proposal")
    };
    // The OS cleanup worker may run late. The native receipt itself must
    // enforce the same five-second upper bound, independently of the watchdog.
    {
        let mut active = rt.0.lock().unwrap();
        let task = active.as_mut().unwrap();
        assert!(
            task.expires <= Instant::now() + Duration::from_secs(5),
            "native receipt retains the entire request lifetime"
        );
        task.expires = Instant::now();
    }
    assert!(matches!(
        rt.validate_delivery(&a, &token, &t, 1, &result, &|| Ok(())),
        Err(ec::AI_TIMEOUT)
    ));
    assert!(rt
        .validate_delivery(&a, &token, &t, 1, &result, &|| Ok(()))
        .is_err());
    Ok(())
}

#[test]
fn late_delivered_city_is_rejected_after_revision_change_or_os_barrier() -> Result<()> {
    let (_p, a, token) = setup()?;
    let rt = P4LocationRuntime::default();
    let t = ticket(&rt, &a, &token)?;
    permitted(&rt, &a, &token, &t)?;
    let Progress::Complete(result) = rt.advance(
        &a,
        &token,
        &t,
        1,
        &|| Ok(()),
        Step::Position(OsAccess::Allowed, sample(), SystemTime::now()),
    )?
    else {
        panic!("expected proposal")
    };
    assert!(matches!(
        rt.validate_delivery(&a, &token, &t, 2, &result, &|| Ok(())),
        Err(ec::SESSION_LOCKED)
    ));
    let t = ticket(&rt, &a, &token)?;
    permitted(&rt, &a, &token, &t)?;
    let Progress::Complete(result) = rt.advance(
        &a,
        &token,
        &t,
        1,
        &|| Ok(()),
        Step::Position(OsAccess::Allowed, sample(), SystemTime::now()),
    )?
    else {
        panic!("expected proposal")
    };
    save(&mut a.lock().unwrap(), &token, 1, false)?;
    assert!(matches!(
        rt.validate_delivery(&a, &token, &t, 1, &result, &|| Ok(())),
        Err(ec::AI_AUTHORIZATION_CHANGED)
    ));
    let current =
        serde_json::to_value(a.lock().unwrap().p4_device_settings(&token, None)?).unwrap();
    assert_eq!(current["city"], "beijing");
    assert_eq!(current["autoLocate"], false);
    Ok(())
}

#[test]
fn final_ipc_cannot_deliver_a_city_after_the_receipt_deadline() -> Result<()> {
    let (_p, a, token) = setup()?;
    let rt = P4LocationRuntime::default();
    let t = ticket(&rt, &a, &token)?;
    permitted(&rt, &a, &token, &t)?;
    let Progress::Complete(mut result) = rt.advance(
        &a,
        &token,
        &t,
        1,
        &|| Ok(()),
        Step::Position(OsAccess::Allowed, sample(), SystemTime::now()),
    )?
    else {
        panic!("expected proposal")
    };
    rt.validate_delivery(&a, &token, &t, 1, &result, &|| Ok(()))?;
    let current = a.lock().unwrap().p4_device_settings(&token, None)?;
    result.check_current(&current)?;
    // Model an IPC worker delayed after the one-use native receipt was
    // consumed, without sleeping or assuming a running Windows watchdog.
    result.expires = Instant::now();
    assert!(matches!(
        result.check_current(&current),
        Err(ec::AI_TIMEOUT)
    ));
    assert_eq!(
        serde_json::to_value(result).unwrap(),
        json!({"status":"proposed","city":"shenzhen","revision":1})
    );
    Ok(())
}
