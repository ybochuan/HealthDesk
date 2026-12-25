//! Strict transient QWeather v1 candidate; NOT v7 and not an active source.
//! DedicatedHost syntax does not confirm account ownership, licensing, or allow HTTP.
//! New v1 metadata.tag is an opaque revision, not publication time. A frozen native
//! request is the authority for the city: these APIs do not echo coordinates.
use super::{
    model::{self, Basis, Condition, Current, Day, Hour, Values, WeatherError},
    open_meteo::PublicCity,
    qweather_wire::{self, DedicatedHost, MAX_JSON_BYTES},
};
use chrono::DateTime;
use serde::{de::IgnoredAny, Deserialize};
use std::collections::BTreeSet;
type W<T> = Result<T, WeatherError>;
pub(crate) const SOURCE_URL: &str = "https://www.qweather.com/";
pub(crate) const ATTRIBUTION_URL: &str = "https://dev.qweather.com/en/docs/terms/attribution/";
pub(crate) const WEATHER_DOCS: &str = "https://dev.qweather.com/en/docs/api/weather/";
pub(crate) const AQI_DOCS: &str = "https://dev.qweather.com/en/docs/api/air-quality/aqi-list/";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Product {
    Current,
    Hourly24,
    Daily7,
    AirCurrent,
}
pub(crate) struct Plan<'a> {
    host: &'a DedicatedHost,
    city: PublicCity,
    product: Product,
}
impl<'a> Plan<'a> {
    pub(crate) fn candidate(host: &'a DedicatedHost, city: PublicCity, product: Product) -> Self {
        Self {
            host,
            city,
            product,
        }
    }
    pub(crate) fn method(&self) -> &'static str {
        "GET"
    }
    pub(crate) fn origin(&self) -> String {
        format!("https://{}", self.host.as_str())
    }
    pub(crate) fn path(&self) -> String {
        let (a, b) = self.city.rounded_hundredths();
        let coords = format!("{}.{:02}/{}.{:02}", a / 100, a % 100, b / 100, b % 100);
        match self.product {
            Product::Current => format!("/weather/v1/current/{coords}?localTime=false"),
            Product::Hourly24 => format!("/weather/v1/hourly/{coords}?hours=24&localTime=false"),
            Product::Daily7 => format!("/weather/v1/daily/{coords}?days=7&localTime=false"),
            Product::AirCurrent => format!("/airquality/v1/current/{coords}"),
        }
    }
    /// Explicit known encoding only, no auto sniff, multiple members or unlimited expansion.
    pub(crate) fn decode(&self, body: &[u8], gzip: bool, received: i64) -> W<Transient> {
        let bytes = if gzip {
            Some(qweather_wire::decompress_gzip(body)?)
        } else {
            None
        };
        decode(
            self.city,
            self.product,
            bytes.as_deref().unwrap_or(body),
            received,
        )
    }
}
pub(crate) struct Transient {
    pub(crate) city: PublicCity,
    pub(crate) received_at: i64,
    pub(crate) source_tag: String,
    pub(crate) attributions: Vec<String>,
    pub(crate) data: Data,
}
impl Transient {
    pub(crate) fn issued_at(&self) -> Option<i64> {
        None
    }
}
pub(crate) enum Data {
    Current {
        valid_at: i64,
        estimate: Current,
    },
    Hourly(Vec<Hour>),
    Daily(Vec<Day>),
    // No raw health advice, station identifier, issuance or sampling time in v1 air response.
    Air {
        cn_index: Option<f64>,
        cn_1h_index: Option<f64>,
        pm25_ug_m3: Option<f64>,
        pm10_ug_m3: Option<f64>,
    },
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Meta {
    tag: String,
    attributions: Vec<String>,
}
impl Meta {
    fn checked(self) -> W<Self> {
        model::valid(
            model::token(&self.tag, 128)
                && !self.attributions.is_empty()
                && self.attributions.len() <= 32
                && self.attributions.iter().all(|s| model::text(s, 1024)),
        )?;
        Ok(self)
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ValueUnit {
    value: Option<f64>,
    unit: String,
}
fn measure(v: Option<ValueUnit>, unit: &str, lo: f64, hi: f64) -> W<Option<f64>> {
    let Some(v) = v else { return Ok(None) };
    model::valid(
        v.unit == unit
            && v.value
                .is_none_or(|n| n.is_finite() && (lo..=hi).contains(&n)),
    )?;
    Ok(v.value)
}
fn ratio(v: Option<f64>) -> W<Option<f64>> {
    model::valid(v.is_none_or(|v| (0.0..=1.0).contains(&v)))?;
    Ok(v.map(|v| 100. * v))
}
fn utc(s: &str) -> W<i64> {
    // Request explicit UTC; docs examples omit seconds. Never accept naive/local offsets.
    let b = s.as_bytes();
    model::valid(matches!(b.len(), 17 | 20) && b.last() == Some(&b'Z') && b.is_ascii())?;
    let full = if b.len() == 17 {
        format!("{}:00Z", &s[..16])
    } else {
        s.to_owned()
    };
    let t = DateTime::parse_from_rfc3339(&full).map_err(|_| WeatherError::Invalid)?;
    model::valid(t.timestamp_subsec_nanos() == 0 && model::supported(t.timestamp()))?;
    Ok(t.timestamp())
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCondition {
    text: String,
    code: String,
}
fn condition(v: Option<RawCondition>) -> W<Option<Condition>> {
    let Some(v) = v else { return Ok(None) };
    model::valid(model::text(&v.text, 128) && model::token(&v.code, 16))?;
    Ok(match v.code.as_str() {
        "100" | "150" => Some(Condition::Clear),
        "101" | "102" | "103" | "151" | "152" | "153" => Some(Condition::PartlyCloudy),
        "104" => Some(Condition::Overcast),
        "300" | "301" | "305" | "306" | "307" | "308" | "309" | "310" | "311" | "312" | "314"
        | "315" | "316" | "317" | "318" | "350" | "351" => Some(Condition::Rain),
        "302" | "303" | "304" => Some(Condition::Thunderstorm),
        "400" | "401" | "402" | "403" | "408" | "409" | "410" => Some(Condition::Snow),
        "404" | "405" => Some(Condition::Sleet),
        "501" => Some(Condition::Fog),
        "503" | "504" | "507" | "508" => Some(Condition::BlowingDust),
        _ => None,
    })
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Wind {
    direction: Option<IgnoredAny>,
    speed: Option<ValueUnit>,
    scale: Option<IgnoredAny>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Precip {
    amount: Option<ValueUnit>,
    intensity: Option<IgnoredAny>,
    probability: Option<IgnoredAny>,
    #[serde(rename = "type")]
    kind: Option<IgnoredAny>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CurrentWire {
    metadata: Meta,
    valid_time: String,
    condition: Option<RawCondition>,
    temperature: Option<ValueUnit>,
    feels_like: Option<ValueUnit>,
    humidity: Option<f64>,
    wind: Option<Wind>,
    precipitation: Option<Precip>,
    uv_index: Option<f64>,
    wind_gust: Option<IgnoredAny>,
    pressure: Option<IgnoredAny>,
    visibility: Option<IgnoredAny>,
    dew_point: Option<IgnoredAny>,
    cloud_cover: Option<IgnoredAny>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct HourWire {
    forecast_time: String,
    condition: Option<RawCondition>,
    temperature: Option<ValueUnit>,
    feels_like: Option<ValueUnit>,
    humidity: Option<f64>,
    wind: Option<Wind>,
    precipitation: Option<Precip>,
    uv_index: Option<f64>,
    wind_gust: Option<IgnoredAny>,
    pressure: Option<IgnoredAny>,
    visibility: Option<IgnoredAny>,
    dew_point: Option<IgnoredAny>,
    cloud_cover: Option<IgnoredAny>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Hourly {
    metadata: Meta,
    hours: Vec<HourWire>,
}
fn values(
    c: Option<RawCondition>,
    temp: Option<ValueUnit>,
    feel: Option<ValueUnit>,
    humidity: Option<f64>,
    wind: Option<Wind>,
    p: Option<Precip>,
    uv: Option<f64>,
) -> W<Values> {
    model::valid(uv.is_none_or(|n| (0.0..=15.0).contains(&n)))?;
    let p = p.and_then(|x| x.amount);
    let wind = wind.and_then(|x| x.speed);
    Ok(Values {
        condition: condition(c)?,
        temperature_c: measure(temp, "°C", -150., 150.)?,
        feels_like_c: measure(feel, "°C", -150., 150.)?,
        humidity_pct: ratio(humidity)?,
        wind_m_s: measure(wind, "m/s", 0., 200.)?,
        precipitation_mm: measure(p, "mm", 0., 10000.)?,
        uv_index: uv,
    })
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct DayWire {
    forecast_start_time: String,
    forecast_end_time: String,
    temperature_max: Option<ValueUnit>,
    temperature_min: Option<ValueUnit>,
    astro: Option<IgnoredAny>,
    temperature_avg: Option<IgnoredAny>,
    uv_index_max: Option<IgnoredAny>,
    daytime: Option<IgnoredAny>,
    nighttime: Option<IgnoredAny>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Daily {
    metadata: Meta,
    days: Vec<DayWire>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Index {
    code: String,
    aqi: Option<f64>,
    name: Option<IgnoredAny>,
    aqi_display: Option<IgnoredAny>,
    level: Option<IgnoredAny>,
    category: Option<IgnoredAny>,
    color: Option<IgnoredAny>,
    primary_pollutant: Option<IgnoredAny>,
    health: Option<IgnoredAny>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Pollutant {
    code: String,
    concentration: Option<ValueUnit>,
    name: Option<IgnoredAny>,
    full_name: Option<IgnoredAny>,
    sub_indexes: Option<IgnoredAny>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AirWire {
    metadata: Meta,
    indexes: Vec<Index>,
    pollutants: Vec<Pollutant>,
    stations: Option<IgnoredAny>,
}
fn parse<T: serde::de::DeserializeOwned>(b: &[u8]) -> W<T> {
    serde_json::from_slice(b).map_err(|_| WeatherError::Invalid)
}
fn decode(city: PublicCity, product: Product, b: &[u8], received_at: i64) -> W<Transient> {
    model::valid(model::supported(received_at) && !b.is_empty() && b.len() <= MAX_JSON_BYTES)?;
    let (metadata, data) = match product {
        Product::Current => {
            let w: CurrentWire = parse(b)?;
            let at = utc(&w.valid_time)?;
            model::valid(at <= received_at && received_at - at < 1800)?;
            (
                w.metadata,
                Data::Current {
                    valid_at: at,
                    estimate: Current {
                        basis: Basis::ModelEstimate,
                        values: values(
                            w.condition,
                            w.temperature,
                            w.feels_like,
                            w.humidity,
                            w.wind,
                            w.precipitation,
                            w.uv_index,
                        )?,
                    },
                },
            )
        }
        Product::Hourly24 => {
            let w: Hourly = parse(b)?;
            model::valid((1..=24).contains(&w.hours.len()))?;
            let mut rows = Vec::with_capacity(w.hours.len());
            let floor = received_at - received_at.rem_euclid(3600);
            let first = utc(&w.hours[0].forecast_time)?;
            model::valid(first == floor || first == floor + 3600)?;
            for (i, h) in w.hours.into_iter().enumerate() {
                let at = utc(&h.forecast_time)?;
                model::valid(at == first + i as i64 * 3600)?;
                rows.push(Hour {
                    at,
                    values: values(
                        h.condition,
                        h.temperature,
                        h.feels_like,
                        h.humidity,
                        h.wind,
                        h.precipitation,
                        h.uv_index,
                    )?,
                });
            }
            (w.metadata, Data::Hourly(rows))
        }
        Product::Daily7 => {
            let w: Daily = parse(b)?;
            model::valid((1..=7).contains(&w.days.len()))?;
            let mut rows = Vec::with_capacity(w.days.len());
            let today = received_at - (received_at + 28800).rem_euclid(86400);
            for (i, d) in w.days.into_iter().enumerate() {
                let from = utc(&d.forecast_start_time)?;
                let until = utc(&d.forecast_end_time)?;
                model::valid(from == today + i as i64 * 86400 && until == from + 86400)?;
                let min = measure(d.temperature_min, "°C", -150., 150.)?;
                let max = measure(d.temperature_max, "°C", -150., 150.)?;
                model::valid(!matches!((min,max),(Some(a),Some(b))if a>b))?;
                // Day/night amounts have 07:00→next-day 07:00 scope, not local calendar-day scope.
                rows.push(Day {
                    local_day: DateTime::from_timestamp(from + 28800, 0)
                        .ok_or(WeatherError::Invalid)?
                        .date_naive()
                        .to_string(),
                    min_c: min,
                    max_c: max,
                    precipitation_mm: None,
                });
            }
            (w.metadata, Data::Daily(rows))
        }
        Product::AirCurrent => {
            let w: AirWire = parse(b)?;
            model::valid(w.indexes.len() <= 2 && w.pollutants.len() <= 8)?;
            let (mut cn, mut cn1, mut pm25, mut pm10) = (None, None, None, None);
            let mut seen = BTreeSet::new();
            for i in w.indexes {
                model::valid(
                    seen.insert(i.code.clone())
                        && i.aqi
                            .is_none_or(|a| (0.0..=500.).contains(&a) && a.fract() == 0.0),
                )?;
                match i.code.as_str() {
                    "cn-mee" => cn = i.aqi,
                    "cn-mee-1h" => cn1 = i.aqi,
                    _ => return Err(WeatherError::Invalid),
                }
            }
            seen.clear();
            for p in w.pollutants {
                model::valid(seen.insert(p.code.clone()))?;
                match p.code.as_str() {
                    "pm2p5" => pm25 = measure(p.concentration, "μg/m3", 0., 1_000_000.)?,
                    "pm10" => pm10 = measure(p.concentration, "μg/m3", 0., 1_000_000.)?,
                    "co" | "no" | "no2" | "so2" | "o3" | "nmhc" => {}
                    _ => return Err(WeatherError::Invalid),
                }
            }
            (
                w.metadata,
                Data::Air {
                    cn_index: cn,
                    cn_1h_index: cn1,
                    pm25_ug_m3: pm25,
                    pm10_ug_m3: pm10,
                },
            )
        }
    };
    let meta = metadata.checked()?;
    Ok(Transient {
        city,
        received_at,
        source_tag: meta.tag,
        attributions: meta.attributions,
        data,
    })
}
#[cfg(test)]
mod tests;
