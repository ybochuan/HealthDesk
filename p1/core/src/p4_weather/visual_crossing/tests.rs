use super::*;
use serde_json::{json, Value};

const T: i64 = 1_798_167_600;
fn sample() -> Value {
    let start = T - (T + OFFSET).rem_euclid(86400);
    let days = (0..15)
        .map(|i| {
            let at = start + i * 86400;
            let date = DateTime::from_timestamp(at + OFFSET, 0)
                .unwrap()
                .date_naive()
                .to_string();
            json!({"datetime":date,"datetimeEpoch":at,"tempmax":19.7,"tempmin":12.,"precip":0,
            "source":if i==0{"comb"}else{"fcst"}})
        })
        .collect::<Vec<_>>();
    json!({"queryCost":1,"latitude":22.55,"longitude":114.07,"timezone":"Asia/Shanghai","tzoffset":8.0,
        "address":"22.55,114.07","resolvedAddress":"22.55,114.07","description":null,"days":days})
}
fn read(v: &Value) -> Result<TransientTimeline, WeatherError> {
    decode(
        PublicCity::Shenzhen,
        DisplayDays::Seven,
        T,
        &serde_json::to_vec(v).unwrap(),
    )
}
#[test]
fn exact_two_city_date_free_metric_paths() {
    assert_eq!(ORIGIN, "https://weather.visualcrossing.com");
    for (city, c) in [
        (PublicCity::Shenzhen, "22.55,114.07"),
        (PublicCity::Beijing, "39.91,116.40"),
    ] {
        assert_eq!(path(city),format!("{PREFIX}/timeline/{c}?unitGroup=metric&include=days&elements=datetime,datetimeEpoch,tempmax,tempmin,precip,source&contentType=json"));
    }
}
#[test]
fn selected_horizon_and_combined_today_not_forecast_or_observation() {
    let v = sample();
    let r = read(&v).unwrap();
    assert_eq!(r.city, PublicCity::Shenzhen);
    assert_eq!(r.received_at, T);
    assert_eq!(r.issued_at(), None);
    assert_eq!(r.days.len(), 7);
    assert_eq!(r.days[0].basis, DayBasis::TodayCombined);
    assert!(r.days.iter().skip(1).all(|x| x.basis == DayBasis::Forecast));
    assert_eq!(r.days[0].day.precipitation_mm, Some(0.));
    assert_eq!(
        decode(
            PublicCity::Shenzhen,
            DisplayDays::Fifteen,
            T,
            v.to_string().as_bytes()
        )
        .unwrap()
        .days
        .len(),
        15
    );
}
#[test]
fn null_distinct_from_zero_missing_requested_measure_is_incompatible() {
    let mut v = sample();
    v["days"][0]["tempmax"] = Value::Null;
    v["days"][0]["precip"] = Value::Null;
    let data = read(&v).unwrap();
    assert_eq!(data.days[0].day.max_c, None);
    assert_eq!(data.days[0].day.precipitation_mm, None);
    for key in ["tempmax", "tempmin", "precip", "source", "datetimeEpoch"] {
        let mut v = sample();
        v["days"][0].as_object_mut().unwrap().remove(key);
        assert!(read(&v).is_err());
    }
}
#[test]
fn rejects_invalid_zone_geo_metric_scope_historical_or_unknown_source() {
    for (field, value) in [
        ("latitude", json!(39.91)),
        ("longitude", json!(116.4)),
        ("timezone", json!("UTC")),
        ("tzoffset", json!(0)),
        ("unitGroup", json!("us")),
        ("queryCost", json!(15)),
    ] {
        let mut v = sample();
        v[field] = value;
        assert!(read(&v).is_err());
    }
    for val in ["obs", "histfcst", "stats", "unknown", "comb"] {
        let mut v = sample();
        v["days"][2]["source"] = json!(val);
        assert!(read(&v).is_err());
    }
    let mut v = sample();
    v["days"][0]["source"] = json!("obs");
    assert!(read(&v).is_err());
    assert!(decode(
        PublicCity::Beijing,
        DisplayDays::Seven,
        T,
        sample().to_string().as_bytes()
    )
    .is_err());
}
#[test]
fn all_15_validated_and_exact_date_continuity_and_range() {
    for (field, value) in [
        ("datetime", json!("2000-01-01")),
        ("datetimeEpoch", json!(T * 1000)),
        ("tempmin", json!(20.)),
        ("precip", json!(-1)),
        ("tempmax", json!(151.)),
        ("tzoffset", json!(7)),
    ] {
        let mut v = sample();
        v["days"][14][field] = value;
        assert!(read(&v).is_err());
    }
    let mut v = sample();
    v["days"].as_array_mut().unwrap().pop();
    assert!(read(&v).is_err());
    let mut v = sample();
    v["days"][1] = v["days"][0].clone();
    assert!(read(&v).is_err());
    let v = sample();
    assert!(decode(
        PublicCity::Shenzhen,
        DisplayDays::Seven,
        T + 86400,
        v.to_string().as_bytes()
    )
    .is_err());
}
#[test]
fn duplicates_extra_sections_trailing_oversize_rejected() {
    let raw = sample().to_string();
    let dup = raw.replacen(
        r#""latitude":22.55"#,
        r#""latitude":39.91,"latitude":22.55"#,
        1,
    );
    let dup2 = raw.replacen(r#""precip":0"#, r#""precip":1,"precip":0"#, 1);
    for dup in [dup, dup2] {
        assert_ne!(dup, raw);
        assert!(decode(PublicCity::Shenzhen, DisplayDays::Seven, T, dup.as_bytes()).is_err());
    }
    for field in ["alerts", "currentConditions", "hours", "stations"] {
        let mut v = sample();
        v[field] = Value::Null;
        assert!(read(&v).is_err());
    }
    for s in [raw + "{}", " ".repeat(MAX_BODY + 1), String::new()] {
        assert!(decode(PublicCity::Shenzhen, DisplayDays::Seven, T, s.as_bytes()).is_err());
    }
}
