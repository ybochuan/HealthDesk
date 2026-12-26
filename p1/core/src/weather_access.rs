//! W-S2 production mode is immutable, selected by this executable, not its
//! renderer, environment, debug feature or old account preferences.
//! All old grants/jobs are process-local. Installing the new executable/restart
//! cannot rehydrate them; the older executable's anti-rollback is a separate
//! signed deployment gate. Merely entering this mode authorizes no new service.
use crate::{error_codes as ec, Result};

pub(crate) enum WeatherAccessMode {
    SharedService,
    #[cfg(test)]
    Compatibility,
}
impl WeatherAccessMode {
    pub(crate) fn old_send_allowed(&self) -> bool {
        match self {
            Self::SharedService => false,
            #[cfg(test)]
            Self::Compatibility => true,
        }
    }
    pub(crate) fn old_write_allowed(&self) -> bool {
        self.old_send_allowed()
    }
    pub(crate) fn fallback_allowed(&self) -> bool {
        false
    }
}
fn mode() -> WeatherAccessMode {
    #[cfg(test)]
    if LEGACY_FIXTURE_DEPTH.with(|depth| depth.get() > 0) {
        return WeatherAccessMode::Compatibility;
    }
    WeatherAccessMode::SharedService
}
/// Discovery only (never a grant). In every real debug/release build this is false.
pub fn legacy_weather_access_available() -> bool {
    mode().old_send_allowed()
}
/// Old direct transport and credential administration are closed in every real build.
pub fn require_legacy_weather_access() -> Result<()> {
    if mode().old_send_allowed() {
        Ok(())
    } else {
        Err(ec::INTERNAL_UNAVAILABLE)
    }
}

#[cfg(test)]
thread_local! {
    static LEGACY_FIXTURE_DEPTH: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
/// Historical regression tests opt in explicitly, on their own test thread.
/// Neither the guard nor any compatibility choice is compiled into real builds.
#[cfg(test)]
pub(crate) struct LegacyWeatherFixture(std::marker::PhantomData<std::rc::Rc<()>>);
#[cfg(test)]
pub(crate) fn legacy_fixture_scope() -> LegacyWeatherFixture {
    LEGACY_FIXTURE_DEPTH.with(|depth| {
        depth.set(depth.get().checked_add(1).expect("fixture nesting"))
    });
    LegacyWeatherFixture(std::marker::PhantomData)
}
#[cfg(test)]
impl Drop for LegacyWeatherFixture {
    fn drop(&mut self) {
        LEGACY_FIXTURE_DEPTH.with(|depth| depth.set(depth.get() - 1));
    }
}

/// Credential registry reserves these exact historical services. Generic OS
/// mutation/read/recovery must not operate on them in shared mode even if a
/// native caller is misrouted. Metadata-only inspection intentionally does not
/// call this function.
pub(crate) fn require_legacy_credential_scope(service: &str) -> Result<()> {
    let id = u128::from_str_radix(service, 16).ok();
    if id == Some(u128::from_be_bytes(*b"weather-qw-v1   "))
        || id == Some(u128::from_be_bytes(*b"weather-api-v1  "))
    {
        require_legacy_weather_access()?;
    }
    Ok(())
}
