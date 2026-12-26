//! Independent offline harness; no Tauri, real network, archive, or credential state.
// Import the actual native guard implementation. Only the surrounding error alias is stubbed.
#![allow(dead_code)]
use std::time::{Duration,Instant};
pub type Result<T>=std::result::Result<T,&'static str>;
mod error_codes{pub const SESSION_LOCKED:&str="session.locked";}
#[path="../../src/access_context.rs"]mod access_context;
#[path="../../src/p4_weather/service_contract.rs"]mod contract;
#[path="../../src/p4_weather/service_runtime.rs"]mod runtime;
#[cfg(test)]mod tests;
