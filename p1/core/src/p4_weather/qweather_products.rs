//! Pure future-QWeather-product display boundary. No authorization, transport, persistence or
//! IPC. Caller must provide the actual frozen city/product, validated echo-free native response,
//! and native wall-clock time; owner must also check its monotonic lease and lifecycle gates.
//! Reviewed QWeather v1 contracts:
//! https://dev.qweather.com/en/docs/api/weather/weather-hourly-forecast/
//! https://dev.qweather.com/en/docs/api/weather/weather-daily-forecast/
//! https://dev.qweather.com/en/docs/api/air-quality/air-current/
//! https://dev.qweather.com/en/docs/api/air-quality/aqi-list/
//! https://dev.qweather.com/en/docs/terms/attribution/
use super::{
    model::{self, Hour, Values, WeatherError},
    open_meteo::PublicCity,
    qweather_v1::{Data, Product, Transient},
};
use chrono::NaiveDate;
type W<T> = Result<T, WeatherError>;

pub(crate) const SOURCE_NAME: &str = "QWeather";
pub(crate) const ATTRIBUTION_URL: &str = "https://developer.qweather.com/attribution.html";
const HOUR: i64 = 3600;
const DAY: i64 = 24 * HOUR;
const CHINA_OFFSET: i64 = 8 * HOUR;
// Display windows bound how long a transient reply can remain on screen. They are NOT
// claims about source issue age or an automatic update/cache schedule.
const HOURLY_DISPLAY: i64 = HOUR;
const DAILY_DISPLAY: i64 = 6 * HOUR;
const UNDATED_AIR_DISPLAY: i64 = 900;

pub(crate) struct Projection {
    city: PublicCity,
    requested: Product,
    received_at: i64,
    display_until: i64,
    payload: Payload,
}
impl Projection {
    pub(crate) fn city(&self) -> PublicCity {
        self.city
    }
    pub(crate) fn product(&self) -> Product {
        self.requested
    }
    pub(crate) fn received_at(&self) -> i64 {
        self.received_at
    }
    /// Neither a data timestamp nor a provider freshness guarantee.
    pub(crate) fn expires_at(&self) -> i64 {
        self.display_until
    }
    pub(crate) fn issued_at(&self) -> Option<i64> {
        None
    }
    /// Only fresh, in-scope, transient presentation. Caller must independently recheck
    /// account/session/source revision and monotonic time. No automatic network or writes.
    pub(crate) fn display_at(&self, now: i64) -> Option<&Payload> {
        (model::supported(now) && (self.received_at..self.display_until).contains(&now))
            .then_some(&self.payload)
    }
}
pub(crate) enum Payload {
    Hourly24 {
        rows: Vec<Hour>,
    },
    Daily7 {
        rows: Vec<DailyRow>,
    },
    /// QWeather current-air v1 does not report measurement/valid or issue time.
    /// This is undated provider-returned information, not a fresh sensor observation.
    AirUndated(AirScalars),
}
impl Payload {
    pub(crate) fn forecast_coverage(&self) -> Option<Coverage> {
        match self {
            Self::Hourly24 { rows } => Some(Coverage {
                requested: 24,
                returned: rows.len(),
            }),
            Self::Daily7 { rows } => Some(Coverage {
                requested: 7,
                returned: rows.len(),
            }),
            Self::AirUndated(_) => None,
        }
    }
}
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Coverage {
    pub(crate) requested: usize,
    pub(crate) returned: usize,
}
impl Coverage {
    pub(crate) fn partial(&self) -> bool {
        self.returned < self.requested
    }
}
pub(crate) struct DailyRow {
    pub(crate) local_day: NaiveDate,
    pub(crate) start_at: i64,
    pub(crate) end_exclusive: i64,
    pub(crate) min_c: Option<f64>,
    pub(crate) max_c: Option<f64>,
    // Always None: source day/night accumulation is 07:00→07:00 local, not 00:00→00:00.
    pub(crate) precipitation_mm: Option<f64>,
}
pub(crate) struct AirScalars {
    /// Do not merge, average, substitute, or relabel the two Chinese index definitions.
    pub(crate) cn_mee_aqi: Option<f64>,
    pub(crate) cn_mee_1h_aqi: Option<f64>,
    pub(crate) pm25_ug_m3: Option<f64>,
    pub(crate) pm10_ug_m3: Option<f64>,
}
impl AirScalars {
    pub(crate) const CN_AQI_SCALE: &'static str = "cn-mee";
    pub(crate) const CN_AQI_1H_SCALE: &'static str = "cn-mee-1h";
    /// QAQI is not currently available in China. Never apply the QAQI or US scale to these indices.
    pub(crate) fn qaqi(&self) -> Option<f64> {
        None
    }
    /// Not part of this air product. Missing is NOT zero pollen or no exposure.
    pub(crate) fn pollen_grains_m3(&self) -> Option<f64> {
        None
    }
    pub(crate) fn source_valid_at(&self) -> Option<i64> {
        None
    }
    pub(crate) fn is_undated(&self) -> bool {
        true
    }
}
fn bounded(v: Option<f64>, lo: f64, hi: f64) -> bool {
    v.is_none_or(|n| n.is_finite() && (lo..=hi).contains(&n))
}
fn values_valid(v: &Values) -> bool {
    bounded(v.temperature_c, -150., 150.)
        && bounded(v.feels_like_c, -150., 150.)
        && bounded(v.humidity_pct, 0., 100.)
        && bounded(v.wind_m_s, 0., 200.)
        && bounded(v.precipitation_mm, 0., 10000.)
        && bounded(v.uv_index, 0., 15.)
}
fn aqi(v: Option<f64>) -> bool {
    bounded(v, 0., 500.) && v.is_none_or(|n| n.fract() == 0.0)
}
fn local_midnight(t: i64) -> i64 {
    t - (t + CHINA_OFFSET).rem_euclid(DAY)
}

/// No raw supplier tag, field names, dynamic text, additional URLs or health advice survives
/// projection. If the supplier requires unexpected attributions, reject display rather than
/// omitting or rewriting them. Caller should not persist this object as an observation/history.
pub(crate) fn project(
    expected_city: PublicCity,
    expected: Product,
    input: Transient,
    now: i64,
) -> W<Projection> {
    model::valid(
        expected_city == input.city
            && model::supported(now)
            && model::supported(input.received_at)
            && now >= input.received_at
            && input.attributions.len() == 1
            && input.attributions[0] == ATTRIBUTION_URL,
    )?;
    let received = input.received_at;
    let (payload, display_until) = match (expected, input.data) {
        (Product::Hourly24, Data::Hourly(rows)) => {
            model::valid((1..=24).contains(&rows.len()))?;
            let first = rows[0].at;
            let start = received - received.rem_euclid(HOUR);
            model::valid(first == start || first == start + HOUR)?;
            for (i, row) in rows.iter().enumerate() {
                model::valid(
                    row.at == first + i as i64 * HOUR
                        && model::supported(row.at)
                        && model::supported(row.at + HOUR)
                        && values_valid(&row.values),
                )?;
            }
            // If the first hour has passed at publication or later, drop the entire snapshot
            // rather than showing 24 future hours when some of those times are already gone.
            let until = (received + HOURLY_DISPLAY).min(first + HOUR);
            (Payload::Hourly24 { rows }, until)
        }
        (Product::Daily7, Data::Daily(rows)) => {
            model::valid((1..=7).contains(&rows.len()))?;
            let mut clean = Vec::with_capacity(rows.len());
            let first = local_midnight(received);
            // Both fixed public points are in Asia/Shanghai; local time is +08:00 for the
            // supported interval 2000..2100. Do not use computer timezone.
            for (i, row) in rows.into_iter().enumerate() {
                let local_day = model::date(&row.local_day)?;
                let start = local_day
                    .and_hms_opt(0, 0, 0)
                    .ok_or(WeatherError::Invalid)?
                    .and_utc()
                    .timestamp()
                    - CHINA_OFFSET;
                model::valid(
                    start == first + i as i64 * DAY
                        && model::supported(start)
                        && model::supported(start + DAY)
                        && bounded(row.min_c, -150., 150.)
                        && bounded(row.max_c, -150., 150.)
                        && !matches!((row.min_c,row.max_c),(Some(a),Some(b)) if a>b)
                        && row.precipitation_mm.is_none(),
                )?;
                clean.push(DailyRow {
                    local_day,
                    start_at: start,
                    end_exclusive: start + DAY,
                    min_c: row.min_c,
                    max_c: row.max_c,
                    precipitation_mm: None,
                });
            }
            let until = (received + DAILY_DISPLAY).min(first + DAY);
            (Payload::Daily7 { rows: clean }, until)
        }
        (
            Product::AirCurrent,
            Data::Air {
                cn_index,
                cn_1h_index,
                pm25_ug_m3,
                pm10_ug_m3,
            },
        ) => {
            model::valid(
                aqi(cn_index)
                    && aqi(cn_1h_index)
                    && bounded(pm25_ug_m3, 0., 1_000_000.)
                    && bounded(pm10_ug_m3, 0., 1_000_000.),
            )?;
            (
                Payload::AirUndated(AirScalars {
                    cn_mee_aqi: cn_index,
                    cn_mee_1h_aqi: cn_1h_index,
                    pm25_ug_m3,
                    pm10_ug_m3,
                }),
                received + UNDATED_AIR_DISPLAY,
            )
        }
        // Current weather is handled by its own existing sender/result. No product substitutions.
        _ => return Err(WeatherError::Invalid),
    };
    model::valid(model::supported(display_until) && now < display_until)?;
    Ok(Projection {
        city: expected_city,
        requested: expected,
        received_at: received,
        display_until,
        payload,
    })
}
#[cfg(test)]
mod tests;
