//! Closed QWeather alert **summary projection**. No full warning, actionable
//! official instructions, source authenticity claim, crawler, IPC, notification,
//! member link, storage or transport activation. Future real owner must first
//! authorize the exact point/purpose, perform bounded authenticated transport
//! with header/body/decoded Key-echo rejection, and independently gate delivery.
//! https://dev.qweather.com/docs/api/warning/weather-alert/
//! https://dev.qweather.com/en/docs/api/warning/alert-changes/
//! https://dev.qweather.com/en/docs/api/warning/alert-coverage/
//! https://dev.qweather.com/en/docs/terms/attribution/
use super::{Certainty, ColorCode, MessageKind, Severity, TransientAlerts, Urgency, WeatherError};
use crate::p4_weather::{model::supported, open_meteo::PublicCity};
use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

/// Count source-returned deduplicated active *messages*, not weather events,
/// hazards or all alerts in a city. No result never means safety.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PointSummary {
    Unknown,
    NoneReturnedAtPoint,
    ActiveMessages(usize),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Disclosure {
    /// No original headline/body/criteria/instructions. Not suitable for
    /// immediate decisions, emergency notification or replacing official warnings.
    PointSummaryOnlyNoOfficialInstructions,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Scope {
    PublicReferencePointOnly,
}
/// Reviewed subset of QWeather's bilingual event table. Dynamic event names
/// and unsupported codes never get transmitted or guessed from descriptions.
/// https://dev.qweather.com/docs/api/warning/alert-events/
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Event {
    Typhoon,
    Tornado,
    Rainstorm,
    SnowStorm,
    ColdWave,
    Gale,
    Sandstorm,
    HighTemperature,
    HeatWave,
    Lightning,
    Hail,
    HeavyFog,
    Haze,
    ThunderGust,
    RoadIcing,
    Drought,
    Unclassified,
}
fn event(code: &str, name: &str) -> Event {
    // Code and canonical localized name must agree. No inference by substring,
    // icon, headline, health-related field or unknown provider alias.
    match (code, name) {
        ("1001", "Typhoon" | "台风") => Event::Typhoon,
        ("1002", "Tornado" | "龙卷风") => Event::Tornado,
        ("1003", "Rainstorm" | "暴雨") => Event::Rainstorm,
        ("1004", "Snow Storm" | "暴雪") => Event::SnowStorm,
        ("1005", "Cold Wave" | "寒潮") => Event::ColdWave,
        ("1006", "Gale" | "大风") => Event::Gale,
        ("1007", "Sandstorm" | "沙尘暴") => Event::Sandstorm,
        ("1009", "High Temperature" | "高温") => Event::HighTemperature,
        ("1010", "Heat Wave" | "热浪") => Event::HeatWave,
        ("1014", "Lightning" | "雷电") => Event::Lightning,
        ("1015", "Hail" | "冰雹") => Event::Hail,
        ("1017", "Heavy Fog" | "大雾") => Event::HeavyFog,
        ("1019", "Haze" | "霾") => Event::Haze,
        ("1020", "Thunder Gust" | "雷雨大风") => Event::ThunderGust,
        ("1021", "Road Icing" | "道路结冰") => Event::RoadIcing,
        ("1022", "Drought" | "干旱") => Event::Drought,
        _ => Event::Unclassified,
    }
}
/// Source-reported issuer: exact reviewed labels only. These are not a
/// complete list of authorities for either point, and do not independently
/// authenticate a QWeather bulletin. Other actual issuers need review before
/// display, not truncation, translation or guessing as a local authority.
/// https://weather.sz.gov.cn/xingxigongkai/jigouzhineng/jigougaikuang/mindex.html
/// https://yjglj.beijing.gov.cn/col/col7460/index.html
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Issuer {
    Shenzhen,
    Beijing,
    NotReported,
}
impl Issuer {
    pub(crate) fn original_name(self) -> Option<&'static str> {
        match self {
            Self::Shenzhen => Some("深圳市气象台"),
            Self::Beijing => Some("北京市气象台"),
            Self::NotReported => None,
        }
    }
    fn reviewed(city: PublicCity, name: Option<&str>) -> Result<Self, WeatherError> {
        match (city, name) {
            (_, None | Some("")) => Ok(Self::NotReported),
            (PublicCity::Shenzhen, Some("深圳市气象台")) => Ok(Self::Shenzhen),
            (PublicCity::Beijing, Some("北京市气象台")) => Ok(Self::Beijing),
            _ => Err(WeatherError::Invalid),
        }
    }
}
/// Static forms reviewed in the current official API examples. Preserve every
/// required metadata attribution, byte-for-byte and in provider order. If any
/// item is unfamiliar, do not publish a partial packet or arbitrary URL/note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Attribution {
    ProviderNotice,
    EnglishDelayNotice,
    ChineseDelayNotice,
}
impl Attribution {
    pub(crate) fn text(self) -> &'static str {
        match self {
            Self::ProviderNotice=>"https://developer.qweather.com/attribution.html",
            Self::EnglishDelayNotice=>"Alert data may be delayed or out of date. Refer to official sources for the latest data.",
            Self::ChineseDelayNotice=>"当前预警数据可能存在延迟或信息过时，以官方数据发布为准。",
        }
    }
    fn reviewed(raw: &[String]) -> Result<Vec<Self>, WeatherError> {
        let mut items = Vec::with_capacity(3);
        for item in raw {
            let a = [
                Self::ProviderNotice,
                Self::EnglishDelayNotice,
                Self::ChineseDelayNotice,
            ]
            .into_iter()
            .find(|x| item == x.text())
            .ok_or(WeatherError::Invalid)?;
            if items.contains(&a) {
                return Err(WeatherError::Invalid);
            }
            items.push(a);
        }
        if !items.contains(&Self::ProviderNotice) {
            return Err(WeatherError::Invalid);
        }
        Ok(items)
    }
}
/// Source-message status. Cancellation notice is never active, even within
/// its validity window. Replaced old IDs never reappear if a cancellation
/// notice subsequently expires or is itself superseded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Status {
    Active,
    NotYetEffective,
    Expired,
    Past,
    Superseded,
    Withdrawn,
    /// Old ID mentioned by both updates and cancellations. Not countable as
    /// active; do not invent which branch of the event history is authoritative.
    ReplacedOrWithdrawn,
    CancellationNotice,
    ExpiredCancellationNotice,
}
const REPLACED: u8 = 1;
const WITHDRAWN: u8 = 2;
struct RowBasis {
    issuer: Issuer,
    event: Event,
    severity: Severity,
    urgency: Option<Urgency>,
    certainty: Option<Certainty>,
    color: Option<ColorCode>,
    issued_at: i64,
    effective_at: i64,
    onset_at: Option<i64>,
    expires_at: i64,
    kind: MessageKind,
    replacement: u8,
}
impl RowBasis {
    fn status(&self, earliest: i64, latest: i64) -> Status {
        match self.replacement {
            REPLACED => return Status::Superseded,
            WITHDRAWN => return Status::Withdrawn,
            3 => return Status::ReplacedOrWithdrawn,
            _ => {}
        }
        if self.kind == MessageKind::Cancel {
            return if latest >= self.expires_at {
                Status::ExpiredCancellationNotice
            } else {
                Status::CancellationNotice
            };
        }
        if self.urgency == Some(Urgency::Past) {
            return Status::Past;
        }
        // Within tolerated integer-second clock skew, a message is active
        // only in the intersection of both times. Never activate early or
        // keep a message active after either clock reached its end.
        if latest >= self.expires_at {
            return Status::Expired;
        }
        if earliest < self.effective_at {
            return Status::NotYetEffective;
        }
        Status::Active
    }
    fn row(&self, earliest: i64, latest: i64) -> Row {
        Row {
            event: self.event,
            issuer: self.issuer,
            severity: self.severity,
            urgency: self.urgency,
            certainty: self.certainty,
            source_color: self.color,
            issued_at: self.issued_at,
            effective_at: self.effective_at,
            onset_at: self.onset_at,
            expires_at: self.expires_at,
            status: self.status(earliest, latest),
        }
    }
}
/// Closed constant/scalar projection; no source ID, tag, predecessor string,
/// event-name string, headline/description/instruction/criteria or provider URL.
/// Severity and color are separate provider-reported labels, not app scores.
pub(crate) struct Row {
    pub(crate) event: Event,
    pub(crate) issuer: Issuer,
    pub(crate) severity: Severity,
    pub(crate) urgency: Option<Urgency>,
    pub(crate) certainty: Option<Certainty>,
    pub(crate) source_color: Option<ColorCode>,
    pub(crate) issued_at: i64,
    pub(crate) effective_at: i64,
    pub(crate) onset_at: Option<i64>,
    pub(crate) expires_at: i64,
    pub(crate) status: Status,
}
/// Counts unresolved fields among the displayed source messages, NOT proof of
/// source coverage/completeness. Null and explicit Unknown remain distinguishable
/// in Row. Even zero unresolved fields leave this only a summary without text.
#[derive(Default)]
pub(crate) struct Partial {
    pub(crate) missing_issuer: usize,
    pub(crate) unclassified_event: usize,
    pub(crate) unknown_urgency: usize,
    pub(crate) unknown_certainty: usize,
    pub(crate) unknown_severity: usize,
}
pub(crate) struct Display {
    pub(crate) summary: PointSummary,
    pub(crate) scope: Scope,
    pub(crate) disclosure: Disclosure,
    pub(crate) source_name: &'static str,
    pub(crate) source_url: &'static str,
    /// Static city-level official information entry, not the dynamic affected
    /// area, not a claim that this authority issued every returned message.
    pub(crate) official_reference_url: &'static str,
    pub(crate) city: PublicCity,
    pub(crate) point_hundredths: (u16, u16),
    pub(crate) received_at: i64,
    pub(crate) display_until: i64,
    pub(crate) attributions: Vec<Attribution>,
    pub(crate) rows: Vec<Row>,
    pub(crate) partial: Partial,
}
/// One transient native representation (no Serialize/Clone/storage). Caller
/// still must validate actual frozen source/identity/revision, exact receipt
/// and real OS lifecycle on every delivery; raw provider data is dropped.
pub(crate) struct Projection {
    city: PublicCity,
    received_at: i64,
    display_until: i64,
    zero_result: bool,
    attributions: Vec<Attribution>,
    rows: Vec<RowBasis>,
    anchor_wall: i64,
    anchor_mono: Instant,
    deadline: Instant,
    last_wall: i64,
    last_mono: Instant,
    retired: bool,
}
impl Projection {
    pub(crate) fn revoke(&mut self) {
        self.retired = true;
        self.rows.clear();
        self.attributions.clear();
    }
    pub(crate) fn display_at(
        &mut self,
        expected_city: PublicCity,
        wall: i64,
        mono: Instant,
    ) -> Option<Display> {
        // Native response expiry cannot be reset by a backwards wall clock,
        // a backwards monotonic sample or switching away and back. Require wall
        // and monotonic elapsed time to agree to second-resolution (2 s margin),
        // otherwise conservatively drop. This is not the owner's authority gate.
        if self.retired
            || self.city != expected_city
            || !supported(wall)
            || wall < self.last_wall
            || mono < self.last_mono
            || wall >= self.display_until
            || mono >= self.deadline
        {
            self.revoke();
            return None;
        }
        let Some(estimated) = mono
            .checked_duration_since(self.anchor_mono)
            .and_then(|duration| i64::try_from(duration.as_secs()).ok())
            .and_then(|elapsed| self.anchor_wall.checked_add(elapsed))
        else {
            self.revoke();
            return None;
        };
        if wall.abs_diff(estimated) > 2 {
            self.revoke();
            return None;
        }
        self.last_wall = wall;
        self.last_mono = mono;
        let earliest = wall.min(estimated);
        let latest = wall.max(estimated);
        let rows: Vec<_> = self.rows.iter().map(|r| r.row(earliest, latest)).collect();
        let active = rows.iter().filter(|r| r.status == Status::Active).count();
        let summary = if active != 0 {
            PointSummary::ActiveMessages(active)
        } else if self.zero_result && rows.is_empty() {
            PointSummary::NoneReturnedAtPoint
        } else {
            PointSummary::Unknown
        };
        let mut partial = Partial::default();
        for r in &rows {
            partial.missing_issuer += usize::from(r.issuer == Issuer::NotReported);
            partial.unclassified_event += usize::from(r.event == Event::Unclassified);
            partial.unknown_urgency +=
                usize::from(matches!(r.urgency, None | Some(Urgency::Unknown)));
            partial.unknown_certainty +=
                usize::from(matches!(r.certainty, None | Some(Certainty::Unknown)));
            partial.unknown_severity += usize::from(r.severity == Severity::Unknown);
        }
        Some(Display {
            summary,
            scope: Scope::PublicReferencePointOnly,
            disclosure: Disclosure::PointSummaryOnlyNoOfficialInstructions,
            source_name: TransientAlerts::SOURCE_NAME,
            source_url: TransientAlerts::SOURCE_URL,
            official_reference_url: match self.city {
                PublicCity::Shenzhen => "https://weather.sz.gov.cn/",
                PublicCity::Beijing => "https://yjglj.beijing.gov.cn/col/col7460/index.html",
            },
            city: self.city,
            point_hundredths: self.city.rounded_hundredths(),
            received_at: self.received_at,
            display_until: self.display_until,
            attributions: self.attributions.clone(),
            rows,
            partial,
        })
    }
}
/// Native-only candidate, not an activation gate. Source point comes solely
/// from the already frozen QWeather request and never from provider strings.
/// `receipt_mono` must be captured by the native owner together with
/// source.received_at() at actual response receipt, BEFORE decoding or
/// projection. It is not a caller-supplied epoch or a fresh sample at
/// projection time. No real source-license/display/coverage approval can
/// be inferred from this helper or its clock checks.
pub(crate) fn project(
    expected_city: PublicCity,
    source: TransientAlerts,
    receipt_mono: Instant,
    now_wall: i64,
    now_mono: Instant,
) -> Result<Projection, WeatherError> {
    let received_at = source.received_at();
    let display_until = source.expires_at();
    if source.city() != expected_city
        || !supported(now_wall)
        || !(received_at..display_until).contains(&now_wall)
    {
        return Err(WeatherError::Invalid);
    }
    let estimated = now_mono
        .checked_duration_since(receipt_mono)
        .and_then(|duration| i64::try_from(duration.as_secs()).ok())
        .and_then(|elapsed| received_at.checked_add(elapsed))
        .ok_or(WeatherError::Invalid)?;
    // Wall/monotonic receipt agreement precedes projection. Re-anchoring at
    // decode/project time would allow a delayed response and a rolled-back
    // wall clock to acquire a longer lifespan than the original receipt.
    let ttl = display_until
        .checked_sub(received_at)
        .and_then(|seconds| u64::try_from(seconds).ok())
        .ok_or(WeatherError::Invalid)?;
    let deadline = receipt_mono
        .checked_add(Duration::from_secs(ttl))
        .ok_or(WeatherError::Invalid)?;
    if now_wall.abs_diff(estimated) > 2 || now_mono >= deadline {
        return Err(WeatherError::Invalid);
    }
    let attributions = Attribution::reviewed(source.attributions())?;
    let mut replacements: BTreeMap<&str, u8> = BTreeMap::new();
    for b in source.alerts() {
        let flag = match b.kind {
            MessageKind::Update => REPLACED,
            MessageKind::Cancel => WITHDRAWN,
            MessageKind::Alert => 0,
        };
        for id in &b.predecessors {
            *replacements.entry(id.as_str()).or_default() |= flag;
        }
    }
    let mut rows = Vec::with_capacity(source.alerts().len());
    for b in source.alerts() {
        rows.push(RowBasis {
            issuer: Issuer::reviewed(expected_city, b.issuer.as_deref())?,
            event: event(&b.event.code, &b.event.name),
            severity: b.severity,
            urgency: b.urgency,
            certainty: b.certainty,
            color: b.color.as_ref().map(|c| c.code),
            issued_at: b.issued_at,
            effective_at: b.effective_at,
            onset_at: b.onset_at,
            expires_at: b.expires_at,
            kind: b.kind,
            replacement: replacements.get(b.id.as_str()).copied().unwrap_or(0),
        });
    }
    Ok(Projection {
        city: expected_city,
        received_at,
        display_until,
        zero_result: source.zero_result,
        attributions,
        rows,
        anchor_wall: received_at,
        anchor_mono: receipt_mono,
        deadline,
        last_wall: now_wall,
        last_mono: now_mono,
        retired: false,
    })
}
#[cfg(test)]
#[path = "projection_tests.rs"]
mod tests;
