use super::*;
use serde_json::{json, Value};
use std::path::PathBuf;

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let d = std::env::temp_dir().join(format!("hd-provider-{}", crate::id().unwrap()));
        fs::create_dir(&d).unwrap();
        Self(d)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn change(rev: u64, provider: Provider) -> P4WeatherProviderChange {
    P4WeatherProviderChange {
        expected_revision: rev,
        provider,
    }
}
#[test]
fn directory_is_closed_and_noncommercial_candidate_not_misrepresented() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let d = Temp::new();
    let s = sync(&d.0, None, || Ok(()))?;
    assert_eq!(s, Selection::default());
    assert!(!d.0.join(STATE).exists() && !d.0.join(LOCK).exists());
    let view = serde_json::to_value(P4WeatherProviders::from(s)).unwrap();
    assert_eq!(view["provider"], "open-meteo");
    let rows = view["providers"].as_array().unwrap();
    assert_eq!(rows.len(), 5);
    assert_eq!(rows[0]["id"], "qweather");
    for p in rows {
        assert!(p["docsUrl"].as_str().unwrap().starts_with("https://"));
        if p["id"] == "open-meteo" {
            let forecast = cfg!(all(
                debug_assertions,
                feature = "p4-forecast-live-candidate"
            ));
            let air = cfg!(all(debug_assertions, feature = "p4-air-live-candidate"));
            assert_eq!(p["forecastRuntimeAvailable"], forecast);
            assert_eq!(p["airRuntimeAvailable"], air);
            assert_eq!(
                p["status"],
                if forecast || air {
                    "personalDebugCandidate"
                } else {
                    "notConnected"
                }
            );
            assert_eq!(p["commercialUse"], "paidOrSelfHosted");
        } else {
            assert_eq!(p["status"], "notConnected");
            assert_eq!(p["forecastRuntimeAvailable"], false);
            assert_eq!(p["airRuntimeAvailable"], false);
            assert_eq!(p["commercialUse"], "conditional");
        }
    }
    for provider in ["OPEN_METEO", "https://a.example", "unknown", ""] {
        assert!(serde_json::from_value::<P4WeatherProviderChange>(
            json!({"expectedRevision":0,"provider":provider})
        )
        .is_err());
    }
    for extra in ["apiKey", "host", "token", "location", "url"] {
        let mut input = json!({"expectedRevision":0,"provider":"qweather"});
        input[extra] = json!("bad");
        assert!(serde_json::from_value::<P4WeatherProviderChange>(input).is_err());
    }
    Ok(())
}
#[test]
fn durable_device_scope_cas_and_lock_no_account_or_health_fields() -> Result<()> {
    let d = Temp::new();
    let mut a = Accounts::new(d.0.clone())?;
    let f = a.authenticate("Provider demo", "Synthetic providers only!", true)?;
    assert_eq!(a.open_meteo_provider_revision(&f.token)?, 0);
    let next = a.p4_weather_providers(&f.token, Some(change(0, Provider::Qweather)))?;
    assert_eq!(next.revision, 1);
    assert_eq!(next.provider, Provider::Qweather);
    assert_eq!(
        a.open_meteo_provider_revision(&f.token),
        Err(ec::AI_PERMISSION_DENIED)
    );
    assert_eq!(
        a.p4_weather_providers(&f.token, Some(change(0, Provider::OpenMeteo)))
            .err(),
        Some(ec::RECORD_REVISION_CONFLICT)
    );
    let m = a.enter(&f.token, &f.self_member_id)?;
    assert!(a
        .p4_weather_providers(&f.token, Some(change(1, Provider::OpenMeteo)))
        .is_err());
    assert_eq!(
        a.p4_weather_providers(&m.token, None)?.provider,
        Provider::Qweather
    );
    assert_eq!(
        a.p4_weather_providers(&m.token, Some(change(1, Provider::OpenMeteo)))?
            .revision,
        2
    );
    assert_eq!(a.open_meteo_provider_revision(&m.token)?, 2);
    a.lock_current();
    assert!(a
        .p4_weather_providers(&m.token, Some(change(2, Provider::Weatherapi)))
        .is_err());
    drop(a);
    // Device preference is shared across accounts, not attached to a health subject.
    let mut other = Accounts::new(d.0.clone())?;
    let f2 = other.authenticate("Provider demo second", "Synthetic other providers!", true)?;
    assert_eq!(other.open_meteo_provider_revision(&f2.token)?, 2);
    assert_eq!(
        other
            .p4_weather_providers(&f2.token, Some(change(2, Provider::OpenMeteo)))?
            .revision,
        3
    );
    let raw = fs::read_to_string(d.0.join(STATE)).unwrap();
    let value: Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(
        value,
        json!({"format":FORMAT,"schemaVersion":1,"revision":3,"provider":"open-meteo"})
    );
    Ok(())
}
#[test]
fn foreign_or_missing_state_never_falls_back_to_open_meteo() -> Result<()> {
    let d = Temp::new();
    sync(&d.0, Some(change(0, Provider::MetNorway)), || Ok(()))?;
    let path = d.0.join(STATE);
    let good: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    for (field, invalid) in [
        ("format", json!("foreign")),
        ("schemaVersion", json!(2)),
        ("revision", json!(0)),
        ("provider", json!("unreviewed")),
        ("extra", json!(true)),
    ] {
        let mut bad = good.clone();
        bad[field] = invalid;
        let bytes = serde_json::to_vec(&bad).unwrap();
        fs::write(&path, &bytes).unwrap();
        assert!(sync(&d.0, None, || Ok(())).is_err());
        assert!(sync(&d.0, Some(change(1, Provider::OpenMeteo)), || Ok(())).is_err());
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
    fs::remove_file(&path).unwrap();
    assert!(sync(&d.0, None, || Ok(())).is_err()); // existing lock means not pristine
    assert!(sync(&d.0, Some(change(0, Provider::OpenMeteo)), || Ok(())).is_err());
    assert!(!path.exists());
    Ok(())
}
#[test]
fn revocation_never_publishes_at_prep_or_delivers_after_commit() -> Result<()> {
    let d = Temp::new();
    sync(&d.0, Some(change(0, Provider::Qweather)), || Ok(()))?;
    let old = fs::read(d.0.join(STATE)).unwrap();
    let run = |n| {
        let seen = std::cell::Cell::new(0);
        sync(&d.0, Some(change(1, Provider::VisualCrossing)), || {
            seen.set(seen.get() + 1);
            if seen.get() == n {
                Err(ec::SESSION_LOCKED)
            } else {
                Ok(())
            }
        })
    };
    assert_eq!(run(1), Err(ec::SESSION_LOCKED));
    assert_eq!(run(2), Err(ec::SESSION_LOCKED));
    assert_eq!(fs::read(d.0.join(STATE)).unwrap(), old);
    assert_eq!(run(3), Err(ec::SESSION_LOCKED));
    assert_eq!(
        sync(&d.0, None, || Ok(()))?.provider,
        Provider::VisualCrossing
    );
    Ok(())
}
#[cfg(unix)]
#[test]
fn foreign_links_are_not_read_or_overwritten() {
    use std::os::unix::fs::symlink;
    let d = Temp::new();
    let other = Temp::new();
    fs::write(other.0.join("foreign"), b"untouched").unwrap();
    symlink(other.0.join("foreign"), d.0.join(STATE)).unwrap();
    assert!(sync(&d.0, None, || Ok(())).is_err());
    fs::remove_file(d.0.join(STATE)).unwrap();
    fs::hard_link(other.0.join("foreign"), d.0.join(LOCK)).unwrap();
    assert!(sync(&d.0, Some(change(0, Provider::OpenMeteo)), || Ok(())).is_err());
    assert_eq!(fs::read(other.0.join("foreign")).unwrap(), b"untouched");
}
#[test]
fn aborted_initial_save_or_stale_revision_cannot_poison_pristine_choice() -> Result<()> {
    let d = Temp::new();
    assert_eq!(
        sync(&d.0, Some(change(9, Provider::MetNorway)), || Ok(())),
        Err(ec::RECORD_REVISION_CONFLICT)
    );
    assert!(!d.0.join(LOCK).exists());
    let n = std::cell::Cell::new(0);
    assert_eq!(
        sync(&d.0, Some(change(0, Provider::Weatherapi)), || {
            n.set(n.get() + 1);
            if n.get() == 2 {
                Err(ec::SESSION_LOCKED)
            } else {
                Ok(())
            }
        }),
        Err(ec::SESSION_LOCKED)
    );
    assert!(!d.0.join(LOCK).exists() && !d.0.join(STATE).exists());
    assert_eq!(
        sync(&d.0, Some(change(0, Provider::Qweather)), || Ok(()))?.revision,
        1
    );
    Ok(())
}


#[test]
fn shared_mode_keeps_local_provider_selection_but_never_advertises_old_direct_access() -> Result<()> {
    let d = Temp::new();
    let next=sync(&d.0,Some(change(0,Provider::Qweather)),||Ok(()))?;
    assert_eq!(next.provider,Provider::Qweather);
    let reopened=sync(&d.0,None,||Ok(()))?;
    assert_eq!(reopened,next);
    let view=serde_json::to_value(P4WeatherProviders::from(reopened)).unwrap();
    assert_eq!(view["provider"],"qweather");
    for row in view["providers"].as_array().unwrap() {
        assert_eq!(row["forecastRuntimeAvailable"],false);
        assert_eq!(row["airRuntimeAvailable"],false);
        assert_eq!(row["status"],"notConnected");
    }
    Ok(())
}
