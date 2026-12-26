//! HealthDesk W-S0-A candidate: independent offline weather broker library.
//! No HTTP server/client, file import or HealthDesk archive dependency. All
//! operation, policy and identity entry points are synthetic fixture APIs.
mod adapter;
mod broker;
mod budget;
mod contract;

pub use adapter::{Capability, CostUnit, FixtureObservation, FixturePolicy};
pub use broker::{Broker, Clock, Flight, SendTicket};
pub use budget::Usage;
pub use contract::{City, ErrorCode, ErrorEnvelope, Product, Provider, Query, Result, Success};

#[derive(Debug)]
pub enum Admission {
    Flight(Flight),
    Ready(Success),
}

#[cfg(test)]
mod native_fixture;
#[cfg(test)]
use native_fixture::access_context;
