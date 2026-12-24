use chrono::{DateTime, Days, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
const MAX_BODY: usize = 128 * 1024;
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum WeatherError {
    Invalid,
    Storage,
    ForeignCache,
    Conflict,
    Revoked,
    Busy,
    Capacity,
}
pub(super) fn valid(v: bool) -> Result<(), WeatherError> {
    if v {
        Ok(())
    } else {
        Err(WeatherError::Invalid)
    }
}
pub(super) fn token(s: &str, max: usize) -> bool {
    !s.is_empty()
        && s.len() <= max
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}
pub(super) fn text(s: &str, max: usize) -> bool {
    !s.trim().is_empty() && s.len() <= max && !s.chars().any(char::is_control)
}
pub(super) fn date(s: &str) -> Result<NaiveDate, WeatherError> {
    let d = NaiveDate::parse_from_str(s, "%Y-%m-%d").map_err(|_| WeatherError::Invalid)?;
    valid(s.len() == 10 && d.to_string() == s)?;
    Ok(d)
}
pub(super) fn supported(t: i64) -> bool {
    (946684800..4102444800).contains(&t)
} // 2000..2100, Unix seconds
pub(super) fn ids(provider: &str, city: &str) -> bool {
    token(provider, 48)
        && !city.is_empty()
        && city.len() <= 12
        && city.bytes().all(|b| b.is_ascii_digit())
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Product {
    Current,
    Hourly,
    Daily,
    AirQuality,
    Alerts,
}
impl Product {
    pub(super) fn ttl(self) -> i64 {
        match self {
            Self::Current => 1800,
            Self::Daily => 21600,
            Self::Alerts => 900,
            Self::Hourly | Self::AirQuality => 3600,
        }
    }
    pub(super) fn id(self) -> u8 {
        match self {
            Self::Current => 1,
            Self::Hourly => 2,
            Self::Daily => 3,
            Self::AirQuality => 4,
            Self::Alerts => 5,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct CacheKey {
    pub(super) provider: String,
    pub(super) city: String,
    pub(super) product: Product,
    pub(super) day: String,
    pub(super) basis: Option<Basis>,
}
impl CacheKey {
    pub(crate) fn new(
        provider: &str,
        city: &str,
        product: Product,
        local_day: &str,
    ) -> Result<Self, WeatherError> {
        let basis = match product {
            Product::Current | Product::AirQuality => Some(Basis::Observation),
            Product::Hourly | Product::Daily => Some(Basis::Forecast),
            Product::Alerts => None,
        };
        Self::for_basis(provider, city, product, local_day, basis)
    }
    pub(crate) fn for_basis(
        provider: &str,
        city: &str,
        product: Product,
        local_day: &str,
        basis: Option<Basis>,
    ) -> Result<Self, WeatherError> {
        valid(ids(provider, city))?;
        date(local_day)?;
        valid(match product {
            Product::Current | Product::AirQuality => basis.is_some(),
            Product::Hourly | Product::Daily => basis == Some(Basis::Forecast),
            Product::Alerts => basis.is_none(),
        })?;
        Ok(Self {
            provider: provider.into(),
            city: city.into(),
            product,
            day: local_day.into(),
            basis,
        })
    }
    pub(super) fn basis_id(&self) -> u8 {
        match self.basis {
            None => 0,
            Some(Basis::Observation) => 1,
            Some(Basis::Forecast) => 2,
            Some(Basis::ModelEstimate) => 3,
        }
    }
}
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Basis {
    Observation,
    ModelEstimate,
    Forecast,
}
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Condition {
    Clear,
    PartlyCloudy,
    Overcast,
    Fog,
    Rain,
    Snow,
    Sleet,
    Thunderstorm,
    BlowingDust,
}
/// Units are encoded in field names; absent fields stay None; unknown never means zero.
#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct Values {
    pub condition: Option<Condition>,
    pub temperature_c: Option<f64>,
    pub feels_like_c: Option<f64>,
    pub humidity_pct: Option<f64>,
    pub wind_m_s: Option<f64>,
    pub precipitation_mm: Option<f64>,
    pub uv_index: Option<f64>,
}
impl Values {
    fn check(&self) -> bool {
        [self.temperature_c, self.feels_like_c]
            .iter()
            .all(|v| bounded(*v, -150., 150.))
            && bounded(self.humidity_pct, 0., 100.)
            && bounded(self.wind_m_s, 0., 200.)
            && bounded(self.precipitation_mm, 0., 10000.)
            && bounded(self.uv_index, 0., 100.)
    }
}
fn bounded(v: Option<f64>, lo: f64, hi: f64) -> bool {
    v.is_none_or(|n| n.is_finite() && n >= lo && n <= hi)
}
#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct Current {
    pub basis: Basis,
    pub values: Values,
}
#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct Hour {
    pub at: i64,
    pub values: Values,
}
#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct Day {
    pub local_day: String,
    pub min_c: Option<f64>,
    pub max_c: Option<f64>,
    pub precipitation_mm: Option<f64>,
}
#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct Air {
    pub basis: Basis,
    pub index: Option<f64>,
    pub scale: Option<String>,
    pub pm25_ug_m3: Option<f64>,
    pub pm10_ug_m3: Option<f64>,
    pub grass_pollen_grains_m3: Option<f64>,
}
#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum AlertCoverage {
    Unavailable,
    ExplicitNone,
    Reported,
}
#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct OfficialAlert {
    pub id: String,
    pub issued_at: i64,
    pub starts_at: i64,
    pub ends_at: i64,
    pub withdrawn: bool,
    pub supersedes: Option<AlertRef>,
    pub issuer: String,
    pub description: String,
}
#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct AlertRef {
    pub id: String,
    pub issued_at: i64,
}
#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct Alerts {
    pub status: AlertCoverage,
    pub items: Vec<OfficialAlert>,
}
#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Data {
    Current(Current),
    Hourly(Vec<Hour>),
    Daily(Vec<Day>),
    AirQuality(Air),
    Alerts(Alerts),
}
impl Data {
    fn product(&self) -> Product {
        match self {
            Self::Current(_) => Product::Current,
            Self::Hourly(_) => Product::Hourly,
            Self::Daily(_) => Product::Daily,
            Self::AirQuality(_) => Product::AirQuality,
            Self::Alerts(_) => Product::Alerts,
        }
    }
}
#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub(super) struct Envelope {
    provider: String,
    city: String,
    source_revision: String,
    zone: String,
    source_at: i64,
    valid_from: i64,
    valid_until: i64,
    data: Data,
}
#[derive(Debug)]
pub(crate) struct Snapshot {
    key: CacheKey,
    envelope: Envelope,
    fetched: i64,
    expires: i64,
}
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum AlertState {
    Unknown,
    NoneReported,
    Active(usize),
}
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Freshness {
    Fresh,
    Stale,
    NotYetValid,
}
pub(crate) struct CacheView {
    pub snapshot: Snapshot,
    pub freshness: Freshness,
    pub attribution: String,
}
pub(super) fn day_at(zone: &tz::TimeZone, t: i64) -> Result<NaiveDate, WeatherError> {
    let delta = zone
        .find_local_time_type(t)
        .map_err(|_| WeatherError::Invalid)?
        .ut_offset();
    Ok(DateTime::<Utc>::from_timestamp(t + i64::from(delta), 0)
        .ok_or(WeatherError::Invalid)?
        .date_naive())
}
// Serde structs accept positional sequences by default. Our normalized JSON contract
// requires named objects. Only daily/hourly rows and the alerts items list are arrays.
// The subsequent typed parse also rejects duplicate/unknown named fields.
fn map_shapes(bytes: &[u8]) -> Result<(), WeatherError> {
    use serde_json::Value;
    fn no_arrays(v: &Value) -> bool {
        match v {
            Value::Array(_) => false,
            Value::Object(m) => m.values().all(no_arrays),
            _ => true,
        }
    }
    fn row(v: &Value) -> bool {
        v.is_object() && no_arrays(v)
    }
    let v: Value = serde_json::from_slice(bytes).map_err(|_| WeatherError::Invalid)?;
    let m = v
        .get("data")
        .and_then(Value::as_object)
        .filter(|m| m.len() == 1)
        .ok_or(WeatherError::Invalid)?;
    let (kind, value) = m.iter().next().ok_or(WeatherError::Invalid)?;
    valid(match kind.as_str() {
        "hourly" | "daily" => value.as_array().is_some_and(|a| a.iter().all(row)),
        "alerts" => value.as_object().is_some_and(|m| {
            m.iter().all(|(k, v)| {
                if k == "items" {
                    v.as_array().is_some_and(|a| a.iter().all(row))
                } else {
                    no_arrays(v)
                }
            })
        }),
        _ => row(value),
    })
}
impl Snapshot {
    /// Input is a bounded normalized DTO from a native adapter, never a vendor response to cache verbatim.
    /// source_at: observation time for observed data; issue/model time for forecast/estimated data.
    /// valid_from/until: half-open product validity (separate from fetch time and local refresh policy).
    pub(crate) fn decode(key: &CacheKey, bytes: &[u8], fetched: i64) -> Result<Self, WeatherError> {
        valid(bytes.len() <= MAX_BODY && supported(fetched))?;
        map_shapes(bytes)?;
        let mut e: Envelope = serde_json::from_slice(bytes).map_err(|_| WeatherError::Invalid)?;
        valid(
            e.provider == key.provider
                && e.city == key.city
                && e.data.product() == key.product
                && token(&e.source_revision, 80),
        )?;
        valid(
            [e.source_at, e.valid_from, e.valid_until]
                .iter()
                .copied()
                .all(supported)
                && e.source_at <= fetched
                && e.valid_from < e.valid_until
                && e.valid_until - e.valid_from <= 14 * 86400,
        )?;
        valid(!e.zone.is_empty() && e.zone.len() <= 64)?;
        let (name, bytes) = jiff_tzdb::get(&e.zone).ok_or(WeatherError::Invalid)?;
        valid(name == e.zone)?;
        let z = tz::TimeZone::from_tz_data(bytes).map_err(|_| WeatherError::Invalid)?;
        let first = day_at(&z, e.valid_from)?;
        valid(first == date(&key.day)?)?;
        let from = e.valid_from;
        let until = e.valid_until;
        match &mut e.data {
            Data::Current(c) => valid(
                Some(c.basis) == key.basis
                    && c.values.check()
                    && (c.basis != Basis::Observation || ((from..until).contains(&e.source_at))),
            )?,
            Data::AirQuality(a) => {
                valid(
                    Some(a.basis) == key.basis
                        && (a.basis != Basis::Observation || (from..until).contains(&e.source_at))
                        && (a.index.is_none() || a.scale.is_some())
                        && a.scale.as_ref().is_none_or(|s| token(s, 64))
                        && bounded(a.index, 0., 10000.)
                        && [a.pm25_ug_m3, a.pm10_ug_m3, a.grass_pollen_grains_m3]
                            .iter()
                            .all(|n| bounded(*n, 0., 1_000_000.)),
                )?;
            }
            Data::Hourly(rows) => {
                valid(
                    !rows.is_empty()
                        && rows.len() <= 24
                        && rows.iter().all(|r| {
                            (from..until.min(from + 86400)).contains(&r.at) && r.values.check()
                        })
                        && rows.windows(2).all(|r| r[0].at < r[1].at),
                )?;
            }
            Data::Daily(rows) => {
                valid(!rows.is_empty() && rows.len() <= 7)?;
                let mut previous = None;
                let last = day_at(&z, until - 1)?.min(
                    first
                        .checked_add_days(Days::new(6))
                        .ok_or(WeatherError::Invalid)?,
                );
                for r in rows {
                    let d = date(&r.local_day)?;
                    valid(
                        (first..=last).contains(&d)
                            && previous.is_none_or(|prev| prev < d)
                            && bounded(r.min_c, -150., 150.)
                            && bounded(r.max_c, -150., 150.)
                            && bounded(r.precipitation_mm, 0., 10000.)
                            && r.min_c.zip(r.max_c).is_none_or(|(a, b)| a <= b),
                    )?;
                    previous = Some(d);
                }
            }
            Data::Alerts(a) => {
                valid(
                    a.items.len() <= 64
                        && (a.status == AlertCoverage::Reported || a.items.is_empty()),
                )?;
                // Exact repeat is one public event; conflicting records with the same issuance are ambiguous.
                let mut unique = BTreeMap::new();
                for row in std::mem::take(&mut a.items) {
                    valid(
                        token(&row.id, 128)
                            && text(&row.issuer, 256)
                            && (!row.description.trim().is_empty()
                                && row.description.len() <= 4096
                                && row
                                    .description
                                    .chars()
                                    .all(|c| !c.is_control() || matches!(c, '\n' | '\t' | '\r')))
                            && [row.issued_at, row.starts_at, row.ends_at]
                                .iter()
                                .copied()
                                .all(supported)
                            && row.issued_at <= e.source_at
                            && row.starts_at < row.ends_at
                            && row.supersedes.as_ref().is_none_or(|r| {
                                token(&r.id, 128)
                                    && supported(r.issued_at)
                                    && r.issued_at < row.issued_at
                            }),
                    )?;
                    let key = (row.id.clone(), row.issued_at);
                    if let Some(old) = unique.get(&key) {
                        valid(*old == row)?;
                    } else {
                        unique.insert(key, row);
                    }
                }
                a.items = unique.into_values().collect();
            }
        }
        // A later retrieval of the same historical observation must not make it new.
        let basis_time = if key.basis == Some(Basis::Observation) {
            e.source_at
        } else {
            fetched
        };
        let expires = (basis_time + key.product.ttl()).min(e.valid_until);
        Ok(Self {
            key: key.clone(),
            envelope: e,
            fetched,
            expires,
        })
    }
    pub(crate) fn data(&self) -> &Data {
        &self.envelope.data
    }
    pub(crate) fn source_at(&self) -> i64 {
        self.envelope.source_at
    }
    pub(crate) fn source_revision(&self) -> &str {
        &self.envelope.source_revision
    }
    pub(crate) fn zone(&self) -> &str {
        &self.envelope.zone
    }
    pub(crate) fn valid_from(&self) -> i64 {
        self.envelope.valid_from
    }
    pub(crate) fn valid_until(&self) -> i64 {
        self.envelope.valid_until
    }
    pub(crate) fn key(&self) -> &CacheKey {
        &self.key
    }
    pub(crate) fn fetched_at(&self) -> i64 {
        self.fetched
    }
    pub(crate) fn expires_at(&self) -> i64 {
        self.expires
    }
    pub(super) fn encoded(&self) -> Result<Vec<u8>, WeatherError> {
        let result = serde_json::to_vec(&self.envelope).map_err(|_| WeatherError::Invalid)?;
        valid(result.len() <= MAX_BODY)?;
        Ok(result)
    }
    pub(crate) fn freshness(&self, now: i64) -> Freshness {
        if now < self.fetched || now >= self.expires {
            Freshness::Stale
        } else if now < self.valid_from()
            && matches!(
                self.key.product,
                Product::Current | Product::AirQuality | Product::Alerts
            )
        {
            Freshness::NotYetValid
        } else {
            Freshness::Fresh
        }
    }
    pub(crate) fn alert_state(&self, now: i64) -> AlertState {
        let Data::Alerts(a) = self.data() else {
            return AlertState::Unknown;
        };
        if self.freshness(now) != Freshness::Fresh || now < self.valid_from() {
            return AlertState::Unknown;
        }
        // A later bulletin for the same official ID replaces the earlier issue, even on withdrawal.
        let mut latest = BTreeMap::new();
        for item in &a.items {
            latest.insert(item.id.as_str(), item);
        }
        let superseded: std::collections::BTreeSet<_> = a
            .items
            .iter()
            .filter_map(|i| i.supersedes.as_ref().map(|r| (r.id.as_str(), r.issued_at)))
            .collect();
        let n = latest
            .values()
            .filter(|i| {
                !superseded.contains(&(i.id.as_str(), i.issued_at))
                    && !i.withdrawn
                    && i.starts_at <= now
                    && now < i.ends_at
            })
            .count();
        if n > 0 {
            AlertState::Active(n)
        } else if a.status == AlertCoverage::ExplicitNone {
            AlertState::NoneReported
        } else {
            AlertState::Unknown
        }
    }
}
