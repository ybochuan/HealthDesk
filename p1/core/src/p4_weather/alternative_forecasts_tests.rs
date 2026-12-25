use super::*;
use chrono::{DateTime, Utc};
use serde_json::{json, Value};
const NOW: i64 = 1798164000; // 2026-12-25 02:00 UTC, 10:00 Asia/Shanghai
fn met_time(t: i64) -> String {
    DateTime::<Utc>::from_timestamp(t, 0)
        .unwrap()
        .format("%Y-%m-%dT%H:%M:%SZ")
        .to_string()
}
fn local_time(t: i64) -> String {
    DateTime::<Utc>::from_timestamp(t + 28800, 0)
        .unwrap()
        .format("%Y-%m-%d %H:%M")
        .to_string()
}
fn met_row(t: i64, next: Option<u8>) -> Value {
    let mut data = json!({"instant":{"details":{"air_temperature":0.0,"relative_humidity":70.0,"wind_speed":3.0,"apparent_air_temperature":null,"air_pressure_at_sea_level":1000}}});
    if let Some(h) = next {
        data[format!("next_{h}_hours")] =
            json!({"summary":{"symbol_code":"rain"},"details":{"precipitation_amount":0.0}});
    }
    json!({"time":met_time(t),"data":data})
}
fn met_fixture() -> Value {
    json!({"type":"Feature","geometry":{"type":"Point","coordinates":[114.07,22.55,3]},
 "properties":{"meta":{"updated_at":met_time(NOW-1800),"units":{"air_temperature":"celsius","relative_humidity":"%","wind_speed":"m/s","apparent_air_temperature":"celsius","precipitation_amount":"mm","air_pressure_at_sea_level":"hPa"}},
 "timeseries":[met_row(NOW,Some(1)),met_row(NOW+3600,Some(6)),met_row(NOW+7*3600,None)]}})
}
fn weather_hour(t: i64) -> Value {
    json!({"time_epoch":t,"time":local_time(t),"temp_c":0.0,"humidity":70.0,"wind_kph":36.0,"feelslike_c":null,"precip_mm":0.0,"condition":{"code":1000,"text":"synthetic not a real condition","icon":"//external.invalid/icon.png"}})
}
fn weather_fixture() -> Value {
    json!({"location":{"name":"synthetic","lat":22.55,"lon":114.07,"tz_id":"Asia/Shanghai","localtime_epoch":NOW,"localtime":local_time(NOW)},
 "current":{"last_updated_epoch":NOW-900,"last_updated":local_time(NOW-900),"temp_c":0.0,"humidity":80,"wind_kph":3.6,"feelslike_c":null,"condition":{"code":1003,"text":"synthetic"}},
 "forecast":{"forecastday":[{"date":"2026-12-25","date_epoch":NOW-7200,"day":{"mintemp_c":null,"maxtemp_c":8.0,"totalprecip_mm":0.0},"hour":[weather_hour(NOW),weather_hour(NOW+7200)],"astro":{} }]}})
}
fn parse_met(v: &Value) -> Result<MetForecast, WeatherError> {
    decode_met(PublicCity::Shenzhen, &serde_json::to_vec(v).unwrap(), NOW)
}
fn parse_weather(v: &Value) -> Result<WeatherApiForecast, WeatherError> {
    decode_weatherapi(PublicCity::Shenzhen, &serde_json::to_vec(v).unwrap(), NOW)
}

#[test]
fn request_grammar_only_uses_public_reference_points() {
    assert_eq!(
        met_public_path(PublicCity::Shenzhen),
        "/weatherapi/locationforecast/2.0/compact?lat=22.55&lon=114.07"
    );
    assert_eq!(
        met_public_path(PublicCity::Beijing),
        "/weatherapi/locationforecast/2.0/compact?lat=39.91&lon=116.40"
    );
    let (o, p, q) = weatherapi_public_descriptor(PublicCity::Beijing);
    assert_eq!(o, "https://api.weatherapi.com");
    assert_eq!(p, "/v1/forecast.json");
    assert_eq!(q, "q=39.91,116.40&days=3&aqi=no&alerts=no");
    assert!(!q.contains("key"));
}
#[test]
fn met_valid_variable_cadence_and_periods_never_fake_hourly_or_observed() {
    let x = parse_met(&met_fixture()).unwrap();
    assert_eq!(x.city, PublicCity::Shenzhen);
    assert_eq!(x.updated_at, NOW - 1800);
    assert_eq!(x.received_at, NOW);
    assert_eq!(x.steps.len(), 3);
    assert_eq!(x.steps[0].instant.temp_c, Some(0.));
    assert_eq!(x.steps[0].instant.feels_like_c, None);
    assert_eq!(x.steps[0].periods[0].hours, 1);
    assert_eq!(x.steps[0].periods[0].precip_mm, Some(0.));
    assert_eq!(x.steps[1].periods[0].hours, 6);
    assert_eq!(x.steps[2].instant.at, NOW + 7 * 3600);
    assert!(x.steps[2].periods.is_empty());
}
#[test]
fn met_rejects_wrong_location_units_reversed_and_impossible_periods() {
    let m = met_fixture();
    for (pointer, bad) in [
        ("/type", json!("FeatureCollection")),
        ("/geometry/coordinates", json!([116.4, 39.91, 0])),
        ("/properties/meta/units/wind_speed", json!("km/h")),
        ("/properties/meta/updated_at", json!(met_time(NOW + 1))),
        ("/properties/timeseries/1/time", json!(met_time(NOW))),
        (
            "/properties/timeseries/2/time",
            json!(met_time(NOW + 10 * 86400)),
        ),
        (
            "/properties/timeseries/0/data/instant/details/relative_humidity",
            json!(101),
        ),
    ] {
        let mut v = m.clone();
        *v.pointer_mut(pointer).unwrap() = bad;
        assert!(parse_met(&v).is_err(), "{pointer}");
    }
    let mut wrong = m.clone();
    wrong["properties"]["timeseries"][1] = met_row(NOW + 3600, Some(1));
    assert!(parse_met(&wrong).is_err());
    let mut wrong = m.clone();
    wrong["properties"]["timeseries"][2] = met_row(NOW + 7 * 3600, Some(6));
    assert!(parse_met(&wrong).is_err());
}
#[test]
fn met_missing_and_unknown_values_are_not_zero_or_clear() {
    let mut v = met_fixture();
    v["properties"]["timeseries"][0]["data"]["instant"]["details"]
        .as_object_mut()
        .unwrap()
        .remove("air_temperature");
    v["properties"]["timeseries"][0]["data"]["next_1_hours"]["details"]["precipitation_amount"] =
        Value::Null;
    v["properties"]["timeseries"][0]["data"]["next_1_hours"]["summary"]["symbol_code"] =
        json!("new_symbol");
    let x = parse_met(&v).unwrap();
    assert_eq!(x.steps[0].instant.temp_c, None);
    assert_eq!(x.steps[0].periods[0].precip_mm, None);
    assert_eq!(x.steps[0].periods[0].symbol.as_deref(), Some("new_symbol"));
}
#[test]
fn weatherapi_keeps_short_local_days_and_gap_with_no_issuance() {
    let x = parse_weather(&weather_fixture()).unwrap();
    assert_eq!(x.city, PublicCity::Shenzhen);
    assert_eq!(x.received_at, NOW);
    assert_eq!(x.current_updated_at, NOW - 900);
    assert_eq!(x.forecast_issued_at(), None);
    assert_eq!(x.current.temp_c, Some(0.));
    assert_eq!(x.current.wind_m_s, Some(1.));
    assert_eq!(x.current_code, Some(1003));
    assert_eq!(x.days.len(), 1);
    assert_eq!(x.days[0].local_date, "2026-12-25");
    assert_eq!(x.days[0].min_c, None);
    assert_eq!(x.days[0].precip_mm, Some(0.));
    assert_eq!(x.days[0].hours.len(), 2);
    assert_eq!(x.days[0].hours[1].instant.at, NOW + 7200);
    assert_eq!(x.days[0].hours[0].instant.wind_m_s, Some(10.));
}
#[test]
fn weatherapi_rejects_zone_location_times_range_and_over_plan() {
    let m = weather_fixture();
    for (pointer, bad) in [
        ("/location/tz_id", json!("UTC")),
        ("/location/lat", json!(39.91)),
        ("/location/localtime_epoch", json!(NOW + 3600)),
        ("/current/last_updated", json!("2026-12-25 10:15")),
        ("/forecast/forecastday/0/date", json!("2026-12-28")),
        ("/forecast/forecastday/0/date_epoch", json!(NOW)),
        ("/forecast/forecastday/0/day/mintemp_c", json!(100)),
        (
            "/forecast/forecastday/0/hour/0/time",
            json!("2026-12-25 11:00"),
        ),
        ("/forecast/forecastday/0/hour/1/time_epoch", json!(NOW)),
        ("/forecast/forecastday/0/hour/0/humidity", json!(110)),
    ] {
        let mut v = m.clone();
        *v.pointer_mut(pointer).unwrap() = bad;
        assert!(parse_weather(&v).is_err(), "{pointer}");
    }
    let mut v = m.clone();
    let day = v["forecast"]["forecastday"][0].clone();
    v["forecast"]["forecastday"] = json!([day.clone(), day.clone(), day.clone(), day]);
    assert!(parse_weather(&v).is_err());
}
#[test]
fn bounded_body_and_duplicate_selected_fields_refused() {
    let too_large = vec![b' '; MAX_BODY + 1];
    assert!(decode_met(PublicCity::Shenzhen, &too_large, NOW).is_err());
    assert!(decode_weatherapi(PublicCity::Shenzhen, &too_large, NOW).is_err());
    let met = serde_json::to_string(&met_fixture()).unwrap().replace(
        "\"wind_speed\":\"m/s\"",
        "\"wind_speed\":\"km/h\",\"wind_speed\":\"m/s\"",
    );
    assert!(decode_met(PublicCity::Shenzhen, met.as_bytes(), NOW).is_err());
    let w = serde_json::to_string(&weather_fixture())
        .unwrap()
        .replace("\"temp_c\":0.0", "\"temp_c\":300.0,\"temp_c\":0.0");
    assert!(decode_weatherapi(PublicCity::Shenzhen, w.as_bytes(), NOW).is_err());
}

#[test]
fn weatherapi_retains_resolved_point_as_public_provider_context_and_whole_hour_gap() {
    let mut v = weather_fixture();
    v["location"]["lat"] = json!(22.60);
    v["location"]["lon"] = json!(114.03);
    v["forecast"]["forecastday"][0]
        .as_object_mut()
        .unwrap()
        .remove("hour");
    let x = parse_weather(&v).unwrap();
    assert_eq!(x.city, PublicCity::Shenzhen);
    assert_eq!(x.resolved_point(), (22.60, 114.03));
    assert!(x.days[0].hours.is_empty());
    assert_eq!(
        x.current_basis(),
        WeatherCurrentBasis::StationOrModelUnspecified
    );
}

#[test]
fn weatherapi_accepts_documented_single_digit_local_hour_only_when_epoch_matches() {
    // Provider examples use both 6:30 and 06:30. The exact numeric epoch and
    // selected city zone remain the authority, not arbitrary text parsing.
    let received = NOW - 4 * 3600 + 30 * 60; // 06:30 Asia/Shanghai
    let mut v = weather_fixture();
    v["location"]["localtime_epoch"] = json!(received);
    v["location"]["localtime"] = json!("2026-12-25 6:30");
    v["current"]["last_updated_epoch"] = json!(received - 900);
    v["current"]["last_updated"] = json!("2026-12-25 6:15");
    v["forecast"]["forecastday"][0]["hour"] = json!([weather_hour(received - 1800)]);
    v["forecast"]["forecastday"][0]["hour"][0]["time"] = json!("2026-12-25 6:00");
    let decode = |doc: &Value| {
        decode_weatherapi(PublicCity::Shenzhen, &serde_json::to_vec(doc).unwrap(), received)
    };
    assert!(decode(&v).is_ok());
    for malformed in [
        "2026-12-25 7:30",
        "2026-12-25 006:30",
        "2026-12-25 6:3",
        "2026-12-25 6:30Z",
        "2026-12-25  6:30",
    ] {
        let mut wrong = v.clone();
        wrong["location"]["localtime"] = json!(malformed);
        assert!(decode(&wrong).is_err(), "{malformed}");
    }
}

#[test]
fn weatherapi_receipt_expiry_and_independent_current_source_age_are_truthful() {
    for age in [0, 900, 1799, 1800, 86400] {
        let mut v = weather_fixture();
        v["current"]["last_updated_epoch"] = json!(NOW - age);
        v["current"]["last_updated"] = json!(local_time(NOW - age));
        let x = parse_weather(&v).unwrap();
        let expected = if age < 1800 {
            (NOW + 900).min(NOW - age + 1800)
        } else {
            NOW + 900
        };
        assert_eq!(x.expires_at(), expected);
        assert!(x.display_at(NOW).is_some());
        assert_eq!(x.days.len(), 1);
        assert_eq!(x.current_display_at(NOW).is_some(), age < 1800);
        assert!(x.display_at(NOW - 1).is_none());
        assert!(x.current_display_at(NOW - 1).is_none());
        assert!(x.display_at(expected - 1).is_some());
        assert!(x.display_at(expected).is_none());
        assert!(x.current_display_at(expected).is_none());
        // This is a provider update time, never a forecast issuance or a ground measurement.
        assert_eq!(x.current_updated_at, NOW - age);
        assert_eq!(x.forecast_issued_at(), None);
    }
}

#[test]
fn weatherapi_fixed_city_three_day_receipt_expires_at_local_midnight() {
    let midnight = NOW - (NOW + 28800).rem_euclid(86400);
    let received = midnight + 86400 - 30;
    let mut v = weather_fixture();
    v["location"]["localtime_epoch"] = json!(received);
    v["location"]["localtime"] = json!(local_time(received));
    v["current"]["last_updated_epoch"] = json!(received - 900);
    v["current"]["last_updated"] = json!(local_time(received - 900));
    let x = decode_weatherapi(PublicCity::Shenzhen, &serde_json::to_vec(&v).unwrap(), received)
        .unwrap();
    assert_eq!(x.expires_at(), midnight + 86400);
    assert!(x.display_at(received + 29).is_some());
    assert!(x.display_at(received + 30).is_none());
    assert_eq!(x.days[0].local_date, "2026-12-25");
    assert_eq!(x.days[0].hours.len(), 2); // source rows retained; no interpolated hours
}
