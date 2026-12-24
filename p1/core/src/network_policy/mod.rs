//! P4 E1a: pure, offline authorization and job state primitives.
//!
//! No IPC, database, credential access, OS listener or network transport is
//! registered here. Existing medical-reference and application-update guards
//! remain authoritative. Native account/session wiring belongs to E1b, and
//! bounded transport to E1c. These primitives must not be treated as a
//! frontend-provided authorization or as an enabled service.

pub mod grants;
pub mod jobs;

pub(crate) mod credentials;
pub(crate) mod installation;
pub(crate) mod windows_credentials;
mod account_credentials;
