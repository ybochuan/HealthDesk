#![allow(dead_code)]
use std::time::{Duration,Instant};
pub type Result<T>=std::result::Result<T,&'static str>;
#[path="../../src/error_codes.rs"]mod error_codes;
#[path="../../src/access_context.rs"]mod access_context;
pub use access_context::OperationGuard;
#[path="../../src/weather_access.rs"]mod weather_access;
#[path="../../src/p4_weather/service_legacy.rs"]mod service_legacy;
#[cfg(test)]
#[path="../../src/p4_weather/legacy_store_tests.rs"]mod legacy_store;
#[cfg(test)]mod tests;
