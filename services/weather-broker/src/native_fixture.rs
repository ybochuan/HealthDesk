//! Test-only linkage of exact desktop native modules; no Tauri or owner/IPC.
//! The actual module uses its own Result alias and compact formatting.
#![allow(dead_code)]
use std::time::{Duration, Instant};
pub type Result<T> = std::result::Result<T, &'static str>;

#[rustfmt::skip]
#[path="../../../p1/core/src/access_context.rs"]
pub(crate) mod access_context;
#[rustfmt::skip]
#[path="../../../p1/core/src/error_codes.rs"]
mod error_codes;
#[rustfmt::skip]
#[path="../../../p1/core/src/p4_weather/service_contract.rs"]
pub(crate) mod contract;
#[rustfmt::skip]
#[path="../../../p1/core/src/p4_weather/service_runtime.rs"]
pub(crate) mod runtime;
