use super::*;
#[cfg(debug_assertions)]
use crate::p4_weather::model::{Basis, Condition, Current, Values};
use std::path::PathBuf;
struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
const SOURCE: WeatherCredentialProvider = WeatherCredentialProvider::Qweather;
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
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let (_d, a, t) = setup()?;
    let owner = P4CommercialWeather::default();
    assert!(owner.prepare(&a, &t, 0, 0, None, OK).is_err());
    assert!(owner.activate(&a, &t, 0, 0, true, OK).is_err());
    select(&a, &t, 0, "shenzhen", false)?;
    assert!(owner.prepare(&a, &t, 1, 0, None, OK).is_err());
    assert!(owner.activate(&a, &t, 1, 0, true, OK).is_err());
    assert!(owner.activate(&a, &t, 1, 0, false, OK).is_err());
    assert!(owner.cancel(&a, &t, "bogus", OK).is_err());
    Ok(())
}
#[test]
fn quota_projection_never_contains_account_secret_or_raw_metadata() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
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
#[cfg(debug_assertions)]
fn synthetic_current() -> CurrentResult {
    CurrentResult {
        valid_at: chrono::Utc::now().timestamp(),
        received_at: chrono::Utc::now().timestamp(),
        estimate: Current {
            basis: Basis::ModelEstimate,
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
#[cfg(all(
    debug_assertions,
    any(
        feature = "p4-weather-commercial-live-candidate",
        not(feature = "p4-weatherapi-live-candidate")
    )
))]
#[test]
fn explicit_activation_exact_preview_single_charge_delivery_and_replay_denial() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let (d, a, t, o) = configured()?;
    assert_eq!(o.quota_status(&a, &t, OK)?["state"], "notActivated");
    assert!(o.prepare(&a, &t, 1, 1, None, OK).is_err());
    assert!(o.activate(&a, &t, 1, 1, false, OK).is_err());
    let q = o.activate(&a, &t, 1, 1, true, OK)?;
    assert_eq!(q["used24h"], 0);
    assert!(o.activate(&a, &t, 1, 1, true, OK).is_err());
    let preview = o.prepare(&a, &t, 1, 1, None, OK)?;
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
            .start_one_bound(
                Provider::Qweather,
                s.stamp.binding.installation,
                || live().map(|_| ()),
                || (),
            )
            .map_err(quota_error)?;
        job.begin_validation(attempt, &live()?)?;
        job.publish(
            attempt,
            Ok(CommercialData::Current(synthetic_current())),
            &live()?,
        )
    })?;
    assert_eq!(out["quota"]["used24h"], 1);
    assert_eq!(out["ticket"], id);
    assert_eq!(
        out["expiresAt"].as_i64(),
        out["validAt"].as_i64().map(|t| t + 1800)
    );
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
#[cfg(all(
    debug_assertions,
    any(
        feature = "p4-weather-commercial-live-candidate",
        not(feature = "p4-weatherapi-live-candidate")
    )
))]
#[test]
fn pause_revoke_and_superseded_ticket_cannot_publish_or_refund() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let (d, a, t, o) = configured()?;
    o.activate(&a, &t, 1, 1, true, OK)?;
    let old = o.prepare(&a, &t, 1, 1, None, OK)?;
    let new = o.prepare(&a, &t, 1, 1, None, OK)?;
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
            .start_one_bound(
                Provider::Qweather,
                s.stamp.binding.installation,
                || live().map(|_| ()),
                || (),
            )
            .map_err(quota_error)?;
        select(&a, &t, 1, "shenzhen", true)?;
        job.begin_validation(attempt, &live()?)?;
        job.publish(
            attempt,
            Ok(CommercialData::Current(synthetic_current())),
            &live()?,
        )
    });
    assert!(result.is_err());
    assert!(o.validate_delivery(&a, &t, id, OK).is_err());
    assert_eq!(o.quota_status(&a, &t, OK)?["quota"]["used24h"], 1);
    select(&a, &t, 2, "shenzhen", false)?;
    let fresh = o.prepare(&a, &t, 3, 1, None, OK)?;
    let id = fresh["ticket"].as_str().unwrap();
    o.cancel(&a, &t, id, OK)?;
    assert!(o
        .run(&a, &t, id, true, OK, |_, _, _| panic!("cancelled"))
        .is_err());
    Ok(())
}

#[cfg(all(debug_assertions, feature = "p4-weatherapi-live-candidate"))]
#[test]
fn selected_weatherapi_can_activate_shared_quota_without_qweather() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let (_d, a, t) = setup()?;
    select(&a, &t, 0, "shenzhen", false)?;
    let provider = WeatherCredentialProvider::Weatherapi;
    {
        let mut a = lock(&a)?;
        a.p4_weather_providers(
            &t,
            Some(
                serde_json::from_value(json!({"expectedRevision":0,"provider":"weatherapi"}))
                    .unwrap(),
            ),
        )?;
        a.p4_save_weather_credential_host(&t, provider, 0, "api.weatherapi.com")?;
        a.test_bind_weather_key(&t, provider, 1, 0)?;
    }
    let o = P4CommercialWeather::default();
    let activated = o.activate(&a, &t, 1, 1, true, OK);
    assert!(
        activated.is_ok(),
        "enabled WeatherAPI candidate must share the native quota owner: {activated:?}"
    );
    assert_eq!(activated?["used24h"], 0);
    Ok(())
}

// These tests exercise the same slot owner and actual account/credential metadata,
// native grant lifecycle and persistent installation quota used by IPC. Only the
// already separately TLS-tested sender's returned data is synthetic here.
#[cfg(debug_assertions)]
fn finish_once(
    d: &Temp,
    s: &Scope,
    job: &mut Job,
    live: &dyn Fn() -> Result<PolicySnapshot>,
    data: CommercialData,
) -> Result<CommercialData> {
    let attempt = job.dispatch(&live()?, &s.stamp)?.into_attempt();
    let provider = quota_provider(s.product.source());
    quota::prepare_reservation(&d.0, provider, || live().map(|_| ()))
        .map_err(quota_error)?
        .start_one_bound(
            provider,
            s.stamp.binding.installation,
            || live().map(|_| ()),
            || (),
        )
        .map_err(quota_error)?;
    job.begin_validation(attempt, &live()?)?;
    job.publish(attempt, Ok(data), &live()?)
}

#[test]
fn capability_manifest_has_only_the_compiled_products_and_no_authorization() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let expected_q = if cfg!(all(
        windows,
        debug_assertions,
        feature = "p4-weather-qweather-extended-candidate"
    )) {
        json!(["current", "hourly24", "daily7", "airCurrent"])
    } else if cfg!(all(
        windows,
        debug_assertions,
        feature = "p4-weather-commercial-live-candidate"
    )) {
        json!(["current"])
    } else {
        json!([])
    };
    let expected_w = if cfg!(all(
        windows,
        debug_assertions,
        feature = "p4-weatherapi-live-candidate"
    )) {
        json!(["forecast3"])
    } else {
        json!([])
    };
    assert_eq!(
        P4CommercialWeather::products(),
        json!({"qweather":expected_q,"weatherapi":expected_w})
    );
    for unsupported in [
        "alert",
        "alerts",
        "forecast7",
        "air",
        "history",
        "https://other.invalid",
    ] {
        assert_eq!(
            CommercialProduct::select(SOURCE, Some(unsupported)),
            Err(ec::INPUT_INVALID)
        );
    }
    assert_eq!(
        CommercialProduct::select(SOURCE, Some("forecast3")),
        Err(ec::AI_PERMISSION_DENIED)
    );
    for unsupported in ["current", "hourly24", "daily7", "airCurrent"] {
        assert_eq!(
            CommercialProduct::select(WeatherCredentialProvider::Weatherapi, Some(unsupported)),
            Err(ec::AI_PERMISSION_DENIED)
        );
    }
    assert_eq!(
        CommercialProduct::select(WeatherCredentialProvider::Weatherapi, None),
        Err(ec::AI_PERMISSION_DENIED)
    );
}

#[cfg(all(
    debug_assertions,
    any(
        feature = "p4-weather-commercial-live-candidate",
        not(feature = "p4-weatherapi-live-candidate")
    )
))]
#[test]
fn invalid_products_and_busy_slot_do_not_replace_or_charge_existing_ticket() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let (d, a, t, o) = configured()?;
    o.activate(&a, &t, 1, 1, true, OK)?;
    let p = o.prepare(&a, &t, 1, 1, None, OK)?;
    let id = p["ticket"].as_str().unwrap();
    assert_eq!(
        o.prepare(&a, &t, 1, 1, Some("forecast3"), OK),
        Err(ec::AI_PERMISSION_DENIED)
    );
    assert_eq!(
        o.prepare(&a, &t, 1, 1, Some("alerts"), OK),
        Err(ec::INPUT_INVALID)
    );
    #[cfg(not(feature = "p4-weather-qweather-extended-candidate"))]
    assert_eq!(
        o.prepare(&a, &t, 1, 1, Some("hourly24"), OK),
        Err(ec::AI_PERMISSION_DENIED)
    );
    let result = o.run(&a, &t, id, true, OK, |s, job, live| {
        assert_eq!(
            o.prepare(&a, &t, 1, 1, None, OK),
            Err(ec::OPERATION_CONFLICT)
        );
        finish_once(
            &d,
            s,
            job,
            live,
            CommercialData::Current(synthetic_current()),
        )
    })?;
    assert_eq!(result["ticket"], id);
    assert_eq!(result["quota"]["used24h"], 1);
    // A result already accepted by the worker cannot outlive its monotonic deadline
    // while awaiting the final IPC return, even if wall time still looks valid.
    {
        let mut slots = lock(&o.0)?;
        let Some((_, Phase::Delivered(fresh))) = slots.active.as_mut() else {
            panic!("must be delivered")
        };
        fresh.deadline = Instant::now();
    }
    assert_eq!(
        o.validate_delivery(&a, &t, id, OK),
        Err(ec::AI_INCOMPATIBLE_RESPONSE)
    );
    o.prune_expired();
    assert_eq!(
        o.validate_delivery(&a, &t, id, OK),
        Err(ec::AI_AUTHORIZATION_CHANGED)
    );
    assert_eq!(o.quota_status(&a, &t, OK)?["quota"]["used24h"], 1);
    Ok(())
}

#[cfg(all(debug_assertions, feature = "p4-weather-qweather-extended-candidate"))]
fn synthetic_extended(product: CommercialProduct, city: PublicCity) -> Result<CommercialData> {
    use crate::p4_weather::{
        model::{Day, Hour},
        qweather_products,
        qweather_v1::Data,
    };
    let received = chrono::Utc::now().timestamp();
    let start = received - (received + 8 * 3600).rem_euclid(86400);
    let local_day = chrono::DateTime::from_timestamp(start + 8 * 3600, 0)
        .unwrap()
        .format("%Y-%m-%d")
        .to_string();
    let data = match product {
        CommercialProduct::Hourly24 => Data::Hourly(vec![Hour {
            at: received - received.rem_euclid(3600) + 3600,
            values: synthetic_current().estimate.values,
        }]),
        CommercialProduct::Daily7 => Data::Daily(vec![Day {
            local_day,
            min_c: Some(0.),
            max_c: None,
            precipitation_mm: None,
        }]),
        CommercialProduct::AirCurrent => Data::Air {
            cn_index: Some(0.),
            cn_1h_index: Some(100.),
            pm25_ug_m3: None,
            pm10_ug_m3: Some(15.),
        },
        _ => return Err(ec::INPUT_INVALID),
    };
    let data = qweather_v1::Transient {
        city,
        received_at: received,
        source_tag: "SYNTHETIC_TAG_MUST_NOT_LEAK".into(),
        attributions: vec![qweather_products::ATTRIBUTION_URL.into()],
        data,
    };
    qweather_products::project(city, product.extended_product()?, data, received)
        .map(CommercialData::Extended)
        .map_err(|_| ec::AI_INCOMPATIBLE_RESPONSE)
}

#[cfg(all(debug_assertions, feature = "p4-weather-qweather-extended-candidate"))]
#[test]
fn every_qweather_product_has_independent_frozen_ticket_single_debit_and_safe_projection(
) -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let (d, a, t, o) = configured()?;
    o.activate(&a, &t, 1, 1, true, OK)?;
    for (i, product) in [
        CommercialProduct::Hourly24,
        CommercialProduct::Daily7,
        CommercialProduct::AirCurrent,
    ]
    .into_iter()
    .enumerate()
    {
        let p = o.prepare(&a, &t, 1, 1, Some(product.id()), OK)?;
        let id = p["ticket"].as_str().unwrap();
        assert_eq!(p["products"], json!([product.id()]));
        assert_eq!(p["requests"], 1);
        assert_eq!(p["provider"], "qweather");
        assert_eq!(p["recipient"], "https://sample1.qweatherapi.com");
        let out = o.run(&a, &t, id, true, OK, |s, job, live| {
            assert_eq!(s.product, product);
            let Plan::Extended(plan) = &s.plan else {
                panic!("must be a dedicated extended plan")
            };
            assert!(
                match product {
                    CommercialProduct::Hourly24 =>
                        plan.target() == "/weather/v1/hourly/22.55/114.07?hours=24&localTime=false",
                    CommercialProduct::Daily7 =>
                        plan.target() == "/weather/v1/daily/22.55/114.07?days=7&localTime=false",
                    CommercialProduct::AirCurrent =>
                        plan.target() == "/airquality/v1/current/22.55/114.07",
                    _ => false,
                },
                "{}",
                plan.target()
            );
            assert_eq!(s.stamp.binding.service, SOURCE.service());
            finish_once(
                &d,
                s,
                job,
                live,
                synthetic_extended(product, PublicCity::Shenzhen)?,
            )
        })?;
        assert_eq!(out["product"], product.id());
        assert_eq!(out["ticket"], id);
        assert_eq!(out["quota"]["used24h"], i + 1);
        assert_eq!(out["issuedAt"], Value::Null);
        assert!(!out.to_string().contains("SYNTHETIC_TAG"));
        assert!(out["expiresAt"].as_i64().unwrap() > out["receivedAt"].as_i64().unwrap());
        match product {
            CommercialProduct::Hourly24 => {
                assert_eq!(out["requested"], 24);
                assert_eq!(out["returned"], 1);
                assert_eq!(out["rows"][0]["temperatureC"], 20.);
            }
            CommercialProduct::Daily7 => {
                assert_eq!(out["requested"], 7);
                assert_eq!(out["returned"], 1);
                assert_eq!(out["rows"][0]["minC"], 0.);
                assert_eq!(out["rows"][0]["precipitationMm"], Value::Null);
            }
            CommercialProduct::AirCurrent => {
                assert_eq!(out["validAt"], Value::Null);
                assert_eq!(out["cnMeeAqi"], 0.);
                assert_eq!(out["cnMee1hAqi"], 100.);
                assert!(out["pm25UgM3"].is_null());
            }
            _ => panic!(),
        }
        o.validate_delivery(&a, &t, id, OK)?;
    }
    // Typed but wrong-city or wrong-product results cannot publish with a different ticket.
    for (product, city) in [
        (CommercialProduct::Hourly24, PublicCity::Beijing),
        (CommercialProduct::Daily7, PublicCity::Shenzhen),
    ] {
        let p = o.prepare(&a, &t, 1, 1, Some("hourly24"), OK)?;
        let id = p["ticket"].as_str().unwrap();
        assert_eq!(
            o.run(&a, &t, id, true, OK, |s, job, live| finish_once(
                &d,
                s,
                job,
                live,
                synthetic_extended(product, city)?
            )),
            Err(ec::AI_AUTHORIZATION_CHANGED)
        );
        assert!(o.validate_delivery(&a, &t, id, OK).is_err());
    }
    assert_eq!(o.quota_status(&a, &t, OK)?["quota"]["used24h"], 5);
    Ok(())
}

#[cfg(any(not(debug_assertions), feature = "p4-weatherapi-live-candidate"))]
fn configured_weatherapi() -> Result<(Temp, Mutex<Accounts>, String, P4CommercialWeather)> {
    let (d, a, t) = setup()?;
    select(&a, &t, 0, "shenzhen", false)?;
    {
        let mut a = lock(&a)?;
        let p = WeatherCredentialProvider::Weatherapi;
        a.p4_weather_providers(
            &t,
            Some(
                serde_json::from_value(json!({"expectedRevision":0,"provider":"weatherapi"}))
                    .unwrap(),
            ),
        )?;
        a.p4_save_weather_credential_host(&t, p, 0, "api.weatherapi.com")?;
        a.test_bind_weather_key(&t, p, 1, 0)?;
    }
    Ok((d, a, t, P4CommercialWeather::default()))
}
#[cfg(all(debug_assertions, feature = "p4-weatherapi-live-candidate"))]
fn synthetic_forecast(city: PublicCity, old: bool) -> Result<CommercialData> {
    let now = chrono::Utc::now().timestamp();
    let update = now - now.rem_euclid(60) - if old { 3600 } else { 0 };
    let local = |t| {
        chrono::DateTime::from_timestamp(t + 8 * 3600, 0)
            .unwrap()
            .format("%Y-%m-%d %H:%M")
            .to_string()
    };
    let day = now - (now + 8 * 3600).rem_euclid(86400);
    let date = chrono::DateTime::from_timestamp(day + 8 * 3600, 0)
        .unwrap()
        .format("%Y-%m-%d")
        .to_string();
    let (x, y) = city.rounded_hundredths();
    let value = json!({"location":{"name":"SYNTHETIC_LOCATION_MUST_NOT_LEAK","lat":f64::from(x)/100.,"lon":f64::from(y)/100.,"tz_id":"Asia/Shanghai","localtime_epoch":now,"localtime":local(now)},"current":{"last_updated_epoch":update,"last_updated":local(update),"temp_c":0,"condition":{"code":1000}},"forecast":{"forecastday":[{"date":date,"date_epoch":day,"day":{"mintemp_c":0,"maxtemp_c":8},"hour":[{"time_epoch":day,"time":local(day),"temp_c":0,"condition":{"code":1111}}]}]}});
    crate::p4_weather::alternative_forecasts::decode_weatherapi(
        city,
        value.to_string().as_bytes(),
        now,
    )
    .map(CommercialData::Forecast3)
    .map_err(|_| ec::AI_INCOMPATIBLE_RESPONSE)
}
#[cfg(all(debug_assertions, feature = "p4-weatherapi-live-candidate"))]
#[test]
fn weatherapi_fixed_only_free_forecast_tickets_and_expired_current_never_leak() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let (d, a, t, o) = configured_weatherapi()?;
    o.activate(&a, &t, 1, 1, true, OK)?;
    assert_eq!(
        o.prepare(&a, &t, 1, 1, None, OK),
        Err(ec::AI_PERMISSION_DENIED)
    );
    for product in ["current", "hourly24", "daily7", "airCurrent"] {
        assert_eq!(
            o.prepare(&a, &t, 1, 1, Some(product), OK),
            Err(ec::AI_PERMISSION_DENIED)
        );
    }
    for old in [false, true] {
        let p = o.prepare(&a, &t, 1, 1, Some("forecast3"), OK)?;
        assert_eq!(p["provider"], "weatherapi");
        assert_eq!(p["products"], json!(["forecast3"]));
        assert_eq!(p["recipient"], "https://api.weatherapi.com");
        let id = p["ticket"].as_str().unwrap();
        let result = o.run(&a, &t, id, true, OK, |s, job, live| {
            assert_eq!(s.product, CommercialProduct::Forecast3);
            assert_eq!(
                s.stamp.binding.service,
                WeatherCredentialProvider::Weatherapi.service()
            );
            let Plan::Forecast3(plan) = &s.plan else {
                panic!("must be dedicated weatherapi plan")
            };
            assert_eq!(
                plan.target(),
                "/v1/forecast.json?q=22.55,114.07&days=3&aqi=no&alerts=no"
            );
            finish_once(
                &d,
                s,
                job,
                live,
                synthetic_forecast(PublicCity::Shenzhen, old)?,
            )
        })?;
        assert_eq!(result["ticket"], id);
        assert_eq!(result["product"], "forecast3");
        assert_eq!(result["returned"], 1);
        assert_eq!(result["requested"], 3);
        assert_eq!(result["issuedAt"], Value::Null);
        assert_eq!(result["days"][0]["hours"][0]["conditionCode"], 1111);
        assert_eq!(result["current"].is_null(), old);
        if !old {
            assert_eq!(result["current"]["temperatureC"], 0.);
        }
        assert!(!result.to_string().contains("SYNTHETIC_LOCATION"));
        o.validate_delivery(&a, &t, id, OK)?;
        assert!(o.validate_delivery(&a, &t, id, OK).is_err());
    }
    assert_eq!(o.quota_status(&a, &t, OK)?["quota"]["used24h"], 2);
    Ok(())
}

#[cfg(all(
    debug_assertions,
    feature = "p4-weatherapi-live-candidate",
    feature = "p4-weather-commercial-live-candidate"
))]
#[test]
fn source_switch_and_aba_across_products_retires_ticket_without_new_installation_allowance(
) -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let (d, a, t, o) = configured()?;
    o.activate(&a, &t, 1, 1, true, OK)?;
    let q = o.prepare(&a, &t, 1, 1, None, OK)?;
    let qid = q["ticket"].as_str().unwrap();
    {
        let mut a = lock(&a)?;
        let w = WeatherCredentialProvider::Weatherapi;
        a.p4_save_weather_credential_host(&t, w, 0, "api.weatherapi.com")?;
        a.test_bind_weather_key(&t, w, 1, 0)?;
        a.p4_weather_providers(
            &t,
            Some(
                serde_json::from_value(json!({"expectedRevision":1,"provider":"weatherapi"}))
                    .unwrap(),
            ),
        )?;
    }
    assert!(o
        .run(&a, &t, qid, true, OK, |_, _, _| panic!(
            "stale QWeather permit"
        ))
        .is_err());
    let w = o.prepare(&a, &t, 1, 2, Some("forecast3"), OK)?;
    let wid = w["ticket"].as_str().unwrap();
    let out = o.run(&a, &t, wid, true, OK, |s, job, live| {
        finish_once(
            &d,
            s,
            job,
            live,
            synthetic_forecast(PublicCity::Shenzhen, false)?,
        )
    })?;
    assert_eq!(out["quota"]["used24h"], 1);
    for (rev, provider) in [(2, "qweather"), (3, "weatherapi")] {
        lock(&a)?.p4_weather_providers(
            &t,
            Some(
                serde_json::from_value(json!({"expectedRevision":rev,"provider":provider}))
                    .unwrap(),
            ),
        )?;
    }
    assert!(o.validate_delivery(&a, &t, wid, OK).is_err());
    assert_eq!(o.quota_status(&a, &t, OK)?["quota"]["used24h"], 1);
    let new = o.prepare(&a, &t, 1, 4, Some("forecast3"), OK)?;
    let id = new["ticket"].as_str().unwrap();
    assert_ne!(id, wid);
    // Late previous callbacks cannot clear a new exact ticket.
    assert!(o.validate_delivery(&a, &t, wid, OK).is_err());
    o.cancel(&a, &t, id, OK)?;
    Ok(())
}

// The positive owner lifecycle fixtures are a debug-only compatibility test.
// Release must reject all products even when a legacy test fixture supplies
// otherwise valid account, provider, city and credential metadata.
#[cfg(not(debug_assertions))]
#[test]
fn release_refuses_configured_products_without_activation_ticket_or_debit() -> Result<()> {
    assert!(!crate::legacy_weather_access_available());
    for provider in [SOURCE, WeatherCredentialProvider::Weatherapi] {
        let fixture = crate::weather_access::legacy_fixture_scope();
        let (d, a, t, owner) = match provider {
            WeatherCredentialProvider::Qweather => configured()?,
            WeatherCredentialProvider::Weatherapi => configured_weatherapi()?,
        };
        assert_eq!(
            P4CommercialWeather::products(),
            json!({"qweather":[],"weatherapi":[]})
        );
        assert!(!available_for(provider));
        let initial = QuotaStatus {
            activation: QuotaActivation::NeedsActivation,
            used_24h: 0,
            used_31d: 0,
        };
        assert_eq!(quota::status(&d.0).map_err(quota_error)?, initial);
        for product in CommercialProduct::ALL {
            assert!(!product.compiled());
            assert!(!product.enabled());
            assert_eq!(
                CommercialProduct::select(provider, Some(product.id())),
                Err(ec::AI_PERMISSION_DENIED),
            );
            assert_eq!(
                owner.prepare(&a, &t, 1, 1, Some(product.id()), OK),
                Err(ec::AI_PERMISSION_DENIED),
            );
        }
        assert_eq!(
            owner.prepare(&a, &t, 1, 1, None, OK),
            Err(ec::AI_PERMISSION_DENIED),
        );
        assert_eq!(
            owner.activate(&a, &t, 1, 1, true, OK),
            Err(ec::AI_PERMISSION_DENIED),
        );
        assert!(lock(&owner.0)?.active.is_none());
        assert_eq!(
            owner.run(&a, &t, "never-issued", true, OK, |_, _, _| {
                panic!("Release must not enter sender")
            }),
            Err(ec::AI_AUTHORIZATION_CHANGED),
        );
        assert_eq!(
            owner.validate_delivery(&a, &t, "never-issued", OK),
            Err(ec::AI_AUTHORIZATION_CHANGED),
        );
        assert_eq!(quota::status(&d.0).map_err(quota_error)?, initial);
        assert_eq!(
            owner.quota_status(&a, &t, OK)?,
            json!({"state":"notActivated","quota":null})
        );
        assert!(lock(&owner.0)?.active.is_none());
        // Outside the synthetic compatibility fixture, production's shared
        // service fence denies the historical owner before any access.
        drop(fixture);
        assert!(!crate::legacy_weather_access_available());
        assert_eq!(
            owner.activate(&a, &t, 1, 1, true, OK),
            Err(ec::INTERNAL_UNAVAILABLE),
        );
        assert_eq!(
            owner.prepare(&a, &t, 1, 1, None, OK),
            Err(ec::INTERNAL_UNAVAILABLE),
        );
        assert_eq!(P4CommercialWeather::products(), json!({"qweather":[],"weatherapi":[]}));
    }
    Ok(())
}
