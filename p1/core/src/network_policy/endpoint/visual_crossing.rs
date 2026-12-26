//! Pending Visual Crossing direct-client request plan: no real transport is exposed.
//! A production app's free quota cannot be multiplied by installing it on many clients.
use super::{EndpointPolicy, FrozenRequest, NetworkClass, Operation};
use crate::{
    error_codes as ec,
    p4_weather::{
        open_meteo::PublicCity,
        visual_crossing::{path, ORIGIN, PREFIX},
    },
    Result,
};
use zeroize::Zeroizing;
pub(crate) struct VisualCrossingPlan {
    request: FrozenRequest,
}
impl VisualCrossingPlan {
    /// Always closed even if another provider is active; this source needs separate
    /// licensing/deployment approval and its own explicit permissions.
    pub(crate) fn prepare(_city: PublicCity) -> Result<Self> {
        crate::require_legacy_weather_access()?;
        Err(ec::AI_PERMISSION_DENIED)
    }
    #[cfg(test)]
    fn candidate(city: PublicCity) -> Result<Self> {
        Ok(Self {
            request: FrozenRequest {
                endpoint: EndpointPolicy::new(ORIGIN, PREFIX, NetworkClass::PublicHttps)?,
                operation: Operation::Weather,
                probe: None,
                analysis: None,
                target: path(city),
                body: Zeroizing::new(Vec::new()),
            },
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_target_release_gate_and_distinct_city_digest() {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        assert!(matches!(
            VisualCrossingPlan::prepare(PublicCity::Shenzhen),
            Err(ec::AI_PERMISSION_DENIED)
        ));
        let a = VisualCrossingPlan::candidate(PublicCity::Shenzhen).unwrap();
        let b = VisualCrossingPlan::candidate(PublicCity::Beijing).unwrap();
        assert_eq!(a.request.host_header(), "weather.visualcrossing.com");
        assert_eq!(a.request.method(), "GET");
        assert!(a.request.body().is_empty());
        assert_eq!(a.request.request_target(), path(PublicCity::Shenzhen));
        assert_ne!(a.request.digest(), b.request.digest());
        assert!(!a.request.request_target().contains("key="));
    }
}
