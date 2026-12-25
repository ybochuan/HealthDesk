//! Visual Crossing date-free Timeline candidate, as documented 2026-12-25.
//! No-key fair-use is IP-based and not a guaranteed quota. Distribution to multiple users
//! requires one application's aggregate limit (normally a licensed central proxy).
//! Attribution near the forecast is required. Raw-data redistribution and competing weather
//! APIs are disallowed. Keep direct-client owner pending; no transport, Key, history or cache.
use super::{
    model::{self, Day, WeatherError},
    open_meteo::PublicCity,
};
use chrono::DateTime;
use serde::{Deserialize, Deserializer};

pub(crate) mod record_cost;
use record_cost::ForecastAccess;
pub(crate) use record_cost::ForecastCostEvidence;

pub(crate) const ORIGIN: &str = "https://weather.visualcrossing.com";
pub(crate) const PREFIX: &str = "/VisualCrossingWebServices/rest/services";
pub(crate) const DOCS: &str =
    "https://www.visualcrossing.com/resources/documentation/weather-api/free-weather-api-no-key/";
pub(crate) const TERMS_GUIDE: &str ="https://www.visualcrossing.com/resources/documentation/what-can-i-do-with-the-visual-crossing-weather-free-plan/";
pub(crate) const LICENCE_URL: &str = "https://www.visualcrossing.com/weather-service-terms/";
pub(crate) const ATTRIBUTION: &str = "Weather data provided by Visual Crossing Weather";
pub(crate) const ATTRIBUTION_URL: &str = "https://www.visualcrossing.com/";
const MAX_BODY: usize = 32 * 1024;
const ZONE: &str = "Asia/Shanghai";
const OFFSET: i64 = 8 * 3600;

/// The API's omitted-date default is a 15-day forecast; requesting 7 explicitly by date
/// would broaden the endpoint's scope to historical data. Select locally after strict decode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DisplayDays {
    Seven,
    Fifteen,
}
impl DisplayDays {
    fn len(self) -> usize {
        match self {
            Self::Seven => 7,
            Self::Fifteen => 15,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DayBasis {
    Forecast,
    TodayCombined,
}
pub(crate) struct Reading {
    pub(crate) basis: DayBasis,
    pub(crate) day: Day,
}
pub(crate) struct TransientTimeline {
    pub(crate) city: PublicCity,
    pub(crate) received_at: i64,
    pub(crate) cost_evidence: ForecastCostEvidence,
    pub(crate) days: Vec<Reading>,
}
impl TransientTimeline {
    pub(crate) fn issued_at(&self) -> Option<i64> {
        None
    }
}
/// Fixed public gazetteer points, not device GPS/address, not user-supplied city strings,
/// and never a user-controlled query. No optional tracking/app-ID/Key.
pub(crate) fn path(city: PublicCity) -> String {
    let (lat, lon) = city.rounded_hundredths();
    format!("{PREFIX}/timeline/{}.{:02},{}.{:02}?unitGroup=metric&include=days&elements=datetime,datetimeEpoch,tempmax,tempmin,precip,source&contentType=json",lat/100,lat%100,lon/100,lon%100)
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Header {
    #[serde(default, deserialize_with = "query_cost")]
    query_cost: Option<u32>,
    latitude: f64,
    longitude: f64,
    address: Option<String>,
    resolved_address: Option<String>,
    timezone: String,
    tzoffset: f64,
    unit_group: Option<String>,
    description: Option<String>,
    days: Vec<RawDay>,
}
// An absent property is allowed only as anonymous-unreported evidence; an explicit
// null, float, string or other malformed value is never evidence of cost.
fn query_cost<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u32>, D::Error> {
    u32::deserialize(d).map(Some)
}
fn nullable<'de, D: Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    Option::<f64>::deserialize(d)
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawDay {
    datetime: String,
    #[serde(rename = "datetimeEpoch")]
    epoch: i64,
    #[serde(deserialize_with = "nullable")]
    tempmax: Option<f64>,
    #[serde(deserialize_with = "nullable")]
    tempmin: Option<f64>,
    #[serde(deserialize_with = "nullable")]
    precip: Option<f64>,
    source: String,
    tzoffset: Option<f64>,
}
fn bounded(n: Option<f64>, lo: f64, hi: f64) -> bool {
    n.is_none_or(|x| x.is_finite() && (lo..=hi).contains(&x))
}
fn label(n: &Option<String>, max: usize) -> bool {
    n.as_ref()
        .is_none_or(|x| x.len() <= max && !x.chars().any(char::is_control))
}
pub(crate) fn decode(
    city: PublicCity,
    display: DisplayDays,
    received_at: i64,
    body: &[u8],
) -> Result<TransientTimeline, WeatherError> {
    decode_for_access(city, display, received_at, body, ForecastAccess::Anonymous)
}

/// For a future native owner only, after it has independently established the
/// registered metered request identity and durable pre-debit. This pure decoder
/// neither accepts nor retrieves a Key and does not authorize dispatch.
pub(crate) fn decode_metered(
    city: PublicCity,
    display: DisplayDays,
    received_at: i64,
    body: &[u8],
) -> Result<TransientTimeline, WeatherError> {
    decode_for_access(
        city,
        display,
        received_at,
        body,
        ForecastAccess::RegisteredMetered,
    )
}

fn decode_for_access(
    city: PublicCity,
    display: DisplayDays,
    received_at: i64,
    body: &[u8],
    access: ForecastAccess,
) -> Result<TransientTimeline, WeatherError> {
    model::valid(model::supported(received_at) && !body.is_empty() && body.len() <= MAX_BODY)?;
    // Typed serde structs reject duplicate keys. Reject unsupported sections, do not grant
    // or infer current conditions, hourly vectors, raw text warnings or historical coverage.
    let h: Header = serde_json::from_slice(body).map_err(|_| WeatherError::Invalid)?;
    let cost_evidence = record_cost::validate(access, h.query_cost)?;
    let (lat, lon) = city.rounded_hundredths();
    model::valid(
        (h.latitude - f64::from(lat) / 100.).abs() <= 0.01
            && (h.longitude - f64::from(lon) / 100.).abs() <= 0.01
            && h.timezone == ZONE
            && h.tzoffset == 8.
            && h.unit_group.as_ref().is_none_or(|s| s == "metric")
            && label(&h.address, 256)
            && label(&h.resolved_address, 256)
            && label(&h.description, 1024)
            && h.days.len() == 15,
    )?;
    let day_start = received_at - (received_at + OFFSET).rem_euclid(86400);
    let mut days = Vec::with_capacity(display.len());
    for (i, row) in h.days.into_iter().enumerate() {
        let expected = day_start + i as i64 * 86400;
        let date = DateTime::from_timestamp(expected + OFFSET, 0)
            .ok_or(WeatherError::Invalid)?
            .date_naive();
        let basis = match (i, row.source.as_str()) {
            (0, "comb") => DayBasis::TodayCombined,
            (_, "fcst") => DayBasis::Forecast,
            _ => return Err(WeatherError::Invalid), // obs/histfcst/stats or unsupported source never relabelled
        };
        model::valid(
            row.epoch == expected
                && model::supported(row.epoch)
                && row.datetime == date.to_string()
                && row.tzoffset.is_none_or(|n| n == 8.)
                && bounded(row.tempmin, -150., 150.)
                && bounded(row.tempmax, -150., 150.)
                && bounded(row.precip, 0., 10000.)
                && !matches!((row.tempmin,row.tempmax),(Some(a),Some(b)) if a>b),
        )?;
        // Every returned day must pass validation, even those not displayed in 7-day mode.
        if i < display.len() {
            days.push(Reading {
                basis,
                day: Day {
                    local_day: row.datetime,
                    min_c: row.tempmin,
                    max_c: row.tempmax,
                    precipitation_mm: row.precip,
                },
            });
        }
    }
    Ok(TransientTimeline {
        city,
        received_at,
        cost_evidence,
        days,
    })
}

#[cfg(test)]
mod tests;
