use super::{input, Temp};
use crate::p4_weather::{
    open_meteo::{
        tests::{doc, T},
        ForecastProduct::*,
    },
    preview::{PreviewRequest, Response},
};
use crate::{Accounts, Result};
use serde_json::{json, Value};

fn select(a: &mut Accounts, token: &str, rev: u64, city: &str, paused: bool) -> Result<()> {
    let mut prefs = input(rev);
    prefs["city"] = json!(city);
    prefs["networkPaused"] = json!(paused);
    a.p4_device_settings(token, Some(serde_json::from_value(prefs).unwrap()))?;
    Ok(())
}

fn response(body: &[u8]) -> Option<Response<'_>> {
    Some(Response {
        body,
        received_at: T + 300,
    })
}

#[test]
fn synthetic_card_packet() -> Result<()> {
    let d = Temp::new();
    let mut a = Accounts::new(d.0.clone())?;
    let f = a.authenticate("Forecast demo", "Synthetic forecast fixture!", true)?;
    let s = a.enter(&f.token, &f.self_member_id)?;
    let token = &s.token;
    select(&mut a, token, 0, "shenzhen", false)?;
    let current = doc(Current).to_string();
    let mut hourly = doc(Hourly24);
    hourly["hourly"]["precipitation"][0] = json!(0.125);
    hourly["hourly"]["weather_code"][0] = json!(2);
    let daily = doc(Daily7).to_string();
    let full = PreviewRequest::capture(&mut a, token)?.finish(
        &mut a,
        response(current.as_bytes()),
        response(hourly.to_string().as_bytes()),
        response(daily.as_bytes()),
    )?;
    assert_eq!(full["current"]["data"]["at"], T * 1000);
    assert_eq!(full["current"]["receivedAt"], (T + 300) * 1000);
    assert_eq!(full["daily"]["data"][6]["at"], (T + 6 * 86400) * 1000);
    assert_eq!(full["hourly"]["data"][0]["precipitationMm"], 0.125);
    assert_eq!(full["current"]["data"]["humidityPct"], 0.0);
    assert_eq!(full["current"]["data"]["temperatureC"], Value::Null);
    assert_eq!(full["issuedAt"], Value::Null);
    hourly["hourly_units"]["precipitation"] = json!("cm");
    let partial = PreviewRequest::capture(&mut a, token)?.finish(
        &mut a,
        response(current.as_bytes()),
        response(hourly.to_string().as_bytes()),
        response(daily.as_bytes()),
    )?;
    assert_eq!(partial["hourly"], Value::Null);
    assert_eq!(partial["current"], full["current"]);
    assert_eq!(partial["daily"], full["daily"]);
    // Only the explicit browser integration run consumes these fixed synthetic fields.
    if std::env::var_os("HEALTHDESK_FORECAST_FIXTURE").is_some() {
        println!("HD_FORECAST={}", json!([full, partial]));
    }
    Ok(())
}

#[test]
fn preview_withholds_packets_after_pause_switch_or_lock() -> Result<()> {
    let d = Temp::new();
    let mut a = Accounts::new(d.0.clone())?;
    let f = a.authenticate("Forecast scope", "Synthetic forecast scope!", true)?;
    let token = &f.token;
    assert!(PreviewRequest::capture(&mut a, token).is_err());
    select(&mut a, token, 0, "shenzhen", false)?;
    let request = PreviewRequest::capture(&mut a, token)?;
    select(&mut a, token, 1, "shenzhen", true)?;
    assert!(request.finish(&mut a, None, None, None).is_err());
    assert!(PreviewRequest::capture(&mut a, token).is_err());
    select(&mut a, token, 2, "beijing", false)?;
    let mut current = doc(Current);
    current["latitude"] = json!(39.91);
    current["longitude"] = json!(116.40);
    let body = current.to_string();
    let packet = PreviewRequest::capture(&mut a, token)?.finish(
        &mut a,
        response(body.as_bytes()),
        None,
        None,
    )?;
    assert!(packet["current"].is_object());
    assert_eq!(packet["city"], "beijing");
    assert!(packet["daily"].is_null());
    let request = PreviewRequest::capture(&mut a, token)?;
    select(&mut a, token, 3, "shenzhen", false)?;
    select(&mut a, token, 4, "beijing", false)?;
    assert!(request
        .finish(&mut a, response(body.as_bytes()), None, None)
        .is_err());
    let request = PreviewRequest::capture(&mut a, token)?;
    let s = a.enter(token, &f.self_member_id)?;
    assert!(request
        .finish(&mut a, response(body.as_bytes()), None, None)
        .is_err());
    let request = PreviewRequest::capture(&mut a, &s.token)?;
    a.lock_current();
    assert!(request
        .finish(&mut a, response(body.as_bytes()), None, None)
        .is_err());
    Ok(())
}
