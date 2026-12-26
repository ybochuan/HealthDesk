//! Public CAMS global Air owner uses one frozen GET; no provider key or dynamic target.
use super::{EndpointPolicy, FrozenRequest, NetworkClass, Operation};
use crate::{
    error_codes as ec,
    network_policy::{
        grants::{Binding, PolicySnapshot, RequestStamp},
        jobs::Job,
        transport::{self, CancelHandle},
        wire::BoundedResponse,
    },
    p4_weather::{
        open_meteo::PublicCity,
        open_meteo_air::{parse, path, TransientAir, ORIGIN},
    },
    Result,
};
use std::time::Instant;
use zeroize::Zeroizing;

pub(crate) struct AirPlan {
    city: PublicCity,
    request: FrozenRequest,
}
impl AirPlan {
    pub(crate) fn candidate(city: PublicCity) -> Result<Self> {
        crate::require_legacy_weather_access()?;
        Ok(Self {
            city,
            request: FrozenRequest {
                endpoint: EndpointPolicy::new(ORIGIN, "/v1", NetworkClass::PublicHttps)?,
                operation: Operation::Weather,
                probe: None,
                analysis: None,
                target: path(city),
                body: Zeroizing::new(Vec::new()),
            },
        })
    }
    pub(crate) fn target(&self) -> &str {
        self.request.request_target()
    }
    pub(crate) fn stamp(
        &self,
        binding: &Binding,
        task: u128,
        expires: Instant,
    ) -> Result<RequestStamp> {
        self.request.stamp(binding, task, expires)
    }
    /// Only the debug, manual-candidate owner may issue the fixed request.
    pub(crate) fn execute(
        &self,
        job: &mut Job,
        approved: &RequestStamp,
        live: &dyn Fn() -> Result<PolicySnapshot>,
        cancel: &CancelHandle,
    ) -> Result<TransientAir> {
        crate::require_legacy_weather_access()?;
        if !cfg!(all(debug_assertions, feature = "p4-air-live-candidate")) {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        job.disable_retries();
        transport::execute(job, &self.request, approved, live, cancel, |r| {
            self.decoded(r)
        })
    }
    fn decoded(&self, response: BoundedResponse) -> Result<TransientAir> {
        match response.status {
            200 => parse(self.city, chrono::Utc::now().timestamp(), &response.body)
                .map_err(|_| ec::AI_INCOMPATIBLE_RESPONSE),
            429 => Err(ec::AI_RATE_LIMITED),
            _ => Err(ec::AI_REQUEST_REJECTED),
        }
    }
    #[cfg(test)]
    pub(crate) fn on_loopback(
        &self,
        addr: std::net::SocketAddr,
        job: &mut Job,
        approved: &RequestStamp,
        live: &dyn Fn() -> Result<PolicySnapshot>,
        cancel: &CancelHandle,
    ) -> Result<TransientAir> {
        job.disable_retries();
        transport::forecast_loopback(addr, job, &self.request, approved, live, cancel, |r| {
            self.decoded(r)
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::network_policy::endpoint::open_meteo::ForecastPlan;
    use crate::p4_weather::open_meteo::ForecastProduct;
    #[test]
    fn air_uses_separate_origin_and_frozen_content() {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let plan = AirPlan::candidate(PublicCity::Shenzhen).unwrap();
        assert!(plan.request.body().is_empty());
        assert_eq!(plan.request.method(), "GET");
        assert_eq!(plan.request.host_header(), "air-quality-api.open-meteo.com");
        assert_ne!(
            plan.request.digest(),
            AirPlan::candidate(PublicCity::Beijing)
                .unwrap()
                .request
                .digest()
        );
        let forecast =
            ForecastPlan::candidate(PublicCity::Shenzhen, ForecastProduct::Current).unwrap();
        assert_ne!(forecast.target(), plan.target());
    }
}
