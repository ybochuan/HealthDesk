use super::*;
use std::path::PathBuf;
const T: i64 = 1798041600;
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!("hd-quotatest-{}", crate::id().unwrap()));
        fs::create_dir(&p).unwrap();
        installation::initialize(&p).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn reserve(p: &Path, src: Provider, t: i64) -> QR<Reservation> {
    reserve_at(p, src, t, || Ok(()))
}
fn setup() -> Temp {
    let d = Temp::new();
    provision_at(&d.0, T, || Ok(())).unwrap();
    d
}
#[test]
fn missing_foreign_or_corrupt_ledger_never_initialized_by_request() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let d = Temp::new();
    assert_eq!(
        reserve(&d.0, Provider::Qweather, T).unwrap_err(),
        QuotaError::Unavailable
    );
    assert!(!d.0.join(STATE).exists() && !d.0.join(LOCK).exists());
    provision_at(&d.0, T, || Ok(())).unwrap();
    let _ = reserve(&d.0, Provider::Qweather, T).unwrap();
    assert!(provision_at(&d.0, T, || Ok(())).is_err());
    fs::write(d.0.join(STATE), b"{\"schemaVersion\":2}").unwrap();
    assert_eq!(
        reserve(&d.0, Provider::Weatherapi, T).unwrap_err(),
        QuotaError::Unavailable
    );
    assert_eq!(fs::read(d.0.join(STATE)).unwrap(), b"{\"schemaVersion\":2}");
    fs::remove_file(d.0.join(STATE)).unwrap();
    assert_eq!(
        reserve(&d.0, Provider::Weatherapi, T).unwrap_err(),
        QuotaError::Unavailable
    );
    assert!(provision_at(&d.0, T, || Ok(())).is_err());
}
#[test]
fn rolling_day_combines_sources_and_never_refunds() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let d = setup();
    for i in 0..DAY_LIMIT {
        let provider = if i % 2 == 0 {
            Provider::Qweather
        } else {
            Provider::Weatherapi
        };
        // A forgotten/dropped reservation, failed network or a cancellation consumes the same one unit.
        drop(reserve(&d.0, provider, T + 3599).unwrap());
    }
    assert_eq!(
        reserve(&d.0, Provider::Qweather, T + DAY).unwrap_err(),
        QuotaError::DayLimit
    );
    // Full cutoff hour is counted even if conservatively over-counting the last few seconds.
    assert_eq!(
        reserve(&d.0, Provider::Weatherapi, T + DAY + 3599).unwrap_err(),
        QuotaError::DayLimit
    );
    assert_eq!(
        reserve(&d.0, Provider::OpenMeteo, T + DAY + 3599).unwrap_err(),
        QuotaError::UnsupportedProvider
    );
    let _ = reserve(&d.0, Provider::Weatherapi, T + DAY + 2 * HOUR).unwrap();
}
#[test]
fn month_window_counts_the_full_oldest_hour() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let d = setup();
    // Allow enough elapsed time for old day buckets to fully expire before each daily burst.
    // 30 groups of 120 separated by 25 hours fit within 31 days; no daily-reset bypass.
    for i in 0..30 {
        for _ in 0..DAY_LIMIT {
            let _ = reserve(&d.0, Provider::Qweather, T + i * 25 * HOUR + 130).unwrap();
        }
    }
    assert_eq!(
        reserve(&d.0, Provider::Weatherapi, T + MONTH).unwrap_err(),
        QuotaError::MonthLimit
    );
    // The old month bucket is now gone; the newest day's burst still blocks.
    assert_eq!(
        reserve(&d.0, Provider::Weatherapi, T + MONTH + 2 * HOUR).unwrap_err(),
        QuotaError::DayLimit
    );
    let _ = reserve(&d.0, Provider::Weatherapi, T + MONTH + DAY).unwrap();
}
#[test]
fn rollback_fails_closed_and_unknown_source_rejected() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let d = setup();
    let _ = reserve(&d.0, Provider::Qweather, T + 7200).unwrap();
    assert_eq!(
        reserve(&d.0, Provider::Weatherapi, T + 7199).unwrap_err(),
        QuotaError::ClockRollback
    );
    let _ = reserve(&d.0, Provider::Weatherapi, T + 7200).unwrap();
    for p in [
        Provider::OpenMeteo,
        Provider::VisualCrossing,
        Provider::MetNorway,
    ] {
        assert_eq!(
            reserve(&d.0, p, T + 7200).unwrap_err(),
            QuotaError::UnsupportedProvider
        );
    }
}

#[test]
fn confirmed_then_revoked_or_expired_or_mismatched_receipt_does_not_refund() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let d = setup();
    let before = read_ledger(&d.0).unwrap();
    let receipt = reserve_at(&d.0, Provider::Qweather, T, || Ok(())).unwrap();
    let after = read_ledger(&d.0).unwrap();
    assert_eq!(after.count_since(i64::MIN), 1);
    assert_eq!(after.revision, before.revision + 1);
    assert_eq!(
        receipt
            .start_at(
                Provider::Weatherapi,
                T,
                Instant::now(),
                || Ok(()),
                || panic!()
            )
            .unwrap_err(),
        QuotaError::UnsupportedProvider
    );
    let receipt = reserve_at(&d.0, Provider::Qweather, T, || Ok(())).unwrap();
    assert_eq!(
        receipt
            .start_at(
                Provider::Qweather,
                T + 6,
                Instant::now(),
                || Ok(()),
                || panic!()
            )
            .unwrap_err(),
        QuotaError::Expired
    );
    let receipt = reserve_at(&d.0, Provider::Weatherapi, T, || Ok(())).unwrap();
    assert_eq!(
        receipt
            .start_at(
                Provider::Weatherapi,
                T,
                Instant::now(),
                || Err("revoked"),
                || panic!()
            )
            .unwrap_err(),
        QuotaError::Revoked
    );
    let receipt = reserve_at(&d.0, Provider::Qweather, T, || Ok(())).unwrap();
    assert_eq!(
        receipt
            .start_at(
                Provider::Qweather,
                T,
                Instant::now(),
                || Ok(()),
                || "transport failed"
            )
            .unwrap(),
        "transport failed"
    );
    assert_eq!(read_ledger(&d.0).unwrap().count_since(i64::MIN), 4);
}
#[test]
fn parallel_last_two_attempts_have_exactly_one_durable_winner() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let d = setup();
    for _ in 0..119 {
        let _ = reserve(&d.0, Provider::Qweather, T).unwrap();
    }
    let go = std::sync::Barrier::new(2);
    std::thread::scope(|s| {
        let one = s.spawn(|| {
            let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
            go.wait();
            reserve(&d.0, Provider::Qweather, T)
        });
        let two = s.spawn(|| {
            let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
            go.wait();
            reserve(&d.0, Provider::Weatherapi, T)
        });
        assert_eq!(
            [one.join().unwrap(), two.join().unwrap()]
                .iter()
                .filter(|x| x.is_ok())
                .count(),
            1
        );
    });
    assert_eq!(read_ledger(&d.0).unwrap().count_since(i64::MIN), 120);
}
#[test]
fn structurally_valid_mutated_count_checksum_rejected_and_no_sensitive_fields() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let d = setup();
    let _ = reserve(&d.0, Provider::Qweather, T).unwrap();
    let mut disk: serde_json::Value =
        serde_json::from_slice(&fs::read(d.0.join(STATE)).unwrap()).unwrap();
    assert_eq!(disk["ledger"].as_object().unwrap().len(), 6);
    assert_eq!(disk["ledger"]["buckets"][0].as_object().unwrap().len(), 2);
    disk["ledger"]["buckets"][0]["attempts"] = serde_json::json!(2);
    fs::write(d.0.join(STATE), serde_json::to_vec(&disk).unwrap()).unwrap();
    assert_eq!(
        reserve(&d.0, Provider::Weatherapi, T).unwrap_err(),
        QuotaError::Unavailable
    );
}
#[test]
fn authority_loss_after_atomic_publication_retains_charge() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let d = setup();
    let guard = || {
        if read_ledger(&d.0).unwrap().revision > 1 {
            Err("revoked")
        } else {
            Ok(())
        }
    };
    assert_eq!(
        reserve_at(&d.0, Provider::Qweather, T, guard).unwrap_err(),
        QuotaError::Revoked
    );
    assert_eq!(read_ledger(&d.0).unwrap().count_since(i64::MIN), 1);
}

#[cfg(unix)]
#[test]
fn replacing_ledger_with_symlink_and_incomplete_first_activation_are_not_recovery() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let d = setup();
    let state = d.0.join(STATE);
    let target = d.0.join("other");
    fs::rename(&state, &target).unwrap();
    std::os::unix::fs::symlink(&target, &state).unwrap();
    let original = fs::read(&target).unwrap();
    assert_eq!(
        reserve(&d.0, Provider::Qweather, T).unwrap_err(),
        QuotaError::Unavailable
    );
    assert_eq!(fs::read(&target).unwrap(), original);
    let empty = Temp::new();
    fs::write(empty.0.join(LOCK), b"").unwrap();
    assert_eq!(
        reserve(&empty.0, Provider::Weatherapi, T).unwrap_err(),
        QuotaError::Unavailable
    );
    assert_eq!(
        provision_at(&empty.0, T, || Ok(())).unwrap_err(),
        QuotaError::Unavailable
    );
}
#[test]
fn denied_advanced_clock_is_sticky_and_month_does_not_reset_on_day_or_zone_boundary() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let d = setup();
    for _ in 0..DAY_LIMIT {
        let _ = reserve(&d.0, Provider::Qweather, T + 600).unwrap();
    }
    assert_eq!(
        reserve(&d.0, Provider::Weatherapi, T + 900).unwrap_err(),
        QuotaError::DayLimit
    );
    assert_eq!(
        reserve(&d.0, Provider::Weatherapi, T + 899).unwrap_err(),
        QuotaError::ClockRollback
    );
    assert_eq!(read_ledger(&d.0).unwrap().last_seen, T + 900);
}

#[test]
fn preexisting_ai_install_can_do_attested_first_enrollment_but_ledger_and_lock_loss_cannot_reset() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let d = Temp::new();
    // The existing E1b installation identity may belong to a completely different service.
    fs::write(
        d.0.join("network-installation-v1"),
        b"1234567890abcdef1234567890abcdef",
    )
    .unwrap();
    provision_at(&d.0, T, || Ok(())).unwrap();
    let _ = reserve(&d.0, Provider::Qweather, T).unwrap();
    let marker = d.0.join("p4-weather-quota-enrollment-v1");
    assert!(marker.exists());
    let bytes = fs::read(&marker).unwrap();
    fs::remove_file(d.0.join(STATE)).unwrap();
    fs::remove_file(d.0.join(LOCK)).unwrap();
    assert_eq!(
        reserve(&d.0, Provider::Qweather, T).unwrap_err(),
        QuotaError::Unavailable
    );
    assert_eq!(
        provision_at(&d.0, T, || Ok(())).unwrap_err(),
        QuotaError::Unavailable
    );
    assert_eq!(fs::read(marker).unwrap(), bytes);
}

#[test]
fn durable_incomplete_enrollment_and_missing_or_changed_marker_are_never_repaired_by_request() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let d = Temp::new();
    let enrollment = d.0.join("p4-weather-quota-enrollment-v1");
    // Simulate a native session loss immediately after publishing enrollment and before saving state.
    assert_eq!(
        provision_at(&d.0, T, || if enrollment.exists() {
            Err("revoked")
        } else {
            Ok(())
        })
        .unwrap_err(),
        QuotaError::Revoked
    );
    assert!(enrollment.exists() && !d.0.join(STATE).exists());
    assert_eq!(
        provision_at(&d.0, T, || Ok(())).unwrap_err(),
        QuotaError::Unavailable
    );
    assert_eq!(
        reserve(&d.0, Provider::Weatherapi, T).unwrap_err(),
        QuotaError::Unavailable
    );
    let d = setup();
    let enrollment = d.0.join("p4-weather-quota-enrollment-v1");
    fs::write(&enrollment, b"Unknown enrollment version").unwrap();
    assert_eq!(
        reserve(&d.0, Provider::Weatherapi, T).unwrap_err(),
        QuotaError::Unavailable
    );
    fs::remove_file(&enrollment).unwrap();
    assert_eq!(
        reserve(&d.0, Provider::Weatherapi, T).unwrap_err(),
        QuotaError::Unavailable
    );
}

#[test]
fn loss_of_entire_quota_layout_cannot_reenrol_installation() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let d = Temp::new();
    let old = crate::network_policy::installation::initialize(&d.0).unwrap();
    provision_at(&d.0, T, || Ok(())).unwrap();
    let _ = reserve(&d.0, Provider::Qweather, T).unwrap();
    for name in [STATE, LOCK, ENROLLMENT] {
        fs::remove_file(d.0.join(name)).unwrap();
    }
    assert_eq!(
        provision_at(&d.0, T + 1, || Ok(())).unwrap_err(),
        QuotaError::Unavailable
    );
    assert_eq!(
        crate::network_policy::installation::read(&d.0).unwrap(),
        Some(old)
    );
}

#[test]
fn quota_status_is_read_only_and_returns_rolling_combined_counts() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let d = Temp::new();
    let before = fs::read_dir(&d.0).unwrap().count();
    assert_eq!(
        status_at(&d.0, T).unwrap(),
        QuotaStatus {
            activation: QuotaActivation::NeedsActivation,
            used_24h: 0,
            used_31d: 0
        }
    );
    assert_eq!(fs::read_dir(&d.0).unwrap().count(), before);
    assert_eq!(
        activate_at(&d.0, T, || Ok(())).unwrap().activation,
        QuotaActivation::Ready
    );
    let _ = reserve(&d.0, Provider::Qweather, T).unwrap();
    let _ = reserve(&d.0, Provider::Weatherapi, T + 1).unwrap();
    let bytes = fs::read(d.0.join(STATE)).unwrap();
    assert_eq!(status_at(&d.0, T), Err(QuotaError::ClockRollback));
    assert_eq!(
        status_at(&d.0, T + 1).unwrap(),
        QuotaStatus {
            activation: QuotaActivation::Ready,
            used_24h: 2,
            used_31d: 2
        }
    );
    assert_eq!(
        status_at(&d.0, T + DAY + 2 * HOUR).unwrap(),
        QuotaStatus {
            activation: QuotaActivation::Ready,
            used_24h: 0,
            used_31d: 2
        }
    );
    assert_eq!(
        status_at(&d.0, T + MONTH + 2 * HOUR).unwrap(),
        QuotaStatus {
            activation: QuotaActivation::Ready,
            used_24h: 0,
            used_31d: 0
        }
    );
    assert_eq!(fs::read(d.0.join(STATE)).unwrap(), bytes);
}

#[test]
fn activation_without_identity_or_account_authority_never_creates_or_claims() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let d = Temp::new();
    let id_path = d.0.join("network-installation-v1");
    let old = fs::read(&id_path).unwrap();
    fs::remove_file(&id_path).unwrap();
    assert_eq!(
        status_at(&d.0, T).unwrap().activation,
        QuotaActivation::NeedsActivation
    );
    assert!(activate_at(&d.0, T, || Ok(())).is_err());
    assert_eq!(fs::read_dir(&d.0).unwrap().count(), 0);
    fs::write(&id_path, &old).unwrap();
    assert_eq!(
        activate_at(&d.0, T, || Err("locked")).unwrap_err(),
        QuotaError::Revoked
    );
    assert_eq!(fs::read_dir(&d.0).unwrap().count(), 1);
    assert_eq!(fs::read(id_path).unwrap(), old);
}
#[test]
fn activation_power_gap_and_legacy_rollback_do_not_reset_installation() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let d = Temp::new();
    let id_path = d.0.join("network-installation-v1");
    let marker = d.0.join("network-installation-commercial-v1.lock");
    let old = fs::read(&id_path).unwrap();
    let id = installation::read(&d.0).unwrap().unwrap();
    assert_eq!(
        activate_at(&d.0, T, || if marker.exists() {
            Err("lock")
        } else {
            Ok(())
        })
        .unwrap_err(),
        QuotaError::Revoked
    );
    assert!(marker.exists());
    assert_eq!(installation::read(&d.0).unwrap(), Some(id));
    assert_eq!(fs::read(&id_path).unwrap(), old);
    assert!(!d.0.join(STATE).exists());
    assert_eq!(status_at(&d.0, T), Err(QuotaError::Unavailable));
    assert!(activate_at(&d.0, T, || Ok(())).is_err());

    let d = setup();
    let path = d.0.join("network-installation-v1");
    let id = installation::read(&d.0).unwrap().unwrap();
    assert_eq!(installation::initialize(&d.0).unwrap(), id);
    let activated = fs::read(&path).unwrap();
    fs::write(&path, format!("{id:032x}")).unwrap(); // old legacy identity restored, claim still survives
    assert_eq!(status_at(&d.0, T), Err(QuotaError::Unavailable));
    assert!(activate_at(&d.0, T, || Ok(())).is_err());
    fs::write(&path, &activated).unwrap();
    fs::remove_file(d.0.join("network-installation-commercial-v1.lock")).unwrap();
    assert_eq!(status_at(&d.0, T), Err(QuotaError::Unavailable)); // upgraded file survives exact marker loss
    assert!(activate_at(&d.0, T, || Ok(())).is_err());
}
#[test]
fn cloned_quota_files_from_another_installation_do_not_bind() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let a = setup();
    let b = setup();
    let _ = reserve(&a.0, Provider::Qweather, T).unwrap();
    assert_ne!(
        installation::read(&a.0).unwrap(),
        installation::read(&b.0).unwrap()
    );
    for name in [STATE, LOCK, ENROLLMENT] {
        fs::copy(a.0.join(name), b.0.join(name)).unwrap();
    }
    assert_eq!(status_at(&b.0, T), Err(QuotaError::Unavailable));
    assert_eq!(
        reserve(&b.0, Provider::Weatherapi, T).unwrap_err(),
        QuotaError::Unavailable
    );
    assert!(activate_at(&b.0, T, || Ok(())).is_err());
}
#[test]
fn concurrent_activation_has_exactly_one_durable_identity_claim() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let d = Temp::new();
    let old = installation::read(&d.0).unwrap();
    let go = std::sync::Barrier::new(2);
    std::thread::scope(|s| {
        let one = s.spawn(|| {
            let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
            go.wait();
            activate_at(&d.0, T, || Ok(()))
        });
        let two = s.spawn(|| {
            let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
            go.wait();
            activate_at(&d.0, T, || Ok(()))
        });
        assert_eq!(
            [one.join().unwrap(), two.join().unwrap()]
                .iter()
                .filter(|x| x.is_ok())
                .count(),
            1
        );
    });
    assert_eq!(
        status_at(&d.0, T).unwrap().activation,
        QuotaActivation::Ready
    );
    assert_eq!(installation::read(&d.0).unwrap(), old);
}
#[test]
fn move_only_receipt_checks_durable_charge_before_write_and_uses_real_clock() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let d = Temp::new();
    activate_once(&d.0, || Ok(())).unwrap();
    let pristine = fs::read(d.0.join(STATE)).unwrap();
    let receipt = prepare_reservation(&d.0, Provider::Qweather, || Ok(())).unwrap();
    receipt
        .consume_before_write(Provider::Qweather, || Ok(()))
        .unwrap();
    let receipt = prepare_reservation(&d.0, Provider::Weatherapi, || Ok(())).unwrap();
    fs::write(d.0.join(STATE), pristine).unwrap(); // authenticated shape but stale count
    assert_eq!(
        receipt
            .consume_before_write(Provider::Weatherapi, || Ok(()))
            .unwrap_err(),
        QuotaError::Unavailable
    );
}

#[test]
fn earlier_receipt_cannot_start_after_shared_persisted_wall_highwater_moves() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let d = setup();
    let a = reserve(&d.0, Provider::Qweather, T).unwrap();
    let _ = reserve(&d.0, Provider::Weatherapi, T + 1).unwrap();
    // Still within A's grace and not behind A's own charge time, but already
    // one second behind the latest durable installation-wide wall clock.
    let result = a.start_at(Provider::Qweather, T, Instant::now(), || Ok(()), || "sent");
    assert_eq!(result, Err(QuotaError::ClockRollback));
    assert_eq!(read_ledger(&d.0).unwrap().count_since(i64::MIN), 2);
}
#[test]
fn highwater_change_during_final_authority_check_is_revalidated_before_write() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let d = setup();
    let a = reserve(&d.0, Provider::Qweather, T).unwrap();
    let n = std::cell::Cell::new(0);
    let result = a.start_at(
        Provider::Qweather,
        T,
        Instant::now(),
        || {
            n.set(n.get() + 1);
            if n.get() == 2 {
                let _ = reserve(&d.0, Provider::Weatherapi, T + 1).unwrap();
            }
            Ok(())
        },
        || "sent",
    );
    assert_eq!(result, Err(QuotaError::ClockRollback));
    assert_eq!(read_ledger(&d.0).unwrap().count_since(i64::MIN), 2);
}

#[test]
fn full_cutoff_hour_retains_charges_through_possible_job_delivery_delay() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let d = setup();
    for _ in 0..DAY_LIMIT {
        let _ = reserve(&d.0, Provider::Qweather, T + HOUR - 1).unwrap();
    }
    // The old five-second cutoff allowed the whole earliest hour to expire
    // before the bounded transport could finish an uncertain delivery.
    let just_after_old_cutoff = T + DAY + HOUR + 7;
    assert_eq!(
        status_at(&d.0, just_after_old_cutoff).unwrap().used_24h,
        DAY_LIMIT
    );
    assert_eq!(
        reserve(&d.0, Provider::Weatherapi, just_after_old_cutoff).unwrap_err(),
        QuotaError::DayLimit
    );
    let after_conservative_cutoff = T + DAY + HOUR + 126;
    assert_eq!(
        status_at(&d.0, after_conservative_cutoff).unwrap().used_24h,
        0
    );
    let _ = reserve(&d.0, Provider::Weatherapi, after_conservative_cutoff).unwrap();
}

#[test]
fn transport_write_deadline_never_renews_with_status_or_key_resolution() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let d = setup();
    let before = Instant::now();
    let receipt = reserve(&d.0, Provider::Qweather, T).unwrap();
    let deadline = receipt.write_deadline();
    assert!(deadline >= before && deadline <= Instant::now() + Duration::from_secs(5));
    assert_eq!(status_at(&d.0, T).unwrap().used_24h, 1);
    assert_eq!(receipt.write_deadline(), deadline);
    assert_eq!(
        receipt.start_at(Provider::Qweather, T, deadline, || Ok(()), || "sent"),
        Err(QuotaError::Expired)
    );
    assert_eq!(read_ledger(&d.0).unwrap().count_since(i64::MIN), 1);
}

#[test]
fn receipt_same_provider_wrong_request_installation_is_rejected_without_send_or_refund() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let a = Temp::new();
    let b = Temp::new();
    let aid = installation::read(&a.0).unwrap().unwrap();
    let bid = installation::read(&b.0).unwrap().unwrap();
    assert_ne!(aid, bid);
    activate_once(&a.0, || Ok(())).unwrap();
    let receipt = prepare_reservation(&a.0, Provider::Weatherapi, || Ok(())).unwrap();
    let called = std::cell::Cell::new(false);
    let result = receipt.start_one_bound(
        Provider::Weatherapi,
        bid,
        || Ok(()),
        || {
            called.set(true);
            "sent"
        },
    );
    assert_eq!(result, Err(QuotaError::Revoked));
    assert!(!called.get());
    assert_eq!(status(&a.0).unwrap().used_24h, 1);
    let exact = prepare_reservation(&a.0, Provider::Weatherapi, || Ok(())).unwrap();
    assert_eq!(
        exact.start_one_bound(
            Provider::Weatherapi,
            aid,
            || Ok(()),
            || {
                called.set(true);
                "sent"
            }
        ),
        Ok("sent")
    );
    assert!(called.get());
    assert_eq!(status(&a.0).unwrap().used_24h, 2);
}
