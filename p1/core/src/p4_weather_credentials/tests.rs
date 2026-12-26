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
    reads: usize,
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
impl credentials::WeatherSecretsProvider for Store {
    fn read_weather_authorized(
        &mut self,
        permit: &credentials::WeatherVaultReadPermit<'_>,
    ) -> Result<Zeroizing<Vec<u8>>> {
        self.reads += 1;
        self.entries
            .get(permit.handle())
            .map(|v| Zeroizing::new(v.to_vec()))
            .ok_or(ec::STORAGE_FAILED)
    }
}
fn key() -> Zeroizing<Vec<u8>> {
    Zeroizing::new(b"SYNTHETICWeatherUnitTestOnly".to_vec())
}

#[test]
fn exact_closed_providers_and_host_grammar_no_connection_or_key_in_dto() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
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
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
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
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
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
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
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
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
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

use crate::network_policy::{
    grants::{decide, Binding, PauseGate, PolicySnapshot},
    jobs::{JobIssuer, WeatherKeyPermit},
};
fn set_weather(a: &mut Accounts, t: &str, expected: u64, paused: bool, city: &str) -> Result<()> {
    a.p4_device_settings(t,Some(serde_json::from_value(serde_json::json!({
        "expectedRevision":expected,"weatherEnabled":true,"autoLocate":false,"notifyAlerts":false,
        "networkPaused":paused,"city":city,"favorites":[],"refresh":"manual"
    })).unwrap()))?;
    Ok(())
}
fn select_provider(a: &mut Accounts, t: &str, expected: u64, provider: &str) -> Result<()> {
    a.p4_weather_providers(
        t,
        Some(
            serde_json::from_value(serde_json::json!({
                "expectedRevision":expected,"provider":provider
            }))
            .unwrap(),
        ),
    )?;
    Ok(())
}
fn ready_commercial() -> Result<(Temp, Accounts, Family, Store)> {
    let (d, mut a, f) = setup()?;
    let t = &f.token;
    let mut os = Store::default();
    a.p4_save_weather_credential_host(t, Q, 0, HOST1)?;
    a.save_weather_key_with(t, Q, 1, 0, key(), &mut os)?;
    set_weather(&mut a, t, 0, false, "shenzhen")?;
    select_provider(&mut a, t, 0, "qweather")?;
    Ok((d, a, f, os))
}
fn stamped_job(
    a: &mut Accounts,
    auth: &AccountNetworkAuthority,
) -> Result<(
    crate::network_policy::jobs::Job,
    PolicySnapshot,
    RequestStamp,
)> {
    let row = a.saved_weather_credential(auth, Q, 1)?;
    let (actor, expires) = a.network_account_binding(auth, 1)?;
    let now = Instant::now();
    let job = JobIssuer::new()?.create(Purpose::WeatherCredentialedQuery, now)?;
    let stamp = RequestStamp {
        binding: Binding {
            purpose: Purpose::WeatherCredentialedQuery,
            actor,
            installation: row.installation,
            device_epoch: 1,
            service: row.service,
            endpoint_revision: row.revision,
            secret_revision: row.key.revision,
            consent_revision: 1,
            target: Target::Service(row.origin),
        },
        task_id: job.id(),
        request_digest: [77; 32],
        payload: Payload::PublicCity,
        expires_at: expires.min(now + std::time::Duration::from_secs(45)),
    };
    let p = PolicySnapshot {
        now,
        pause: PauseGate::from_native_revision(false, 1),
        enabled: true,
        binding: Some(stamp.binding.clone()),
        confirmed: Some(stamp.clone()),
        authority_expires_at: Some(expires),
        os_location_allowed: false,
    };
    Ok((job, p, stamp))
}
fn approved(
    a: &mut Accounts,
    auth: &AccountNetworkAuthority,
) -> Result<(RequestStamp, WeatherKeyPermit)> {
    let (mut job, p, s) = stamped_job(a, auth)?;
    job.authorize(decide(&p, &s)?, &p)?;
    let (_, permit) = job.dispatch(&p, &s)?.test_weather_permit(&s)?;
    Ok((s, permit))
}
#[test]
fn commercial_weather_requires_explicit_account_grant_and_sealed_single_dispatch() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let (_d, mut a, f, mut os) = ready_commercial()?;
    let auth = a.capture_account(&f.token)?;
    let (mut job, mut p, s) = stamped_job(&mut a, &auth)?;
    p.confirmed = None;
    assert!(decide(&p, &s).is_err());
    p.confirmed = Some(s.clone());
    let mut wrong = s.clone();
    wrong.binding.actor = Authority::Device;
    p.binding = Some(wrong.binding.clone());
    p.confirmed = Some(wrong.clone());
    assert!(decide(&p, &wrong).is_err());
    p.binding = Some(s.binding.clone());
    p.confirmed = Some(s.clone());
    job.authorize(decide(&p, &s)?, &p)?;
    // The ordinary noncredentialed/AI dispatch route cannot redeem this job.
    assert!(job.dispatch(&p, &s)?.consume_for(&s).is_err());
    assert!(job.dispatch(&p, &s).is_err());
    let (s, permit) = approved(&mut a, &auth)?;
    a.weather_credential_current(&auth, Q, City::Shenzhen, &s, || Ok(()))?;
    let secret =
        a.resolve_weather_with(&auth, Q, City::Shenzhen, &s, permit, &mut os, || Ok(()))?;
    assert_eq!(os.reads, 1);
    let bytes = secret.test_consume_for(&s, Q, HOST1)?;
    assert!(bytes.as_slice() == key().as_slice());
    Ok(())
}
#[test]
fn exact_native_host_city_revision_provider_and_dispatch_digest_reject_before_os_read() -> Result<()>
{
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let (_d, mut a, f, mut os) = ready_commercial()?;
    let auth = a.capture_account(&f.token)?;
    let (s, permit) = approved(&mut a, &auth)?;
    let mut altered = s.clone();
    altered.request_digest[0] ^= 1;
    assert!(a
        .resolve_weather_with(&auth, Q, City::Shenzhen, &altered, permit, &mut os, || Ok(
            ()
        ))
        .is_err());
    let (s, permit) = approved(&mut a, &auth)?;
    assert!(a
        .resolve_weather_with(&auth, Q, City::Beijing, &s, permit, &mut os, || Ok(()))
        .is_err());
    let (s, permit) = approved(&mut a, &auth)?;
    assert!(a
        .resolve_weather_with(&auth, W, City::Shenzhen, &s, permit, &mut os, || Ok(()))
        .is_err());
    for field in 0..5 {
        let (s, permit) = approved(&mut a, &auth)?;
        let mut wrong = s.clone();
        match field {
            0 => wrong.binding.endpoint_revision += 1,
            1 => wrong.binding.secret_revision += 1,
            2 => wrong.binding.installation += 1,
            3 => wrong.binding.target = Target::Service(format!("https://{HOST2}")),
            _ => wrong.task_id += 1,
        }
        assert!(a
            .resolve_weather_with(&auth, Q, City::Shenzhen, &wrong, permit, &mut os, || Ok(()))
            .is_err());
    }
    assert_eq!(os.reads, 0);
    let (s, permit) = approved(&mut a, &auth)?;
    let secret =
        a.resolve_weather_with(&auth, Q, City::Shenzhen, &s, permit, &mut os, || Ok(()))?;
    let mut wrong = s.clone();
    wrong.request_digest[1] ^= 1;
    assert!(secret.test_consume_for(&wrong, Q, HOST1).is_err());
    let (s, permit) = approved(&mut a, &auth)?;
    let secret =
        a.resolve_weather_with(&auth, Q, City::Shenzhen, &s, permit, &mut os, || Ok(()))?;
    assert!(secret.test_consume_for(&s, Q, HOST2).is_err());
    Ok(())
}
#[test]
fn pause_provider_aba_and_member_switch_revoke_read_authority() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let (_d, mut a, f, mut os) = ready_commercial()?;
    let t = &f.token;
    let auth = a.capture_account(t)?;
    let (s, permit) = approved(&mut a, &auth)?;
    set_weather(&mut a, t, 1, true, "shenzhen")?;
    assert!(a
        .weather_credential_current(&auth, Q, City::Shenzhen, &s, || Ok(()))
        .is_err());
    set_weather(&mut a, t, 2, false, "shenzhen")?;
    assert!(a
        .resolve_weather_with(&auth, Q, City::Shenzhen, &s, permit, &mut os, || Ok(()))
        .is_err());
    let (s, permit) = approved(&mut a, &auth)?;
    select_provider(&mut a, t, 1, "weatherapi")?;
    select_provider(&mut a, t, 2, "qweather")?;
    assert!(a
        .resolve_weather_with(&auth, Q, City::Shenzhen, &s, permit, &mut os, || Ok(()))
        .is_err());
    let (s, permit) = approved(&mut a, &auth)?;
    let _member = a.enter(t, &f.self_member_id)?;
    assert!(a
        .resolve_weather_with(&auth, Q, City::Shenzhen, &s, permit, &mut os, || Ok(()))
        .is_err());
    assert_eq!(os.reads, 0);
    Ok(())
}
#[test]
fn cancelled_or_revoked_during_os_read_never_releases_bytes() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    use std::cell::Cell;
    struct Reader<'a> {
        os: &'a mut Store,
        allowed: &'a Cell<bool>,
    }
    impl credentials::WeatherSecretsProvider for Reader<'_> {
        fn read_weather_authorized(
            &mut self,
            permit: &credentials::WeatherVaultReadPermit<'_>,
        ) -> Result<Zeroizing<Vec<u8>>> {
            let key =
                credentials::WeatherSecretsProvider::read_weather_authorized(self.os, permit)?;
            self.allowed.set(false);
            Ok(key)
        }
    }
    let (_d, mut a, f, mut os) = ready_commercial()?;
    let auth = a.capture_account(&f.token)?;
    let (s, permit) = approved(&mut a, &auth)?;
    let allowed = Cell::new(true);
    let err = a.resolve_weather_with(
        &auth,
        Q,
        City::Shenzhen,
        &s,
        permit,
        &mut Reader {
            os: &mut os,
            allowed: &allowed,
        },
        || {
            if allowed.get() {
                Ok(())
            } else {
                Err(ec::AI_CANCELLED)
            }
        },
    );
    assert!(matches!(err, Err(ec::AI_CANCELLED)));
    assert_eq!(os.reads, 1);
    let (s, permit) = approved(&mut a, &auth)?;
    a.revoke_weather_key_with(&f.token, Q, 1, 1, &mut os)?;
    assert!(a
        .resolve_weather_with(&auth, Q, City::Shenzhen, &s, permit, &mut os, || Ok(()))
        .is_err());
    assert_eq!(os.reads, 1);
    Ok(())
}
#[test]
fn new_legacy_metadata_is_read_only_and_cleanup_commands_stay_closed()->Result<()> {
    let (_d,mut a,f)=setup()?;
    let token=&f.token;
    let before=serde_json::to_value(a.p4_weather_legacy_status(token)?).unwrap();
    assert_eq!(before["cleanupAvailable"],false);
    assert_eq!(before["providers"][0]["state"],"absent");
    let mut os=Store::default();
    let legacy = crate::weather_access::legacy_fixture_scope();
    a.p4_save_weather_credential_host(token,Q,0,HOST1)?;
    let configured=serde_json::to_value(a.p4_weather_legacy_status(token)?).unwrap();
    assert_eq!(configured["providers"][0]["state"],"configured");
    a.save_weather_key_with(token,Q,1,0,key(),&mut os)?;
    drop(legacy);
    assert!(a.p4_weather_credential(token,Q).is_err());
    assert!(a.p4_save_weather_credential_host(token,Q,1,HOST2).is_err());
    assert!(a.save_weather_key_with(token,Q,1,1,key(),&mut os).is_err());
    assert!(a.revoke_weather_key_with(token,Q,1,1,&mut os).is_err());
    let seen=serde_json::to_value(a.p4_weather_legacy_status(token)?).unwrap();
    assert_eq!(seen["providers"],serde_json::json!([{"providerId":"qweather","state":"bound-metadata"},{"providerId":"weatherapi","state":"absent"}]));
    let serialized=serde_json::to_string(&seen).unwrap();
    assert!(!serialized.contains(HOST1));assert!(!serialized.contains(os.entries.keys().next().unwrap()));
    let prep=serde_json::from_value(serde_json::json!({"providerId":"qweather"})).unwrap();
    assert!(a.p4_weather_legacy_prepare(token,prep).is_err());
    let conf=serde_json::from_value(serde_json::json!({"ticket":"fixture-1","confirmed":true})).unwrap();
    assert!(a.p4_weather_legacy_confirm(token,conf).is_err());
    assert_eq!(os.entries.len(),1);
    assert!(a.p4_weather_legacy_status("wrong-session").is_err());
    Ok(())
}


#[test]
fn weather_legacy_credentials_not_in_family_restore_scope()->Result<()> {
    let (_d,mut a,f)=setup()?;
    let mut os=Store::default();
    let legacy = crate::weather_access::legacy_fixture_scope();
    a.p4_save_weather_credential_host(&f.token,Q,0,HOST1)?;
    a.save_weather_key_with(&f.token,Q,1,0,key(),&mut os)?;
    drop(legacy);
    let bk_pass="Synthetic legacy-family archive!";
    let bk=a.backup_family(&f.token,vec![f.self_member_id.clone()],bk_pass)?;
    let preview=a.preview_family_backup(&f.token,&bk,bk_pass)?;
    let fresh_pass="Synthetic legacy-family restored!";
    assert!(matches!(a.restore_family(&f.token,&bk,bk_pass,"Legacy isolated restored household",fresh_pass,&preview.digest),Err(crate::error_codes::MEMBER_NAME_INVALID)));
    a.restore_family(&f.token,&bk,bk_pass,"Legacy restored household",fresh_pass,&preview.digest)?;
    let fresh=a.authenticate("Legacy restored household",fresh_pass,false)?;
    let status=serde_json::to_value(a.p4_weather_legacy_status(&fresh.token)?).unwrap();
    assert_eq!(status["providers"],serde_json::json!([{"providerId":"qweather","state":"absent"},{"providerId":"weatherapi","state":"absent"}]));
    assert_eq!(os.entries.len(),1); // No delete or new copy in OS store.
    assert!(a.p4_weather_legacy_status(&f.token).is_err());
    Ok(())
}


#[test]
fn shared_mode_retires_stamped_old_key_permit_before_any_os_read() -> Result<()> {
    let legacy=crate::weather_access::legacy_fixture_scope();
    let (_d,mut a,f,mut os)=ready_commercial()?;
    let auth=a.capture_account(&f.token)?;
    let (stamp,permit)=approved(&mut a,&auth)?;
    drop(legacy);
    assert!(a.saved_weather_credential(&auth,Q,1).is_err());
    assert!(a.weather_credential_current(&auth,Q,City::Shenzhen,&stamp,||Ok(())).is_err());
    assert!(a.resolve_weather_with(&auth,Q,City::Shenzhen,&stamp,permit,&mut os,||Ok(())).is_err());
    assert_eq!(os.reads,0);
    let seen=serde_json::to_value(a.p4_weather_legacy_status(&f.token)?).unwrap();
    assert_eq!(seen["providers"][0]["state"],"bound-metadata");
    assert_eq!(os.entries.len(),1);
    Ok(())
}
