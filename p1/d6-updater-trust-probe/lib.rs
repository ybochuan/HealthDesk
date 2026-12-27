//! Offline D6 trust policy probe. No listeners, DNS, external HTTP, or trust-store mutation.
// Compile the identical production package transport implementation, not a mock.
#[cfg(test)]
#[path = "../core/src/app_update_http.rs"]
mod app_update_http;

#[cfg(all(test, windows))]
mod platform_verifier_controls {
    use rcgen::generate_simple_self_signed;
    use rustls::client::danger::ServerCertVerifier;
    use rustls::pki_types::{ServerName, UnixTime};
    use std::sync::Arc;

    #[test]
    fn official_platform_verifier_rejects_an_untrusted_ephemeral_leaf() {
        let fixture = generate_simple_self_signed(vec!["d6-untrusted-fixture.invalid".into()]).unwrap();
        // The ephemeral key remains in memory and never enters an OS store or a file.
        let verifier = rustls_platform_verifier::Verifier::new(Arc::new(rustls::crypto::aws_lc_rs::default_provider())).unwrap();
        let correct_name = ServerName::try_from("d6-untrusted-fixture.invalid").unwrap();
        let wrong_name = ServerName::try_from("d6-different-fixture.invalid").unwrap();
        let now = UnixTime::now();
        assert!(verifier.verify_server_cert(fixture.cert.der(), &[], &correct_name, &[], now).is_err());
        assert!(verifier.verify_server_cert(fixture.cert.der(), &[], &wrong_name, &[], now).is_err());
    }
}
#[cfg(test)]
#[test]
fn candidate_agent_conversion_preserves_the_real_compiled_config() {
    let http: ureq::Agent = app_update_http::package_http_config().into();
    assert!(matches!(http.config().tls_config().root_certs(), ureq::tls::RootCerts::PlatformVerifier));
    assert!(http.config().https_only());
    assert_eq!(http.config().max_redirects(), 0);
}

#[cfg(all(test, windows))]
#[test]
fn cache_only_in_memory_fixture_checks_hostname_and_expiry_independently() {
    use rcgen::{date_time_ymd, BasicConstraints, CertificateParams, DnType, ExtendedKeyUsagePurpose, IsCa, KeyPair, KeyUsagePurpose};
    use rustls::pki_types::{ServerName, UnixTime};
    use rustls::{CertificateError, Error};
    use std::{sync::Arc, time::Duration};

    // Test-only memory CA. Never add it to either Windows trust store, put it
    // in product code, or use it in a network request. The official debug
    // verifier's Windows chain engine is cache-only and takes this one root.
    let mut ca_params = CertificateParams::new(Vec::<String>::new()).unwrap();
    ca_params.distinguished_name.push(DnType::CommonName, "D6 ephemeral memory CA");
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    ca_params.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
    ca_params.not_before = date_time_ymd(2020, 1, 1);
    ca_params.not_after = date_time_ymd(2035, 1, 1);
    let ca_key = KeyPair::generate().unwrap();
    let ca = ca_params.self_signed(&ca_key).unwrap();

    let make_leaf = |expired: bool| {
        let mut params = CertificateParams::new(vec!["d6-trust-memory.invalid".into()]).unwrap();
        params.distinguished_name.push(DnType::CommonName, "d6-trust-memory.invalid");
        params.key_usages = vec![KeyUsagePurpose::DigitalSignature];
        params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
        params.use_authority_key_identifier_extension = true;
        params.not_before = date_time_ymd(2024, 1, 1);
        params.not_after = if expired { date_time_ymd(2025, 1, 1) } else { date_time_ymd(2030, 1, 1) };
        let key = KeyPair::generate().unwrap();
        params.signed_by(&key, &ca, &ca_key).unwrap()
    };
    let valid = make_leaf(false);
    let expired = make_leaf(true);
    let verifier = rustls_platform_verifier::verifier_for_dbg(
        ca.der().clone(), Arc::new(rustls::crypto::aws_lc_rs::default_provider()));
    let correct = ServerName::try_from("d6-trust-memory.invalid").unwrap();
    let incorrect = ServerName::try_from("d6-other-memory.invalid").unwrap();
    let now = UnixTime::since_unix_epoch(Duration::from_secs(1767225600)); // 2026-01-01 UTC
    assert!(verifier.verify_server_cert(valid.der(), &[], &correct, &[], now).is_ok());
    assert!(matches!(verifier.verify_server_cert(valid.der(), &[], &incorrect, &[], now),
        Err(Error::InvalidCertificate(CertificateError::NotValidForName))));
    assert!(matches!(verifier.verify_server_cert(expired.der(), &[], &correct, &[], now),
        Err(Error::InvalidCertificate(CertificateError::Expired))));
}
