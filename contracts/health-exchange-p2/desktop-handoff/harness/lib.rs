#![cfg(test)]
#![allow(dead_code)]
type Result<T> = std::result::Result<T,&'static str>;
mod error_codes;
mod ingest_contract;
mod frozen_projection {
    use crate::Result;
    use serde_json::{Value,json};
    const BAD:&str=crate::error_codes::INPUT_INVALID; // test adapter error boundary
    include!("ingest_ledger/projection.rs");
    pub fn verify(e:&Value,p:&Value)->Result<()> {check_projection(e,p)}
}
mod handoff_tests;
mod review_plan;
