//! Program updater package transport only; unrelated ureq consumers keep their own policy.
use std::time::Duration;

pub(super) fn package_http_config() -> ureq::config::Config {
    // Match the candidate manifest client's Windows platform trust policy. Keep
    // normal certificate and hostname verification; no embedded or extra roots.
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::Rustls)
        .root_certs(ureq::tls::RootCerts::PlatformVerifier)
        .build();
    ureq::Agent::config_builder().https_only(true)
        .tls_config(tls)
        .max_redirects(0).timeout_global(Some(Duration::from_secs(300)))
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ureq::tls::{RootCerts, TlsProvider};

    #[test]
    fn private_candidate_download_uses_platform_certificate_verifier() {
        let config = package_http_config();
        assert!(matches!(config.tls_config().root_certs(), RootCerts::PlatformVerifier));
    }

    #[test]
    fn package_client_preserves_https_redirect_timeout_and_tls_verification_fences() {
        let config = package_http_config();
        assert!(config.https_only());
        assert_eq!(config.max_redirects(), 0);
        assert_eq!(config.timeouts().global, Some(Duration::from_secs(300)));
        assert!(matches!(config.tls_config().provider(), TlsProvider::Rustls));
        assert!(config.tls_config().use_sni());
        assert!(!config.tls_config().disable_verification());
    }

    #[test]
    fn unrelated_default_ureq_keeps_webpki_and_normal_tls_checks() {
        let config = ureq::Agent::config_builder().build();
        assert!(matches!(config.tls_config().root_certs(), RootCerts::WebPki));
        assert!(config.tls_config().use_sni());
        assert!(!config.tls_config().disable_verification());
    }
}
