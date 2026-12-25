use super::*;
use crate::p4_weather::qweather_alerts;
use serde_json::{json, Value};
use std::time::Duration;
const NOW: i64 = 1798164000;
const URL: &str = "https://developer.qweather.com/attribution.html";
const EN: &str =
    "Alert data may be delayed or out of date. Refer to official sources for the latest data.";
const ZH: &str = "当前预警数据可能存在延迟或信息过时，以官方数据发布为准。";
fn row(id: &str, issued: i64, kind: &str, previous: &[&str]) -> Value {
    let ts = |v| {
        chrono::DateTime::<chrono::Utc>::from_timestamp(v, 0)
            .unwrap()
            .format("%Y-%m-%dT%H:%M:%SZ")
            .to_string()
    };
    json!({
     "id":id,"senderName":"深圳市气象台","issuedTime":ts(issued),
     "messageType":{"code":kind,"supersedes":previous},"latestChange":null,
     "eventType":{"name":"大风","code":"1006"},"urgency":"expected","severity":"moderate","certainty":"likely",
     "effectiveTime":ts(NOW-60),"onsetTime":null,"expireTime":ts(NOW+600),
     "headline":"Synthetic opaque vendor headline","description":"Synthetic opaque vendor description",
     "instruction":"Synthetic raw instruction (never projected)","criteria":"Synthetic raw criterion",
     "responseTypes":["monitor"],"icon":"1006","color":{"code":"blue","red":1,"green":2,"blue":3,"alpha":1}
    })
}
fn wire(rows: Vec<Value>, zero: bool, attributions: &[&str]) -> Vec<u8> {
    serde_json::to_vec(&json!({"metadata":{"tag":"opaque-synthetic-tag","zeroResult":zero,"attributions":attributions},"alerts":rows})).unwrap()
}
fn source(
    city: PublicCity,
    rows: Vec<Value>,
    zero: bool,
    attributions: &[&str],
) -> qweather_alerts::TransientAlerts {
    qweather_alerts::decode(city, &wire(rows, zero, attributions), NOW).unwrap()
}
fn projection(rows: Vec<Value>, zero: bool, mono: Instant) -> Projection {
    project(
        PublicCity::Shenzhen,
        source(PublicCity::Shenzhen, rows, zero, &[URL, ZH]),
        mono,
        NOW,
        mono,
    )
    .unwrap()
}
fn advance(t: Instant, seconds: u64) -> Instant {
    t + Duration::from_secs(seconds)
}

#[test]
fn exact_reviewed_attribution_and_agency_and_summary_only_scope() {
    let t = Instant::now();
    let mut p = project(
        PublicCity::Shenzhen,
        source(
            PublicCity::Shenzhen,
            vec![row("id", NOW - 120, "alert", &[])],
            false,
            &[EN, URL, ZH],
        ),
        t,
        NOW,
        t,
    )
    .unwrap();
    let d = p.display_at(PublicCity::Shenzhen, NOW, t).unwrap();
    assert_eq!(d.summary, PointSummary::ActiveMessages(1));
    assert_eq!(d.scope, Scope::PublicReferencePointOnly);
    assert_eq!(
        d.disclosure,
        Disclosure::PointSummaryOnlyNoOfficialInstructions
    );
    assert_eq!(d.city, PublicCity::Shenzhen);
    assert_eq!(d.point_hundredths, (2255, 11407));
    assert_eq!(d.received_at, NOW);
    assert_eq!(d.display_until, NOW + 900);
    assert_eq!(
        d.attributions.iter().map(|a| a.text()).collect::<Vec<_>>(),
        [EN, URL, ZH]
    );
    assert_eq!(d.rows[0].issuer.original_name(), Some("深圳市气象台"));
    assert_eq!(d.rows[0].event, Event::Gale);
    assert_eq!(d.rows[0].issued_at, NOW - 120);
    assert_eq!(d.rows[0].effective_at, NOW - 60);
    assert_eq!(d.rows[0].expires_at, NOW + 600);
    assert_eq!(d.rows[0].status, Status::Active);
}

#[test]
fn unknown_attribution_or_nonreviewed_issuer_blocks_entire_packet() {
    let t = Instant::now();
    for attrs in [
        vec!["https://other.invalid/notice", ZH],
        vec![URL, "Unexpected raw vendor note"],
        vec![URL, URL],
        vec![ZH],
    ] {
        let x = source(
            PublicCity::Shenzhen,
            vec![row("a", NOW - 180, "alert", &[])],
            false,
            &attrs,
        );
        assert!(project(PublicCity::Shenzhen, x, t, NOW, t).is_err());
    }
    for sender in [
        "其他机构",
        "北京市气象台",
        " 深圳市气象台",
        "深圳市气象台\u{00a0}",
    ] {
        let mut bad = row("b", NOW - 120, "alert", &[]);
        bad["senderName"] = json!(sender);
        let x = source(
            PublicCity::Shenzhen,
            vec![row("a", NOW - 180, "alert", &[]), bad],
            false,
            &[URL, ZH],
        );
        assert!(
            project(PublicCity::Shenzhen, x, t, NOW, t).is_err(),
            "unknown attribution must not hide only one message"
        );
    }
    let mut b = row("b", NOW - 120, "alert", &[]);
    b["senderName"] = json!("北京市气象台");
    let p = project(
        PublicCity::Beijing,
        source(PublicCity::Beijing, vec![b], false, &[URL, EN]),
        t,
        NOW,
        t,
    );
    assert!(p.is_ok());
}

#[test]
fn nullable_unknown_and_unclassified_events_preserve_partial_counts() {
    let t = Instant::now();
    let mut a = row("a", NOW - 120, "alert", &[]);
    a["senderName"] = Value::Null;
    a["urgency"] = Value::Null;
    a["certainty"] = Value::Null;
    a["eventType"] = json!({"code":"999999","name":"Opaque unfamiliar event"});
    let mut b = row("b", NOW - 140, "alert", &[]);
    b["eventType"] = json!({"code":"1001","name":"大风"}); // conflicting code/name is not Typhoon
    b["urgency"] = json!("unknown");
    b["certainty"] = json!("unknown");
    b["severity"] = json!("unknown");
    let mut p = projection(vec![a, b], false, t);
    let d = p.display_at(PublicCity::Shenzhen, NOW, t).unwrap();
    assert_eq!(d.summary, PointSummary::ActiveMessages(2));
    assert_eq!(d.partial.missing_issuer, 1);
    assert_eq!(d.partial.unclassified_event, 2);
    assert_eq!(d.partial.unknown_urgency, 2);
    assert_eq!(d.partial.unknown_certainty, 2);
    assert_eq!(d.partial.unknown_severity, 1);
    let a = d.rows.iter().find(|r| r.issued_at == NOW - 120).unwrap();
    let b = d.rows.iter().find(|r| r.issued_at == NOW - 140).unwrap();
    assert_eq!((a.urgency, a.certainty), (None, None));
    assert_eq!(
        (b.urgency, b.certainty),
        (Some(Urgency::Unknown), Some(Certainty::Unknown))
    );
    assert_eq!(a.issuer, Issuer::NotReported);
    assert_eq!(
        (a.event, b.event),
        (Event::Unclassified, Event::Unclassified)
    );
}

#[test]
fn cancelled_and_superseded_predecessors_never_reappear_after_cancel_expiry() {
    let t = Instant::now();
    let a = row("a", NOW - 240, "alert", &[]);
    let b = row("b", NOW - 180, "update", &["a"]);
    let mut c = row("c", NOW - 120, "cancel", &["b"]);
    c["expireTime"] = json!("2026-12-25T02:01:00Z");
    let mut future = row("d", NOW - 100, "alert", &[]);
    future["effectiveTime"] = json!("2026-12-25T02:02:00Z");
    future["expireTime"] = json!("2026-12-25T02:04:00Z");
    let mut p = projection(vec![a, b, c, future], false, t);
    let d = p.display_at(PublicCity::Shenzhen, NOW, t).unwrap();
    assert_eq!(d.summary, PointSummary::Unknown);
    assert!(d.rows.iter().any(|r| r.status == Status::Superseded));
    assert!(d.rows.iter().any(|r| r.status == Status::Withdrawn));
    assert!(d
        .rows
        .iter()
        .any(|r| r.status == Status::CancellationNotice));
    assert!(d.rows.iter().any(|r| r.status == Status::NotYetEffective));
    let d = p
        .display_at(PublicCity::Shenzhen, NOW + 60, advance(t, 60))
        .unwrap();
    assert_eq!(d.summary, PointSummary::Unknown);
    assert!(d
        .rows
        .iter()
        .any(|r| r.status == Status::ExpiredCancellationNotice));
    assert!(d.rows.iter().any(|r| r.status == Status::Withdrawn));
    let d = p
        .display_at(PublicCity::Shenzhen, NOW + 120, advance(t, 120))
        .unwrap();
    assert_eq!(d.summary, PointSummary::ActiveMessages(1));
    let d = p
        .display_at(PublicCity::Shenzhen, NOW + 240, advance(t, 240))
        .unwrap();
    assert_eq!(d.summary, PointSummary::Unknown);
    assert!(d.rows.iter().any(|r| r.status == Status::Expired));
}

#[test]
fn point_zero_result_is_not_citywide_safety_and_absence_is_unknown() {
    let t = Instant::now();
    let mut empty = projection(vec![], true, t);
    let d = empty.display_at(PublicCity::Shenzhen, NOW, t).unwrap();
    assert_eq!(d.summary, PointSummary::NoneReturnedAtPoint);
    assert_eq!(d.scope, Scope::PublicReferencePointOnly);
    assert!(d.rows.is_empty());
    let mut missing = projection(vec![], false, t);
    assert_eq!(
        missing
            .display_at(PublicCity::Shenzhen, NOW, t)
            .unwrap()
            .summary,
        PointSummary::Unknown
    );
}

#[test]
fn expiry_wall_rollback_drift_and_cross_city_permanently_retire() {
    let t = Instant::now();
    let rows = || vec![row("a", NOW - 120, "alert", &[])];
    assert!(project(
        PublicCity::Beijing,
        source(PublicCity::Shenzhen, rows(), false, &[URL, ZH]),
        t,
        NOW,
        t
    )
    .is_err());
    assert!(project(
        PublicCity::Shenzhen,
        source(PublicCity::Shenzhen, rows(), false, &[URL, ZH]),
        t,
        NOW - 1,
        t
    )
    .is_err());
    assert!(project(
        PublicCity::Shenzhen,
        source(PublicCity::Shenzhen, rows(), false, &[URL, ZH]),
        t,
        NOW + 900,
        t
    )
    .is_err());
    let mut p = projection(rows(), false, t);
    assert!(p
        .display_at(PublicCity::Shenzhen, NOW + 100, advance(t, 100))
        .is_some());
    assert!(p
        .display_at(PublicCity::Shenzhen, NOW + 99, advance(t, 101))
        .is_none());
    assert!(p
        .display_at(PublicCity::Shenzhen, NOW + 102, advance(t, 102))
        .is_none());
    let mut p = projection(rows(), false, t);
    assert!(p
        .display_at(PublicCity::Shenzhen, NOW + 899, advance(t, 899))
        .is_some());
    assert!(p
        .display_at(PublicCity::Shenzhen, NOW + 899, advance(t, 900))
        .is_none());
    assert!(p.display_at(PublicCity::Shenzhen, NOW, t).is_none());
    let mut p = projection(rows(), false, t);
    assert!(p
        .display_at(PublicCity::Shenzhen, NOW + 100, advance(t, 10))
        .is_none());
    let mut p = projection(rows(), false, t);
    assert!(p.display_at(PublicCity::Beijing, NOW, t).is_none());
    assert!(p.display_at(PublicCity::Shenzhen, NOW, t).is_none());
    let mut p = projection(rows(), false, t);
    p.revoke();
    assert!(p.display_at(PublicCity::Shenzhen, NOW, t).is_none());
}

#[test]
fn tolerated_second_resolution_skew_never_activates_early_or_keeps_expired_active() {
    let t = Instant::now();
    let mut ending = row("ending", NOW - 120, "alert", &[]);
    ending["expireTime"] = json!("2026-12-25T02:00:01Z");
    let mut p = projection(vec![ending], false, t);
    assert_eq!(
        p.display_at(PublicCity::Shenzhen, NOW, t).unwrap().summary,
        PointSummary::ActiveMessages(1)
    );
    // Wall clock's second has not advanced yet, but monotonic elapsed time
    // already reached the exclusive source expiry.
    let d = p
        .display_at(PublicCity::Shenzhen, NOW, advance(t, 1))
        .unwrap();
    assert_eq!(d.rows[0].status, Status::Expired);
    assert_eq!(d.summary, PointSummary::Unknown);
    let mut upcoming = row("upcoming", NOW - 120, "alert", &[]);
    upcoming["effectiveTime"] = json!("2026-12-25T02:00:01Z");
    let mut p = projection(vec![upcoming], false, t);
    // Wall has advanced, elapsed time has not. Do not activate early.
    let d = p.display_at(PublicCity::Shenzhen, NOW + 1, t).unwrap();
    assert_eq!(d.rows[0].status, Status::NotYetEffective);
}

#[test]
fn conflicting_successor_and_empty_issuer_are_explicit_not_resurrected_or_guessed() {
    let t = Instant::now();
    let mut a = row("a", NOW - 240, "alert", &[]);
    a["senderName"] = json!("");
    let mut b = row("b", NOW - 180, "update", &["a"]);
    b["urgency"] = json!("past");
    let mut c = row("c", NOW - 120, "cancel", &["a"]);
    c["effectiveTime"] = json!("2026-12-25T02:05:00Z");
    let mut p = projection(vec![a, b, c], false, t);
    let d = p.display_at(PublicCity::Shenzhen, NOW, t).unwrap();
    assert_eq!(d.summary, PointSummary::Unknown);
    assert_eq!(d.partial.missing_issuer, 1);
    let a = d.rows.iter().find(|r| r.issued_at == NOW - 240).unwrap();
    assert_eq!(a.issuer, Issuer::NotReported);
    assert_eq!(a.status, Status::ReplacedOrWithdrawn);
    assert!(d.rows.iter().any(|r| r.status == Status::Past));
    assert!(d
        .rows
        .iter()
        .any(|r| r.status == Status::CancellationNotice));
}

#[test]
fn delayed_projection_cannot_reanchor_receipt_age_or_accept_clock_rollback() {
    let t = Instant::now();
    let source = || source(PublicCity::Shenzhen, vec![], true, &[URL, ZH]);
    // Decoding/projection occurs after 400 seconds of native monotonic time.
    // Wall clock was rolled back yet still lies after response receipt.
    assert!(project(
        PublicCity::Shenzhen,
        source(),
        t,
        NOW + 100,
        advance(t, 400)
    )
    .is_err());
    // A forward discontinuity also refuses, rather than laundering stale data.
    assert!(project(
        PublicCity::Shenzhen,
        source(),
        t,
        NOW + 400,
        advance(t, 100)
    )
    .is_err());
    // Negative monotonic duration must reject even with an apparently valid wall.
    assert!(project(PublicCity::Shenzhen, source(), advance(t, 1), NOW, t).is_err());
    // An integer-clock skew within 2s cannot regain elapsed lifespan.
    assert!(project(
        PublicCity::Shenzhen,
        source(),
        t,
        NOW + 898,
        advance(t, 900)
    )
    .is_err());
    let mut delayed = project(
        PublicCity::Shenzhen,
        source(),
        t,
        NOW + 698,
        advance(t, 700),
    )
    .unwrap();
    assert!(delayed
        .display_at(PublicCity::Shenzhen, NOW + 897, advance(t, 899))
        .is_some());
    assert!(delayed
        .display_at(PublicCity::Shenzhen, NOW + 898, advance(t, 900))
        .is_none());
    assert!(delayed
        .display_at(PublicCity::Shenzhen, NOW + 899, advance(t, 901))
        .is_none());
}
