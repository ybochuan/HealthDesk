use super::*;
use serde_json::{json, Value};

const RECEIVED: i64 = 1798164000; // 2026-12-25 02:00 UTC
fn seconds(s: &str) -> i64 {
    chrono::DateTime::parse_from_rfc3339(s).unwrap().timestamp()
}
fn record(id: &str, issued: &str, code: &str, predecessors: &[&str]) -> Value {
    json!({
        "id":id,"senderName":"Synthetic issuer","issuedTime":issued,
        "messageType":{"code":code,"supersedes":predecessors},
        "latestChange":null,"eventType":{"name":"Synthetic wind","code":"2551"},
        "urgency":"expected","severity":"moderate","certainty":"likely","icon":"2551",
        "color":{"code":"orange","red":255,"green":13,"blue":24,"alpha":1},
        "effectiveTime":"2026-12-25T01:00Z","onsetTime":null,"expireTime":"2026-12-25T06:00:00Z",
        "headline":"Synthetic warning","description":"Synthetic only.\nNot provider data.",
        "criteria":null,"responseTypes":["monitor"],"instruction":null
    })
}
fn response(alerts: Vec<Value>, zero: bool) -> Vec<u8> {
    serde_json::to_vec(&json!({
        "metadata":{
            "tag":"synthetic-revision",
            "zeroResult":zero,
            "attributions":["https://example.invalid/notice","Synthetic source notice · 原文"]
        },
        "alerts":alerts
    }))
    .unwrap()
}
fn decode_response(records: Vec<Value>, zero: bool) -> Result<TransientAlerts, WeatherError> {
    decode(PublicCity::Shenzhen, &response(records, zero), RECEIVED)
}
fn decode_value(v: &Value) -> Result<TransientAlerts, WeatherError> {
    decode(
        PublicCity::Shenzhen,
        &serde_json::to_vec(v).unwrap(),
        RECEIVED,
    )
}
fn issued() -> &'static str {
    "2026-12-25T01:15Z"
}

#[test]
fn exact_scope_attributions_and_nullable_issuer_preserved() {
    let mut row = record("alertA", issued(), "alert", &[]);
    row["senderName"] = Value::Null;
    let x = decode_response(vec![row], false).unwrap();
    assert_eq!(x.city(), PublicCity::Shenzhen);
    assert_eq!(x.point_hundredths(), (2255, 11407));
    assert_eq!(x.received_at(), RECEIVED);
    assert_eq!(x.expires_at(), RECEIVED + 900);
    assert_eq!(x.source_tag(), "synthetic-revision");
    assert_eq!(
        x.attributions(),
        &[
            "https://example.invalid/notice",
            "Synthetic source notice · 原文"
        ]
    );
    assert_eq!(x.alerts()[0].issuer, None);
    assert_eq!(x.alerts()[0].issued_at, seconds("2026-12-25T01:15:00Z"));
    assert_eq!(x.alerts()[0].onset_at, None);
    assert_eq!(x.state_at(RECEIVED), AlertState::Active(1));
    let x = decode(PublicCity::Beijing, &response(vec![], true), RECEIVED).unwrap();
    assert_eq!(x.point_hundredths(), (3991, 11640));
}

#[test]
fn zero_result_is_point_only_and_requires_fresh_receipt() {
    let x = decode_response(vec![], true).unwrap();
    assert_eq!(x.state_at(RECEIVED), AlertState::NoneReturnedAtPoint);
    assert_eq!(x.state_at(RECEIVED - 1), AlertState::Unknown);
    assert_eq!(x.state_at(RECEIVED + 899), AlertState::NoneReturnedAtPoint);
    assert_eq!(x.state_at(RECEIVED + 900), AlertState::Unknown);
    assert_eq!(
        decode_response(vec![], false).unwrap().state_at(RECEIVED),
        AlertState::Unknown
    );
    assert!(decode_response(vec![record("A", issued(), "alert", &[])], true).is_err());
}

#[test]
fn update_supersedes_all_predecessors_and_cancel_never_active() {
    let a = record("a", "2026-12-25T00:01Z", "alert", &[]);
    let b = record("b", "2026-12-25T00:02Z", "alert", &[]);
    let update = record("c", issued(), "update", &["a", "b", "notInResponse"]);
    let x = decode_response(
        vec![a.clone(), update.clone(), b.clone(), update.clone()],
        false,
    )
    .unwrap();
    assert_eq!(x.alerts().len(), 3);
    assert_eq!(
        x.active_at(RECEIVED)
            .iter()
            .map(|b| b.id.as_str())
            .collect::<Vec<_>>(),
        vec!["c"]
    );
    assert_eq!(
        x.active_at(RECEIVED)[0].predecessors,
        ["a", "b", "notInResponse"]
    );
    let cancel = record("d", "2026-12-25T01:40Z", "cancel", &["c"]);
    let x = decode_response(vec![cancel, b, update, a], false).unwrap();
    assert_eq!(x.state_at(RECEIVED), AlertState::Unknown);
    assert!(x.active_at(RECEIVED).is_empty());
}

#[test]
fn expired_and_future_messages_are_not_active_or_no_alert_evidence() {
    let mut expired = record("expired", "2026-12-25T00:01Z", "alert", &[]);
    expired["expireTime"] = json!("2026-12-25T02:00Z");
    let mut future = record("future", issued(), "alert", &[]);
    future["effectiveTime"] = json!("2026-12-25T02:10Z");
    let x = decode_response(vec![expired, future], false).unwrap();
    assert_eq!(x.state_at(RECEIVED), AlertState::Unknown);
    assert_eq!(x.state_at(RECEIVED + 599), AlertState::Unknown);
    assert_eq!(x.state_at(RECEIVED + 600), AlertState::Active(1));
    assert_eq!(x.state_at(RECEIVED + 900), AlertState::Unknown);
}

#[test]
fn malformed_supersession_or_duplicate_conflict_rejected() {
    let a = record("a", issued(), "alert", &[]);
    let mut other = a.clone();
    other["description"] = json!("conflicting duplicate");
    for rows in [
        vec![a.clone(), other],
        vec![record("a", issued(), "alert", &["b"])],
        vec![record("a", issued(), "update", &[])],
        vec![record("a", issued(), "cancel", &["a"])],
        vec![record("a", issued(), "update", &["b", "b"])],
        vec![
            a.clone(),
            record("b", "2026-12-25T00:00Z", "update", &["a"]),
        ],
        vec![a.clone(), record("b", issued(), "cancel", &["a"])],
        vec![
            a.clone(),
            record("b", "2026-12-25T01:16Z", "unknown", &["a"]),
        ],
    ] {
        assert!(decode_response(rows, false).is_err());
    }
}

#[test]
fn required_fields_and_timestamp_shape_rejected_without_guessing() {
    for field in [
        "senderName",
        "issuedTime",
        "effectiveTime",
        "expireTime",
        "messageType",
        "description",
        "eventType",
    ] {
        let mut a = record("a", issued(), "alert", &[]);
        a.as_object_mut().unwrap().remove(field);
        assert!(decode_response(vec![a], false).is_err(), "{field}");
    }
    for time in [
        "2026-12-25T01:15",
        "2026-12-25T03:00Z",
        "2026-12-25T01:15:00.1Z",
        "2026-02-30T01:15Z",
        "2026-12-25T01:15-00:00",
    ] {
        assert!(
            decode_response(vec![record("a", time, "alert", &[])], false).is_err(),
            "{time}"
        );
    }
    let x = decode_response(
        vec![record("a", "2026-12-25T09:15+08:00", "alert", &[])],
        false,
    )
    .unwrap();
    assert_eq!(x.alerts()[0].issued_at, seconds("2026-12-25T01:15:00Z"));
}

#[test]
fn attribution_and_body_limits_fail_closed_without_truncation() {
    let valid = response(vec![], true);
    let mut parsed: Value = serde_json::from_slice(&valid).unwrap();
    for bad in [
        json!([]),
        json!([""]),
        json!(["bad\u{0000}text"]),
        json!(["x".repeat(4097)]),
        json!(vec!["notice"; 33]),
    ] {
        parsed["metadata"]["attributions"] = bad;
        assert!(decode_value(&parsed).is_err());
    }
    let mut p: Value = serde_json::from_slice(&valid).unwrap();
    p["metadata"].as_object_mut().unwrap().remove("zeroResult");
    assert!(decode_value(&p).is_err());
    let mut p: Value = serde_json::from_slice(&valid).unwrap();
    p["metadata"]["tag"] = json!("x".repeat(129));
    assert!(decode_value(&p).is_err());
    assert!(decode(PublicCity::Shenzhen, &vec![b' '; 128 * 1024 + 1], RECEIVED).is_err());
    assert!(decode_response(
        (0..65)
            .map(|i| record(&i.to_string(), issued(), "alert", &[]))
            .collect(),
        false
    )
    .is_err());
    let mut item = record("A", issued(), "alert", &[]);
    item["description"] = json!("x".repeat(8193));
    assert!(decode_response(vec![item], false).is_err());
}

#[test]
fn invalid_json_and_unknown_critical_enums_are_rejected() {
    for body in [&b""[..], &b"{"[..], &b"{\"metadata\":{},\"alerts\":[]}"[..], &b"{\"metadata\":{\"tag\":\"a\",\"tag\":\"b\",\"zeroResult\":true,\"attributions\":[\"source\"]},\"alerts\":[]}"[..]] {
        assert!(decode(PublicCity::Shenzhen,body,RECEIVED).is_err());
    }
    let mut a = record("a", issued(), "alert", &[]);
    a["severity"] = json!("surprise");
    assert!(decode_response(vec![a], false).is_err());
    let mut a = record("a", issued(), "alert", &[]);
    a["effectiveTime"] = json!("2026-12-25T07:00Z");
    assert!(decode_response(vec![a], false).is_err());
}

#[test]
fn past_event_is_not_active_and_supersession_survives_expired_cancel() {
    let mut a = record("a", issued(), "alert", &[]);
    a["urgency"] = json!("past");
    assert_eq!(
        decode_response(vec![a], false).unwrap().state_at(RECEIVED),
        AlertState::Unknown
    );
    let a = record("a", "2026-12-25T00:01Z", "alert", &[]);
    let mut canceled = record("b", "2026-12-25T00:15Z", "cancel", &["a"]);
    canceled["expireTime"] = json!("2026-12-25T01:15Z");
    let x = decode_response(vec![a, canceled], false).unwrap();
    assert_eq!(x.state_at(RECEIVED), AlertState::Unknown);
}

#[test]
fn undocumented_change_semantics_cannot_be_silently_ignored() {
    let mut a = record("a", issued(), "alert", &[]);
    a["latestChange"] = json!({"unknown":"authority-change"});
    assert!(decode_response(vec![a], false).is_err());
}

#[test]
fn china_documented_nullable_urgency_and_certainty_are_not_missing_or_explicit_unknown() {
    let mut a = record("a", issued(), "alert", &[]);
    a["urgency"] = Value::Null;
    a["certainty"] = Value::Null;
    let x = decode_response(vec![a.clone()], false)
        .expect("Official Chinese v1 example uses explicit null for these two fields");
    assert_eq!(
        (x.alerts()[0].urgency, x.alerts()[0].certainty),
        (None, None)
    );
    let mut reported_unknown = a.clone();
    reported_unknown["urgency"] = json!("unknown");
    reported_unknown["certainty"] = json!("unknown");
    let x = decode_response(vec![reported_unknown], false).unwrap();
    assert_eq!(
        (x.alerts()[0].urgency, x.alerts()[0].certainty),
        (Some(Urgency::Unknown), Some(Certainty::Unknown))
    );
    for field in ["urgency", "certainty"] {
        let mut missing = a.clone();
        missing.as_object_mut().unwrap().remove(field);
        assert!(
            decode_response(vec![missing], false).is_err(),
            "missing {field}"
        );
        let mut invalid = a.clone();
        invalid[field] = json!("not-a-documented-enum");
        assert!(
            decode_response(vec![invalid], false).is_err(),
            "unexpected {field}"
        );
    }
}
