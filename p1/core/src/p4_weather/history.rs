//! W12 admission boundary. This is not a member archive, export permission, or IPC.
//! A native adapter identifies itself independently of the data it has decoded.
use super::model::{Basis, Data, Freshness, Product, Snapshot};

#[derive(Clone, Copy)]
pub(super) enum NativeOrigin {
    OpenMeteo,
    QWeather,
    #[cfg(test)]
    OwnedFixture,
}

#[derive(Debug, PartialEq)]
pub(super) enum Ineligible {
    NoReviewedArchivalRights,
    WrongProductOrProvenance,
    NoValueOrStale,
}

/// Immutable owned *projection*, not a cache reference or an IPC input. No
/// Deserialize: bytes from a renderer or a restored archive cannot mint eligibility.
#[derive(Debug)]
pub(super) struct FrozenWeather {
    pub(super) provider: &'static str,
    pub(super) terms_version: &'static str,
    pub(super) credit: &'static str,
    pub(super) city: String,
    pub(super) zone: String,
    pub(super) city_day: String,
    pub(super) revision: String,
    pub(super) basis: Basis,
    /// Observation time for observations; issue/model time for model estimates.
    pub(super) source_at: i64,
    pub(super) valid_from: i64,
    pub(super) valid_until: i64,
    pub(super) fetched_at: i64,
    pub(super) temperature_c: Option<f64>,
    pub(super) humidity_pct: Option<f64>,
}

struct Rights {
    provider: &'static str,
    terms: &'static str,
    credit: &'static str,
}
impl NativeOrigin {
    fn archival_rights(self) -> Option<Rights> {
        match self {
            Self::OpenMeteo | Self::QWeather => None,
            // An authored, unrestricted fixture, *not* an invented licence for vendor data.
            #[cfg(test)]
            Self::OwnedFixture => Some(Rights {
                provider: "healthdesk-owned-fixture",
                terms: "fixture-unrestricted-v1",
                credit: "HealthDesk synthetic fixture; no real weather",
            }),
        }
    }
}

/// Currently no real producer can succeed. Zero cache TTL, public visibility, account
/// networking permission or a licence string in a provider response aren't archival rights.
pub(super) fn freeze(
    origin: NativeOrigin,
    s: &Snapshot,
    now: i64,
) -> Result<FrozenWeather, Ineligible> {
    let rights = origin
        .archival_rights()
        .ok_or(Ineligible::NoReviewedArchivalRights)?;
    let k = s.key();
    let Data::Current(current) = s.data() else {
        return Err(Ineligible::WrongProductOrProvenance);
    };
    if k.provider != rights.provider
        || k.product != Product::Current
        || !matches!(current.basis, Basis::Observation | Basis::ModelEstimate)
    {
        return Err(Ineligible::WrongProductOrProvenance);
    }
    let values = &current.values;
    // Validity ranges can cross midnight. Never attach a second-day observation
    // to the first day's journal just because the provider used one envelope.
    let zone = jiff_tzdb::get(s.zone()).and_then(|(_, raw)| tz::TimeZone::from_tz_data(raw).ok());
    let local_day_matches =
        zone.is_some_and(|z| super::model::day_at(&z, now).is_ok_and(|d| d.to_string() == k.day));
    if s.freshness(now) != Freshness::Fresh
        || !local_day_matches
        || (values.temperature_c.is_none() && values.humidity_pct.is_none())
    {
        return Err(Ineligible::NoValueOrStale);
    }
    Ok(FrozenWeather {
        provider: rights.provider,
        terms_version: rights.terms,
        credit: rights.credit,
        city: k.city.clone(),
        zone: s.zone().into(),
        city_day: k.day.clone(),
        revision: s.source_revision().into(),
        basis: current.basis,
        source_at: s.source_at(),
        valid_from: s.valid_from(),
        valid_until: s.valid_until(),
        fetched_at: s.fetched_at(),
        temperature_c: values.temperature_c,
        humidity_pct: values.humidity_pct,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::p4_weather::model::CacheKey;
    use serde_json::{json, Value};
    const T: i64 = 1798041600;
    const P: &str = "healthdesk-owned-fixture";

    fn decoded(provider: &str, basis: Basis, values: Value) -> Snapshot {
        let key = CacheKey::for_basis(provider, "101", Product::Current, "2026-12-24", Some(basis))
            .unwrap();
        let bytes = serde_json::to_vec(
            &json!({"provider":provider,"city":"101","zone":"Asia/Shanghai",
            "valid_from":T,"valid_until":T+86400,"source_at":T+5,"source_revision":"r4",
            "data":{"current":{"basis":basis,"values":values}}}),
        )
        .unwrap();
        Snapshot::decode(&key, &bytes, T + 9).unwrap()
    }

    #[test]
    fn real_providers_not_enabled_even_with_valid_normalized_facts() {
        for (origin, provider) in [
            (NativeOrigin::OpenMeteo, "open-meteo"),
            (NativeOrigin::QWeather, "qweather"),
        ] {
            let snapshot = decoded(provider, Basis::ModelEstimate, json!({"temperature_c":2.}));
            assert_eq!(
                freeze(origin, &snapshot, T + 10).unwrap_err(),
                Ineligible::NoReviewedArchivalRights
            );
            assert_eq!(
                freeze(NativeOrigin::OwnedFixture, &snapshot, T + 10).unwrap_err(),
                Ineligible::WrongProductOrProvenance
            );
        }
    }

    #[test]
    fn projection_outlives_source_without_relabeling_times_missing_values_or_basis() {
        let frozen = {
            let snapshot = decoded(P, Basis::ModelEstimate, json!({"temperature_c":0.0}));
            freeze(NativeOrigin::OwnedFixture, &snapshot, T + 10).unwrap()
        };
        assert_eq!(
            (frozen.provider, frozen.terms_version, frozen.credit),
            (
                P,
                "fixture-unrestricted-v1",
                "HealthDesk synthetic fixture; no real weather"
            )
        );
        assert_eq!(
            (
                frozen.city.as_str(),
                frozen.zone.as_str(),
                frozen.city_day.as_str(),
                frozen.revision.as_str()
            ),
            ("101", "Asia/Shanghai", "2026-12-24", "r4")
        );
        assert_eq!(
            (frozen.basis, frozen.temperature_c, frozen.humidity_pct),
            (Basis::ModelEstimate, Some(0.), None)
        );
        assert_eq!(
            (
                frozen.source_at,
                frozen.valid_from,
                frozen.valid_until,
                frozen.fetched_at
            ),
            (T + 5, T, T + 86400, T + 9)
        );
    }

    #[test]
    fn a_fresh_multi_day_envelope_must_not_link_a_later_day_to_the_first_day() {
        let k = CacheKey::for_basis(
            P,
            "101",
            Product::Current,
            "2026-12-24",
            Some(Basis::ModelEstimate),
        )
        .unwrap();
        let raw = json!({"provider":P,"city":"101","zone":"Asia/Shanghai","source_revision":"r4",
            "source_at":T,"valid_from":T,"valid_until":T+2*86400,
            "data":{"current":{"basis":"model_estimate","values":{"temperature_c":20.0}}}});
        let s = Snapshot::decode(&k, &serde_json::to_vec(&raw).unwrap(), T + 86400).unwrap();
        assert_eq!(s.freshness(T + 86401), Freshness::Fresh);
        assert_eq!(
            freeze(NativeOrigin::OwnedFixture, &s, T + 86401).unwrap_err(),
            Ineligible::NoValueOrStale
        );
    }

    #[test]
    fn stale_future_forecast_and_empty_projection_are_not_day_history() {
        let s = decoded(P, Basis::Observation, json!({"humidity_pct":0.}));
        for now in [T + 8, s.expires_at()] {
            assert_eq!(
                freeze(NativeOrigin::OwnedFixture, &s, now).unwrap_err(),
                Ineligible::NoValueOrStale
            );
        }
        assert_eq!(
            freeze(NativeOrigin::OwnedFixture, &s, T + 10)
                .unwrap()
                .humidity_pct,
            Some(0.)
        );
        let forecast = decoded(P, Basis::Forecast, json!({"temperature_c":2.}));
        assert_eq!(
            freeze(NativeOrigin::OwnedFixture, &forecast, T + 10).unwrap_err(),
            Ineligible::WrongProductOrProvenance
        );
        let empty = decoded(P, Basis::ModelEstimate, json!({"uv_index":2.}));
        assert_eq!(
            freeze(NativeOrigin::OwnedFixture, &empty, T + 10).unwrap_err(),
            Ineligible::NoValueOrStale
        );
    }
}
