//! P4 E1a–E1c: typed native authorization, credential metadata and bounded transport.
//!
//! No new Tauri command, automatic network/credential access, provider activation,
//! or health export is registered here. Existing program and reference update paths
//! remain authoritative. Native E2/E3 adapters must supply real lifecycle snapshots,
//! explicitly confirmed service profiles, typed payload and response validation.
//! The restricted transport cannot be called from WebView.

pub mod grants;
pub mod jobs;

pub(crate) mod credentials;
pub(crate) mod installation;
pub(crate) mod windows_credentials;
mod account_credentials;

pub(crate) mod endpoint;
pub(crate) mod wire;
mod dial;
pub(crate) mod transport;
