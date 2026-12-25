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
        qweather_alerts, qweather_v1,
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
pub(crate) struct QWeatherPlan {
    city: PublicCity,
    product: Product,
    request: FrozenRequest,
}
impl QWeatherPlan {
    /// Keep closed independently of unrelated weather or production release flags.
    pub(crate) fn prepare(
        _host: &DedicatedHost,
        _city: PublicCity,
        _product: Product,
    ) -> Result<Self> {
        Err(ec::AI_PERMISSION_DENIED)
    }
    #[cfg(test)]
    fn candidate(host: &DedicatedHost, city: PublicCity, product: Product) -> Result<Self> {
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
