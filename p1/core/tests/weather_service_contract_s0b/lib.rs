//! Isolated synthetic verification only; deliberately no Tauri, provider or HTTP implementation.
#[allow(dead_code)]
#[path = "../../src/p4_weather/service_contract.rs"]
mod contract;
#[cfg(test)]
mod tests;
