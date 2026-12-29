"""Compile the actual commercial product/profile predicate and native test cfgs.
This is a targeted compiler-configuration oracle, not account/SQLCipher, quota,
network, Windows linking, or the complete native Release test. No network/device.
"""
import argparse
from pathlib import Path
import subprocess
import tempfile

STUBS = """#![allow(dead_code)]
type Result<T> = std::result::Result<T, &'static str>;
mod ec {
    pub const INPUT_INVALID: &str = "input.invalid";
    pub const AI_PERMISSION_DENIED: &str = "ai.permissionDenied";
    pub const AI_AUTHORIZATION_CHANGED: &str = "ai.authorizationChanged";
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WeatherCredentialProvider { Qweather, Weatherapi }
enum Product { Current, Hourly24, Daily7, Air }
mod qweather_v1 { pub enum Product { Hourly24, Daily7, AirCurrent } }
"""
CURRENT = (
    "explicit_activation_exact_preview_single_charge_delivery_and_replay_denial",
    "pause_revoke_and_superseded_ticket_cannot_publish_or_refund",
    "invalid_products_and_busy_slot_do_not_replace_or_charge_existing_ticket",
)
WEATHERAPI = (
    "selected_weatherapi_can_activate_shared_quota_without_qweather",
    "weatherapi_fixed_only_free_forecast_tickets_and_expired_current_never_leak",
)
EXTENDED = "every_qweather_product_has_independent_frozen_ticket_single_debit_and_safe_projection"
BOTH = "source_switch_and_aba_across_products_retires_ticket_without_new_installation_allowance"
RELEASE = "release_refuses_configured_products_without_activation_ticket_or_debit"
INVARIANT = "actual_release_profile_has_no_enabled_product"
FEATURES = {
    "default": (),
    "qweather": ("p4-weather-commercial-live-candidate",),
    "weatherapi": ("p4-weatherapi-live-candidate",),
    "extended": ("p4-weather-commercial-live-candidate",
                 "p4-weather-qweather-extended-candidate", "p4-weatherapi-live-candidate"),
}


def cfg_attr(tests, name):
    pos = tests.index("fn " + name + "(")
    begin = tests.rindex("#[cfg(", 0, pos)
    end = tests.index("\n#[test]", begin)
    if end > pos:
        raise ValueError("missing exact cfg for " + name)
    return tests[begin:end]


def program(root):
    source = (root / "p1/core/src/p4_weather_commercial.rs").read_text(encoding="utf-8")
    tests = (root / "p1/core/src/p4_weather_commercial/tests.rs").read_text(encoding="utf-8")
    begin = source.index("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\nenum CommercialProduct")
    end = source.index("fn quota_provider", begin)
    part = STUBS + source[begin:end]
    # Keep test names and registration cfgs from the real native source. Only
    # each positive owner's product-availability precondition is projected.
    products = {name: ("Current",) for name in CURRENT}
    products.update({name: ("Forecast3",) for name in WEATHERAPI})
    products[EXTENDED] = ("Hourly24", "Daily7", "AirCurrent")
    products[BOTH] = ("Current", "Forecast3")
    for name, items in products.items():
        part += cfg_attr(tests, name) + "\n#[test]\nfn " + name + "() {\n"
        for item in items:
            part += f'    assert!(CommercialProduct::{item}.enabled(), "positive owner selected in disabled profile");\n'
        part += "}\n"
    part += """
#[test]
fn actual_release_profile_has_no_enabled_product() {
    if !cfg!(debug_assertions) {
        assert!(CommercialProduct::ALL.iter().all(|p| !p.enabled() && !p.compiled()));
        assert!(!available_for(WeatherCredentialProvider::Qweather));
        assert!(!available_for(WeatherCredentialProvider::Weatherapi));
    }
}
"""
    if ("fn " + RELEASE + "(") in tests:
        part += cfg_attr(tests, RELEASE) + """
#[test]
fn release_refuses_configured_products_without_activation_ticket_or_debit() {
    for provider in [WeatherCredentialProvider::Qweather, WeatherCredentialProvider::Weatherapi] {
        assert!(!available_for(provider));
        for product in CommercialProduct::ALL {
            assert_eq!(CommercialProduct::select(provider, Some(product.id())), Err(ec::AI_PERMISSION_DENIED));
        }
        assert_eq!(CommercialProduct::select(provider, None), Err(ec::AI_PERMISSION_DENIED));
    }
}
"""
    return part


def run(root, rustc):
    compiled = program(root)
    with tempfile.TemporaryDirectory(prefix="hd-profile-cfg-") as d:
        root = Path(d)
        src = root / "profile.rs"
        src.write_text(compiled, encoding="utf-8")
        for debug in (True, False):
            for profile, features in FEATURES.items():
                exe = root / ("profile-" + profile + ("-debug" if debug else "-release"))
                args = [str(rustc), "--edition", "2021", "--test", "-C",
                        "opt-level=" + ("0" if debug else "3"), "-C",
                        "debug-assertions=" + ("yes" if debug else "no")]
                for feat in features:
                    args.extend(("--cfg", 'feature="' + feat + '"'))
                subprocess.run([*args, str(src), "-o", str(exe)], check=True)
                if debug:
                    expected = {INVARIANT}
                    if profile != "weatherapi":
                        expected.update(CURRENT)
                    if profile in ("weatherapi", "extended"):
                        expected.update(WEATHERAPI)
                    if profile == "extended":
                        expected.update((EXTENDED, BOTH))
                else:
                    expected = {INVARIANT, RELEASE}
                print("profile=" + profile + " debug_assertions=" + str(debug), flush=True)
                # Execute before comparing registration: old Release must fail
                # its actually selected positive tests, not just a count check.
                subprocess.run([str(exe)], check=True)
                listed = subprocess.check_output([str(exe), "--list"], text=True)
                actual = {line.removesuffix(": test") for line in listed.splitlines()
                          if line.endswith(": test")}
                if actual != expected:
                    raise ValueError("test registrations differ: " + str(actual ^ expected))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, required=True)
    parser.add_argument("--rustc", type=Path, required=True)
    args = parser.parse_args()
    run(args.repo, args.rustc)
