// Integration tests link the ordinary non-cfg(test) library target.
#[test]
fn real_library_target_is_shared_mode_without_any_compatibility_mint() {
    assert!(!weather_access_cutover_s2_tests::legacy_weather_access_available());
    assert!(weather_access_cutover_s2_tests::require_legacy_weather_access().is_err());
}
