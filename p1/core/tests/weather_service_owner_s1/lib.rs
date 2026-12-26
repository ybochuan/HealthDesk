//! Isolated harness using actual core session guard and weather lifecycle modules.
#![allow(dead_code)]
use std::time::{Duration,Instant};
pub type Result<T>=std::result::Result<T,&'static str>;
#[path="../../src/error_codes.rs"]mod error_codes;
#[path="../../src/access_context.rs"]mod access_context;
pub use access_context::OperationGuard;
#[path="../../src/p4_weather/service_contract.rs"]mod contract;
#[path="../../src/p4_weather/service_runtime.rs"]mod service_runtime;
#[path="../../src/p4_weather/service_owner.rs"]mod service_owner;
#[cfg(test)]mod tests;
