use super::*;
use serde_json::{json, Value};
use std::io::Write;
const T: i64 = 1798167600;
fn ts(t: i64) -> String {
    DateTime::from_timestamp(t, 0)
        .unwrap()
        .format("%Y-%m-%dT%H:%MZ")
        .to_string()
}
fn meta() -> Value {
    json!({"tag":"synthetic-test","attributions":["https://developer.qweather.com/attribution.html"]})
}
fn measure(v: f64, u: &str) -> Value {
    json!({"value":v,"unit":u})
}
fn current() -> Value {
    json!({"metadata":meta(),"validTime":ts(T),"temperature":measure(18.3,"°C"),"humidity":0.65,
 "wind":{"speed":measure(2.,"m/s")},"precipitation":{"amount":measure(0.,"mm")},"condition":{"text":"Clear","code":"100"}})
}
fn air() -> Value {
    json!({"metadata":meta(),"indexes":[{"code":"cn-mee","aqi":100},{"code":"cn-mee-1h","aqi":120}],
 "pollutants":[{"code":"pm2p5","concentration":measure(0.,"μg/m3")},{"code":"pm10","concentration":null}]})
}
fn read(p: Product, v: &Value) -> W<Transient> {
    decode(PublicCity::Shenzhen, p, v.to_string().as_bytes(), T)
}
#[test]
fn exact_modern_endpoints_only_and_bounded_gzip() {
    let h = DedicatedHost::parse("demo.qweatherapi.com").unwrap();
    for (p, s) in [
        (
            Product::Current,
            "/weather/v1/current/22.55/114.07?localTime=false",
        ),
        (
            Product::Hourly24,
            "/weather/v1/hourly/22.55/114.07?hours=24&localTime=false",
        ),
        (
            Product::Daily7,
            "/weather/v1/daily/22.55/114.07?days=7&localTime=false",
        ),
        (Product::AirCurrent, "/airquality/v1/current/22.55/114.07"),
    ] {
        let plan = Plan::candidate(&h, PublicCity::Shenzhen, p);
        assert_eq!(plan.method(), "GET");
        assert_eq!(plan.origin(), "https://demo.qweatherapi.com");
        assert_eq!(plan.path(), s);
        assert!(!plan.path().contains("key"));
    }
    let plan = Plan::candidate(&h, PublicCity::Shenzhen, Product::Current);
    let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    enc.write_all(current().to_string().as_bytes()).unwrap();
    let gz = enc.finish().unwrap();
    assert!(plan.decode(&gz, true, T).is_ok());
    assert!(plan.decode(&gz, false, T).is_err());
    assert!(plan
        .decode(current().to_string().as_bytes(), true, T)
        .is_err());
}
#[test]
fn current_valid_time_is_not_issue_time_and_missing_zero_distinct() {
    let r = read(Product::Current, &current()).unwrap();
    assert_eq!(r.issued_at(), None);
    assert_eq!(r.received_at, T);
    assert_eq!(r.city, PublicCity::Shenzhen);
    let Data::Current { valid_at, estimate } = r.data else {
        panic!()
    };
    assert_eq!(valid_at, T);
    assert_eq!(estimate.basis, Basis::ModelEstimate);
    assert_eq!(estimate.values.precipitation_mm, Some(0.));
    assert_eq!(estimate.values.feels_like_c, None);
    assert_eq!(estimate.values.humidity_pct, Some(65.));
    for (field, val) in [
        ("validTime", json!(ts(T + 60))),
        ("validTime", json!(ts(T - 1800))),
        ("temperature", measure(32., "°F")),
        ("humidity", json!(65)),
        ("wind", json!({"speed":measure(2.,"km/h")})),
        ("precipitation", json!({"amount":measure(3.,"mm/h")})),
        ("uvIndex", json!(16)),
    ] {
        let mut v = current();
        v[field] = val;
        assert!(read(Product::Current, &v).is_err());
    }
}
#[test]
fn hourly_partial_coverage_and_day_continuity_no_fabricated_amount() {
    let hours = json!({"metadata":meta(),"hours":[{"forecastTime":ts(T),"temperature":measure(16.,"°C")},{"forecastTime":ts(T+3600),"temperature":null}]});
    let Data::Hourly(rows) = read(Product::Hourly24, &hours).unwrap().data else {
        panic!()
    };
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1].values.temperature_c, None);
    let mut malformed = hours.clone();
    malformed["hours"][1]["forecastTime"] = json!(ts(T + 7200));
    assert!(read(Product::Hourly24, &malformed).is_err());
    let today = T - (T + 28800).rem_euclid(86400);
    let days = json!({"metadata":meta(),"days":[{"forecastStartTime":ts(today),"forecastEndTime":ts(today+86400),"temperatureMin":measure(4.,"°C"),"temperatureMax":measure(13.,"°C"),"daytime":{"precipitation":{"amount":measure(4.,"mm")}},"nighttime":{"precipitation":{"amount":measure(2.,"mm")}}}]});
    let Data::Daily(rows) = read(Product::Daily7, &days).unwrap().data else {
        panic!()
    };
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].precipitation_mm, None);
    let mut v = days.clone();
    v["days"][0]["forecastEndTime"] = json!(ts(today + 86460));
    assert!(read(Product::Daily7, &v).is_err());
    let mut v = days.clone();
    v["days"][0]["temperatureMin"] = measure(14., "°C");
    assert!(read(Product::Daily7, &v).is_err());
}
#[test]
fn china_aqi_code_and_pm_units_distinct_no_time_or_health_advice_in_output() {
    let r = read(Product::AirCurrent, &air()).unwrap();
    assert_eq!(r.issued_at(), None);
    let Data::Air {
        cn_index,
        cn_1h_index,
        pm25_ug_m3,
        pm10_ug_m3,
    } = r.data
    else {
        panic!()
    };
    assert_eq!(cn_index, Some(100.));
    assert_eq!(cn_1h_index, Some(120.));
    assert_eq!(pm25_ug_m3, Some(0.));
    assert_eq!(pm10_ug_m3, None);
    for c in ["us-epa", "qaqi", "cn-mee-1h"] {
        let mut v = air();
        v["indexes"][0]["code"] = json!(c);
        assert!(read(Product::AirCurrent, &v).is_err());
    }
    let mut v = air();
    v["pollutants"][0]["concentration"] = measure(0., "mg/m3");
    assert!(read(Product::AirCurrent, &v).is_err());
    let mut v = air();
    v["indexes"][0]["aqi"] = json!(501.);
    assert!(read(Product::AirCurrent, &v).is_err());
}
#[test]
fn rejects_legacy_v7_duplicate_fields_wrong_product_missing_attribution_and_improper_coordinates() {
    let v = current();
    let dup = v
        .to_string()
        .replacen(r#""humidity":0.65"#, r#""humidity":0.8,"humidity":0.65"#, 1);
    assert_ne!(dup, v.to_string());
    assert!(decode(PublicCity::Shenzhen, Product::Current, dup.as_bytes(), T).is_err());
    assert!(read(Product::Hourly24, &v).is_err());
    assert!(read(
        Product::Current,
        &json!({"code":"200","updateTime":"2026-12-25T16:00+08:00","now":{"temp":"20"}})
    )
    .is_err());
    let mut v = current();
    v["metadata"]["attributions"] = json!([]);
    assert!(read(Product::Current, &v).is_err());
    let mut v = current();
    v["latitude"] = json!(39.91);
    assert!(read(Product::Current, &v).is_err()); // not part of documented response; never trust body to select city
}
