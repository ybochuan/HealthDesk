//! E2a-1 native normalized weather data, independent of accounts, UI and network.
//! A licensed adapter must normalize units, timezone, attribution and official alert semantics
//! before calling this API. No live provider or IPC uses this candidate yet.
#![allow(dead_code)]
pub(crate) mod cache;
pub(crate) mod model;
#[cfg(test)]
mod tests;

pub(crate) mod open_meteo;
#[cfg(any(test, all(debug_assertions, feature = "p4-forecast-smoke")))]
pub(crate) mod preview;
