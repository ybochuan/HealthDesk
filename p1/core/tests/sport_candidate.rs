//! Candidate scratch SQLCipher test target only, never linked by the application.
#![cfg(feature = "sport-workbench-candidate")]
#[path="../src/sport/candidate.rs"]
mod candidate;
