//! Native account authentication for closed first-party weather legacy migration.
//! Read status only when the reviewed old metadata implementation is compiled;
//! otherwise explicitly unavailable. No OS credential call or actual cleanup mint.
use super::service_legacy::{
    self, CleanupCancel, CleanupConfirm, CleanupOutcome, CleanupPrepare, CleanupPreview,
    LegacyStatus,
};
use crate::{Accounts, Result};
impl Accounts {
    pub fn p4_weather_legacy_status(&mut self, token: &str) -> Result<LegacyStatus> {
        let auth = self.capture_account(token)?;
        #[cfg(any(
            test,
            all(
                windows,
                debug_assertions,
                feature = "p4-weather-credentials-candidate"
            )
        ))]
        {
            self.weather_legacy_metadata(&auth)
        }
        #[cfg(not(any(
            test,
            all(
                windows,
                debug_assertions,
                feature = "p4-weather-credentials-candidate"
            )
        )))]
        {
            self.revalidate_account(&auth)?;
            Ok(LegacyStatus::unavailable())
        }
    }
    pub fn p4_weather_legacy_prepare(
        &mut self,
        token: &str,
        request: CleanupPrepare,
    ) -> Result<CleanupPreview> {
        let auth = self.capture_account(token)?;
        self.with_network_account(&auth, |_, _, g| service_legacy::prepare_closed(g, request))
    }
    pub fn p4_weather_legacy_confirm(
        &mut self,
        token: &str,
        request: CleanupConfirm,
    ) -> Result<CleanupOutcome> {
        let auth = self.capture_account(token)?;
        self.with_network_account(&auth, |_, _, g| service_legacy::confirm_closed(g, request))
    }
    pub fn p4_weather_legacy_cancel(&mut self, token: &str, request: CleanupCancel) -> Result<()> {
        let auth = self.capture_account(token)?;
        self.with_network_account(&auth, |_, _, g| service_legacy::cancel_closed(g, request))
    }
}
