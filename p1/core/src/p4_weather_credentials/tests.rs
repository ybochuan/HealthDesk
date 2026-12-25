use super::*;
use crate::Family;
use std::{collections::BTreeMap, path::PathBuf};

const PASSWORD: &str = "Weather synthetic account pass!";
const HOST1: &str = "sample1.qweatherapi.com";
const HOST2: &str = "sample2.qweatherapi.com";
const Q: WeatherCredentialProvider = WeatherCredentialProvider::Qweather;
const W: WeatherCredentialProvider = WeatherCredentialProvider::Weatherapi;
struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn setup() -> Result<(Temp, Accounts, Family)> {
    let d = Temp(std::env::temp_dir().join(format!("hd-weather-config-{}", crate::id()?)));
    let mut a = Accounts::new(d.0.clone())?;
    let f = a.authenticate("Weather synthetic owner", PASSWORD, true)?;
    Ok((d, a, f))
}
#[derive(Default)]
struct Store {
    entries: BTreeMap<String, Zeroizing<Vec<u8>>>,
    blocked_cleanup: bool,
}
impl SecretsProvider for Store {
    fn write(&mut self, h: &str, key: &[u8]) -> Result<()> {
        if self.entries.contains_key(h) {
            return Err(ec::OPERATION_CONFLICT);
        }
        self.entries.insert(h.into(), Zeroizing::new(key.to_vec()));
        Ok(())
    }
    fn delete(&mut self, h: &str) -> Result<()> {
        if self.blocked_cleanup {
            return Err(ec::INTERNAL_UNAVAILABLE);
        }
        self.entries.remove(h);
        Ok(())
    }
    fn contains(&mut self, h: &str) -> Result<bool> {
        Ok(self.entries.contains_key(h))
    }
}
fn key() -> Zeroizing<Vec<u8>> {
    Zeroizing::new(b"SYNTHETICWeatherUnitTestOnly".to_vec())
}

#[test]
fn exact_closed_providers_and_host_grammar_no_connection_or_key_in_dto() -> Result<()> {
    let (d, mut a, f) = setup()?;
    let read = a.p4_weather_credential(&f.token, Q)?;
    assert_eq!(
        serde_json::to_value(read).unwrap(),
        serde_json::json!({
            "provider":"qweather","revision":0,"host":null,"keyRevision":0,"hasKey":false,
            "cleanupPending":false,"needsRevoke":false,"runtimeAvailable":false
        })
    );
    let read = a.p4_weather_credential(&f.token, W)?;
    assert_eq!(read.host.as_deref(), Some(WEATHERAPI_HOST));
    assert_eq!(read.revision, 0);
    assert!(!d.0.join("network-installation-v1").exists());
    let mut os = Store::default();
    assert!(a
        .save_weather_key_with(&f.token, W, 0, 0, key(), &mut os)
        .is_err());
    for raw in [
        "https://sample1.qweatherapi.com",
        "SAMPLE.qweatherapi.com",
        "127.0.0.1",
        "foo.qweatherapi.com:443",
        "foo.qweatherapi.com/",
        "foo.qweatherapi.com.example",
        "a-b.qweatherapi.com",
        "qweatherapi.com",
        "a..qweatherapi.com",
    ] {
        assert!(matches!(
            a.p4_save_weather_credential_host(&f.token, Q, 0, raw),
            Err(ec::INPUT_INVALID)
        ));
    }
    assert!(a
        .p4_save_weather_credential_host(&f.token, W, 0, "weatherapi.com")
        .is_err());
    assert!(a
        .p4_save_weather_credential_host(&f.token, Q, 99, HOST1)
        .is_err());
    assert!(!d.0.join("network-installation-v1").exists());
    let row = a.p4_save_weather_credential_host(&f.token, Q, 0, HOST1)?;
    assert_eq!(row.revision, 1);
    assert_eq!(row.host.as_deref(), Some(HOST1));
    assert!(!row.runtime_available);
    let same = a.p4_save_weather_credential_host(&f.token, Q, 1, HOST1)?;
    assert_eq!(same.revision, 1);
    assert!(os.entries.is_empty());
    assert!(serde_json::from_str::<WeatherCredentialProvider>("\"open-meteo\"").is_err());
    Ok(())
}
#[test]
fn exact_host_and_key_cas_old_key_and_aba_do_not_rebind() -> Result<()> {
    let (_d, mut a, f) = setup()?;
    let t = &f.token;
    let mut os = Store::default();
    a.p4_save_weather_credential_host(t, Q, 0, HOST1)?;
    let unready = a.capture_account(t)?;
    assert!(matches!(
        a.saved_weather_credential(&unready, Q, 1),
        Err(ec::AI_PERMISSION_DENIED)
    ));
    for bytes in [
        vec![],
        b" leading".to_vec(),
        b"line\r\n".to_vec(),
        b"token&injected=1".to_vec(),
        b"token%0d%0a".to_vec(),
        b"token?fragment#".to_vec(),
        b"token-with-punctuation".to_vec(),
        b"token_with_underscore".to_vec(),
        vec![b'a'; 129],
        vec![0xff],
    ] {
        assert!(a
            .save_weather_key_with(t, Q, 1, 0, Zeroizing::new(bytes), &mut os)
            .is_err());
    }
    assert!(os.entries.is_empty());
    let saved = a.save_weather_key_with(t, Q, 1, 0, key(), &mut os)?;
    assert!(saved.has_key);
    assert_eq!(saved.key_revision, 1);
    let json = serde_json::to_string(&saved).unwrap();
    assert!(!json.contains("SYNTHETIC") && !json.contains(os.entries.keys().next().unwrap()));
    assert!(a.save_weather_key_with(t, Q, 1, 0, key(), &mut os).is_err());
    assert!(matches!(
        a.p4_save_weather_credential_host(t, Q, 1, HOST2),
        Err(ec::OPERATION_CONFLICT)
    ));
    assert!(a.revoke_weather_key_with(t, Q, 1, 0, &mut os).is_err());
    // WeatherAPI's independent account slot can neither read nor revoke QWeather's Key.
    a.p4_save_weather_credential_host(t, W, 0, WEATHERAPI_HOST)?;
    let other = a.p4_weather_credential(t, W)?;
    assert!(!other.has_key);
    a.revoke_weather_key_with(t, W, 1, 0, &mut os)?;
    assert_eq!(os.entries.len(), 1);
    let auth = a.capture_account(t)?;
    let metadata = a.saved_weather_credential(&auth, Q, 1)?;
    assert!(metadata.key.has_key);
    assert_eq!(metadata.origin, format!("https://{HOST1}"));
    assert_eq!(metadata.service, Q.service());
    assert_ne!(metadata.service, W.service());
    let revoked = a.revoke_weather_key_with(t, Q, 1, 1, &mut os)?;
    assert!(!revoked.has_key);
    assert_eq!(revoked.key_revision, 2);
    assert!(os.entries.is_empty());
    assert!(matches!(
        a.saved_weather_credential(&auth, Q, 1),
        Err(ec::AI_PERMISSION_DENIED)
    ));
    let moved = a.p4_save_weather_credential_host(t, Q, 1, HOST2)?;
    assert_eq!(moved.revision, 2);
    assert_eq!(moved.key_revision, 2);
    assert!(!moved.has_key);
    let returned = a.p4_save_weather_credential_host(t, Q, 2, HOST1)?;
    assert_eq!(returned.revision, 3);
    assert!(!returned.has_key);
    assert!(a.saved_weather_credential(&auth, Q, 1).is_err());
    assert!(a.save_weather_key_with(t, Q, 1, 2, key(), &mut os).is_err());
    a.save_weather_key_with(t, Q, 3, 2, key(), &mut os)?;
    assert_eq!(os.entries.len(), 1);
    Ok(())
}
#[test]
fn cleanup_pending_never_counts_as_key_or_permits_host_change() -> Result<()> {
    let (_d, mut a, f) = setup()?;
    let t = &f.token;
    let mut os = Store::default();
    a.p4_save_weather_credential_host(t, Q, 0, HOST1)?;
    a.save_weather_key_with(t, Q, 1, 0, key(), &mut os)?;
    os.blocked_cleanup = true;
    let revoked = a.revoke_weather_key_with(t, Q, 1, 1, &mut os)?;
    assert_eq!(revoked.key_revision, 2);
    assert!(revoked.cleanup_pending);
    assert!(!revoked.has_key);
    assert!(a.p4_save_weather_credential_host(t, Q, 1, HOST2).is_err());
    os.blocked_cleanup = false;
    let repaired = a.revoke_weather_key_with(t, Q, 1, 2, &mut os)?;
    assert!(!repaired.cleanup_pending);
    assert_eq!(repaired.key_revision, 2);
    assert!(os.entries.is_empty());
    a.p4_save_weather_credential_host(t, Q, 1, HOST2)?;
    Ok(())
}
#[test]
fn lock_member_switch_installation_and_account_never_transfer_host_or_key() -> Result<()> {
    let (d, mut a, f) = setup()?;
    let mut os = Store::default();
    a.p4_save_weather_credential_host(&f.token, Q, 0, HOST1)?;
    a.save_weather_key_with(&f.token, Q, 1, 0, key(), &mut os)?;
    let auth = a.capture_account(&f.token)?;
    let member = a.enter(&f.token, &f.self_member_id)?;
    assert!(a.saved_weather_credential(&auth, Q, 1).is_err());
    assert!(a.p4_weather_credential(&f.token, Q).is_err());
    assert!(a.p4_weather_credential(&member.token, Q)?.has_key);
    a.lock_current();
    assert!(a
        .revoke_weather_key_with(&member.token, Q, 1, 1, &mut os)
        .is_err());
    let f = a.authenticate("Weather synthetic owner", PASSWORD, false)?;
    assert!(a.p4_weather_credential(&f.token, Q)?.has_key);
    let second = a.authenticate("Weather second synthetic", PASSWORD, true)?;
    assert_eq!(a.p4_weather_credential(&second.token, Q)?.revision, 0);
    assert!(a
        .save_weather_key_with(&second.token, Q, 1, 1, key(), &mut os)
        .is_err());
    assert_eq!(os.entries.len(), 1);
    let f = a.authenticate("Weather synthetic owner", PASSWORD, false)?;
    std::fs::remove_file(d.0.join("network-installation-v1")).unwrap();
    assert!(matches!(
        a.p4_weather_credential(&f.token, Q),
        Err(ec::AI_AUTHORIZATION_CHANGED)
    ));
    assert!(a
        .p4_save_weather_credential_host(&f.token, W, 0, WEATHERAPI_HOST)
        .is_err());
    assert!(a
        .save_weather_key_with(&f.token, Q, 1, 1, key(), &mut os)
        .is_err());
    assert!(!d.0.join("network-installation-v1").exists());
    assert_eq!(os.entries.len(), 1);
    Ok(())
}
#[test]
fn family_restore_excludes_host_metadata_and_weather_key() -> Result<()> {
    let (_d, mut a, f) = setup()?;
    let mut os = Store::default();
    a.p4_save_weather_credential_host(&f.token, Q, 0, HOST1)?;
    a.save_weather_key_with(&f.token, Q, 1, 0, key(), &mut os)?;
    let archive = a.backup_family(&f.token, vec![f.self_member_id.clone()], PASSWORD)?;
    let preview = a.preview_family_backup(&f.token, &archive, PASSWORD)?;
    a.restore_family(
        &f.token,
        &archive,
        PASSWORD,
        "Restored synthetic weather",
        "New synthetic restore secret!",
        &preview.digest,
    )?;
    let new = a.authenticate(
        "Restored synthetic weather",
        "New synthetic restore secret!",
        false,
    )?;
    let row = a.p4_weather_credential(&new.token, Q)?;
    assert_eq!(row.revision, 0);
    assert!(row.host.is_none());
    assert!(!row.has_key);
    assert!(a
        .revoke_weather_key_with(&new.token, Q, 1, 1, &mut os)
        .is_err());
    assert_eq!(os.entries.len(), 1);
    Ok(())
}
