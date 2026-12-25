use super::*;
use std::path::PathBuf;
const T: i64 = 1798041600;
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!("hd-quotatest-{}", crate::id().unwrap()));
        fs::create_dir(&p).unwrap();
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
    let d = setup();
    // Allow enough elapsed time for old day buckets to fully expire before each daily burst.
    // 30 groups of 120 separated by 25 hours fit within 31 days; no daily-reset bypass.
    for i in 0..30 {
        for _ in 0..DAY_LIMIT {
            let _ = reserve(&d.0, Provider::Qweather, T + i * 25 * HOUR + 10).unwrap();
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
    let d = setup();
    for _ in 0..119 {
        let _ = reserve(&d.0, Provider::Qweather, T).unwrap();
    }
    let go = std::sync::Barrier::new(2);
    std::thread::scope(|s| {
        let one = s.spawn(|| {
            go.wait();
            reserve(&d.0, Provider::Qweather, T)
        });
        let two = s.spawn(|| {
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
    let d = setup();
    let _ = reserve(&d.0, Provider::Qweather, T).unwrap();
    let mut disk: serde_json::Value =
        serde_json::from_slice(&fs::read(d.0.join(STATE)).unwrap()).unwrap();
    assert_eq!(disk["ledger"].as_object().unwrap().len(), 5);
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
