use super::*;
use chrono::{DateTime, Utc};
use serde_json::json;
const NOW: i64 = 1798164000;
const TERMS: &str = "2026-11-05";
const CONTACT: &str = "https://github.com/example-org/healthdesk-fixture/issues";
fn http(t: i64) -> String {
    DateTime::<Utc>::from_timestamp(t, 0)
        .unwrap()
        .format("%a, %d %b %Y %H:%M:%S GMT")
        .to_string()
}
fn iso(t: i64) -> String {
    DateTime::<Utc>::from_timestamp(t, 0)
        .unwrap()
        .format("%Y-%m-%dT%H:%M:%SZ")
        .to_string()
}
fn fixture(updated: i64, at: i64) -> Vec<u8> {
    serde_json::to_vec(
        &json!({"type":"Feature","geometry":{"type":"Point","coordinates":[114.07,22.55,0]},
 "properties":{"meta":{"updated_at":iso(updated),"units":{"air_temperature":"celsius"}},
 "timeseries":[{"time":iso(at),"data":{"instant":{"details":{"air_temperature":0.0}}}},
 {"time":iso(at+3600),"data":{"instant":{"details":{"air_temperature":2.0}}}}]}}),
    )
    .unwrap()
}
struct Headers {
    date: String,
    expires: String,
    last_modified: Option<String>,
    cache_control: Option<String>,
    vary: Option<String>,
    age: Option<String>,
}
impl Headers {
    fn good(now: i64) -> Self {
        Self {
            date: http(now),
            expires: http(now + 1800),
            last_modified: Some(http(now - 300)),
            cache_control: None,
            vary: Some("Accept, Accept-Encoding".to_string()),
            age: None,
        }
    }
    fn meta(&self) -> ResponseMeta<'_> {
        ResponseMeta {
            date: Some(&self.date),
            expires: Some(&self.expires),
            last_modified: self.last_modified.as_deref(),
            cache_control: self.cache_control.as_deref(),
            vary: self.vary.as_deref(),
            age: self.age.as_deref(),
        }
    }
}
fn state() -> MetState {
    MetState::reviewed(PublicCity::Shenzhen, TERMS, true, true, Some(CONTACT)).unwrap()
}
fn first(s: &mut MetState, h: &Headers) {
    let p = s.begin_candidate(NOW).unwrap();
    s.accept(p, 200, h.meta(), &fixture(NOW - 600, NOW), NOW)
        .unwrap();
}
#[test]
fn terms_contact_and_fixed_identified_request_are_mandatory() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    assert!(MetPlan::prepare(PublicCity::Shenzhen).is_err());
    for (rev, human, verified, contact) in [
        ("2025-01-01", true, true, Some(CONTACT)),
        (TERMS, false, true, Some(CONTACT)),
        (TERMS, true, false, Some(CONTACT)),
        (TERMS, true, true, None),
        (TERMS, true, true, Some("")),
        (
            TERMS,
            true,
            true,
            Some("http://github.com/example/example/issues"),
        ),
        (
            TERMS,
            true,
            true,
            Some("https://github.com.example.invalid/example/example/issues"),
        ),
        (
            TERMS,
            true,
            true,
            Some("https://github.com/example/example/issues?secret=x"),
        ),
        (
            TERMS,
            true,
            true,
            Some("https://github.com/example/example/issues\r\nX: y"),
        ),
        (
            TERMS,
            true,
            true,
            Some("https://github.com/example/../issues"),
        ),
        (TERMS, true, true, Some("a@personal.invalid")),
    ] {
        assert!(
            MetState::reviewed(PublicCity::Shenzhen, rev, human, verified, contact).is_err(),
            "{contact:?}"
        );
    }
    let mut s = state();
    let p = s.begin_candidate(NOW).unwrap();
    assert_eq!(p.origin(), "https://api.met.no");
    assert_eq!(p.method(), "GET");
    assert_eq!(
        p.target(),
        "/weatherapi/locationforecast/2.0/compact?lat=22.55&lon=114.07"
    );
    assert_eq!(
        p.user_agent(),
        format!("HealthDesk/{} {CONTACT}", env!("CARGO_PKG_VERSION"))
    );
    assert_eq!(p.if_modified_since(), None);
    assert_eq!(p.accept_encoding(), "gzip, deflate");
    let mut b = MetState::reviewed(PublicCity::Beijing, TERMS, true, true, Some(CONTACT)).unwrap();
    assert_eq!(
        b.begin_candidate(NOW).unwrap().target(),
        "/weatherapi/locationforecast/2.0/compact?lat=39.91&lon=116.40"
    );
}
#[test]
fn refresh_waits_longer_of_expires_and_three_hours_even_if_display_stale() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let mut s = state();
    let mut h = Headers::good(NOW);
    h.expires = http(NOW + 4 * 3600);
    h.cache_control = Some("public, max-age=600".into());
    first(&mut s, &h);
    assert_eq!(s.next_request_at(), Some(NOW + 4 * 3600));
    assert!(s.view(NOW + 599).unwrap().unwrap().fresh);
    assert!(!s.view(NOW + 600).unwrap().unwrap().fresh);
    assert!(s.begin_candidate(NOW + 3 * 3600).is_err());
    assert!(s.begin_candidate(NOW + 4 * 3600 - 1).is_err());
    let p = s.begin_candidate(NOW + 4 * 3600).unwrap();
    assert_eq!(p.if_modified_since(), h.last_modified.as_deref());
}
#[test]
fn conditional_304_does_not_reissue_forecast_or_rejuvenate_model() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let mut s = state();
    let h = Headers::good(NOW);
    first(&mut s, &h);
    assert_eq!(s.next_request_at(), Some(NOW + 3 * 3600));
    let t = NOW + 3 * 3600;
    let p = s.begin_candidate(t).unwrap();
    assert_eq!(p.if_modified_since(), h.last_modified.as_deref());
    let mut newer = Headers::good(t);
    newer.last_modified = None;
    s.accept(p, 304, newer.meta(), b"", t).unwrap();
    let v = s.view(t).unwrap().unwrap();
    assert_eq!(v.forecast.updated_at, NOW - 600);
    assert_eq!(v.forecast.received_at, NOW);
    assert_eq!(v.last_checked_at, t);
    assert!(!v.fresh);
    assert_eq!(s.next_request_at(), Some(t + 3 * 3600));
}
#[test]
fn missing_validator_never_fabricates_conditional_request() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let mut s = state();
    let mut h = Headers::good(NOW);
    h.last_modified = None;
    first(&mut s, &h);
    let t = NOW + 10800;
    let p = s.begin_candidate(t).unwrap();
    assert_eq!(p.if_modified_since(), None);
    assert!(s.accept(p, 304, Headers::good(t).meta(), b"", t).is_err());
    assert!(s.next_request_at().is_none());
    assert!(s.begin_candidate(t + 86400).is_err());
}
#[test]
fn invalid_headers_provider_times_and_size_never_auto_retry() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    for case in 0..13 {
        let mut s = state();
        let p = s.begin_candidate(NOW).unwrap();
        let mut h = Headers::good(NOW);
        let mut raw = fixture(NOW - 600, NOW);
        match case {
            0 => h.date.clear(),
            1 => h.expires.clear(),
            2 => h.date = http(NOW + 1),
            3 => h.expires = http(NOW - 1),
            4 => h.expires = http(NOW + 2 * 86400),
            5 => h.last_modified = Some(http(NOW + 1)),
            6 => h.cache_control = Some("no-store".into()),
            7 => h.cache_control = Some("max-age=999999999".into()),
            8 => h.vary = Some("*".into()),
            9 => raw = fixture(NOW - 100, NOW), // model newer than HTTP Last-Modified
            10 => raw = vec![b'x'; 256 * 1024 + 1],
            11 => h.age = Some("86401".into()),
            12 => h.last_modified = Some("Fri, 25 Dec 2026 01:55:00 GMT\r\nX: forged".into()),
            _ => unreachable!(),
        }
        assert!(
            s.accept(p, 200, h.meta(), &raw, NOW).is_err(),
            "case {case}"
        );
        assert!(s.next_request_at().is_none());
        assert!(s.begin_candidate(NOW + 86400).is_err());
    }
    let mut s = state();
    let p = s.begin_candidate(NOW).unwrap();
    let h = Headers::good(NOW);
    let mut m = h.meta();
    m.expires = None;
    assert!(s.accept(p, 200, m, &fixture(NOW - 600, NOW), NOW).is_err());
}
#[test]
fn wrong_304_body_changed_validator_and_nonfinal_status_fail_closed() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    for case in 0..4 {
        let mut s = state();
        let h = Headers::good(NOW);
        first(&mut s, &h);
        let t = NOW + 10800;
        let p = s.begin_candidate(t).unwrap();
        let mut newer = Headers::good(t);
        newer.last_modified = h.last_modified.clone();
        let (status, body) = match case {
            0 => (304, &b"unexpected body"[..]),
            1 => {
                newer.last_modified = Some(http(t - 10));
                (304, &b""[..])
            }
            2 => (203, &b""[..]),
            _ => (429, &b""[..]),
        };
        assert!(s.accept(p, status, newer.meta(), body, t).is_err());
        assert!(s.begin_candidate(t + 86400).is_err());
    }
}
#[test]
fn wrong_ticket_cancel_and_rollback_preserve_no_extra_attempt() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let mut a = state();
    let mut b = state();
    let p = a.begin_candidate(NOW).unwrap();
    let foreign = b.begin_candidate(NOW).unwrap();
    assert!(a
        .accept(
            foreign,
            200,
            Headers::good(NOW).meta(),
            &fixture(NOW - 600, NOW),
            NOW
        )
        .is_err());
    assert!(a.begin_candidate(NOW).is_err());
    a.accept(
        p,
        200,
        Headers::good(NOW).meta(),
        &fixture(NOW - 600, NOW),
        NOW,
    )
    .unwrap();
    let p = a.begin_candidate(NOW + 10800).unwrap();
    a.cancel(p).unwrap();
    assert!(a.begin_candidate(NOW + 86400).is_err());
    let mut s = state();
    first(&mut s, &Headers::good(NOW));
    assert!(s.view(NOW - 1).is_err());
    assert!(s.begin_candidate(NOW + 86400).is_err());
}
#[test]
fn clear_and_retention_expiry_never_reset_cooldown() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let mut s = state();
    first(&mut s, &Headers::good(NOW));
    s.discard_cached();
    assert!(s.view(NOW).unwrap().is_none());
    assert!(s.begin_candidate(NOW + 1).is_err());
    assert_eq!(
        s.begin_candidate(NOW + 10800).unwrap().if_modified_since(),
        None
    );
    let mut s = state();
    first(&mut s, &Headers::good(NOW));
    assert!(s.view(NOW + 86400).unwrap().is_none());
    assert_eq!(
        s.begin_candidate(NOW + 86400).unwrap().if_modified_since(),
        None
    );
}

#[test]
fn must_revalidate_withholds_http_stale_view_and_304_inherits_omitted_policy() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let mut s = state();
    let mut h = Headers::good(NOW);
    h.cache_control = Some("public, max-age=600, must-revalidate".into());
    first(&mut s, &h);
    assert!(s.view(NOW + 599).unwrap().unwrap().fresh);
    assert!(s.view(NOW + 600).unwrap().is_none());
    let t = NOW + 10800;
    let p = s.begin_candidate(t).unwrap();
    let mut updated = Headers::good(t);
    updated.last_modified = None;
    // Omitted Cache-Control on 304 must not discard prior directives.
    s.accept(p, 304, updated.meta(), b"", t).unwrap();
    assert!(!s.view(t).unwrap().unwrap().fresh);
    assert!(s.view(t + 600).unwrap().is_none());
    assert!(s.begin_candidate(t + 600).is_err());
}

#[test]
fn delayed_response_and_clearing_pending_candidate_never_grant_retry() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let mut s = state();
    let p = s.begin_candidate(NOW).unwrap();
    let received = NOW + 121;
    assert!(s
        .accept(
            p,
            200,
            Headers::good(received).meta(),
            &fixture(NOW - 600, NOW),
            received
        )
        .is_err());
    assert!(s.begin_candidate(NOW + 86400).is_err());
    let mut s = state();
    first(&mut s, &Headers::good(NOW));
    let p = s.begin_candidate(NOW + 10800).unwrap();
    s.discard_cached();
    assert!(s
        .accept(p, 304, Headers::good(NOW + 10800).meta(), b"", NOW + 10800)
        .is_err());
    assert!(s.begin_candidate(NOW + 86400).is_err());
}
