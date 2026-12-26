use super::*;
use crate::p4_weather::open_meteo::{decode, fixtures::synthetic_document};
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
    let temp = Temp(std::env::temp_dir().join(format!("hd-forecast-live-{}", crate::id()?)));
    let mut a = Accounts::new(temp.0.clone())?;
    let f = a.authenticate("Demo forecast", "Synthetic weather testing!", true)?;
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
#[test]
fn exact_three_public_gets_partial_decode_no_keys_and_no_replay() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let (_tmp, a, t) = setup()?;
    let w = P4ForecastLive::default();
    assert!(w.prepare(&a, &t, 0, OK).is_err());
    select(&a, &t, 0, "shenzhen", false)?;
    assert!(w.prepare(&a, &t, 0, OK).is_err());
    let p = w.prepare(&a, &t, 1, OK)?;
    assert_eq!(p["recipient"], ORIGIN);
    assert_eq!(p["latitude"], 22.55);
    let id = ticket(&p);
    assert_eq!(
        w.run(&a, &t, id, false, OK, |_, _, _, _, _, _| panic!(
            "unconfirmed send"
        )),
        Err(ec::AI_PERMISSION_DENIED)
    );
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let addr = listener.local_addr().unwrap();
    let paths = p["paths"].as_array().unwrap().clone();
    let server = thread::spawn(move || {
        for (i, expected) in paths.iter().enumerate() {
            let until = Instant::now() + Duration::from_secs(8);
            let mut stream = loop {
                match listener.accept() {
                    Ok((s, _)) => break s,
                    Err(e)
                        if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < until =>
                    {
                        thread::sleep(Duration::from_millis(5))
                    }
                    Err(e) => panic!("missing expected test request: {e}"),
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
            let mut raw = Vec::new();
            while !raw.ends_with(b"\r\n\r\n") && raw.len() < 8192 {
                let mut c = [0];
                stream.read_exact(&mut c).unwrap();
                raw.push(c[0]);
            }
            assert_eq!(String::from_utf8(raw).unwrap(),format!("GET {} HTTP/1.1\r\nHost: api.open-meteo.com\r\nConnection: close\r\nAccept-Encoding: identity\r\n\r\n",expected.as_str().unwrap()));
            let now = chrono::Utc::now().timestamp();
            let mut doc = synthetic_document(PRODUCTS[i], now);
            if i == 1 {
                doc["hourly_units"]["temperature_2m"] = json!("wrong");
            }
            let bytes = doc.to_string();
            write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",bytes.len(),bytes).unwrap();
        }
    });
    let ret = w.run(&a, &t, id, true, OK, |_, plan, job, stamp, live, cancel| {
        plan.on_loopback(addr, job, stamp, live, cancel)
    });
    server.join().unwrap();
    let packet = ret?;
    assert_eq!(packet["source"], "open-meteo");
    assert_eq!(packet["issuedAt"], Value::Null);
    assert!(
        packet["current"].is_object() && packet["hourly"].is_null() && packet["daily"].is_object()
    );
    assert!(!packet.as_object().unwrap().contains_key("alerts"));
    w.validate_delivery(&a, &t, id, OK)?;
    assert!(w.validate_delivery(&a, &t, id, OK).is_err());
    assert!(w
        .run(&a, &t, id, true, OK, |_, _, _, _, _, _| panic!("replayed"))
        .is_err());
    select(&a, &t, 1, "shenzhen", true)?;
    select(&a, &t, 2, "shenzhen", false)?;
    assert!(w.validate_delivery(&a, &t, id, OK).is_err());
    let next = w.prepare(&a, &t, 3, OK)?;
    assert_eq!(
        w.run(&a, &t, ticket(&next), true, OK, |_, _, _, _, _, _| panic!(
            "rate"
        )),
        Err(ec::AI_RATE_LIMITED)
    );
    Ok(())
}
#[test]
fn superseded_consent_cancel_and_new_session_cannot_deliver() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let (_tmp, a, t) = setup()?;
    select(&a, &t, 0, "beijing", false)?;
    let w = P4ForecastLive::default();
    let old = w.prepare(&a, &t, 1, OK)?;
    let p = w.prepare(&a, &t, 1, OK)?;
    assert_eq!(p["longitude"], 116.4);
    assert!(w.cancel(&a, &t, ticket(&old)).is_err());
    assert!(w
        .run(&a, &t, ticket(&old), true, OK, |_, _, _, _, _, _| panic!(
            "superseded"
        ))
        .is_err());
    w.cancel(&a, &t, ticket(&p))?;
    assert!(w
        .run(&a, &t, ticket(&p), true, OK, |_, _, _, _, _, _| panic!(
            "cancelled"
        ))
        .is_err());
    let p = w.prepare(&a, &t, 1, OK)?;
    let n = std::cell::Cell::new(0);
    let err = w.run(&a, &t, ticket(&p), true, OK, |_, _, _, _, live, _| {
        n.set(n.get() + 1);
        live()?;
        lock(&a)?.lock_current();
        Err(ec::AI_REQUEST_REJECTED)
    });
    assert!(err.is_err());
    assert_eq!(n.get(), 1);
    Ok(())
}
#[test]
fn late_barrier_after_read_and_all_product_failures_never_publish() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let (_tmp, a, t) = setup()?;
    select(&a, &t, 0, "shenzhen", false)?;
    let w = P4ForecastLive::default();
    let p = w.prepare(&a, &t, 1, OK)?;
    let open = std::cell::Cell::new(true);
    let gate = || {
        if open.get() {
            Ok(())
        } else {
            Err(ec::SESSION_LOCKED)
        }
    };
    let result = w.run(&a, &t, ticket(&p), true, &gate, |_, _, _, _, _, _| {
        open.set(false);
        Err(ec::AI_INCOMPATIBLE_RESPONSE)
    });
    assert_eq!(result, Err(ec::SESSION_LOCKED));
    let w = P4ForecastLive::default();
    let p = w.prepare(&a, &t, 1, OK)?;
    let n = std::cell::Cell::new(0);
    let err = w.run(&a, &t, ticket(&p), true, OK, |_, _, _, _, _, _| {
        n.set(n.get() + 1);
        Err(ec::AI_INCOMPATIBLE_RESPONSE)
    });
    assert_eq!(err, Err(ec::AI_INCOMPATIBLE_RESPONSE));
    assert_eq!(n.get(), 3);
    assert!(w.validate_delivery(&a, &t, ticket(&p), OK).is_err());
    Ok(())
}
/// Optional explicit developer compatibility check on a previously acquired public sample.
/// Kept ignored during CI: synthetic/local runs never imply supplier acceptance.
#[test]
#[ignore]
fn previously_acquired_public_city_samples_decode() {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let dir = PathBuf::from(std::env::var_os("HD_PUBLIC_FORECAST_FIXTURES").unwrap());
    let at = std::env::var("HD_PUBLIC_FORECAST_RECEIVED")
        .unwrap()
        .parse()
        .unwrap();
    for (product, name) in PRODUCTS.into_iter().zip(["current", "hourly", "daily"]) {
        let bytes = std::fs::read(dir.join(format!("shenzhen-{name}.json"))).unwrap();
        assert!(
            decode(PublicCity::Shenzhen, product, &bytes, at).is_ok(),
            "{name}"
        );
    }
}
#[test]
fn pause_aba_invalidates_prepared_ticket_new_city_cannot_accept_it() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let (_tmp, a, t) = setup()?;
    select(&a, &t, 0, "shenzhen", false)?;
    let w = P4ForecastLive::default();
    let p = w.prepare(&a, &t, 1, OK)?;
    select(&a, &t, 1, "shenzhen", true)?;
    select(&a, &t, 2, "shenzhen", false)?;
    assert_eq!(
        w.run(&a, &t, ticket(&p), true, OK, |_, _, _, _, _, _| panic!(
            "ABA send"
        )),
        Err(ec::AI_AUTHORIZATION_CHANGED)
    );
    let p = w.prepare(&a, &t, 3, OK)?;
    select(&a, &t, 3, "beijing", false)?;
    assert!(w
        .run(&a, &t, ticket(&p), true, OK, |_, _, _, _, _, _| panic!(
            "wrong city"
        ))
        .is_err());
    let p = w.prepare(&a, &t, 4, OK)?;
    w.invalidate();
    assert!(w
        .run(&a, &t, ticket(&p), true, OK, |_, _, _, _, _, _| panic!(
            "invalidated"
        ))
        .is_err());
    Ok(())
}
#[test]
fn source_scope_checked_after_last_result_and_before_ipc_delivery() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let (_tmp, a, t) = setup()?;
    select(&a, &t, 0, "shenzhen", false)?;
    let w = P4ForecastLive::default();
    let p = w.prepare(&a, &t, 1, OK)?;
    let resolve = |kind| {
        let now = chrono::Utc::now().timestamp();
        decode(
            PublicCity::Shenzhen,
            kind,
            synthetic_document(kind, now).to_string().as_bytes(),
            now,
        )
        .map_err(|_| ec::AI_INCOMPATIBLE_RESPONSE)
    };
    let _withheld = w.run(&a, &t, ticket(&p), true, OK, |kind, _, _, _, _, _| {
        resolve(kind)
    })?;
    select(&a, &t, 1, "beijing", false)?;
    assert_eq!(
        w.validate_delivery(&a, &t, ticket(&p), OK),
        Err(ec::AI_AUTHORIZATION_CHANGED)
    );
    Ok(())
}
#[test]
fn provider_change_alone_blocks_forecast_prepare_start_and_late_delivery() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let (_tmp, a, t) = setup()?;
    select(&a, &t, 0, "shenzhen", false)?;
    let w = P4ForecastLive::default();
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
    change_provider(0, "qweather")?;
    assert!(w.prepare(&a, &t, 1, OK).is_err());
    assert!(w
        .run(&a, &t, ticket(&p), true, OK, |_, _, _, _, _, _| panic!(
            "unsupported source fallback"
        ))
        .is_err());
    change_provider(1, "open-meteo")?;
    assert!(w
        .run(&a, &t, ticket(&p), true, OK, |_, _, _, _, _, _| panic!(
            "provider ABA"
        ))
        .is_err());
    let p = w.prepare(&a, &t, 1, OK)?;
    let received = |kind| {
        let now = chrono::Utc::now().timestamp();
        decode(
            PublicCity::Shenzhen,
            kind,
            synthetic_document(kind, now).to_string().as_bytes(),
            now,
        )
        .map_err(|_| ec::AI_INCOMPATIBLE_RESPONSE)
    };
    let _late = w.run(&a, &t, ticket(&p), true, OK, |kind, _, _, _, _, _| {
        received(kind)
    })?;
    change_provider(2, "weatherapi")?;
    assert!(w.validate_delivery(&a, &t, ticket(&p), OK).is_err());
    Ok(())
}
