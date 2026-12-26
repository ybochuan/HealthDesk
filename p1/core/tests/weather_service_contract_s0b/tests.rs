use super::contract::*;
use serde_json::{json, Value};

const T: i64 = 1767225900000; // 2026-01-01T00:05:00Z
fn req() -> Value {
    json!({"schemaVersion":1,"requestId":"fixture-nonce-a","providerId":"visual-crossing","cityId":"shenzhen","product":"current","purpose":"public-weather-display","policyRevision":"fixture-r1"})
}
fn reply() -> Value {
    json!({"schemaVersion":1,"requestId":"fixture-nonce-a","status":"ok","providerId":"visual-crossing","cityId":"shenzhen","product":"current","policyRevision":"fixture-r1","resultId":"fixture-content-001","source":{"kind":"observation","timezone":"Asia/Shanghai","sourceAt":"2026-01-01T00:00:00Z","receivedAt":"2026-01-01T00:02:00Z","expiresAt":"2026-01-01T00:17:00Z","freshnessRule":"fixture-current-900s","attribution":"Fixture provider","licenseRevision":"fixture-license-r1"},"cacheState":"miss","values":{"temperatureC":21.0,"relativeHumidityPct":null}})
}
fn bytes(v: &Value) -> Vec<u8> {
    serde_json::to_vec(v).unwrap()
}
fn validate(raw: &[u8]) -> Result<Display, Failure> {
    let mut c = Client::fixture(&bytes(&req()), T, 1000)?;
    let p = c.prepare(&bytes(&req()), T, 1000)?;
    c.complete(p, raw, T, 1001)
}
#[test]
fn accepted_fixture_is_display_only() {
    let d = validate(&bytes(&reply())).unwrap();
    assert_eq!(d.temperature_c, Some(21.));
    assert_eq!(d.humidity_pct, None);
    assert_eq!(d.attribution, "Fixture provider");
    assert_ne!(d.content_digest, [0; 32]);
}
#[test]
fn off_means_no_permit() {
    let mut c = Client::default();
    assert!(c.prepare(&bytes(&req()), T, 1000).is_err());
}
#[test]
fn no_reuse_after_prepare_or_revoke() {
    let q = bytes(&req());
    let mut c = Client::fixture(&q, T, 1000).unwrap();
    let p = c.prepare(&q, T, 1001).unwrap();
    assert!(c.prepare(&q, T, 1002).is_err());
    c.revoke();
    assert!(c.complete(p, &bytes(&reply()), T, 1003).is_err());
}
#[test]
fn wrong_context_is_not_transferable() {
    let q = bytes(&req());
    let mut a = Client::fixture(&q, T, 1000).unwrap();
    let b = Client::fixture(&q, T, 1000).unwrap();
    let p = a.prepare(&q, T, 1000).unwrap();
    assert!(b.complete(p, &bytes(&reply()), T, 1001).is_err());
}
#[test]
fn known_request_cannot_publish_another_nonce_city_source_or_revision() {
    for (k, v) in [
        ("requestId", "other"),
        ("providerId", "weatherapi"),
        ("cityId", "beijing"),
        ("product", "daily7"),
        ("policyRevision", "fixture-r2"),
    ] {
        let mut r = reply();
        r[k] = json!(v);
        assert!(validate(&bytes(&r)).is_err(), "{k}");
    }
}
#[test]
fn request_is_closed_and_scope_is_bound() {
    let raw = bytes(&req());
    for (k, v) in [
        ("schemaVersion", json!(2)),
        ("deviceId", json!("foo")),
        ("memberId", json!("A")),
        ("health", json!(1)),
        ("latitude", json!(0)),
        ("url", json!("https://example.invalid")),
        ("date", json!("2026-01-01")),
        ("dateRange", json!([])),
        ("policyRevision", json!("x")),
        ("purpose", json!("public-weather-history-lookup")),
        ("cityId", json!("http://example.invalid")),
        ("product", json!("unknown")),
        ("providerId", json!("foo")),
        ("requestId", json!("other")),
    ] {
        let mut c = Client::fixture(&raw, T, 1000).unwrap();
        let mut q = req();
        q[k] = v;
        assert!(c.prepare(&bytes(&q), T, 1000).is_err(), "{k}");
    }
}
#[test]
fn duplicate_fields_rejected_even_if_equal() {
    let q = bytes(&req());
    let dup = String::from_utf8(q.clone()).unwrap().replace(
        "\"schemaVersion\":1",
        "\"schemaVersion\":1,\"schemaVersion\":1",
    );
    let mut c = Client::fixture(&q, T, 1000).unwrap();
    assert!(c.prepare(dup.as_bytes(), T, 1000).is_err());
    let dup = reply().to_string().replace(
        "\"temperatureC\":21.0",
        "\"temperatureC\":21.0,\"temperatureC\":21.0",
    );
    assert!(validate(dup.as_bytes()).is_err());
}
#[test]
fn source_and_values_are_closed_and_bounded() {
    for (path, v) in [
        ("/source/kind", json!("modelEstimate")),
        ("/source/timezone", json!("UTC")),
        ("/source/attribution", json!("https://example.invalid")),
        ("/source/licenseRevision", json!("wrong")),
        ("/source/freshnessRule", json!("unbounded")),
        ("/values/temperatureC", json!(-151)),
        ("/values/relativeHumidityPct", json!(101)),
        ("/cacheState", json!("stale")),
    ] {
        let mut r = reply();
        *r.pointer_mut(path).unwrap() = v;
        assert!(validate(&bytes(&r)).is_err(), "{path}");
    }
    for depth in ["source", "values"] {
        let mut r = reply();
        r[depth]["unknown"] = json!(true);
        assert!(validate(&bytes(&r)).is_err());
    }
}
#[test]
fn required_null_is_not_missing_or_zero() {
    let mut r = reply();
    r["values"]
        .as_object_mut()
        .unwrap()
        .remove("relativeHumidityPct");
    assert!(validate(&bytes(&r)).is_err());
    r["values"] = json!({"relativeHumidityPct":0,"temperatureC":null});
    assert_eq!(validate(&bytes(&r)).unwrap().humidity_pct, Some(0.));
    r["values"]["relativeHumidityPct"] = Value::Null;
    assert!(validate(&bytes(&r)).is_err());
}
#[test]
fn clocks_dates_and_ttl_are_checked() {
    for (f, t) in [
        ("sourceAt", "2027-01-01T00:00:00Z"),
        ("sourceAt", "2026-02-30T00:00:00Z"),
        ("sourceAt", "2025-12-01T00:00:00Z"),
        ("receivedAt", "2026-01-01T00:06:00Z"),
        ("expiresAt", "2026-01-01T00:05:00Z"),
        ("expiresAt", "2026-01-01T00:17:01Z"),
    ] {
        let mut r = reply();
        r["source"][f] = json!(t);
        assert!(validate(&bytes(&r)).is_err(), "{f}={t}");
    }
}
#[test]
fn permit_expires_under_either_clock() {
    for (w, m) in [(T - 1, 1001), (T, 999), (T, 61000), (T + 60000, 1001)] {
        let q = bytes(&req());
        let mut c = Client::fixture(&q, T, 1000).unwrap();
        let p = c.prepare(&q, T, 1000).unwrap();
        assert!(c.complete(p, &bytes(&reply()), w, m).is_err());
    }
}
#[test]
fn error_no_leaks_or_mismatched_request() {
    let e = json!({"schemaVersion":1,"requestId":"fixture-nonce-a","status":"error","code":"weather_service_quota_exhausted","retryAt":"2026-01-01T01:00:00Z"});
    assert!(matches!(
        validate(&bytes(&e)),
        Err(Failure::Service(_, Some(_)))
    ));
    for (k, v) in [
        ("requestId", json!("another")),
        ("message", json!("bad raw body")),
        ("code", json!("unknown")),
        ("retryAt", json!("bad")),
    ] {
        let mut x = e.clone();
        x[k] = v;
        assert!(!matches!(validate(&bytes(&x)), Err(Failure::Service(..))));
    }
}
#[test]
fn sizes_before_decode_and_roundtrip() {
    let mut q = bytes(&req());
    q.resize(4097, b' ');
    let mut c = Client::fixture(&bytes(&req()), T, 1000).unwrap();
    assert!(c.prepare(&q, T, 1000).is_err());
    let mut r = bytes(&reply());
    r.resize(65537, b' ');
    assert!(validate(&r).is_err());
}
#[test]
fn canonical_digest_not_json_spacing() {
    let q = bytes(&req());
    let mut c = Client::fixture(&q, T, 1000).unwrap();
    let b = serde_json::to_vec_pretty(&req()).unwrap();
    let p = c.prepare(&b, T, 1000).unwrap();
    assert_ne!(p.request_digest(), [0; 32]);
    let d = c
        .complete(p, &serde_json::to_vec_pretty(&reply()).unwrap(), T, 1000)
        .unwrap();
    assert_eq!(
        d.content_digest,
        validate(&bytes(&reply())).unwrap().content_digest
    );
}
#[test]
fn routes_are_only_the_two_first_party_routes() {
    assert_eq!(
        FirstPartyRoute::Capabilities.method_path(),
        ("GET", "/v1/weather/capabilities")
    );
    assert_eq!(
        FirstPartyRoute::Query.method_path(),
        ("POST", "/v1/weather/query")
    );
}
#[test]
fn all_nine_safe_codes_and_unbound_error_are_distinct() {
    for code in [
        "disabled",
        "contract_invalid",
        "permission_revoked",
        "license_pending",
        "rate_limited",
        "quota_exhausted",
        "source_unavailable",
        "circuit_open",
        "expired",
    ] {
        let c = format!("weather_service_{code}");
        let mut e =
            json!({"schemaVersion":1,"requestId":"fixture-nonce-a","status":"error","code":c});
        assert!(
            matches!(validate(&bytes(&e)), Err(Failure::Service(_, None))),
            "{code}"
        );
        e["requestId"] = Value::Null;
        // A well-formed server parsing error with no nonce still may NOT attach to an existing request.
        assert_eq!(validate(&bytes(&e)).unwrap_err(), Failure::Invalid);
        assert_eq!(
            Client::valid_unbound_error(&bytes(&e)),
            code == "contract_invalid"
        );
    }
}
#[test]
fn cache_hit_keeps_source_times_and_near_expiry_uses_steady_clock() {
    let q = bytes(&req());
    let mut c = Client::fixture(&q, T, 1000).unwrap();
    let p = c.prepare(&q, T, 1000).unwrap();
    let mut r = reply();
    r["cacheState"] = json!("hit");
    r["source"]["expiresAt"] = json!("2026-01-01T00:05:01Z");
    let d = validate(&bytes(&r)).unwrap();
    assert_eq!(d.received_at_ms, T - 180_000);
    assert_eq!(d.source_at_ms, T - 300_000);
    assert!(matches!(
        c.complete(p, &bytes(&r), T, 2000),
        Err(Failure::Expired)
    ));
}
#[test]
fn negative_zero_is_canonical_and_never_changes_facts_digest() {
    let mut r = reply();
    r["values"]["temperatureC"] = json!(-0.0);
    let neg = validate(&bytes(&r)).unwrap();
    r["values"]["temperatureC"] = json!(0.0);
    let pos = validate(&bytes(&r)).unwrap();
    assert!(!neg.temperature_c.unwrap().is_sign_negative());
    assert_eq!(neg.content_digest, pos.content_digest);
}
#[test]
fn known_but_unadmitted_provider_or_product_is_not_a_grant() {
    for (k, vs) in [
        (
            "providerId",
            vec!["qweather", "open-meteo", "weatherapi", "met-norway"],
        ),
        (
            "product",
            vec!["hourly24", "daily7", "airCurrent", "forecast3"],
        ),
        ("cityId", vec!["beijing"]),
    ] {
        for v in vs {
            let mut q = req();
            q[k] = json!(v);
            assert!(Client::fixture(&bytes(&q), T, 1000).is_err());
        }
    }
}
#[test]
fn invalid_calendar_offset_precision_and_wrong_schema_reject() {
    for s in [
        "2026-01-01T08:00:00+08:00",
        "2026-01-01T00:00:60Z",
        "2026-02-30T00:00:00Z",
        "2026-01-01T00:00:00.0001Z",
        "☀",
        "2026-01-01T00:00:00.000Ｚ",
    ] {
        let mut r = reply();
        r["source"]["sourceAt"] = json!(s);
        assert!(validate(&bytes(&r)).is_err());
    }
    let mut r = reply();
    r["schemaVersion"] = json!(2);
    assert!(validate(&bytes(&r)).is_err());
}
#[cfg(feature = "shared-fixture")]
#[test]
fn run_frozen_c_contract_vectors() {
    let p = std::env::var("HEALTHDESK_SYNTHETIC_WEATHER_WIRE")
        .expect("point to W-S0-C fixtures/wire-v1.json");
    let b = std::fs::read(p).unwrap();
    let f: Value = serde_json::from_slice(&b).unwrap();
    assert_eq!(f["schemaVersion"], 1);
    assert_eq!(f["fixtureOnly"], true);
    for group in ["requests", "responses", "errors"] {
        let cases = f[group].as_array().unwrap();
        assert!(!cases.is_empty());
        for case in cases {
            let raw = if let Some(s) = case["rawJson"].as_str() {
                s.as_bytes().to_vec()
            } else {
                bytes(&case["message"])
            };
            let ok = match group {
                "requests" => Client::fixture(&raw, T, 1000)
                    .and_then(|mut c| c.prepare(&raw, T, 1000))
                    .is_ok(),
                "responses" => validate(&raw).is_ok(),
                "errors" => {
                    matches!(validate(&raw), Err(Failure::Service(..)))
                        || Client::valid_unbound_error(&raw)
                }
                _ => unreachable!(),
            };
            let expected = case["expected"].as_str().unwrap();
            assert!(["accept", "reject"].contains(&expected));
            assert_eq!(ok, expected == "accept", "{group}: {}", case["id"]);
        }
        println!("{group}: {} shared wire vectors", cases.len());
    }
}
#[test]
fn verified_content_digest_uses_public_facts_not_delivery_envelope() {
    let r = reply();
    let a = validate(&bytes(&r)).unwrap();
    let mut hit = r.clone();
    hit["cacheState"] = json!("hit");
    hit["source"]["sourceAt"] = json!("2026-01-01T00:00:00.000Z");
    assert_eq!(
        a.content_digest,
        validate(&bytes(&hit)).unwrap().content_digest
    );
    let mut revised = r;
    revised["values"]["temperatureC"] = json!(21.01);
    assert_ne!(
        a.content_digest,
        validate(&bytes(&revised)).unwrap().content_digest
    );
}
#[test]
fn ascii_identifiers_follow_same_96_byte_bound_as_broker() {
    for (raw_id, ok) in [
        ("x".repeat(96), true),
        ("x".repeat(97), false),
        ("https://bad.invalid".to_owned(), false),
        ("".to_owned(), false),
    ] {
        let mut q = req();
        q["requestId"] = json!(raw_id);
        assert_eq!(Client::fixture(&bytes(&q), T, 1000).is_ok(), ok);
    }
}
