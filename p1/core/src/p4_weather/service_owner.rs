//! Native weather-service owner, wired to existing application invalidation hooks.
//! No approved first-party endpoint or service identity: every real action is
//! deliberately unavailable. The only grant constructor remains test-only.
use super::{
    contract::{City, Product, Provider},
    service_runtime::Runtime,
};
use crate::{error_codes as ec, OperationGuard, Result};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherServiceCapabilities {
    schema_version: u8,
    mode: &'static str,
    runtime_available: bool,
    actual_authorization: bool,
    policy_revision: Option<&'static str>,
    allowed_providers: [Provider; 0],
    allowed_cities: [City; 0],
    allowed_products: [Product; 0],
    display: bool,
    operational_cache: bool,
    archive_new: bool,
    private_backup: bool,
    authorized_family_restore: bool,
    derived_export: bool,
    reason: &'static str,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ServiceSelection {
    provider_id: Provider,
    city_id: City,
    product: Product,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ServiceStart {
    ticket: String,
    confirmed: bool,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ServiceCancel {
    ticket: String,
}
fn checked_ticket(s: &str) -> Result<()> {
    if !(1..=96).contains(&s.len())
        || !s
            .bytes()
            .all(|v| v.is_ascii_alphanumeric() || matches!(v, b'-' | b'_'))
    {
        return Err(ec::INPUT_INVALID);
    }
    Ok(())
}
#[derive(Default)]
pub struct WeatherServiceOwner(Runtime);
impl WeatherServiceOwner {
    pub fn capabilities(&self, main_window: bool) -> WeatherServiceCapabilities {
        // Local discovery is safe before login and does not inspect a token,
        // settings, archive, service status cache or existing credentials.
        WeatherServiceCapabilities {
            schema_version: 1,
            mode: "disabled",
            runtime_available: false,
            actual_authorization: false,
            policy_revision: None,
            allowed_providers: [],
            allowed_cities: [],
            allowed_products: [],
            display: false,
            operational_cache: false,
            archive_new: false,
            private_backup: false,
            authorized_family_restore: false,
            derived_export: false,
            reason: if main_window {
                "not-connected"
            } else {
                "window-unavailable"
            },
        }
    }
    pub fn prepare(&self, guard: &OperationGuard, _selection: ServiceSelection) -> Result<()> {
        guard.check()?;
        Err(ec::INTERNAL_UNAVAILABLE)
    }
    pub fn start(&self, guard: &OperationGuard, request: ServiceStart) -> Result<()> {
        guard.check()?;
        checked_ticket(&request.ticket)?;
        Err(ec::INTERNAL_UNAVAILABLE)
    }
    pub fn cancel(&self, guard: &OperationGuard, request: ServiceCancel) -> Result<()> {
        guard.check()?;
        checked_ticket(&request.ticket)?;
        // No real prepared ticket exists in this candidate. Never interpret a
        // renderer string as a test owner handle. Native lifecycle revocation
        // below is independent of any positive operation guard or clock.
        Err(ec::INTERNAL_UNAVAILABLE)
    }
    pub fn invalidate(&self) -> Result<()> {
        self.0.invalidate().map_err(|_| ec::INTERNAL_UNAVAILABLE)
    }
    pub fn prune_expired(&self) {
        let _ = self.0.state();
    }
    #[cfg(test)]
    pub(super) fn fixture(wall: i64, mono: u64) -> Self {
        Self(Runtime::fixture(wall, mono))
    }
    #[cfg(test)]
    pub(super) fn fixture_runtime(&self) -> &Runtime {
        &self.0
    }
}
