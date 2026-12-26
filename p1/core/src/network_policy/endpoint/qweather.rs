//! QWeather request/transport candidate. No production credential read or sender exists.
//! Real owner must supply a separate weather ReadPermit; do not use AI send permissions.
use super::{EndpointPolicy, FrozenRequest, NetworkClass, Operation};
use crate::{
    error_codes as ec,
    network_policy::{
        grants::{Binding, RequestStamp},
        wire::BoundedResponse,
    },
    p4_weather::{
        open_meteo::PublicCity,
        qweather_alerts, qweather_products, qweather_v1,
        qweather_wire::{self, DedicatedHost},
    },
    Result,
};
use std::time::Instant;
use zeroize::Zeroizing;
#[derive(Clone, Copy)]
pub(crate) enum Product {
    Current,
    Hourly24,
    Daily7,
    Air,
    Alerts,
}
impl Product {
    fn extended(self) -> Option<qweather_v1::Product> {
        match self {
            Self::Hourly24 | Self::Daily7 | Self::Air => self.weather(),
            Self::Current | Self::Alerts => None,
        }
    }
    fn weather(self) -> Option<qweather_v1::Product> {
        Some(match self {
            Self::Current => qweather_v1::Product::Current,
            Self::Hourly24 => qweather_v1::Product::Hourly24,
            Self::Daily7 => qweather_v1::Product::Daily7,
            Self::Air => qweather_v1::Product::AirCurrent,
            Self::Alerts => return None,
        })
    }
}
pub(crate) enum Data {
    Weather(qweather_v1::Transient),
    Alerts(qweather_alerts::TransientAlerts),
}
/// First actual product's projection. No upstream tag, station, health advice, links,
/// arbitrary metadata or alert text can leave the native sender.
pub(crate) struct CurrentResult {
    pub(crate) valid_at: i64,
    pub(crate) received_at: i64,
    pub(crate) estimate: crate::p4_weather::model::Current,
}
impl CurrentResult {
    pub(crate) const ATTRIBUTION: &'static str = "Weather data: QWeather";
    pub(crate) const ATTRIBUTION_URL: &'static str =
        "https://developer.qweather.com/attribution.html";
    /// Current is a model estimate, not a measurement; its source-valid time
    /// bounds display without ever renewing validity from a later receipt.
    pub(crate) fn expires_at(&self) -> i64 {
        self.valid_at.saturating_add(1800)
    }
    pub(crate) fn display_at(&self, now: i64) -> Option<&Self> {
        (self.valid_at <= self.received_at
            && (self.received_at..self.expires_at()).contains(&now))
            .then_some(self)
    }
}
pub(crate) struct QWeatherPlan {
    city: PublicCity,
    product: Product,
    request: FrozenRequest,
}
impl QWeatherPlan {
    /// First live candidate: only Current, independently of all other features.
    pub(crate) fn prepare(
        host: &DedicatedHost,
        city: PublicCity,
        product: Product,
    ) -> Result<Self> {
        crate::require_legacy_weather_access()?;
        #[cfg(any(
            test,
            all(
                windows,
                debug_assertions,
                feature = "p4-weather-commercial-live-candidate"
            )
        ))]
        if matches!(product, Product::Current) {
            return Self::candidate(host, city, product);
        }
        let _ = (host, city, product);
        Err(ec::AI_PERMISSION_DENIED)
    }
    /// Separate extended candidate. Current-only capability never permits these products;
    /// each plan freezes exactly one approved public-city product, never Alerts.
    pub(crate) fn prepare_extended(
        host: &DedicatedHost,
        city: PublicCity,
        product: Product,
    ) -> Result<Self> {
        crate::require_legacy_weather_access()?;
        #[cfg(all(
            any(windows, test),
            debug_assertions,
            feature = "p4-weather-qweather-extended-candidate"
        ))]
        if product.extended().is_some() {
            return Self::candidate(host, city, product);
        }
        let _ = (host, city, product);
        Err(ec::AI_PERMISSION_DENIED)
    }
    #[cfg(any(
        test,
        all(
            windows,
            debug_assertions,
            feature = "p4-weather-commercial-live-candidate"
        )
    ))]
    fn candidate(host: &DedicatedHost, city: PublicCity, product: Product) -> Result<Self> {
        crate::require_legacy_weather_access()?;
        let path = match product.weather() {
            Some(p) => qweather_v1::Plan::candidate(host, city, p).path(),
            None => host.alert_at(city).path(),
        };
        let prefix = match product {
            Product::Current | Product::Hourly24 | Product::Daily7 => "/weather/v1",
            Product::Air => "/airquality/v1",
            Product::Alerts => "/weatheralert/v1",
        };
        let origin = format!("https://{}", host.as_str());
        let id = u128::from_str_radix(&crate::id()?, 16).map_err(|_| ec::INTERNAL_UNAVAILABLE)?;
        if id == 0 {
            return Err(ec::INTERNAL_UNAVAILABLE);
        }
        Ok(Self {
            city,
            product,
            request: FrozenRequest {
                endpoint: EndpointPolicy::new(&origin, prefix, NetworkClass::PublicHttps)?,
                operation: Operation::QWeather(id),
                probe: None,
                analysis: None,
                target: path,
                body: Zeroizing::new(Vec::new()),
            },
        })
    }
    pub(crate) fn target(&self) -> &str {
        self.request.request_target()
    }
    pub(crate) fn origin(&self) -> &str {
        self.request.endpoint().origin()
    }
    pub(crate) fn stamp(
        &self,
        binding: &Binding,
        task: u128,
        expires: Instant,
    ) -> Result<RequestStamp> {
        self.request.stamp(binding, task, expires)
    }
    pub(crate) fn instance(&self) -> u128 {
        self.request
            .qweather_instance()
            .expect("native weather plan")
    }
    #[cfg(all(
        any(windows, test),
        debug_assertions,
        feature = "p4-weather-commercial-live-candidate"
    ))]
    pub(crate) fn execute(
        &self,
        job: &mut crate::network_policy::jobs::Job,
        approved: &RequestStamp,
        live: &dyn Fn() -> Result<crate::network_policy::grants::PolicySnapshot>,
        cancel: &crate::network_policy::transport::CancelHandle,
        resolve: impl FnOnce(
            crate::network_policy::jobs::WeatherKeyPermit,
            &RequestStamp,
            &str,
            &dyn Fn() -> Result<()>,
        ) -> Result<(
            crate::network_policy::credentials::WeatherSendSecret,
            crate::p4_weather_providers::quota::Reservation,
        )>,
    ) -> Result<CurrentResult> {
        crate::require_legacy_weather_access()?;
        if !matches!(self.product, Product::Current) {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        crate::network_policy::transport::execute_qweather(
            job,
            &self.request,
            approved,
            live,
            cancel,
            resolve,
            |r| self.current(r),
            |value| Self::check_current_display(value, chrono::Utc::now().timestamp()),
        )
    }
    fn check_current_display(value: &CurrentResult, now: i64) -> Result<()> {
        if value.display_at(now).is_none() {
            return Err(ec::AI_INCOMPATIBLE_RESPONSE);
        }
        Ok(())
    }
    /// The native owner must authorize this exact plan separately, predebit quota and
    /// resolve a move-only Key permit after verified TLS. Reuse the one-shot guarded
    /// sender; no multi-product batch, retry, persistence or other provider is possible.
    #[cfg(all(
        any(windows, test),
        debug_assertions,
        feature = "p4-weather-qweather-extended-candidate"
    ))]
    pub(crate) fn execute_extended(
        &self,
        job: &mut crate::network_policy::jobs::Job,
        approved: &RequestStamp,
        live: &dyn Fn() -> Result<crate::network_policy::grants::PolicySnapshot>,
        cancel: &crate::network_policy::transport::CancelHandle,
        resolve: impl FnOnce(
            crate::network_policy::jobs::WeatherKeyPermit,
            &RequestStamp,
            &str,
            &dyn Fn() -> Result<()>,
        ) -> Result<(
            crate::network_policy::credentials::WeatherSendSecret,
            crate::p4_weather_providers::quota::Reservation,
        )>,
    ) -> Result<qweather_products::Projection> {
        crate::require_legacy_weather_access()?;
        if self.product.extended().is_none() {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        crate::network_policy::transport::execute_qweather(
            job,
            &self.request,
            approved,
            live,
            cancel,
            resolve,
            |r| self.extended(r),
            |value| Self::check_extended_display(value, chrono::Utc::now().timestamp()),
        )
    }
    fn check_extended_display(value: &qweather_products::Projection, now: i64) -> Result<()> {
        if value.display_at(now).is_none() {
            return Err(ec::AI_INCOMPATIBLE_RESPONSE);
        }
        Ok(())
    }
    fn extended(&self, r: BoundedResponse) -> Result<qweather_products::Projection> {
        let product = self.product.extended().ok_or(ec::AI_PERMISSION_DENIED)?;
        let Data::Weather(data) = self.decoded(r)? else {
            return Err(ec::AI_INCOMPATIBLE_RESPONSE);
        };
        qweather_products::project(self.city, product, data, chrono::Utc::now().timestamp())
            .map_err(|_| ec::AI_INCOMPATIBLE_RESPONSE)
    }
    pub(crate) fn current(&self, r: BoundedResponse) -> Result<CurrentResult> {
        let Data::Weather(data) = self.decoded(r)? else {
            return Err(ec::AI_INCOMPATIBLE_RESPONSE);
        };
        // Only reviewed source-required attribution allowed in the first candidate. Unknown
        // attribution cannot be dropped, transmitted as a dynamic URL or displayed unsafely.
        if data.attributions.len() != 1 || data.attributions[0] != CurrentResult::ATTRIBUTION_URL {
            return Err(ec::AI_INCOMPATIBLE_RESPONSE);
        }
        let qweather_v1::Data::Current { valid_at, estimate } = data.data else {
            return Err(ec::AI_INCOMPATIBLE_RESPONSE);
        };
        Ok(CurrentResult {
            valid_at,
            received_at: data.received_at,
            estimate,
        })
    }
    fn decoded(&self, r: BoundedResponse) -> Result<Data> {
        match r.status {
            200 => {}
            429 => return Err(ec::AI_RATE_LIMITED),
            _ => return Err(ec::AI_REQUEST_REJECTED),
        }
        let now = chrono::Utc::now().timestamp();
        let host = DedicatedHost::parse(self.request.endpoint().host())
            .map_err(|_| ec::AI_AUTHORIZATION_CHANGED)?;
        match self.product.weather() {
            Some(p) => qweather_v1::Plan::candidate(&host, self.city, p)
                .decode(&r.body, r.gzip, now)
                .map(Data::Weather)
                .map_err(|_| ec::AI_INCOMPATIBLE_RESPONSE),
            None => {
                let expanded = if r.gzip {
                    Some(
                        qweather_wire::decompress_gzip(&r.body)
                            .map_err(|_| ec::AI_INCOMPATIBLE_RESPONSE)?,
                    )
                } else {
                    None
                };
                qweather_alerts::decode(self.city, expanded.as_deref().unwrap_or(&r.body), now)
                    .map(Data::Alerts)
                    .map_err(|_| ec::AI_INCOMPATIBLE_RESPONSE)
            }
        }
    }
}
#[cfg(test)]
mod tests;
