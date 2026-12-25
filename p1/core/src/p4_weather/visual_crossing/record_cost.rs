//! Pure accounting contract for the date-free, single-location Timeline forecast.
//! Official queryCost reference (2026-06-08):
//! https://www.visualcrossing.com/resources/documentation/weather-api/what-is-the-querycost-parameter/
//! Pricing reviewed 2026-12-25: https://www.visualcrossing.com/weather-data-pricing/
//! Anonymous fair-use and application-wide licensing are separate from a registered
//! account's metered records. In particular, a cost of one does not grant an allowance,
//! authorize a network request or allow distributed client installations.
//! No-key guide (2026-10-28):
//! https://www.visualcrossing.com/resources/documentation/weather-api/free-weather-api-no-key/
//! License updated 2026-11: https://www.visualcrossing.com/weather-service-terms/
use super::WeatherError;

const SINGLE_CITY_FORECAST_RECORDS: u32 = 1;
const REGISTERED_FREE_DAILY_RECORD_CEILING: u32 = 1_000;
const REGISTERED_FREE_MONTHLY_RECORD_CEILING: u32 = 30_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ForecastAccess {
    Anonymous,
    RegisteredMetered,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ForecastCostEvidence {
    AnonymousUnreported,
    AnonymousReportedOne,
    // A response accounting field, not proof that the caller had free quota.
    RegisteredMeteredOne,
}

/// Accept only the exact fixed request cost. For anonymous responses absence is
/// not proof of zero cost and cannot be used as a registered metered receipt.
pub(super) fn validate(
    access: ForecastAccess,
    reported: Option<u32>,
) -> Result<ForecastCostEvidence, WeatherError> {
    match (access, reported) {
        (ForecastAccess::Anonymous, None) => Ok(ForecastCostEvidence::AnonymousUnreported),
        (ForecastAccess::Anonymous, Some(SINGLE_CITY_FORECAST_RECORDS)) => {
            Ok(ForecastCostEvidence::AnonymousReportedOne)
        }
        (ForecastAccess::RegisteredMetered, Some(SINGLE_CITY_FORECAST_RECORDS)) => {
            Ok(ForecastCostEvidence::RegisteredMeteredOne)
        }
        _ => Err(WeatherError::Invalid),
    }
}

/// Pure pre-debit calculation for this one fixed registered request only, not
/// for history, multiple locations or anonymous API traffic. Callers must supply
/// authoritative rolling totals and approved conservative local caps, persist the
/// debit atomically before dispatch, and never refund on failure/unknown delivery.
/// There is no ledger, reset, retry, licence check or dispatch in this function.
/// A local cap must not be advertised as a vendor-wide or per-installation allowance.
pub(crate) fn checked_metered_forecast_charge(
    used_daily: u32,
    used_monthly: u32,
    local_daily_limit: u32,
    local_monthly_limit: u32,
) -> Option<(u32, u32)> {
    if used_daily > used_monthly
        || !(1..=REGISTERED_FREE_DAILY_RECORD_CEILING).contains(&local_daily_limit)
        || !(1..=REGISTERED_FREE_MONTHLY_RECORD_CEILING).contains(&local_monthly_limit)
    {
        return None;
    }
    let daily = used_daily.checked_add(SINGLE_CITY_FORECAST_RECORDS)?;
    let monthly = used_monthly.checked_add(SINGLE_CITY_FORECAST_RECORDS)?;
    (daily <= local_daily_limit && monthly <= local_monthly_limit).then_some((daily, monthly))
}
