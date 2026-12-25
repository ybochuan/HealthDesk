use super::*;
use crate::p4_weather::model::{Basis, Condition, Current, Values};
use std::path::PathBuf;
struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
const OK: &dyn Fn() -> Result<()> = &|| Ok(());
fn setup() -> Result<(Temp, Mutex<Accounts>, String)> {
    let temp = Temp(std::env::temp_dir().join(format!("hd-commercial-owner-{}", crate::id()?)));
    let mut a = Accounts::new(temp.0.clone())?;
    let f = a.authenticate(
        "Synthetic commercial owner",
        "Synthetic weather password!",
        true,
    )?;
    let m = a.enter(&f.token, &f.self_member_id)?;
    Ok((temp, Mutex::new(a), m.token))
}
fn select(a: &Mutex<Accounts>, t: &str, rev: u64, city: &str, paused: bool) -> Result<()> {
    let c = json!({"expectedRevision":rev,"weatherEnabled":true,"autoLocate":false,"notifyAlerts":false,"networkPaused":paused,"city":city,"favorites":[],"refresh":"manual"});
    lock(a)?
        .p4_device_settings(t, Some(serde_json::from_value(c).unwrap()))
        .map(|_| ())
}
#[test]
fn no_preview_or_activation_without_selected_bound_credential() -> Result<()> {
    let (_d, a, t) = setup()?;
    let owner = P4CommercialWeather::default();
    assert!(owner.prepare(&a, &t, 0, 0, OK).is_err());
    assert!(owner.activate(&a, &t, 0, 0, true, OK).is_err());
    select(&a, &t, 0, "shenzhen", false)?;
    assert!(owner.prepare(&a, &t, 1, 0, OK).is_err());
    assert!(owner.activate(&a, &t, 1, 0, true, OK).is_err());
    assert!(owner.activate(&a, &t, 1, 0, false, OK).is_err());
    assert!(owner.cancel(&a, &t, "bogus", OK).is_err());
    Ok(())
}
#[test]
fn quota_projection_never_contains_account_secret_or_raw_metadata() {
    let row = quota_json(3, 41);
    assert_eq!(
        row,
        json!({"used24h":3,"limit24h":120,"used31d":41,"limit31d":3600})
    );
}

fn configured() -> Result<(Temp, Mutex<Accounts>, String, P4CommercialWeather)> {
    let (d, a, t) = setup()?;
    select(&a, &t, 0, "shenzhen", false)?;
    {
        let mut a = lock(&a)?;
        a.p4_weather_providers(
            &t,
            Some(
                serde_json::from_value(json!({"expectedRevision":0,"provider":"qweather"}))
                    .unwrap(),
            ),
        )?;
        a.p4_save_weather_credential_host(&t, SOURCE, 0, "sample1.qweatherapi.com")?;
        a.test_bind_weather_key(&t, SOURCE, 1, 0)?;
    }
    Ok((d, a, t, P4CommercialWeather::default()))
}
fn synthetic_current() -> CurrentResult {
    CurrentResult {
        valid_at: chrono::Utc::now().timestamp(),
        received_at: chrono::Utc::now().timestamp(),
        estimate: Current {
            basis: Basis::Observation,
            values: Values {
                condition: Some(Condition::Clear),
                temperature_c: Some(20.),
                feels_like_c: None,
                humidity_pct: None,
                wind_m_s: Some(2.),
                precipitation_mm: None,
                uv_index: None,
            },
        },
    }
}
#[test]
fn explicit_activation_exact_preview_single_charge_delivery_and_replay_denial() -> Result<()> {
    let (d, a, t, o) = configured()?;
    assert_eq!(o.quota_status(&a, &t, OK)?["state"], "notActivated");
    assert!(o.prepare(&a, &t, 1, 1, OK).is_err());
    assert!(o.activate(&a, &t, 1, 1, false, OK).is_err());
    let q = o.activate(&a, &t, 1, 1, true, OK)?;
    assert_eq!(q["used24h"], 0);
    assert!(o.activate(&a, &t, 1, 1, true, OK).is_err());
    let preview = o.prepare(&a, &t, 1, 1, OK)?;
    let id = preview["ticket"].as_str().unwrap();
    assert_eq!(preview["provider"], "qweather");
    assert_eq!(preview["recipient"], "https://sample1.qweatherapi.com");
    assert_eq!(preview["requests"], 1);
    assert_eq!(preview["products"], json!(["current"]));
    assert_eq!(preview["credentialRevision"], 1);
    assert_eq!(preview["keyRevision"], 1);
    assert_eq!(
        o.run(&a, &t, id, false, OK, |_, _, _| panic!("no consent")),
        Err(ec::AI_PERMISSION_DENIED)
    );
    assert_eq!(o.quota_status(&a, &t, OK)?["quota"]["used24h"], 0);
    let out = o.run(&a, &t, id, true, OK, |s, job, live| {
        let snapshot = live()?;
        let attempt = job.dispatch(&snapshot, &s.stamp)?.into_attempt();
        let receipt = quota::prepare_reservation(&d.0, Provider::Qweather, || live().map(|_| ()))
            .map_err(quota_error)?;
        receipt
            .start_one_bound(Provider::Qweather, s.stamp.binding.installation, || live().map(|_| ()), || ())
            .map_err(quota_error)?;
        job.begin_validation(attempt, &live()?)?;
        job.publish(attempt, Ok(synthetic_current()), &live()?)
    })?;
    assert_eq!(out["quota"]["used24h"], 1);
    assert_eq!(out["temperatureC"], 20.);
    assert_eq!(out["windKmh"], 7.2);
    assert_eq!(out["feelsLikeC"], Value::Null);
    assert_eq!(out["condition"], "clear");
    assert!(!out.to_string().contains("sample1"));
    o.validate_delivery(&a, &t, id, OK)?;
    assert!(o.validate_delivery(&a, &t, id, OK).is_err());
    assert!(o
        .run(&a, &t, id, true, OK, |_, _, _| panic!("replay"))
        .is_err());
    assert_eq!(o.quota_status(&a, &t, OK)?["quota"]["used24h"], 1);
    Ok(())
}
#[test]
fn pause_revoke_and_superseded_ticket_cannot_publish_or_refund() -> Result<()> {
    let (d, a, t, o) = configured()?;
    o.activate(&a, &t, 1, 1, true, OK)?;
    let old = o.prepare(&a, &t, 1, 1, OK)?;
    let new = o.prepare(&a, &t, 1, 1, OK)?;
    assert!(o
        .run(
            &a,
            &t,
            old["ticket"].as_str().unwrap(),
            true,
            OK,
            |_, _, _| panic!("superseded")
        )
        .is_err());
    let id = new["ticket"].as_str().unwrap();
    let result = o.run(&a, &t, id, true, OK, |s, job, live| {
        let snapshot = live()?;
        let attempt = job.dispatch(&snapshot, &s.stamp)?.into_attempt();
        let receipt = quota::prepare_reservation(&d.0, Provider::Qweather, || live().map(|_| ()))
            .map_err(quota_error)?;
        receipt
            .start_one_bound(Provider::Qweather, s.stamp.binding.installation, || live().map(|_| ()), || ())
            .map_err(quota_error)?;
        select(&a, &t, 1, "shenzhen", true)?;
        job.begin_validation(attempt, &live()?)?;
        job.publish(attempt, Ok(synthetic_current()), &live()?)
    });
    assert!(result.is_err());
    assert!(o.validate_delivery(&a, &t, id, OK).is_err());
    assert_eq!(o.quota_status(&a, &t, OK)?["quota"]["used24h"], 1);
    select(&a, &t, 2, "shenzhen", false)?;
    let fresh = o.prepare(&a, &t, 3, 1, OK)?;
    let id = fresh["ticket"].as_str().unwrap();
    o.cancel(&a, &t, id, OK)?;
    assert!(o
        .run(&a, &t, id, true, OK, |_, _, _| panic!("cancelled"))
        .is_err());
    Ok(())
}
