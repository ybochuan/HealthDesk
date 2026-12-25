use super::*;
use serde_json::{json, Value};

const T: i64 = 1_798_167_600;
fn sample() -> Value {
    json!({"latitude":22.6,"longitude":114.1,"generationtime_ms":0.2,"elevation":12.,
        "utc_offset_seconds":28800,"timezone":"Asia/Shanghai","timezone_abbreviation":"GMT+8",
        "current_units":{"time":"unixtime","interval":"seconds","us_aqi":"USAQI","pm2_5":"μg/m³","pm10":"μg/m³","grass_pollen":"grains/m³"},
        "current":{"time":T,"interval":3600,"us_aqi":32,"pm2_5":0,"pm10":5.1,"grass_pollen":null}})
}
fn read(v: &Value) -> Result<TransientAir, WeatherError> {
    parse(
        PublicCity::Shenzhen,
        T + 180,
        &serde_json::to_vec(v).unwrap(),
    )
}
#[test]
fn only_two_public_get_paths_on_dedicated_air_origin() {
    assert_eq!(ORIGIN, "https://air-quality-api.open-meteo.com");
    for (city, coordinates) in [
        (PublicCity::Shenzhen, "latitude=22.55&longitude=114.07"),
        (PublicCity::Beijing, "latitude=39.91&longitude=116.40"),
    ] {
        assert_eq!(path(city), format!("/v1/air-quality?{coordinates}&domains=cams_global&current=us_aqi,pm2_5,pm10,grass_pollen&timezone=Asia%2FShanghai&timeformat=unixtime"));
    }
    assert!(ATTRIBUTION.contains("Copernicus") && ATTRIBUTION.contains("Open-Meteo"));
}
#[test]
fn labeled_model_estimate_and_explicit_missing_are_not_observations_or_zeros() {
    let mut v = sample();
    let r = read(&v).unwrap();
    assert_eq!(
        (r.city, r.valid_at, r.received_at),
        (PublicCity::Shenzhen, T, T + 180)
    );
    assert_eq!(r.estimate.basis, Basis::ModelEstimate);
    assert_eq!(r.estimate.index, Some(32.));
    assert_eq!(r.estimate.scale.as_deref(), Some("US-AQI"));
    assert_eq!(r.estimate.pm25_ug_m3, Some(0.));
    assert_eq!(r.estimate.pm10_ug_m3, Some(5.1));
    assert_eq!(r.estimate.grass_pollen_grains_m3, None);
    for field in ["us_aqi", "pm10", "pm2_5"] {
        v["current"][field] = Value::Null;
    }
    let air = read(&v).unwrap().estimate;
    assert!(
        air.index.is_none()
            && air.scale.is_none()
            && air.pm10_ug_m3.is_none()
            && air.pm25_ug_m3.is_none()
    );
    for field in ["us_aqi", "pm10", "pm2_5"] {
        let mut missing = v.clone();
        missing["current"].as_object_mut().unwrap().remove(field);
        assert!(read(&missing).is_err());
    }
}
#[test]
fn absent_china_pollen_never_implies_zero_and_never_admits_european_numbers() {
    let mut v = sample();
    for x in [json!(0), json!(7)] {
        v["current"]["grass_pollen"] = x;
        assert!(read(&v).is_err());
    }
    v["current"].as_object_mut().unwrap().remove("grass_pollen");
    v["current_units"]
        .as_object_mut()
        .unwrap()
        .remove("grass_pollen");
    assert!(read(&v).unwrap().estimate.grass_pollen_grains_m3.is_none());
}
#[test]
fn rejects_unit_or_scale_substitutions_and_invalid_numeric_domains() {
    for (field, wrong) in [
        ("us_aqi", "EAQI"),
        ("pm10", "mg/m³"),
        ("pm2_5", "ug/L"),
        ("grass_pollen", "μg/m³"),
        ("time", "iso8601"),
        ("interval", "minutes"),
    ] {
        let mut v = sample();
        v["current_units"][field] = json!(wrong);
        assert!(read(&v).is_err());
    }
    for (field, val) in [
        ("us_aqi", json!(-1)),
        ("pm2_5", json!(-0.01)),
        ("pm10", json!(1000001)),
        ("pm10", json!("0")),
    ] {
        let mut v = sample();
        v["current"][field] = val;
        assert!(read(&v).is_err());
    }
}
#[test]
fn hour_and_zone_and_city_must_match_frozen_request() {
    let v = sample();
    let bytes = serde_json::to_vec(&v).unwrap();
    assert!(parse(PublicCity::Beijing, T, &bytes).is_err());
    assert!(parse(PublicCity::Shenzhen, T + 3599, &bytes).is_ok());
    assert!(parse(PublicCity::Shenzhen, T + 3600, &bytes).is_err());
    assert!(parse(PublicCity::Shenzhen, T - 1, &bytes).is_err());
    for (field, val) in [
        ("timezone", json!("UTC")),
        ("utc_offset_seconds", json!(0)),
        ("longitude", json!(116.4)),
        ("latitude", json!(39.91)),
    ] {
        let mut v = sample();
        v[field] = val;
        assert!(read(&v).is_err());
    }
    for (field, val) in [
        ("time", T + 20),
        ("time", T * 1000),
        ("interval", 900),
        ("interval", 0),
    ] {
        let mut v = sample();
        v["current"][field] = json!(val);
        assert!(read(&v).is_err());
    }
}
#[test]
fn rejects_duplicates_extra_columns_oversize_or_trailing_body() {
    let source = sample().to_string();
    for (old, new) in [
        (r#""latitude":22.6"#, r#""latitude":39.91,"latitude":22.6"#),
        (r#""us_aqi":"USAQI""#, r#""us_aqi":"EAQI","us_aqi":"USAQI""#),
        (r#""pm2_5":0"#, r#""pm2_5":15,"pm2_5":0"#),
    ] {
        let dup = source.replacen(old, new, 1);
        assert_ne!(dup, source);
        assert!(parse(PublicCity::Shenzhen, T, dup.as_bytes()).is_err());
    }
    let mut v = sample();
    v["current"]["european_aqi"] = json!(17);
    assert!(read(&v).is_err());
    for s in [source + "{}", " ".repeat(BODY_LIMIT + 1), String::new()] {
        assert!(parse(PublicCity::Shenzhen, T, s.as_bytes()).is_err());
    }
}
