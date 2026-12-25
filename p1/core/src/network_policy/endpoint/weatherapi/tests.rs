use super::*;
use crate::network_policy::grants::Target;
use std::time::Duration;
const TEST_KEY: &[u8] = b"DemoKey9876543";
const NOW: i64 = 1798164000;
fn binding(plan: &WeatherApiPlan) -> Binding {
    Binding {
        purpose: plan.request().purpose(),
        actor: Authority::Account {
            account: 2,
            principal: 3,
            generation: 4,
            policy_revision: 5,
        },
        installation: 6,
        device_epoch: 7,
        service: 8,
        endpoint_revision: 9,
        secret_revision: 10,
        consent_revision: 11,
        target: Target::Service(ORIGIN.into()),
    }
}
fn stamp(plan: &WeatherApiPlan) -> RequestStamp {
    plan.stamp(&binding(plan), 12, Instant::now() + Duration::from_secs(60))
        .unwrap()
}
fn sealed(plan: &WeatherApiPlan, stamp: &RequestStamp) -> Result<SecretQuery> {
    SecretQuery::seal_test(plan, stamp, Zeroizing::new(TEST_KEY.to_vec()))
}
#[derive(Default)]
struct FakeSink(usize);
impl CheckedSink for FakeSink {
    fn check(&mut self) -> Result<()> {
        Ok(())
    }
    fn write(&mut self, bytes: &[u8]) -> Result<usize> {
        self.0 += bytes.len();
        Ok(bytes.len())
    }
    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}
fn sent(plan: &WeatherApiPlan, s: &RequestStamp) -> ResponseGuard {
    let mut fake = FakeSink::default();
    sealed(plan, s)
        .unwrap()
        .simulate_checked_sink(plan, s, &mut fake)
        .unwrap()
}
fn body(status: u16, raw: &[u8]) -> BoundedResponse {
    BoundedResponse {
        status,
        body: Zeroizing::new(raw.to_vec()),
        gzip: false,
    }
}
fn good_json() -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({
        "location":{"name":"synthetic","lat":22.55,"lon":114.07,"tz_id":"Asia/Shanghai",
            "localtime_epoch":NOW,"localtime":"2026-12-25 10:00"},
        "current":{"last_updated_epoch":NOW,"last_updated":"2026-12-25 10:00","temp_c":0},
        "forecast":{"forecastday":[{"date":"2026-12-25","date_epoch":NOW-7200,"day":{"mintemp_c":0,"maxtemp_c":8}}]}
    })).unwrap()
}
#[test]
fn closed_prepare_distinct_frozen_public_digest_and_generic_writer_no_bytes() {
    assert!(matches!(
        WeatherApiPlan::prepare(PublicCity::Shenzhen),
        Err(ec::AI_PERMISSION_DENIED)
    ));
    let a = WeatherApiPlan::candidate(PublicCity::Shenzhen).unwrap();
    let b = WeatherApiPlan::candidate(PublicCity::Shenzhen).unwrap();
    assert_ne!(a.request().digest(), b.request().digest());
    assert_eq!(a.origin(), ORIGIN);
    assert_eq!(
        a.target(),
        "/v1/forecast.json?q=22.55,114.07&days=3&aqi=no&alerts=no"
    );
    assert!(!a.target().contains("key"));
    let mut raw = Zeroizing::new(Vec::<u8>::new());
    assert!(crate::network_policy::wire::write_request(&mut *raw, a.request()).is_err());
    assert!(raw.is_empty());
}
#[test]
fn seal_rejects_changed_instance_scope_revision_digest_expiry_and_wrong_recipient() {
    let a = WeatherApiPlan::candidate(PublicCity::Shenzhen).unwrap();
    let b = WeatherApiPlan::candidate(PublicCity::Shenzhen).unwrap();
    let c = WeatherApiPlan::candidate(PublicCity::Beijing).unwrap();
    let s = stamp(&a);
    assert!(sealed(&a, &s).is_ok());
    assert!(sealed(&b, &s).is_err());
    assert!(sealed(&c, &s).is_err());
    let mut invalid = s.clone();
    invalid.request_digest[0] ^= 1;
    assert!(sealed(&a, &invalid).is_err());
    let mut invalid = s.clone();
    invalid.binding.actor = Authority::Device;
    assert!(sealed(&a, &invalid).is_err());
    let mut invalid = s.clone();
    invalid.binding.secret_revision = 0;
    assert!(sealed(&a, &invalid).is_err());
    let mut invalid = s.clone();
    invalid.expires_at = Instant::now();
    assert!(sealed(&a, &invalid).is_err());
    let mut invalid = s.clone();
    invalid.binding.target = Target::Service("https://example.invalid".into());
    assert!(sealed(&a, &invalid).is_err());
    for altered in [
        {
            let mut z = s.clone();
            z.binding.secret_revision += 1;
            z
        },
        {
            let mut z = s.clone();
            z.binding.endpoint_revision += 1;
            z
        },
        {
            let mut z = s.clone();
            z.binding.device_epoch += 1;
            z
        },
        {
            let mut z = s.clone();
            z.task_id += 1;
            z
        },
    ] {
        let mut sink = FakeSink::default();
        assert!(sealed(&a, &s)
            .unwrap()
            .simulate_checked_sink(&a, &altered, &mut sink)
            .is_err());
        assert_eq!(sink.0, 0);
    }
}
#[test]
fn response_requires_actual_header_check_and_failed_or_duplicate_check_poison() {
    let p = WeatherApiPlan::candidate(PublicCity::Shenzhen).unwrap();
    let s = stamp(&p);
    let good = good_json();
    let h = b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n";
    assert!(sent(&p, &s).decode(&p, &s, body(200, &good), NOW).is_err());
    let mut guard = sent(&p, &s);
    let mut echo = Zeroizing::new(b"X-Synthetic: ".to_vec());
    echo.extend_from_slice(TEST_KEY);
    assert!(guard.reject_header_echo(&echo).is_err());
    assert!(guard.reject_header_echo(h).is_err());
    assert!(guard.decode(&p, &s, body(200, &good), NOW).is_err());
    let mut guard = sent(&p, &s);
    guard.reject_header_echo(h).unwrap();
    assert!(guard.reject_header_echo(h).is_err());
    assert!(guard.decode(&p, &s, body(200, &good), NOW).is_err());
}
#[test]
fn only_typed_bounded_response_and_generic_error_no_key_echo() {
    let p = WeatherApiPlan::candidate(PublicCity::Shenzhen).unwrap();
    let s = stamp(&p);
    let checked = || {
        let mut guard = sent(&p, &s);
        guard
            .reject_header_echo(b"HTTP/1.1 200 OK\r\n\r\n")
            .unwrap();
        guard
    };
    let good = good_json();
    let v = checked().decode(&p, &s, body(200, &good), NOW).unwrap();
    assert_eq!(v.current.temp_c, Some(0.));
    assert_eq!(v.days.len(), 1);
    let mut echoed: serde_json::Value = serde_json::from_slice(&good).unwrap();
    echoed["location"]["name"] = serde_json::json!("DemoKey9876543");
    let raw = Zeroizing::new(serde_json::to_vec(&echoed).unwrap());
    assert!(matches!(
        checked().decode(&p, &s, body(200, &raw), NOW),
        Err(ec::AI_INCOMPATIBLE_RESPONSE)
    ));
    assert!(matches!(
        checked().decode(&p, &s, body(429, b""), NOW),
        Err(ec::AI_RATE_LIMITED)
    ));
    assert!(matches!(
        checked().decode(&p, &s, body(401, br#"{"error":"synthetic reason"}"#), NOW),
        Err(ec::AI_REQUEST_REJECTED)
    ));
    assert!(checked()
        .decode(&p, &s, body(200, &vec![b'x'; MAX_BODY + 1]), NOW)
        .is_err());
    let mut gzip = body(200, &good);
    gzip.gzip = true;
    assert!(checked().decode(&p, &s, gzip, NOW).is_err());
    let mut changed = s.clone();
    changed.binding.secret_revision += 1;
    assert!(checked()
        .decode(&p, &changed, body(200, &good), NOW)
        .is_err());
}
