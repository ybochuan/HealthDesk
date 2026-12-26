//! Strict, versioned, public-city-only wire contract. No network transport.
use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Deserializer, Serialize};
use sha2::{Digest, Sha256};

pub const MAX_QUERY_BYTES: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Provider {
    VisualCrossing,
    Qweather,
    Weatherapi,
    MetNorway,
    OpenMeteo,
}
impl Provider {
    pub fn id(self) -> &'static str {
        match self {
            Self::VisualCrossing => "visual-crossing",
            Self::Qweather => "qweather",
            Self::Weatherapi => "weatherapi",
            Self::MetNorway => "met-norway",
            Self::OpenMeteo => "open-meteo",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum City {
    Shenzhen,
    Beijing,
}
impl City {
    pub fn id(self) -> &'static str {
        match self {
            Self::Shenzhen => "shenzhen",
            Self::Beijing => "beijing",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Product {
    Current,
    Hourly24,
    Daily7,
    AirCurrent,
    Forecast3,
}
impl Product {
    pub fn id(self) -> &'static str {
        match self {
            Self::Current => "current",
            Self::Hourly24 => "hourly24",
            Self::Daily7 => "daily7",
            Self::AirCurrent => "airCurrent",
            Self::Forecast3 => "forecast3",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Purpose {
    PublicWeatherDisplay,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum ErrorCode {
    #[serde(rename = "weather_service_disabled")]
    Disabled,
    #[serde(rename = "weather_service_contract_invalid")]
    ContractInvalid,
    #[serde(rename = "weather_service_permission_revoked")]
    PermissionRevoked,
    #[serde(rename = "weather_service_license_pending")]
    LicensePending,
    #[serde(rename = "weather_service_rate_limited")]
    RateLimited,
    #[serde(rename = "weather_service_quota_exhausted")]
    QuotaExhausted,
    #[serde(rename = "weather_service_source_unavailable")]
    SourceUnavailable,
    #[serde(rename = "weather_service_circuit_open")]
    CircuitOpen,
    #[serde(rename = "weather_service_expired")]
    Expired,
}
pub type Result<T> = std::result::Result<T, ErrorCode>;
impl From<rusqlite::Error> for ErrorCode {
    fn from(_: rusqlite::Error) -> Self {
        Self::SourceUnavailable
    }
}
impl From<serde_json::Error> for ErrorCode {
    fn from(_: serde_json::Error) -> Self {
        Self::ContractInvalid
    }
}
pub(crate) fn identifier(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 96
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}
// Identity is an out-of-wire synthetic service principal, not a HealthDesk account/member.
pub(crate) fn fixture_identity(s: &str) -> bool {
    identifier(s) && s.starts_with("fixture-install-")
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Query {
    schema_version: u8,
    request_id: String,
    provider_id: Provider,
    city_id: City,
    product: Product,
    purpose: Purpose,
    policy_revision: String,
}
impl Query {
    pub fn parse(input: &[u8]) -> Result<Self> {
        if input.len() > MAX_QUERY_BYTES {
            return Err(ErrorCode::ContractInvalid);
        }
        // Derived struct rejects unknown and duplicate fields and missing/null required fields.
        let q: Self = serde_json::from_slice(input)?;
        // W-S0 v1 has a current-only payload; future products need their own frozen DTO.
        if q.schema_version != 1
            || q.product != Product::Current
            || !identifier(&q.request_id)
            || !identifier(&q.policy_revision)
        {
            return Err(ErrorCode::ContractInvalid);
        }
        Ok(q)
    }
    pub fn provider(&self) -> Provider {
        self.provider_id
    }
    pub fn city(&self) -> City {
        self.city_id
    }
    pub fn product(&self) -> Product {
        self.product
    }
    pub fn request_id(&self) -> &str {
        &self.request_id
    }
    pub fn revision(&self) -> &str {
        &self.policy_revision
    }
    pub(crate) fn digest(&self) -> Result<Vec<u8>> {
        // Hash normalized typed fields; whitespace/order in request JSON is immaterial.
        Ok(Sha256::digest(serde_json::to_vec(self)?).to_vec())
    }
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorEnvelope {
    schema_version: u8,
    request_id: Option<String>,
    status: &'static str,
    code: ErrorCode,
}
impl ErrorEnvelope {
    pub fn new(request_id: Option<&str>, mut code: ErrorCode) -> Self {
        let request_id = request_id.filter(|s| identifier(s)).map(str::to_owned);
        // Never echo malformed input; missing valid request identity means contract-invalid.
        if request_id.is_none() {
            code = ErrorCode::ContractInvalid;
        }
        Self {
            schema_version: 1,
            request_id,
            status: "error",
            code,
        }
    }
}
// Required-but-nullable fields remain explicit in persisted results. The
// deserializer must not treat a missing field as a measured null.
fn nullable<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> std::result::Result<Option<T>, D::Error> {
    Option::<T>::deserialize(deserializer)
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Values {
    #[serde(deserialize_with = "nullable")]
    pub temperature_c: Option<f64>,
    #[serde(deserialize_with = "nullable")]
    pub relative_humidity_pct: Option<f64>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Source {
    pub kind: String,
    pub timezone: String,
    pub source_at: String,
    pub received_at: String,
    pub expires_at: String,
    pub freshness_rule: String,
    pub attribution: String,
    pub license_revision: String,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Normalized {
    pub result_id: String,
    pub source: Source,
    pub values: Values,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Success {
    schema_version: u8,
    request_id: String,
    status: &'static str,
    provider_id: Provider,
    city_id: City,
    product: Product,
    policy_revision: String,
    result_id: String,
    source: Source,
    cache_state: &'static str,
    values: Values,
}
impl Success {
    pub(crate) fn from_normalized(q: &Query, n: Normalized, hit: bool) -> Self {
        Self {
            schema_version: 1,
            request_id: q.request_id.clone(),
            status: "ok",
            provider_id: q.provider_id,
            city_id: q.city_id,
            product: q.product,
            policy_revision: q.policy_revision.clone(),
            result_id: n.result_id,
            source: n.source,
            cache_state: if hit { "hit" } else { "miss" },
            values: n.values,
        }
    }
    // Only the offline delivery fixture inspects the already-typed response.
    #[cfg(test)]
    pub(crate) fn fixture_normalized(&self, q: &Query, hit: bool) -> Result<Normalized> {
        if self.schema_version != 1
            || self.status != "ok"
            || self.request_id != q.request_id
            || self.provider_id != q.provider_id
            || self.city_id != q.city_id
            || self.product != q.product
            || self.policy_revision != q.policy_revision
            || self.cache_state != if hit { "hit" } else { "miss" }
        {
            return Err(ErrorCode::PermissionRevoked);
        }
        Ok(Normalized {
            result_id: self.result_id.clone(),
            source: self.source.clone(),
            values: self.values.clone(),
        })
    }
    pub fn result_id(&self) -> &str {
        &self.result_id
    }
}
pub(crate) fn iso(t: i64) -> Result<String> {
    DateTime::<Utc>::from_timestamp(t, 0)
        .map(|d| d.to_rfc3339_opts(SecondsFormat::Secs, true))
        .ok_or(ErrorCode::ContractInvalid)
}
