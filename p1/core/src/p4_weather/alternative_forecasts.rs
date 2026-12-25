//! Independent transient MET Norway / WeatherAPI forecast wire candidates.
//! MET: https://docs.api.met.no/doc/ForecastJSON.html
//! https://api.met.no/weatherapi/locationforecast/2.0/documentation
//! https://docs.api.met.no/doc/TermsOfService.html
//! WeatherAPI: https://www.weatherapi.com/docs/forecast-api/
//! https://www.weatherapi.com/pricing and https://www.weatherapi.com/terms
//! No real requests, credentials, IPC, cache, account/member access or
//! serialization. Neither provider has an approved production retention policy.
use super::model::{supported, token, valid, WeatherError};
use super::open_meteo::PublicCity;
use chrono::{DateTime, NaiveDate, Utc};
use serde::Deserialize;

pub(crate) const MAX_BODY: usize = 256 * 1024;
const OFFSET: i64 = 8 * 3600;
const MET_ORIGIN: &str = "https://api.met.no";
const WEATHERAPI_ORIGIN: &str = "https://api.weatherapi.com";

fn decimal(n: u16) -> String {
    format!("{}.{:02}", n / 100, n % 100)
}
/// Fixed public gazetteer point only. Real MET usage still needs an accepted
/// application/version/contact User-Agent, Cache-Control/Expires and exact
/// Last-Modified conditional GET. No User-Agent or contact data fabricated here.
pub(crate) fn met_public_path(city: PublicCity) -> String {
    let (lat, lon) = city.rounded_hundredths();
    format!(
        "/weatherapi/locationforecast/2.0/compact?lat={}&lon={}",
        decimal(lat),
        decimal(lon)
    )
}
/// Public fields only, explicitly NOT a complete authenticated request. No key
/// argument, key-bearing URL, header, actual transport or paid-plan horizon.
pub(crate) fn weatherapi_public_descriptor(
    city: PublicCity,
) -> (&'static str, &'static str, String) {
    let (lat, lon) = city.rounded_hundredths();
    (
        WEATHERAPI_ORIGIN,
        "/v1/forecast.json",
        format!(
            "q={},{}&days=3&aqi=no&alerts=no",
            decimal(lat),
            decimal(lon)
        ),
    )
}
#[derive(Debug)]
pub(crate) struct ForecastPoint {
    pub(crate) at: i64,
    pub(crate) temp_c: Option<f64>,
    pub(crate) humidity_pct: Option<f64>,
    pub(crate) wind_m_s: Option<f64>,
    pub(crate) feels_like_c: Option<f64>,
}
#[derive(Debug)]
pub(crate) struct Period {
    /// Source aggregation period starting at the forecast step: 1, 6, or 12 hours.
    pub(crate) hours: u8,
    pub(crate) precip_mm: Option<f64>,
    /// Provider's own symbol, not a WMO code; unknown tokens are not clear weather.
    pub(crate) symbol: Option<String>,
}
#[derive(Debug)]
pub(crate) struct MetStep {
    pub(crate) instant: ForecastPoint,
    pub(crate) periods: Vec<Period>,
}
/// Forecast-only model values, variable cadence. No observed current, no
/// invented hourly interpolation or daily minima/maxima from coarse samples.
pub(crate) struct MetForecast {
    pub(crate) city: PublicCity,
    /// Provider metadata update time, not a station observation.
    pub(crate) updated_at: i64,
    pub(crate) received_at: i64,
    pub(crate) steps: Vec<MetStep>,
}
impl MetForecast {
    pub(crate) const ORIGIN: &'static str = MET_ORIGIN;
    pub(crate) const ATTRIBUTION: &'static str =
        "Weather forecast data: MET Norway. Public city coordinates: GeoNames (rounded).";
    pub(crate) const LICENCE_URL: &'static str = "https://creativecommons.org/licenses/by/4.0/";
    pub(crate) const TERMS_URL: &'static str = "https://docs.api.met.no/doc/TermsOfService.html";
}
#[derive(Debug)]
pub(crate) struct WeatherDay {
    /// Local date from provider, not an inferred date from device time zone.
    pub(crate) local_date: String,
    /// Source's date epoch preserved, not a forecast issuance or instant.
    pub(crate) date_epoch: i64,
    pub(crate) min_c: Option<f64>,
    pub(crate) max_c: Option<f64>,
    pub(crate) precip_mm: Option<f64>,
    pub(crate) hours: Vec<WeatherHour>,
}
#[derive(Debug)]
pub(crate) struct WeatherHour {
    pub(crate) instant: ForecastPoint,
    pub(crate) precip_mm: Option<f64>,
    pub(crate) condition_code: Option<u16>,
}
/// Source current may be nearest station or model data. Current updated time
/// is vendor's update timestamp, never a confirmed measurement or issuance.
/// Free-tier 1–3 available dates only; missing day/hour remains missing.
pub(crate) struct WeatherApiForecast {
    pub(crate) city: PublicCity,
    resolved_lat_lon: (f64, f64),
    pub(crate) received_at: i64,
    pub(crate) current_updated_at: i64,
    pub(crate) current: ForecastPoint,
    pub(crate) current_code: Option<u16>,
    pub(crate) days: Vec<WeatherDay>,
}
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum WeatherCurrentBasis {
    StationOrModelUnspecified,
}
impl WeatherApiForecast {
    /// Public reference point resolved by provider. Not a device location.
    pub(crate) fn resolved_point(&self) -> (f64, f64) {
        self.resolved_lat_lon
    }
    pub(crate) fn current_basis(&self) -> WeatherCurrentBasis {
        WeatherCurrentBasis::StationOrModelUnspecified
    }

    pub(crate) const ATTRIBUTION: &'static str =
        "Weather data: WeatherAPI.com (wind converted from km/h to m/s). Public city coordinates: GeoNames (rounded).";
    pub(crate) const TERMS_URL: &'static str = "https://www.weatherapi.com/terms";
    pub(crate) fn forecast_issued_at(&self) -> Option<i64> {
        None
    }
    /// Conservative transient presentation only. Expiry is neither a vendor issue
    /// timestamp nor a refresh/cache permission. A fresh current reading can shorten
    /// the bound; an already-stale current does not invalidate the separate forecast.
    pub(crate) fn expires_at(&self) -> i64 {
        let received = self.received_at;
        let local_end = received.saturating_add(
            86400 - received.saturating_add(OFFSET).rem_euclid(86400),
        );
        let mut end = received.saturating_add(900).min(local_end);
        if self.current_updated_at <= received
            && received.saturating_sub(self.current_updated_at) < 1800
        {
            end = end.min(self.current_updated_at.saturating_add(1800));
        }
        end
    }
    /// Owner must also check independent monotonic/lifecycle/selection revisions.
    /// Use `current_display_at` for the current fields, not the raw current snapshot.
    pub(crate) fn display_at(&self, now: i64) -> Option<&Self> {
        (supported(self.received_at)
            && supported(self.current_updated_at)
            && self.current_updated_at <= self.received_at
            && supported(now)
            && (self.received_at..self.expires_at()).contains(&now))
            .then_some(self)
    }
    /// Last-updated source time isn't an observation timestamp. An expired or
    /// stale-at-receipt current must be omitted (null), never refreshed from receipt
    /// time, forecast values, or zero. Forecast dates/hours may still be displayed.
    pub(crate) fn current_display_at(&self, now: i64) -> Option<&ForecastPoint> {
        (self.display_at(now).is_some()
            && (0..1800).contains(&now.saturating_sub(self.current_updated_at)))
            .then_some(&self.current)
    }
}
fn bounded(v: Option<f64>, lo: f64, hi: f64) -> bool {
    v.is_none_or(|n| (lo..=hi).contains(&n))
}
fn checked_point(
    at: i64,
    temp_c: Option<f64>,
    humidity_pct: Option<f64>,
    wind_m_s: Option<f64>,
    feels_like_c: Option<f64>,
) -> Result<ForecastPoint, WeatherError> {
    valid(
        supported(at)
            && bounded(temp_c, -150., 150.)
            && bounded(humidity_pct, 0., 100.)
            && bounded(wind_m_s, 0., 150.)
            && bounded(feels_like_c, -150., 150.),
    )?;
    Ok(ForecastPoint {
        at,
        temp_c,
        humidity_pct,
        wind_m_s,
        feels_like_c,
    })
}
fn point_matches(city: PublicCity, lat: f64, lon: f64, tolerance: f64) -> bool {
    let (x, y) = city.rounded_hundredths();
    lat.is_finite()
        && lon.is_finite()
        && (lat - f64::from(x) / 100.).abs() <= tolerance
        && (lon - f64::from(y) / 100.).abs() <= tolerance
}
fn utc(s: &str) -> Result<i64, WeatherError> {
    valid(s.len() == 20 && s.ends_with('Z'))?;
    let t = DateTime::parse_from_rfc3339(s).map_err(|_| WeatherError::Invalid)?;
    valid(
        supported(t.timestamp())
            && t.timestamp_subsec_nanos() == 0
            && t.format("%Y-%m-%dT%H:%M:%SZ").to_string() == s,
    )?;
    Ok(t.timestamp())
}
fn local_minute(epoch: i64, s: &str) -> bool {
    // Official WeatherAPI examples contain both padded and single-digit hours.
    // https://www.weatherapi.com/docs/bulk-request/
    // Accept only the exact epoch-rendered local minute in either representation.
    supported(epoch)
        && matches!(s.len(), 15 | 16)
        && DateTime::<Utc>::from_timestamp(epoch + OFFSET, 0).is_some_and(|d| {
            d.format("%Y-%m-%d %H:%M").to_string() == s
                || d.format("%Y-%m-%d %-H:%M").to_string() == s
        })
}
fn local_day(epoch: i64) -> Result<NaiveDate, WeatherError> {
    valid(supported(epoch))?;
    Ok(DateTime::<Utc>::from_timestamp(epoch + OFFSET, 0)
        .ok_or(WeatherError::Invalid)?
        .date_naive())
}
fn body_ok(body: &[u8], received: i64) -> Result<(), WeatherError> {
    valid(!body.is_empty() && body.len() <= MAX_BODY && supported(received))
}
// Only typed fields consumed by the projection are interpreted. Known field
// duplicates/types fail via serde; unused vendor detail fields are ignored,
// not persisted, forwarded or used as URLs/icons. Envelope shape is closed.
#[derive(Deserialize, PartialEq)]
enum GeoType {
    Feature,
    Point,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MetWire {
    #[serde(rename = "type")]
    kind: GeoType,
    geometry: Geometry,
    properties: MetProperties,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Geometry {
    #[serde(rename = "type")]
    kind: GeoType,
    coordinates: Vec<f64>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MetProperties {
    meta: MetMeta,
    timeseries: Vec<MetRow>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MetMeta {
    updated_at: String,
    units: Units,
}
#[derive(Deserialize)]
struct Units {
    air_temperature: Option<String>,
    relative_humidity: Option<String>,
    wind_speed: Option<String>,
    apparent_air_temperature: Option<String>,
    precipitation_amount: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MetRow {
    time: String,
    data: MetData,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MetData {
    instant: Instant,
    next_1_hours: Option<MetPeriod>,
    next_6_hours: Option<MetPeriod>,
    next_12_hours: Option<MetPeriod>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Instant {
    details: InstantFields,
}
#[derive(Deserialize)]
struct InstantFields {
    air_temperature: Option<f64>,
    relative_humidity: Option<f64>,
    wind_speed: Option<f64>,
    apparent_air_temperature: Option<f64>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MetPeriod {
    summary: Option<MetSummary>,
    details: Option<MetPeriodFields>,
}
#[derive(Deserialize)]
struct MetSummary {
    symbol_code: Option<String>,
}
#[derive(Deserialize)]
struct MetPeriodFields {
    precipitation_amount: Option<f64>,
}
/// Missing fields remain unavailable. A used value requires its exact unit;
/// a provided but wrong unit rejects the packet even if that value is missing.
fn unit(u: Option<&str>, value: Option<f64>, expected: &str) -> bool {
    match u {
        Some(s) => s == expected,
        None => value.is_none(),
    }
}
pub(crate) fn decode_met(
    city: PublicCity,
    body: &[u8],
    received_at: i64,
) -> Result<MetForecast, WeatherError> {
    body_ok(body, received_at)?;
    let w: MetWire = serde_json::from_slice(body).map_err(|_| WeatherError::Invalid)?;
    let points = &w.geometry.coordinates;
    valid(
        w.kind == GeoType::Feature
            && w.geometry.kind == GeoType::Point
            && matches!(points.len(), 2 | 3)
            && point_matches(city, points[1], points[0], 0.0001)
            && points.get(2).is_none_or(|n| (-500.0..=10000.0).contains(n)),
    )?;
    let updated_at = utc(&w.properties.meta.updated_at)?;
    valid(
        updated_at <= received_at
            && updated_at >= received_at - 86400
            && !w.properties.timeseries.is_empty()
            && w.properties.timeseries.len() <= 217,
    )?;
    let units = w.properties.meta.units;
    let mut steps = Vec::with_capacity(w.properties.timeseries.len());
    for r in w.properties.timeseries {
        let at = utc(&r.time)?;
        valid(
            at.rem_euclid(3600) == 0 && at >= received_at - 86400 && at <= received_at + 9 * 86400,
        )?;
        let f = r.data.instant.details;
        valid(
            unit(
                units.air_temperature.as_deref(),
                f.air_temperature,
                "celsius",
            ) && unit(units.relative_humidity.as_deref(), f.relative_humidity, "%")
                && unit(units.wind_speed.as_deref(), f.wind_speed, "m/s")
                && unit(
                    units.apparent_air_temperature.as_deref(),
                    f.apparent_air_temperature,
                    "celsius",
                ),
        )?;
        let instant = checked_point(
            at,
            f.air_temperature,
            f.relative_humidity,
            f.wind_speed,
            f.apparent_air_temperature,
        )?;
        let mut periods = Vec::with_capacity(3);
        for (hours, p) in [
            (1, r.data.next_1_hours),
            (6, r.data.next_6_hours),
            (12, r.data.next_12_hours),
        ] {
            if let Some(p) = p {
                let precip_mm = p.details.and_then(|d| d.precipitation_amount);
                let symbol = p.summary.and_then(|s| s.symbol_code);
                valid(
                    unit(units.precipitation_amount.as_deref(), precip_mm, "mm")
                        && bounded(precip_mm, 0., 10000.)
                        && symbol.as_deref().is_none_or(|s| token(s, 128)),
                )?;
                periods.push(Period {
                    hours,
                    precip_mm,
                    symbol,
                });
            }
        }
        steps.push(MetStep { instant, periods });
    }
    let end = steps.last().ok_or(WeatherError::Invalid)?.instant.at;
    for (i, s) in steps.iter().enumerate() {
        let distance = steps.get(i + 1).map(|n| n.instant.at - s.instant.at);
        valid(distance.is_none_or(|d| d % 3600 == 0 && (3600..=21600).contains(&d)))?;
        for p in &s.periods {
            let seconds = i64::from(p.hours) * 3600;
            valid(distance.is_some_and(|d| d <= seconds) && s.instant.at + seconds <= end)?;
        }
    }
    Ok(MetForecast {
        city,
        updated_at,
        received_at,
        steps,
    })
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WeatherWire {
    location: WeatherLocation,
    current: WeatherCurrent,
    forecast: WeatherForecastWire,
    // Optional unsolicited presence never grants an alert feature or authority.
    #[serde(rename = "alerts")]
    _alerts: Option<serde::de::IgnoredAny>,
}
#[derive(Deserialize)]
struct WeatherLocation {
    lat: f64,
    lon: f64,
    tz_id: String,
    localtime_epoch: i64,
    localtime: String,
}
#[derive(Deserialize)]
struct WeatherCurrent {
    last_updated_epoch: i64,
    last_updated: String,
    #[serde(flatten)]
    fields: WeatherFields,
}
#[derive(Deserialize)]
struct WeatherFields {
    temp_c: Option<f64>,
    humidity: Option<f64>,
    wind_kph: Option<f64>,
    feelslike_c: Option<f64>,
    precip_mm: Option<f64>,
    condition: Option<WeatherCondition>,
}
#[derive(Deserialize)]
struct WeatherCondition {
    code: Option<u16>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WeatherForecastWire {
    forecastday: Vec<WeatherDayWire>,
}
#[derive(Deserialize)]
struct WeatherDayWire {
    date: String,
    date_epoch: i64,
    day: WeatherDayFields,
    hour: Option<Vec<WeatherHourWire>>,
}
#[derive(Deserialize)]
struct WeatherDayFields {
    mintemp_c: Option<f64>,
    maxtemp_c: Option<f64>,
    totalprecip_mm: Option<f64>,
}
#[derive(Deserialize)]
struct WeatherHourWire {
    time_epoch: i64,
    time: String,
    #[serde(flatten)]
    fields: WeatherFields,
}
impl WeatherFields {
    fn checked(self, at: i64) -> Result<(ForecastPoint, Option<f64>, Option<u16>), WeatherError> {
        let code = self.condition.and_then(|c| c.code);
        valid(
            code.is_none_or(|c| (1000..=9999).contains(&c))
                && bounded(self.precip_mm, 0., 10000.)
                && bounded(self.wind_kph, 0., 540.),
        )?;
        let instant = checked_point(
            at,
            self.temp_c,
            self.humidity,
            self.wind_kph.map(|v| v / 3.6),
            self.feelslike_c,
        )?;
        Ok((instant, self.precip_mm, code))
    }
}
pub(crate) fn decode_weatherapi(
    city: PublicCity,
    body: &[u8],
    received_at: i64,
) -> Result<WeatherApiForecast, WeatherError> {
    body_ok(body, received_at)?;
    let w: WeatherWire = serde_json::from_slice(body).map_err(|_| WeatherError::Invalid)?;
    let l = w.location;
    // This service can return a nearby resolved location; require same selected
    // public city zone and a limited distance from its catalogue point, never
    // claim the returned location is a device or a precise station location.
    valid(
        point_matches(city, l.lat, l.lon, 0.20)
            && l.tz_id == "Asia/Shanghai"
            && local_minute(l.localtime_epoch, &l.localtime)
            && l.localtime_epoch.abs_diff(received_at) <= 300,
    )?;
    let updated = w.current.last_updated_epoch;
    valid(
        updated <= received_at
            && updated >= received_at - 86400
            && local_minute(updated, &w.current.last_updated),
    )?;
    let (current, _, current_code) = w.current.fields.checked(updated)?;
    let today = local_day(received_at)?;
    let end = today
        .succ_opt()
        .and_then(|d| d.succ_opt())
        .ok_or(WeatherError::Invalid)?;
    valid((1..=3).contains(&w.forecast.forecastday.len()))?;
    let mut days = Vec::new();
    let mut prev = None;
    for row in w.forecast.forecastday {
        let d =
            NaiveDate::parse_from_str(&row.date, "%Y-%m-%d").map_err(|_| WeatherError::Invalid)?;
        // Documentation describes date_epoch as a date, without promising UTC
        // vs local midnight. Accept only those two exact encodings of the
        // supplied same city date; retain the epoch, never make it issuance.
        valid(
            row.date.len() == 10
                && d.to_string() == row.date
                && today <= d
                && d <= end
                && prev.is_none_or(|p| p < d)
                && local_day(row.date_epoch)? == d
                && (row.date_epoch.rem_euclid(86400) == 0
                    || (row.date_epoch + OFFSET).rem_euclid(86400) == 0),
        )?;
        prev = Some(d);
        let m = row.day;
        let source_hours = row.hour.unwrap_or_default();
        valid(
            bounded(m.mintemp_c, -150., 150.)
                && bounded(m.maxtemp_c, -150., 150.)
                && bounded(m.totalprecip_mm, 0., 10000.)
                && m.mintemp_c.zip(m.maxtemp_c).is_none_or(|(a, b)| a <= b)
                && source_hours.len() <= 24,
        )?;
        let mut hours = Vec::new();
        let mut previous_hour = None;
        for h in source_hours {
            valid(
                local_day(h.time_epoch)? == d
                    && local_minute(h.time_epoch, &h.time)
                    && h.time_epoch.rem_euclid(3600) == 0
                    && previous_hour.is_none_or(|p| p < h.time_epoch),
            )?;
            previous_hour = Some(h.time_epoch);
            let (instant, precip_mm, condition_code) = h.fields.checked(h.time_epoch)?;
            hours.push(WeatherHour {
                instant,
                precip_mm,
                condition_code,
            });
        }
        days.push(WeatherDay {
            local_date: row.date,
            date_epoch: row.date_epoch,
            min_c: m.mintemp_c,
            max_c: m.maxtemp_c,
            precip_mm: m.totalprecip_mm,
            hours,
        });
    }
    Ok(WeatherApiForecast {
        city,
        resolved_lat_lon: (l.lat, l.lon),
        received_at,
        current_updated_at: updated,
        current,
        current_code,
        days,
    })
}
#[cfg(test)]
#[path = "alternative_forecasts_tests.rs"]
mod tests;
