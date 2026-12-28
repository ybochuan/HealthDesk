//! Candidate scratch SQLCipher test target only, never linked by the application.
#![cfg(feature = "sport-workbench-candidate")]
#[path="../src/sport/candidate.rs"]
mod candidate;
#[allow(dead_code)]
use std::time::{Duration,Instant};
type Result<T> = std::result::Result<T, &'static str>;
#[allow(dead_code)]
#[path="../src/error_codes.rs"] mod error_codes;
#[allow(dead_code)]
#[path="../src/access_context.rs"] mod access_context;
#[path="../src/sport/access_guard_tests.rs"] mod access_guard_tests;
