//! Real legacy policy and single-use job/dispatch modules, no app or network.
#![allow(dead_code)]
pub type Result<T> = std::result::Result<T, &'static str>;
#[path = "../../src/error_codes.rs"]
mod error_codes;
#[path = "../../src/weather_access.rs"]
mod weather_access;
pub use weather_access::{legacy_weather_access_available,require_legacy_weather_access};
#[path = "../../src/network_policy/grants.rs"]
mod grants;
#[path = "../../src/network_policy/jobs.rs"]
mod jobs;
#[cfg(test)]
mod tests;
