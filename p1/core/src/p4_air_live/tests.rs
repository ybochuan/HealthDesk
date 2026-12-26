use super::*;
use crate::p4_weather::open_meteo_air::parse;
use std::{
    io::{Read, Write},
    net::TcpListener,
    path::PathBuf,
    thread,
};

struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn setup() -> Result<(Temp, Mutex<Accounts>, String)> {
    let temp = Temp(std::env::temp_dir().join(format!("hd-air-live-{}", crate::id()?)));
    let mut a = Accounts::new(temp.0.clone())?;
    let f = a.authenticate("Demo CAMS", "Synthetic air only!", true)?;
    let m = a.enter(&f.token, &f.self_member_id)?;
    Ok((temp, Mutex::new(a), m.token))
}
fn select(a: &Mutex<Accounts>, token: &str, rev: u64, city: &str, paused: bool) -> Result<()> {
    let c = json!({"expectedRevision":rev,"weatherEnabled":true,"autoLocate":false,"notifyAlerts":false,
        "networkPaused":paused,"city":city,"favorites":[],"refresh":"manual"});
    lock(a)?
        .p4_device_settings(token, Some(serde_json::from_value(c).unwrap()))
        .map(|_| ())
}
const OK: &dyn Fn() -> Result<()> = &|| Ok(());
fn ticket(p: &Value) -> &str {
    p["ticket"].as_str().unwrap()
}
fn source(now: i64, city: PublicCity) -> Value {
    let (lat, lon) = city.rounded_hundredths();
    json!({"latitude":f64::from(lat)/100.,"longitude":f64::from(lon)/100.,
        "generationtime_ms":0.01,"utc_offset_seconds":28800,"timezone":"Asia/Shanghai","timezone_abbreviation":"GMT+8",
        "current_units":{"time":"unixtime","interval":"seconds","us_aqi":"USAQI","pm2_5":"μg/m³","pm10":"μg/m³","grass_pollen":"grains/m³"},
        "current":{"time":now-now.rem_euclid(3600),"interval":3600,"us_aqi":141,"pm2_5":0,"pm10":null,"grass_pollen":null}})
}
fn synthetic(city: PublicCity) -> Result<TransientAir> {
    let now = chrono::Utc::now().timestamp();
    parse(city, now, source(now, city).to_string().as_bytes())
        .map_err(|_| ec::AI_INCOMPATIBLE_RESPONSE)
}
fn local_server(
    expected: String,
    status: u16,
    body: impl FnOnce() -> String + Send + 'static,
) -> (std::net::SocketAddr, thread::JoinHandle<()>) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let addr = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let until = Instant::now() + Duration::from_secs(8);
        let mut stream = loop {
            match listener.accept() {
                Ok((s, _)) => break s,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < until => {
                    thread::sleep(Duration::from_millis(5))
                }
                Err(e) => panic!("test request missing {e}"),
            }
        };
        // Windows may inherit nonblocking mode from the listening socket.
        // Keep bounded accept; the accepted fixture stream uses bounded blocking I/O.
        stream.set_nonblocking(false).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        stream
            .set_write_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let mut bytes = Vec::new();
        while !bytes.ends_with(b"\r\n\r\n") && bytes.len() < 8192 {
            let mut b = [0];
            stream.read_exact(&mut b).unwrap();
            bytes.push(b[0]);
        }
        assert_eq!(String::from_utf8(bytes).unwrap(),format!("GET {expected} HTTP/1.1\r\nHost: air-quality-api.open-meteo.com\r\nConnection: close\r\nAccept-Encoding: identity\r\n\r\n"));
        let body = body();
        write!(stream,"HTTP/1.1 {status} TEST\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",body.len(),body).unwrap();
        drop(stream);
        // A second request is forbidden even on a vendor error. Bound test wait and avoid an external dial.
        let until = Instant::now() + Duration::from_millis(150);
        while Instant::now() < until {
            match listener.accept() {
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5))
                }
                _ => panic!("unexpected retry"),
            }
        }
    });
    (addr, server)
}
#[test]
fn manual_single_public_get_exact_wire_no_credentials_and_single_delivery() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let (_tmp, a, t) = setup()?;
    let w = P4AirLive::default();
    assert!(w.prepare(&a, &t, 0, OK).is_err());
    select(&a, &t, 0, "shenzhen", false)?;
    assert!(w.prepare(&a, &t, 0, OK).is_err());
    let p = w.prepare(&a, &t, 1, OK)?;
    let id = ticket(&p);
    assert_eq!(p["recipient"], ORIGIN);
    assert_eq!(p["scale"], US_AQI);
    assert_eq!(p["requests"], 1);
    assert_eq!(p["latitude"], 22.55);
    assert_eq!(p["attribution"], ATTRIBUTION);
    assert_eq!(
        w.run(&a, &t, id, false, OK, |_, _, _, _, _| panic!(
            "unconfirmed send"
        )),
        Err(ec::AI_PERMISSION_DENIED)
    );
    let (addr, thread) = local_server(p["paths"][0].as_str().unwrap().to_owned(), 200, || {
        source(chrono::Utc::now().timestamp(), PublicCity::Shenzhen).to_string()
    });
    let result = w.run(&a, &t, id, true, OK, |plan, job, stamp, live, cancel| {
        plan.on_loopback(addr, job, stamp, live, cancel)
    });
    thread.join().unwrap();
    let packet = result?;
    assert_eq!(packet["source"], "open-meteo-air");
    assert_eq!(packet["issuedAt"], Value::Null);
    assert_eq!(packet["air"]["basis"], "model_estimate");
    assert_eq!(packet["air"]["scale"], "US-AQI");
    assert_eq!(packet["air"]["usAqi"].as_f64(), Some(141.));
    assert_eq!(packet["air"]["pm25UgM3"].as_f64(), Some(0.));
    assert_eq!(packet["air"]["pm10UgM3"], Value::Null);
    assert_eq!(packet["air"]["grassPollenGrainsM3"], Value::Null);
    assert_eq!(
        packet["expiresAt"].as_i64().unwrap(),
        packet["air"]["validAt"].as_i64().unwrap() + 3600
    );
    assert_eq!(packet["attribution"], ATTRIBUTION);
    w.validate_delivery(&a, &t, id, OK)?;
    assert!(w.validate_delivery(&a, &t, id, OK).is_err());
    assert!(w
        .run(&a, &t, id, true, OK, |_, _, _, _, _| panic!("replay"))
        .is_err());
    let p = w.prepare(&a, &t, 1, OK)?;
    assert_eq!(
        w.run(&a, &t, ticket(&p), true, OK, |_, _, _, _, _| panic!("rate")),
        Err(ec::AI_RATE_LIMITED)
    );
    Ok(())
}
#[test]
fn provider_429_once_sanitized_and_ticket_consumed() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let (_tmp, a, t) = setup()?;
    select(&a, &t, 0, "shenzhen", false)?;
    let w = P4AirLive::default();
    let p = w.prepare(&a, &t, 1, OK)?;
    let (addr, server) = local_server(p["paths"][0].as_str().unwrap().into(), 429, || {
        r#"{"reason":"test never echo raw upstream"}"#.into()
    });
    let result = w.run(
        &a,
        &t,
        ticket(&p),
        true,
        OK,
        |plan, job, stamp, live, cancel| plan.on_loopback(addr, job, stamp, live, cancel),
    );
    server.join().unwrap();
    assert_eq!(result, Err(ec::AI_RATE_LIMITED));
    assert!(w.validate_delivery(&a, &t, ticket(&p), OK).is_err());
    assert!(w
        .run(&a, &t, ticket(&p), true, OK, |_, _, _, _, _| panic!(
            "replayed rejected send"
        ))
        .is_err());
    Ok(())
}
#[test]
fn distinct_owner_tickets_stale_scope_pause_aba_and_cancel_are_rejected() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let (_tmp, a, t) = setup()?;
    select(&a, &t, 0, "beijing", false)?;
    let w = P4AirLive::default();
    let f = crate::p4_weather_live::P4ForecastLive::default();
    let forecast = f.prepare(&a, &t, 1, OK)?;
    assert!(w
        .run(&a, &t, ticket(&forecast), true, OK, |_, _, _, _, _| panic!(
            "forecast consent opened air"
        ))
        .is_err());
    let old = w.prepare(&a, &t, 1, OK)?;
    let p = w.prepare(&a, &t, 1, OK)?;
    assert_eq!(p["longitude"], 116.4);
    assert!(w.cancel(&a, &t, ticket(&old)).is_err());
    w.cancel(&a, &t, ticket(&p))?;
    assert!(w
        .run(&a, &t, ticket(&p), true, OK, |_, _, _, _, _| panic!(
            "cancelled"
        ))
        .is_err());
    let p = w.prepare(&a, &t, 1, OK)?;
    select(&a, &t, 1, "beijing", true)?;
    select(&a, &t, 2, "beijing", false)?;
    assert!(w
        .run(&a, &t, ticket(&p), true, OK, |_, _, _, _, _| panic!(
            "pause ABA"
        ))
        .is_err());
    let p = w.prepare(&a, &t, 3, OK)?;
    w.invalidate();
    assert!(w
        .run(&a, &t, ticket(&p), true, OK, |_, _, _, _, _| panic!(
            "invalidated"
        ))
        .is_err());
    Ok(())
}
#[test]
fn late_results_revoked_by_city_change_or_system_barrier() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let (_tmp, a, t) = setup()?;
    select(&a, &t, 0, "shenzhen", false)?;
    let w = P4AirLive::default();
    let p = w.prepare(&a, &t, 1, OK)?;
    w.run(&a, &t, ticket(&p), true, OK, |_, _, _, _, _| {
        synthetic(PublicCity::Shenzhen)
    })?;
    select(&a, &t, 1, "beijing", false)?;
    assert_eq!(
        w.validate_delivery(&a, &t, ticket(&p), OK),
        Err(ec::AI_AUTHORIZATION_CHANGED)
    );
    let w = P4AirLive::default();
    let p = w.prepare(&a, &t, 2, OK)?;
    let open = std::cell::Cell::new(true);
    let gate = || {
        if open.get() {
            Ok(())
        } else {
            Err(ec::SESSION_LOCKED)
        }
    };
    let err = w.run(&a, &t, ticket(&p), true, &gate, |_, _, _, _, _| {
        open.set(false);
        synthetic(PublicCity::Beijing)
    });
    assert_eq!(err, Err(ec::SESSION_LOCKED));
    assert!(w.validate_delivery(&a, &t, ticket(&p), OK).is_err());
    Ok(())
}
#[test]
fn native_session_lock_invalidates_a_running_reply() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let (_tmp, a, t) = setup()?;
    select(&a, &t, 0, "shenzhen", false)?;
    let w = P4AirLive::default();
    let p = w.prepare(&a, &t, 1, OK)?;
    let err = w.run(&a, &t, ticket(&p), true, OK, |_, _, _, live, _| {
        live()?;
        lock(&a)?.lock_current();
        synthetic(PublicCity::Shenzhen)
    });
    assert!(err.is_err());
    assert!(w.validate_delivery(&a, &t, ticket(&p), OK).is_err());
    Ok(())
}
#[test]
fn provider_revision_and_selection_also_gate_air() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let (_tmp, a, t) = setup()?;
    select(&a, &t, 0, "shenzhen", false)?;
    let w = P4AirLive::default();
    let change_provider = |rev, provider| {
        lock(&a)?.p4_weather_providers(
            &t,
            Some(
                serde_json::from_value(json!({"expectedRevision":rev,"provider":provider}))
                    .unwrap(),
            ),
        )
    };
    let p = w.prepare(&a, &t, 1, OK)?;
    change_provider(0, "met-norway")?;
    assert!(w.prepare(&a, &t, 1, OK).is_err());
    assert!(w
        .run(&a, &t, ticket(&p), true, OK, |_, _, _, _, _| panic!(
            "unsupported air source fallback"
        ))
        .is_err());
    change_provider(1, "open-meteo")?;
    assert!(w
        .run(&a, &t, ticket(&p), true, OK, |_, _, _, _, _| panic!(
            "provider ABA"
        ))
        .is_err());
    let p = w.prepare(&a, &t, 1, OK)?;
    let _late = w.run(&a, &t, ticket(&p), true, OK, |_, _, _, _, _| {
        synthetic(PublicCity::Shenzhen)
    })?;
    change_provider(2, "visual-crossing")?;
    assert!(w.validate_delivery(&a, &t, ticket(&p), OK).is_err());
    Ok(())
}
