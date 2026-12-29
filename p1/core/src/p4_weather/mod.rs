//! E2a-1 native normalized weather data, independent of accounts, UI and network.
//! A licensed adapter must normalize units, timezone, attribution and official alert semantics
//! before calling this API. No live provider or IPC uses this candidate yet.
#![allow(dead_code)]
pub(crate) mod cache;
pub(crate) mod model;
#[cfg(test)]
mod tests;

pub(crate) mod open_meteo;
#[cfg(any(
    test,
    all(
        debug_assertions,
        any(feature = "p4-forecast-smoke", feature = "p4-forecast-live-candidate")
    )
))]
pub(crate) mod preview;
pub(crate) mod open_meteo_air;
pub(crate) mod location;
pub(crate) mod qweather_alerts;
pub(crate) mod qweather_wire;
mod history;
pub(crate) use history::journal;
#[cfg(any(test,all(windows,debug_assertions,feature="p4-w12-history-candidate")))]
pub(crate) use history::runtime;

pub(crate) mod visual_crossing;

pub(crate) mod alternative_forecasts;

pub(crate) mod qweather_v1;

pub(crate) mod qweather_products;

// First-party native owner. Wire parser and lifecycle remain deny-only in production.
#[path = "service_contract.rs"]
mod contract;
mod service_runtime;
pub(crate) mod service_owner;
#[cfg(test)]
mod service_owner_account_tests;

pub(crate) mod service_legacy;
mod service_legacy_accounts;
#[cfg(test)]
mod legacy_store_tests;

#[cfg(all(test, feature = "sport-workbench-candidate"))]
pub(crate) use history::sport_observation;
#[cfg(all(test, feature = "sport-workbench-candidate"))]
pub(crate) use history::without_transfer;
