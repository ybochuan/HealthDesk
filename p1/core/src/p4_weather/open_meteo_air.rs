//! Fixed-city CAMS global current air-quality parser. This module neither performs I/O nor
//! grants transport authority; adding the separate origin to any live sender needs own consent.
//! https://open-meteo.com/en/docs/air-quality-api : 0.4° global model (not an observation).
use super::{
    model::{self, Air, Basis, WeatherError},
    open_meteo::PublicCity,
};
use serde::{Deserialize, Deserializer};

pub(crate) const ORIGIN: &str = "https://air-quality-api.open-meteo.com";
pub(crate) const SOURCE_DOCS: &str = "https://open-meteo.com/en/docs/air-quality-api";
pub(crate) const ATTRIBUTION: &str = "CAMS global atmospheric composition forecasts (Copernicus Atmosphere Monitoring Service), via Open-Meteo; city locations: GeoNames (rounded).";
pub(crate) const PROVIDER_TERMS: &str = "https://open-meteo.com/en/terms";
pub(crate) const US_AQI: &str = "US-AQI";
pub(crate) const BODY_LIMIT: usize = 8 * 1024;

/// Constructed only from the two checked-in public city points. No arbitrary host, path, query,
/// device coordinates, key, profile, or free text; this path is not accepted from the WebView.
pub(crate) fn path(city: PublicCity) -> String {
    let (lat, lon) = city.rounded_hundredths();
    format!("/v1/air-quality?latitude={}.{:02}&longitude={}.{:02}&domains=cams_global&current=us_aqi,pm2_5,pm10,grass_pollen&timezone=Asia%2FShanghai&timeformat=unixtime",lat/100,lat%100,lon/100,lon%100)
}

pub(crate) struct TransientAir {
    pub(crate) city: PublicCity,
    pub(crate) valid_at: i64,
    pub(crate) received_at: i64,
    pub(crate) estimate: Air,
    // The current response has no CAMS run/issuance time; never infer it from these clocks.
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Header<'a> {
    latitude: f64,
    longitude: f64,
    generationtime_ms: f64,
    elevation: Option<f64>,
    utc_offset_seconds: i32,
    timezone: &'a str,
    timezone_abbreviation: Option<&'a str>,
    #[serde(borrow)]
    current_units: Units<'a>,
    current: Current,
}

// Borrowed ASCII labels are sufficient for time and timezone. Unit labels permit JSON
// Unicode escapes so an equivalent escaped μ or superscript does not change their semantics.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Units<'a> {
    time: &'a str,
    interval: &'a str,
    us_aqi: String,
    pm2_5: String,
    pm10: String,
    #[serde(default, deserialize_with = "pollen_unit")]
    grass_pollen: bool,
}

fn pollen_unit<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    if String::deserialize(d)? == "grains/m³" {
        Ok(true)
    } else {
        Err(serde::de::Error::custom("incompatible pollen unit"))
    }
}
fn nullable<'de, D: Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
    Option::<f64>::deserialize(d)
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Current {
    time: i64,
    interval: u32,
    // A missing requested core column is a schema failure. Explicit null remains a data gap.
    #[serde(deserialize_with = "nullable")]
    us_aqi: Option<f64>,
    #[serde(deserialize_with = "nullable")]
    pm2_5: Option<f64>,
    #[serde(deserialize_with = "nullable")]
    pm10: Option<f64>,
    // CAMS global has no grass-pollen coverage. Absence or an explicit null is OK; any
    // reported number (including 0) must not become a measurement for these Chinese cities.
    #[serde(default, deserialize_with = "pollen_gap")]
    grass_pollen: bool,
}
fn pollen_gap<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    <()>::deserialize(d)?;
    Ok(true)
}

pub(crate) fn parse(
    city: PublicCity,
    received_at: i64,
    body: &[u8],
) -> Result<TransientAir, WeatherError> {
    model::valid(model::supported(received_at) && !body.is_empty() && body.len() <= BODY_LIMIT)?;
    // Typed (not Value/map) deserialization rejects duplicate keys, unexpected fields and
    // multi-city arrays, including duplicates inside current_units.
    let h: Header = serde_json::from_slice(body).map_err(|_| WeatherError::Invalid)?;
    let (lat, lon) = city.rounded_hundredths();
    let (c, u) = (h.current, h.current_units);
    let bounded =
        |x: Option<f64>, max: f64| x.is_none_or(|v| v.is_finite() && (0.0..=max).contains(&v));
    model::valid(
        (h.latitude - f64::from(lat) / 100.).abs() <= 0.4
            && (h.longitude - f64::from(lon) / 100.).abs() <= 0.4
            && h.utc_offset_seconds == 28800
            && h.timezone == "Asia/Shanghai"
            && h.timezone_abbreviation
                .is_none_or(|s| matches!(s, "GMT+8" | "CST" | "+08"))
            && h.generationtime_ms.is_finite()
            && h.generationtime_ms >= 0.
            && h.elevation.is_none_or(|n| (-500.0..=9000.0).contains(&n))
            && model::supported(c.time)
            && c.interval == 3600
            && c.time == received_at - received_at.rem_euclid(3600)
            && u.time == "unixtime"
            && u.interval == "seconds"
            && u.us_aqi == "USAQI"
            && u.pm2_5 == "μg/m³"
            && u.pm10 == "μg/m³"
            && (!c.grass_pollen || u.grass_pollen)
            && bounded(c.us_aqi, 10000.)
            && bounded(c.pm2_5, 1_000_000.)
            && bounded(c.pm10, 1_000_000.),
    )?;
    Ok(TransientAir {
        city,
        valid_at: c.time,
        received_at,
        estimate: Air {
            basis: Basis::ModelEstimate,
            index: c.us_aqi,
            scale: c.us_aqi.map(|_| US_AQI.to_owned()),
            pm25_ug_m3: c.pm2_5,
            pm10_ug_m3: c.pm10,
            grass_pollen_grains_m3: None,
        },
    })
}

#[cfg(test)]
mod tests;
