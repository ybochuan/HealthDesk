//! E2 official-alert wire candidate; **transient only**, not an active provider.
//! Contract: https://dev.qweather.com/en/docs/api/warning/weather-alert/
//! https://dev.qweather.com/en/docs/api/warning/alert-changes/
//! https://dev.qweather.com/en/docs/terms/attribution/
//! The native caller, not response JSON, supplies the fixed public point and reception
//! time. Neither an empty result nor a missing/expired bulletin proves a safe city.
//! No serialization, network, storage, account/member data, credential or IPC here.
use super::model::{supported, token, valid, WeatherError};
use super::open_meteo::PublicCity;
use chrono::DateTime;
use serde::{de::IgnoredAny, Deserialize, Deserializer};
use std::collections::{BTreeMap, BTreeSet};

const LIMIT: usize = 128 * 1024;
const MAX_ALERTS: usize = 64;
const MAX_PREDECESSORS: usize = 64;
const MAX_ATTRIBUTIONS: usize = 32;
const TTL: i64 = 900;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AlertState {
    Unknown,
    /// Successful source query without returned data, for the queried point only.
    /// Not evidence that there is no official alert in the city, or at the user.
    NoneReturnedAtPoint,
    Active(usize),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum MessageKind {
    Alert,
    Update,
    Cancel,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Urgency {
    Immediate,
    Expected,
    Future,
    Past,
    Unknown,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Severity {
    Unknown,
    Minor,
    Moderate,
    Severe,
    Extreme,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Certainty {
    Observed,
    Likely,
    Possible,
    Unlikely,
    Unknown,
}
#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EventType {
    pub(crate) name: String,
    pub(crate) code: String,
}
#[derive(Debug, Copy, Clone, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ColorCode {
    White,
    Gray,
    Green,
    Blue,
    Yellow,
    Amber,
    Orange,
    Red,
    Purple,
    Black,
}
#[derive(Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AlertColor {
    pub(crate) code: ColorCode,
    pub(crate) red: u8,
    pub(crate) green: u8,
    pub(crate) blue: u8,
    pub(crate) alpha: f64,
}
/// A source message, not a synthesized forecast or a medical assessment.
#[derive(Debug, PartialEq)]
pub(crate) struct Bulletin {
    pub(crate) id: String,
    pub(crate) issuer: Option<String>,
    pub(crate) issued_at: i64,
    pub(crate) kind: MessageKind,
    /// Provider returns IDs only (possibly multiple, possibly absent from this
    /// response). Do not manufacture predecessor issue times.
    pub(crate) predecessors: Vec<String>,
    pub(crate) event: EventType,
    pub(crate) urgency: Option<Urgency>,
    pub(crate) severity: Severity,
    pub(crate) certainty: Option<Certainty>,
    pub(crate) effective_at: i64,
    pub(crate) onset_at: Option<i64>,
    pub(crate) expires_at: i64,
    pub(crate) headline: String,
    pub(crate) description: String,
    pub(crate) criteria: Option<String>,
    pub(crate) response_types: Option<Vec<String>>,
    pub(crate) instruction: Option<String>,
    pub(crate) icon: Option<String>,
    pub(crate) color: Option<AlertColor>,
}
/// Intentionally not convertible to model::Snapshot or deserializable from IPC.
/// metadata.tag is an opaque revision, NOT an issuance/publication time.
pub(crate) struct TransientAlerts {
    city: PublicCity,
    received_at: i64,
    source_tag: String,
    attributions: Vec<String>,
    zero_result: bool,
    alerts: Vec<Bulletin>,
    superseded: BTreeSet<String>,
}
impl TransientAlerts {
    pub(crate) const SOURCE_NAME: &'static str = "QWeather";
    pub(crate) const SOURCE_URL: &'static str = "https://www.qweather.com/";
    pub(crate) fn city(&self) -> PublicCity {
        self.city
    }
    /// Rounded gazetteer point; a city-wide or device-location claim is prohibited.
    pub(crate) fn point_hundredths(&self) -> (u16, u16) {
        self.city.rounded_hundredths()
    }
    pub(crate) fn received_at(&self) -> i64 {
        self.received_at
    }
    pub(crate) fn expires_at(&self) -> i64 {
        self.received_at + TTL
    }
    pub(crate) fn source_tag(&self) -> &str {
        &self.source_tag
    }
    /// Retain ALL source-required strings unchanged, including plain-text URLs.
    pub(crate) fn attributions(&self) -> &[String] {
        &self.attributions
    }
    /// May include withdrawn, superseded, future, or expired messages. Not an
    /// active-warning API. Notification code must use active_at with a fresh clock.
    pub(crate) fn alerts(&self) -> &[Bulletin] {
        &self.alerts
    }
    fn fresh_at(&self, now: i64) -> bool {
        supported(now) && (self.received_at..self.expires_at()).contains(&now)
    }
    pub(crate) fn active_at(&self, now: i64) -> Vec<&Bulletin> {
        if !self.fresh_at(now) {
            return vec![];
        }
        self.alerts
            .iter()
            .filter(|a| {
                a.kind != MessageKind::Cancel
                    && a.urgency != Some(Urgency::Past)
                    && !self.superseded.contains(&a.id)
                    && (a.effective_at..a.expires_at).contains(&now)
            })
            .collect()
    }
    pub(crate) fn state_at(&self, now: i64) -> AlertState {
        if !self.fresh_at(now) {
            return AlertState::Unknown;
        }
        let n = self.active_at(now).len();
        if n > 0 {
            AlertState::Active(n)
        } else if self.zero_result {
            AlertState::NoneReturnedAtPoint
        } else {
            AlertState::Unknown
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireResponse {
    metadata: Metadata,
    alerts: Vec<WireAlert>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Metadata {
    tag: String,
    zero_result: bool,
    attributions: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireMessage {
    code: MessageKind,
    supersedes: Vec<String>,
}
// Require a key to be present even when the documented value is nullable.
fn nullable<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<T>, D::Error> {
    Option::<T>::deserialize(d)
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct WireAlert {
    id: String,
    #[serde(deserialize_with = "nullable")]
    sender_name: Option<String>,
    issued_time: String,
    message_type: WireMessage,
    // Current documented sample includes latestChange:null, but its semantics
    // are not specified. Reject non-null changes until the contract is verified.
    latest_change: Option<IgnoredAny>,
    event_type: EventType,
    #[serde(deserialize_with = "nullable")]
    urgency: Option<Urgency>,
    severity: Severity,
    #[serde(deserialize_with = "nullable")]
    certainty: Option<Certainty>,
    effective_time: String,
    #[serde(deserialize_with = "nullable")]
    onset_time: Option<String>,
    expire_time: String,
    headline: String,
    description: String,
    criteria: Option<String>,
    response_types: Option<Vec<String>>,
    instruction: Option<String>,
    icon: Option<String>,
    color: Option<AlertColor>,
}
fn plain(s: &str, max: usize, multiline: bool) -> bool {
    !s.trim().is_empty()
        && s.len() <= max
        && s.chars().all(|c| {
            (!c.is_control() || multiline && matches!(c, '\n' | '\r' | '\t'))
                && !matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
}
fn time(s: &str) -> Result<i64, WeatherError> {
    // Provider examples use ISO 8601 with minute precision, as well as seconds.
    // Require an explicit known UTC/offset designator. Reject unsupported precision
    // rather than truncate the issuance and accidentally coalesce different events.
    let b = s.as_bytes();
    let minute = matches!(b.len(), 17 | 22);
    let n = if minute { 16 } else { 19 };
    valid(
        matches!(b.len(), 17 | 20 | 22 | 25)
            && b.get(4) == Some(&b'-')
            && b.get(7) == Some(&b'-')
            && b.get(10) == Some(&b'T')
            && b.get(13) == Some(&b':')
            && (minute || b.get(16) == Some(&b':'))
            && (b.get(n..) == Some(&b"Z"[..])
                || b.get(n..).is_some_and(|t| {
                    t.len() == 6
                        && matches!(t[0], b'+' | b'-')
                        && t[3] == b':'
                        && t != b"-00:00"
                        && [t[1], t[2], t[4], t[5]].iter().all(u8::is_ascii_digit)
                }))
            && b.iter()
                .take(n)
                .enumerate()
                .all(|(i, c)| matches!(i, 4 | 7 | 10 | 13 | 16) || c.is_ascii_digit()),
    )?;
    let expanded;
    let s = if minute {
        expanded = format!("{}:00{}", &s[..16], &s[16..]);
        &expanded
    } else {
        s
    };
    let dt = DateTime::parse_from_rfc3339(s).map_err(|_| WeatherError::Invalid)?;
    valid(dt.timestamp_subsec_nanos() == 0 && supported(dt.timestamp()))?;
    Ok(dt.timestamp())
}
impl WireAlert {
    fn validated(self, received: i64) -> Result<Bulletin, WeatherError> {
        let issued_at = time(&self.issued_time)?;
        let effective_at = time(&self.effective_time)?;
        let onset_at = self.onset_time.as_deref().map(time).transpose()?;
        let expires_at = time(&self.expire_time)?;
        let predecessors = self.message_type.supersedes;
        let kind = self.message_type.code;
        valid(
            issued_at <= received
                && issued_at < expires_at
                && effective_at < expires_at
                && self.latest_change.is_none()
                && token(&self.id, 128)
                && predecessors.len() <= MAX_PREDECESSORS
                && (kind == MessageKind::Alert) == predecessors.is_empty()
                && predecessors.iter().all(|p| token(p, 128) && p != &self.id)
                && predecessors.iter().collect::<BTreeSet<_>>().len() == predecessors.len()
                && self
                    .sender_name
                    .as_deref()
                    .is_none_or(|v| v.is_empty() || plain(v, 512, false))
                && plain(&self.event_type.name, 256, false)
                && token(&self.event_type.code, 64)
                && plain(&self.headline, 1024, false)
                && plain(&self.description, 8192, true)
                && self
                    .criteria
                    .as_deref()
                    .is_none_or(|v| plain(v, 8192, true))
                && self
                    .instruction
                    .as_deref()
                    .is_none_or(|v| plain(v, 8192, true))
                && self
                    .response_types
                    .as_ref()
                    .is_none_or(|v| v.len() <= 32 && v.iter().all(|s| token(s, 64)))
                && self.icon.as_deref().is_none_or(|v| token(v, 64))
                && self
                    .color
                    .as_ref()
                    .is_none_or(|c| (0.0..=1.0).contains(&c.alpha)),
        )?;
        Ok(Bulletin {
            id: self.id,
            issuer: self.sender_name,
            issued_at,
            kind,
            predecessors,
            event: self.event_type,
            urgency: self.urgency,
            severity: self.severity,
            certainty: self.certainty,
            effective_at,
            onset_at,
            expires_at,
            headline: self.headline,
            description: self.description,
            criteria: self.criteria,
            response_types: self.response_types,
            instruction: self.instruction,
            icon: self.icon,
            color: self.color,
        })
    }
}
/// Validate a decompressed UTF-8 JSON body. Future transport must separately
/// bound the compressed wire, decompression, scope, credentials and publication.
/// Retain only this response; no prior bulletin or cross-city fallback.
pub(crate) fn decode(
    city: PublicCity,
    body: &[u8],
    received_at: i64,
) -> Result<TransientAlerts, WeatherError> {
    valid(supported(received_at) && !body.is_empty() && body.len() <= LIMIT)?;
    let raw: WireResponse = serde_json::from_slice(body).map_err(|_| WeatherError::Invalid)?;
    valid(
        token(&raw.metadata.tag, 128)
            && !raw.metadata.attributions.is_empty()
            && raw.metadata.attributions.len() <= MAX_ATTRIBUTIONS
            && raw
                .metadata
                .attributions
                .iter()
                .all(|a| plain(a, 4096, true))
            && raw.alerts.len() <= MAX_ALERTS
            && (!raw.metadata.zero_result || raw.alerts.is_empty()),
    )?;
    let mut unique = BTreeMap::<String, Bulletin>::new();
    for row in raw.alerts {
        let row = row.validated(received_at)?;
        if let Some(old) = unique.get(&row.id) {
            // One message ID must have a single unambiguous meaning in a response.
            valid(old == &row)?;
        } else {
            unique.insert(row.id.clone(), row);
        }
    }
    let mut superseded = BTreeSet::new();
    for row in unique.values() {
        for pred in &row.predecessors {
            // Explicit older ID is valid even if absent from this response. Known
            // predecessor must be strictly earlier; rejects cycles and reversals.
            valid(
                unique
                    .get(pred)
                    .is_none_or(|old| old.issued_at < row.issued_at),
            )?;
            superseded.insert(pred.clone());
        }
    }
    // A later message supersedes its predecessors at issuance, independent of
    // the replacement event's effective time or the cancellation's own expiry.
    // Missing messages never resurrect a superseded item within this response.
    Ok(TransientAlerts {
        city,
        received_at,
        source_tag: raw.metadata.tag,
        attributions: raw.metadata.attributions,
        zero_result: raw.metadata.zero_result,
        alerts: unique.into_values().collect(),
        superseded,
    })
}

#[cfg(test)]
#[path = "qweather_alerts_tests.rs"]
mod tests;

pub(crate) mod projection;
