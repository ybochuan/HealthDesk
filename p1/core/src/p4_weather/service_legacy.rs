//! Closed first-party migration command contract. The old account-local provider
//! credential row and AI credentials are different scopes. No real deletion,
//! old-key read, transport, migration grant, or OS operations in this module.
use crate::{error_codes as ec, OperationGuard, Result};
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LegacyProvider {
    Qweather,
    Weatherapi,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum LegacyState {
    Unavailable,
    Absent,
    Configured,
    BoundMetadata,
    CleanupPending,
    Unknown,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProviderStatus {
    provider_id: LegacyProvider,
    state: LegacyState,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyStatus {
    schema_version: u8,
    cleanup_available: bool,
    providers: [ProviderStatus; 2],
}
impl LegacyStatus {
    pub fn unavailable() -> Self {
        Self::from_states(LegacyState::Unavailable, LegacyState::Unavailable)
    }
    pub(crate) fn from_states(q: LegacyState, w: LegacyState) -> Self {
        Self {
            schema_version: 1,
            cleanup_available: false,
            providers: [
                ProviderStatus {
                    provider_id: LegacyProvider::Qweather,
                    state: q,
                },
                ProviderStatus {
                    provider_id: LegacyProvider::Weatherapi,
                    state: w,
                },
            ],
        }
    }
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CleanupPrepare {
    provider_id: LegacyProvider,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CleanupConfirm {
    ticket: String,
    confirmed: bool,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CleanupCancel {
    ticket: String,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupPreview {
    ticket: String,
    provider_id: LegacyProvider,
    state: LegacyState,
}
#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
enum FinalState {
    Removed,
    CleanupPending,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupOutcome {
    provider_id: LegacyProvider,
    state: FinalState,
}
// Future native mode selection is not an IPC input. This policy fragment is a
// tested requirement for the coordinated cutover (not yet mounted on legacy
// live entrypoints). Compatibility preserves the existing isolated old gates.
pub(crate) enum WeatherAccessMode {
    Compatibility,
    SharedService,
}
impl WeatherAccessMode {
    pub(crate) fn old_send_allowed(&self) -> bool {
        matches!(self, Self::Compatibility)
    }
    pub(crate) fn old_write_allowed(&self) -> bool {
        matches!(self, Self::Compatibility)
    }
    pub(crate) fn fallback_allowed(&self) -> bool {
        false
    }
}
fn ticket(s: &str) -> Result<()> {
    if !(1..=96).contains(&s.len())
        || !s
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return Err(ec::INPUT_INVALID);
    }
    Ok(())
}
// Real endpoint shapes exist but no ticket mint. A successful old session
// proves only the caller owns the account, never migration/cleanup authority.
pub(crate) fn prepare_closed(g: &OperationGuard, _: CleanupPrepare) -> Result<CleanupPreview> {
    g.check()?;
    Err(ec::INTERNAL_UNAVAILABLE)
}
pub(crate) fn confirm_closed(g: &OperationGuard, r: CleanupConfirm) -> Result<CleanupOutcome> {
    g.check()?;
    ticket(&r.ticket)?;
    Err(ec::INTERNAL_UNAVAILABLE)
}
pub(crate) fn cancel_closed(g: &OperationGuard, r: CleanupCancel) -> Result<()> {
    g.check()?;
    ticket(&r.ticket)?;
    Err(ec::INTERNAL_UNAVAILABLE)
}
