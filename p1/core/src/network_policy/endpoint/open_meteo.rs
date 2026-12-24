//! Open-Meteo candidate: no user input for hosts, geolocation, fields, date, model, headers or Key.
//! Access to the public free service is not implied by its data licence. Keep the
//! owner/usage gate closed until approved deployment, quota & attribution are implemented.
use super::{EndpointPolicy, FrozenRequest, NetworkClass, Operation};
use crate::network_policy::{
    grants::{Binding, PolicySnapshot, RequestStamp},
    jobs::Job,
    transport::{self, CancelHandle},
};
use crate::p4_weather::open_meteo::{decode, ForecastProduct, PublicCity, TransientForecast};
use crate::{error_codes as ec, Result};
use std::time::Instant;
use zeroize::Zeroizing;

const ORIGIN: &str = "https://api.open-meteo.com";
const PROVIDER_RELEASED: bool = false;

// Combining request grammar and decoder makes a cross-city/product response swap impossible
// for this owner. There is no externally supplied canonical request or validation callback.
pub(crate) struct ForecastPlan {
    city: PublicCity,
    product: ForecastProduct,
    request: FrozenRequest,
}
impl ForecastPlan {
    /// Preview only after separate legal/coverage/usage approval; the ordinary build is disabled.
    pub(crate) fn prepare(city: PublicCity, product: ForecastProduct) -> Result<Self> {
        if !PROVIDER_RELEASED {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        Self::candidate(city, product)
    }
    fn candidate(city: PublicCity, product: ForecastProduct) -> Result<Self> {
        let endpoint = EndpointPolicy::new(ORIGIN, "/v1", NetworkClass::PublicHttps)?;
        let (lat, lon) = city.rounded_hundredths();
        let coord = |n: u16| format!("{}.{:02}", n / 100, n % 100);
        let fields=match product {
            ForecastProduct::Current=>"current=temperature_2m,relative_humidity_2m,wind_speed_10m,weather_code&temperature_unit=celsius&wind_speed_unit=ms",
            ForecastProduct::Hourly24=>"hourly=temperature_2m,precipitation,weather_code&forecast_hours=24&temperature_unit=celsius&precipitation_unit=mm",
            ForecastProduct::Daily7=>"daily=temperature_2m_min,temperature_2m_max,precipitation_sum&forecast_days=7&temperature_unit=celsius&precipitation_unit=mm",
        };
        let target=format!("/v1/forecast?latitude={}&longitude={}&timezone=Asia%2FShanghai&timeformat=unixtime&{fields}",coord(lat),coord(lon));
        Ok(Self {
            city,
            product,
            request: FrozenRequest {
                endpoint,
                operation: Operation::Weather,
                probe: None,
                analysis: None,
                target,
                body: Zeroizing::new(Vec::new()),
            },
        })
    }
    pub(crate) fn stamp(
        &self,
        binding: &Binding,
        task_id: u128,
        expires_at: Instant,
    ) -> Result<RequestStamp> {
        self.request.stamp(binding, task_id, expires_at)
    }
    pub(crate) fn execute(
        &self,
        job: &mut Job,
        approved: &RequestStamp,
        live: &dyn Fn() -> Result<PolicySnapshot>,
        cancel: &CancelHandle,
    ) -> Result<TransientForecast> {
        if !PROVIDER_RELEASED {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        transport::execute(job, &self.request, approved, live, cancel, |response| {
            if response.status != 200 {
                return Err(ec::AI_REQUEST_REJECTED);
            }
            // A local reception timestamp labels collection only, not source issuance.
            decode(
                self.city,
                self.product,
                &response.body,
                chrono::Utc::now().timestamp(),
            )
            .map_err(|_| ec::AI_INCOMPATIBLE_RESPONSE)
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::network_policy::grants::Purpose;
    #[test]
    fn release_gate_is_closed_and_forecast_request_scopes_content() {
        let first =
            ForecastPlan::candidate(PublicCity::Shenzhen, ForecastProduct::Current).unwrap();
        assert!(matches!(
            ForecastPlan::prepare(PublicCity::Shenzhen, ForecastProduct::Current),
            Err(ec::AI_PERMISSION_DENIED)
        ));
        let req = &first.request;
        assert_eq!(req.purpose(), Purpose::WeatherQuery);
        assert_eq!(req.host_header(), "api.open-meteo.com");
        assert_eq!(req.method(), "GET");
        assert!(req.body().is_empty());
        assert_eq!(req.request_target(),"/v1/forecast?latitude=22.55&longitude=114.07&timezone=Asia%2FShanghai&timeformat=unixtime&current=temperature_2m,relative_humidity_2m,wind_speed_10m,weather_code&temperature_unit=celsius&wind_speed_unit=ms");
        for (city, p, marker) in [
            (
                PublicCity::Beijing,
                ForecastProduct::Current,
                "latitude=39.91",
            ),
            (
                PublicCity::Shenzhen,
                ForecastProduct::Hourly24,
                "forecast_hours=24",
            ),
            (
                PublicCity::Shenzhen,
                ForecastProduct::Daily7,
                "forecast_days=7",
            ),
        ] {
            let other = ForecastPlan::candidate(city, p).unwrap();
            assert_ne!(req.digest(), other.request.digest());
            assert!(other.request.request_target().contains(marker));
        }
    }
}
