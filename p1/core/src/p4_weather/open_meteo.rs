//! Open-Meteo forecast candidate, bounded typed extraction only; no UI/IPC, HTTP or storage.
//! https://open-meteo.com/en/docs — current conditions are based on 15-minute model data.
//! Valid times, generation duration, and local reception time are *not* forecast issuance.
use super::model::{self, Basis, Condition, Current, Day, Hour, Values, WeatherError};
use chrono::DateTime;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

const LIMIT: usize = 128 * 1024;
const LOCAL_OFFSET: i64 = 8 * 3600;
const ZONE: &str = "Asia/Shanghai";
// Rounded public gazetteer reference points, not device coordinates, residences or live location.
// GeoNames: https://www.geonames.org/1795565 and https://www.geonames.org/1816670 (CC BY).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PublicCity {
    Shenzhen,
    Beijing,
}
impl PublicCity {
    pub(crate) fn rounded_hundredths(self) -> (u16, u16) {
        match self {
            Self::Shenzhen => (2255, 11407),
            Self::Beijing => (3991, 11640),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ForecastProduct {
    Current,
    Hourly24,
    Daily7,
}
pub(crate) struct TransientForecast {
    pub(crate) city: PublicCity,
    pub(crate) received_at: i64,
    pub(crate) data: ForecastData,
}
impl TransientForecast {
    pub(crate) fn issued_at(&self) -> Option<i64> {
        None
    }
    pub(crate) const SOURCE_URL: &'static str = "https://open-meteo.com/";
    pub(crate) const LICENCE_URL: &'static str = "https://creativecommons.org/licenses/by/4.0/";
    pub(crate) const TERMS_URL: &'static str = "https://open-meteo.com/en/terms";
    pub(crate) fn attribution(&self) -> &'static str {
        "Weather data: Open-Meteo (CC BY 4.0); city locations: GeoNames (rounded, CC BY)."
    }
}
/// Intentionally not a serializable/cached Snapshot. AQI/official alerts are not forecast fields.
pub(crate) enum ForecastData {
    Current { valid_at: i64, estimate: Current },
    Hourly(Vec<Hour>),
    Daily(Vec<Day>),
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Header {
    latitude: f64,
    longitude: f64,
    timezone: String,
    utc_offset_seconds: i64,
    generationtime_ms: f64,
    elevation: Option<f64>,
    timezone_abbreviation: Option<String>,
    current: Option<RawCurrent>,
    current_units: Option<Units>,
    hourly: Option<RawHourly>,
    hourly_units: Option<Units>,
    daily: Option<RawDaily>,
    daily_units: Option<Units>,
}
// Explicit nullable keys: if a selected variable is missing the response is structurally
// incompatible, unlike a present JSON null, which legitimately records a gap.
fn nullable<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> Result<Option<T>, D::Error> {
    Option::<T>::deserialize(d)
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCurrent {
    time: i64,
    interval: u32,
    #[serde(deserialize_with = "nullable")]
    temperature_2m: Option<f64>,
    #[serde(deserialize_with = "nullable")]
    relative_humidity_2m: Option<f64>,
    #[serde(deserialize_with = "nullable")]
    wind_speed_10m: Option<f64>,
    #[serde(deserialize_with = "nullable")]
    weather_code: Option<u8>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawHourly {
    time: Vec<i64>,
    temperature_2m: Vec<Option<f64>>,
    precipitation: Vec<Option<f64>>,
    weather_code: Vec<Option<u8>>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawDaily {
    time: Vec<i64>,
    temperature_2m_min: Vec<Option<f64>>,
    temperature_2m_max: Vec<Option<f64>>,
    precipitation_sum: Vec<Option<f64>>,
}

type W<T> = Result<T, WeatherError>;
fn check(ok: bool) -> W<()> {
    model::valid(ok)
}
fn bounded(x: Option<f64>, lo: f64, hi: f64) -> bool {
    x.is_none_or(|v| v.is_finite() && (lo..=hi).contains(&v))
}
fn condition(wmo: Option<u8>) -> Option<Condition> {
    match wmo? {
        0 => Some(Condition::Clear),
        1 | 2 => Some(Condition::PartlyCloudy),
        3 => Some(Condition::Overcast),
        45 | 48 => Some(Condition::Fog),
        51 | 53 | 55 | 61 | 63 | 65 | 80 | 81 | 82 => Some(Condition::Rain),
        71 | 73 | 75 | 77 | 85 | 86 => Some(Condition::Snow),
        95 | 96 | 99 => Some(Condition::Thunderstorm),
        // Unrepresentable (e.g. freezing rain is not sleet) and future codes: unknown.
        _ => None,
    }
}
fn values(
    temp: Option<f64>,
    humidity: Option<f64>,
    wind: Option<f64>,
    precip: Option<f64>,
    wmo: Option<u8>,
) -> W<Values> {
    check(
        bounded(temp, -150., 150.)
            && bounded(humidity, 0., 100.)
            && bounded(wind, 0., 200.)
            && bounded(precip, 0., 10000.),
    )?;
    Ok(Values {
        condition: condition(wmo),
        temperature_c: temp,
        feels_like_c: None,
        humidity_pct: humidity,
        wind_m_s: wind,
        precipitation_mm: precip,
        uv_index: None,
    })
}
// A map's default deserializer silently keeps its last duplicate. In a units object
// that could relabel a value (e.g. km/h as m/s), so reject the entire response.
struct Units(BTreeMap<String, String>);
impl<'de> Deserialize<'de> for Units {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> serde::de::Visitor<'de> for V {
            type Value = Units;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("unique units object")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(self, mut a: A) -> Result<Units, A::Error> {
                let mut m = BTreeMap::new();
                while let Some((k, v)) = a.next_entry::<String, String>()? {
                    if m.len() >= 8 || k.len() > 32 || v.len() > 16 || m.insert(k, v).is_some() {
                        return Err(serde::de::Error::custom("invalid unit field"));
                    }
                }
                Ok(Units(m))
            }
        }
        d.deserialize_map(V)
    }
}
fn unit(m: Option<Units>, pairs: &[(&str, &str)]) -> W<()> {
    let Units(m) = m.ok_or(WeatherError::Invalid)?;
    check(
        m.len() == pairs.len()
            && pairs
                .iter()
                .all(|(key, u)| m.get(*key).is_some_and(|v| v == u)),
    )
}
fn sequence(times: &[i64], len: usize, first: i64, step: i64) -> W<()> {
    check(
        times.len() == len
            && times
                .iter()
                .enumerate()
                .all(|(i, &t)| model::supported(t) && t == first + i as i64 * step),
    )
}
const COMMON_UNITS: (&str, &str) = ("time", "unixtime");

/// `received_at` is supplied by the native transport after collection, never parsed from the body.
pub(crate) fn decode(
    city: PublicCity,
    product: ForecastProduct,
    body: &[u8],
    received_at: i64,
) -> W<TransientForecast> {
    check(model::supported(received_at) && !body.is_empty() && body.len() <= LIMIT)?;
    // Require a map at every object boundary (Serde structs may otherwise accept tuples).
    // This first pass also enforces that a sibling product, even null, is not accepted.
    let section = match product {
        ForecastProduct::Current => "current",
        ForecastProduct::Hourly24 => "hourly",
        ForecastProduct::Daily7 => "daily",
    };
    {
        let shape: Value = serde_json::from_slice(body).map_err(|_| WeatherError::Invalid)?;
        let root = shape.as_object().ok_or(WeatherError::Invalid)?;
        for name in ["current", "hourly", "daily"] {
            for k in [name.to_string(), format!("{name}_units")] {
                check(if name == section {
                    root.get(&k).is_some_and(Value::is_object)
                } else {
                    !root.contains_key(&k)
                })?;
            }
        }
    }
    let s: Header = serde_json::from_slice(body).map_err(|_| WeatherError::Invalid)?;
    let (lat, lon) = city.rounded_hundredths();
    // The provider returns the selected grid cell, not exactly the requested city reference point.
    check(
        (s.latitude - f64::from(lat) / 100.).abs() <= 0.5
            && (s.longitude - f64::from(lon) / 100.).abs() <= 0.5
            && s.utc_offset_seconds == LOCAL_OFFSET
            && s.timezone == ZONE
            && s.generationtime_ms.is_finite()
            && s.generationtime_ms >= 0.
            && bounded(s.elevation, -500., 9000.)
            && s.timezone_abbreviation
                .as_ref()
                .is_none_or(|a| a.len() <= 32 && !a.chars().any(char::is_control)),
    )?;
    let hour = received_at - received_at.rem_euclid(3600);
    let day = received_at - (received_at + LOCAL_OFFSET).rem_euclid(86400);
    // The API uses its offset at request time even across a DST boundary. Our two
    // candidate city records are deliberately fixed-offset; if a future tzdb revision
    // changes them, fail closed rather than labelling a UTC day as a local day.
    let (_, zone_data) = jiff_tzdb::get(ZONE).ok_or(WeatherError::Invalid)?;
    let zone = tz::TimeZone::from_tz_data(zone_data).map_err(|_| WeatherError::Invalid)?;
    let horizon = match product {
        ForecastProduct::Current => 0,
        ForecastProduct::Hourly24 => 1,
        ForecastProduct::Daily7 => 7,
    };
    for i in 0..=horizon {
        check(
            i64::from(
                zone.find_local_time_type(day + i * 86400)
                    .map_err(|_| WeatherError::Invalid)?
                    .ut_offset(),
            ) == LOCAL_OFFSET,
        )?;
    }
    let data = match product {
        ForecastProduct::Current => {
            unit(
                s.current_units,
                &[
                    COMMON_UNITS,
                    ("interval", "seconds"),
                    ("temperature_2m", "°C"),
                    ("relative_humidity_2m", "%"),
                    ("wind_speed_10m", "m/s"),
                    ("weather_code", "wmo code"),
                ],
            )?;
            let c = s.current.ok_or(WeatherError::Invalid)?;
            check(
                model::supported(c.time)
                    && c.interval == 900
                    && c.time.rem_euclid(900) == 0
                    && c.time <= received_at
                    && received_at - c.time < i64::from(c.interval),
            )?;
            ForecastData::Current {
                valid_at: c.time,
                estimate: Current {
                    basis: Basis::ModelEstimate,
                    values: values(
                        c.temperature_2m,
                        c.relative_humidity_2m,
                        c.wind_speed_10m,
                        None,
                        c.weather_code,
                    )?,
                },
            }
        }
        ForecastProduct::Hourly24 => {
            unit(
                s.hourly_units,
                &[
                    COMMON_UNITS,
                    ("temperature_2m", "°C"),
                    ("precipitation", "mm"),
                    ("weather_code", "wmo code"),
                ],
            )?;
            let h = s.hourly.ok_or(WeatherError::Invalid)?;
            sequence(&h.time, 24, hour, 3600)?;
            check(
                [
                    h.temperature_2m.len(),
                    h.precipitation.len(),
                    h.weather_code.len(),
                ] == [24; 3],
            )?;
            let mut hours = Vec::with_capacity(24);
            for (i, at) in h.time.into_iter().enumerate() {
                hours.push(Hour {
                    at,
                    values: values(
                        h.temperature_2m[i],
                        None,
                        None,
                        h.precipitation[i],
                        h.weather_code[i],
                    )?,
                });
            }
            ForecastData::Hourly(hours)
        }
        ForecastProduct::Daily7 => {
            unit(
                s.daily_units,
                &[
                    COMMON_UNITS,
                    ("temperature_2m_min", "°C"),
                    ("temperature_2m_max", "°C"),
                    ("precipitation_sum", "mm"),
                ],
            )?;
            let d = s.daily.ok_or(WeatherError::Invalid)?;
            sequence(&d.time, 7, day, 86400)?;
            check(
                [
                    d.temperature_2m_min.len(),
                    d.temperature_2m_max.len(),
                    d.precipitation_sum.len(),
                ] == [7; 3],
            )?;
            let mut days = Vec::with_capacity(7);
            for (i, at) in d.time.into_iter().enumerate() {
                let (lo, hi, precip) = (
                    d.temperature_2m_min[i],
                    d.temperature_2m_max[i],
                    d.precipitation_sum[i],
                );
                check(
                    bounded(lo, -150., 150.)
                        && bounded(hi, -150., 150.)
                        && bounded(precip, 0., 10000.)
                        && !matches!((lo,hi),(Some(a),Some(b)) if a>b),
                )?;
                let local_day = DateTime::from_timestamp(at + LOCAL_OFFSET, 0)
                    .ok_or(WeatherError::Invalid)?
                    .date_naive()
                    .to_string();
                days.push(Day {
                    local_day,
                    min_c: lo,
                    max_c: hi,
                    precipitation_mm: precip,
                });
            }
            ForecastData::Daily(days)
        }
    };
    Ok(TransientForecast {
        city,
        received_at,
        data,
    })
}
#[cfg(any(test, all(debug_assertions, feature = "p4-forecast-smoke")))]
pub(crate) mod fixtures {
    use super::{ForecastProduct, LOCAL_OFFSET};
    use serde_json::{json, Value};
    pub(crate) fn synthetic_document(p: ForecastProduct, received: i64) -> Value {
        let hour = received - received.rem_euclid(3600);
        let day = received - (received + LOCAL_OFFSET).rem_euclid(86400);
        let mut v = json!({"latitude":22.55,"longitude":114.0625,"generationtime_ms":0.01,"utc_offset_seconds":28800,
            "timezone":"Asia/Shanghai","timezone_abbreviation":"GMT+8","elevation":9.0});
        match p {
            ForecastProduct::Current => {
                v["current_units"] = json!({"time":"unixtime","interval":"seconds","temperature_2m":"°C","relative_humidity_2m":"%","wind_speed_10m":"m/s","weather_code":"wmo code"});
                v["current"] = json!({"time":received-received.rem_euclid(900),"interval":900,"temperature_2m":null,"relative_humidity_2m":0,"wind_speed_10m":0.5,"weather_code":0});
            }
            ForecastProduct::Hourly24 => {
                v["hourly_units"] = json!({"time":"unixtime","temperature_2m":"°C","precipitation":"mm","weather_code":"wmo code"});
                v["hourly"] = json!({"time":(0..24).map(|i|hour+i*3600).collect::<Vec<_>>(),"temperature_2m":vec![Some(5.);24],"precipitation":vec![None::<f32>;24],"weather_code":vec![None::<u8>;24]});
            }
            ForecastProduct::Daily7 => {
                v["daily_units"] = json!({"time":"unixtime","temperature_2m_min":"°C","temperature_2m_max":"°C","precipitation_sum":"mm"});
                v["daily"] = json!({"time":(0..7).map(|i|day+i*86400).collect::<Vec<_>>(),"temperature_2m_min":vec![-1;7],"temperature_2m_max":vec![5;7],"precipitation_sum":vec![0;7]});
            }
        }
        v
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use serde_json::{json, Value};
    pub(crate) const T: i64 = 1798041600; // 2026-12-24 midnight in Asia/Shanghai (synthetic clock)
    pub(crate) fn doc(p: ForecastProduct) -> Value {
        super::fixtures::synthetic_document(p, T)
    }
    fn parse(p: ForecastProduct, v: &Value) -> Result<TransientForecast, WeatherError> {
        decode(
            PublicCity::Shenzhen,
            p,
            &serde_json::to_vec(v).unwrap(),
            T + 300,
        )
    }
    #[test]
    fn model_output_is_transient_attributed_and_never_observed() {
        let r = parse(ForecastProduct::Current, &doc(ForecastProduct::Current)).unwrap();
        assert_eq!(r.issued_at(), None);
        assert_eq!(r.received_at, T + 300);
        assert!(r.attribution().contains("Open-Meteo"));
        let ForecastData::Current { valid_at, estimate } = r.data else {
            panic!()
        };
        assert_eq!(valid_at, T);
        assert_eq!(estimate.basis, Basis::ModelEstimate);
        assert_eq!(estimate.values.temperature_c, None);
        assert_eq!(estimate.values.humidity_pct, Some(0.0));
    }
    #[test]
    fn contiguous_hours_days_preserve_gaps_and_zero() {
        let mut v = doc(ForecastProduct::Hourly24);
        v["hourly"]["temperature_2m"][3] = Value::Null;
        let ForecastData::Hourly(hours) = parse(ForecastProduct::Hourly24, &v).unwrap().data else {
            panic!()
        };
        assert_eq!(hours.len(), 24);
        assert_eq!(hours[3].values.temperature_c, None);
        let ForecastData::Daily(days) =
            parse(ForecastProduct::Daily7, &doc(ForecastProduct::Daily7))
                .unwrap()
                .data
        else {
            panic!()
        };
        assert_eq!(days.len(), 7);
        assert_eq!(days[0].local_day, "2026-12-24");
        assert_eq!(days[6].precipitation_mm, Some(0.0));
    }
    #[test]
    fn rejects_positional_objects_duplicates_trailing_and_oversize() {
        let v = doc(ForecastProduct::Current);
        let mut arr = v.clone();
        arr["current"] = json!([T, 900, null, 0, 0.5]);
        assert!(parse(ForecastProduct::Current, &arr).is_err());
        let s = v
            .to_string()
            .replacen("\"interval\":900", "\"interval\":900,\"interval\":900", 1);
        for bad in [s, format!("{} null", v), " ".repeat(131073)] {
            assert!(decode(
                PublicCity::Shenzhen,
                ForecastProduct::Current,
                bad.as_bytes(),
                T
            )
            .is_err());
        }
    }
    #[test]
    fn duplicate_unit_cannot_override_prior_unit_and_unknown_wmo_is_not_clear() {
        let mut v = doc(ForecastProduct::Current);
        let dup = v.to_string().replacen(
            "\"wind_speed_10m\":\"m/s\"",
            "\"wind_speed_10m\":\"km/h\",\"wind_speed_10m\":\"m/s\"",
            1,
        );
        assert!(decode(
            PublicCity::Shenzhen,
            ForecastProduct::Current,
            dup.as_bytes(),
            T
        )
        .is_err());
        v["current"]["weather_code"] = json!(66);
        let ForecastData::Current { estimate, .. } =
            parse(ForecastProduct::Current, &v).unwrap().data
        else {
            panic!()
        };
        assert_eq!(estimate.values.condition, None);
    }
    #[test]
    fn rejects_mismatched_city_time_zone_units_and_products() {
        let base = doc(ForecastProduct::Current);
        for (field, value) in [
            ("timezone", json!("UTC")),
            ("utc_offset_seconds", json!(0)),
            ("latitude", json!(39.90)),
            ("longitude", json!(1000)),
        ] {
            let mut v = base.clone();
            v[field] = value;
            assert!(parse(ForecastProduct::Current, &v).is_err());
        }
        for (field, value) in [
            ("time", json!("iso8601")),
            ("temperature_2m", json!("°F")),
            ("wind_speed_10m", json!("km/h")),
        ] {
            let mut v = base.clone();
            v["current_units"][field] = value;
            assert!(parse(ForecastProduct::Current, &v).is_err());
        }
        let mut extra = base.clone();
        extra["daily"] = doc(ForecastProduct::Daily7)["daily"].clone();
        assert!(parse(ForecastProduct::Current, &extra).is_err());
        assert!(parse(ForecastProduct::Daily7, &base).is_err());
        assert!(decode(
            PublicCity::Beijing,
            ForecastProduct::Current,
            &serde_json::to_vec(&base).unwrap(),
            T
        )
        .is_err());
    }
    #[test]
    fn rejects_stale_future_nonfinite_out_of_range_and_missing_requested_fields() {
        for (k, value) in [
            ("time", json!(T - 7200)),
            ("time", json!(T - 900)),
            ("time", json!(T + 7200)),
            ("time", json!(T + 5)),
            ("interval", json!(0)),
            ("relative_humidity_2m", json!(100.01)),
            ("wind_speed_10m", json!(-0.1)),
            ("temperature_2m", json!("unknown")),
        ] {
            let mut v = doc(ForecastProduct::Current);
            v["current"][k] = value;
            assert!(parse(ForecastProduct::Current, &v).is_err(), "{k}");
        }
        let mut v = doc(ForecastProduct::Current);
        v["current"]
            .as_object_mut()
            .unwrap()
            .remove("temperature_2m");
        assert!(parse(ForecastProduct::Current, &v).is_err());
    }
    #[test]
    fn rejects_bad_arrays_timesteps_local_boundaries_and_reversed_extrema() {
        for p in [ForecastProduct::Hourly24, ForecastProduct::Daily7] {
            let section = if p == ForecastProduct::Hourly24 {
                "hourly"
            } else {
                "daily"
            };
            for time in [T, T + 1, T + 3 * 86400] {
                let mut v = doc(p);
                v[section]["time"][1] = json!(time);
                assert!(parse(p, &v).is_err());
            }
            let mut v = doc(p);
            v[section]["time"].as_array_mut().unwrap().pop();
            assert!(parse(p, &v).is_err());
        }
        let mut v = doc(ForecastProduct::Daily7);
        v["daily"]["temperature_2m_max"][4] = json!(-10.0);
        assert!(parse(ForecastProduct::Daily7, &v).is_err());
    }
}
