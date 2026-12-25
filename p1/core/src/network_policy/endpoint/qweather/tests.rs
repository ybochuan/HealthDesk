use super::*;
use crate::network_policy::{
    grants::{decide, test_request_for, PolicySnapshot, Purpose, Target},
    jobs::{Job, JobIssuer},
    transport::{self, CancelHandle},
    wire::{self, HeaderAuth},
};
use serde_json::json;
use std::{
    io::{Read, Write},
    net::TcpListener,
    thread,
    time::Duration,
};
const HOST: &str = "synthetic.qweatherapi.com";
const KEY: &[u8] = b"SyntheticWeather123";
fn fixture(product: Product) -> Result<(QWeatherPlan, Job, RequestStamp, PolicySnapshot)> {
    let host = DedicatedHost::parse(HOST).unwrap();
    let plan = QWeatherPlan::candidate(&host, PublicCity::Shenzhen, product)?;
    let mut issuer = JobIssuer::new()?;
    let mut job = issuer.create(Purpose::WeatherCredentialedQuery, Instant::now())?;
    let (mut snap, raw) = test_request_for(Purpose::WeatherCredentialedQuery, job.id());
    let mut binding = raw.binding;
    binding.target = Target::Service(plan.origin().into());
    binding.secret_revision = 1;
    binding.service = crate::p4_weather_credentials::WeatherCredentialProvider::Qweather.service();
    let stamp = plan.stamp(&binding, job.id(), raw.expires_at)?;
    snap.binding = Some(binding);
    snap.confirmed = Some(stamp.clone());
    job.authorize(decide(&snap, &stamp)?, &snap)?;
    Ok((plan, job, stamp, snap))
}
fn gzip(b: &[u8]) -> Vec<u8> {
    let mut g = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    g.write_all(b).unwrap();
    g.finish().unwrap()
}
fn response() -> Vec<u8> {
    let now = chrono::Utc::now().format("%Y-%m-%dT%H:%MZ").to_string();
    gzip(json!({"metadata":{"tag":"test","attributions":["synthetic"]},"validTime":now,"temperature":{"value":12.3,"unit":"°C"}}).to_string().as_bytes())
}
fn serve(
    plan: &QWeatherPlan,
    status: u16,
    body: Vec<u8>,
) -> (std::net::SocketAddr, thread::JoinHandle<()>) {
    serve_with_hook(plan, status, body, || {})
}
fn serve_with_hook(
    plan: &QWeatherPlan,
    status: u16,
    body: Vec<u8>,
    after_read: impl FnOnce() + Send + 'static,
) -> (std::net::SocketAddr, thread::JoinHandle<()>) {
    let expected=format!("GET {} HTTP/1.1\r\nHost: {HOST}\r\nConnection: close\r\nAccept-Encoding: gzip\r\nX-QW-Api-Key: {}\r\n\r\n",plan.target(),std::str::from_utf8(KEY).unwrap());
    let l = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    l.set_nonblocking(true).unwrap();
    let addr = l.local_addr().unwrap();
    let h = thread::spawn(move || {
        let until = Instant::now() + Duration::from_secs(5);
        let mut s = loop {
            match l.accept() {
                Ok((s, _)) => break s,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < until => {
                    thread::sleep(Duration::from_millis(5))
                }
                Err(e) => panic!("test request missing {e}"),
            }
        };
        s.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        let mut bytes = Vec::new();
        while !bytes.ends_with(b"\r\n\r\n") && bytes.len() < 8192 {
            let mut b = [0];
            s.read_exact(&mut b).unwrap();
            bytes.push(b[0]);
        }
        assert!(bytes == expected.as_bytes(), "wire mismatch");
        after_read();
        let _=write!(s,"HTTP/1.1 {status} TEST\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",body.len());
        let _ = s.write_all(&body);
        drop(s);
        let until = Instant::now() + Duration::from_millis(100);
        while Instant::now() < until {
            match l.accept() {
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5))
                }
                _ => panic!("unexpected retry"),
            }
        }
    });
    (addr, h)
}
#[test]
fn exact_public_products_and_release_closed() -> Result<()> {
    let host = DedicatedHost::parse(HOST).unwrap();
    assert!(QWeatherPlan::prepare(&host, PublicCity::Shenzhen, Product::Current).is_ok());
    assert!(QWeatherPlan::prepare(&host, PublicCity::Shenzhen, Product::Alerts).is_err());
    for (product, path) in [
        (
            Product::Current,
            "/weather/v1/current/22.55/114.07?localTime=false",
        ),
        (
            Product::Hourly24,
            "/weather/v1/hourly/22.55/114.07?hours=24&localTime=false",
        ),
        (
            Product::Daily7,
            "/weather/v1/daily/22.55/114.07?days=7&localTime=false",
        ),
        (Product::Air, "/airquality/v1/current/22.55/114.07"),
        (Product::Alerts, "/weatheralert/v1/current/22.55/114.07"),
    ] {
        let a = QWeatherPlan::candidate(&host, PublicCity::Shenzhen, product)?;
        assert_eq!(a.target(), path);
        assert!(a.request.requires_authorized_writer());
        assert!(wire::write_request(&mut Vec::new(), &a.request).is_err());
    }
    Ok(())
}
#[test]
fn exact_authenticated_gzip_loopback_and_429_no_retry() -> Result<()> {
    for status in [200, 429] {
        let (p, mut job, stamp, snap) = fixture(Product::Current)?;
        let (addr, h) = serve(&p, status, response());
        let out = transport::qweather_loopback(
            addr,
            &mut job,
            &p.request,
            &stamp,
            &|| Ok(snap.clone()),
            &CancelHandle::default(),
            Zeroizing::new(KEY.to_vec()),
            |r| p.decoded(r),
        );
        h.join().unwrap();
        if status == 200 {
            let Data::Weather(x) = out? else { panic!() };
            assert_eq!(x.issued_at(), None);
            let qweather_v1::Data::Current { estimate, .. } = x.data else {
                panic!()
            };
            assert_eq!(estimate.values.temperature_c, Some(12.3));
        } else {
            assert!(matches!(out, Err(ec::AI_RATE_LIMITED)))
        }
    }
    Ok(())
}
#[test]
fn per_request_seal_and_narrowed_auth_scope() -> Result<()> {
    let (p, _, stamp, _) = fixture(Product::Current)?;
    let host = DedicatedHost::parse(HOST).unwrap();
    let another = QWeatherPlan::candidate(&host, PublicCity::Shenzhen, Product::Current)?;
    let auth = HeaderAuth::qweather_synthetic(&p.request, &stamp, Zeroizing::new(KEY.to_vec()))?;
    assert!(wire::write_authorized_request(&mut Vec::new(), &another.request, &auth).is_err()); // equivalent target not same frozen request
    let mut good = Vec::new();
    wire::write_authorized_request(&mut good, &p.request, &auth).unwrap();
    assert!(wire::write_authorized_request(&mut Vec::new(), &p.request, &auth).is_err());
    assert!(HeaderAuth::qweather_synthetic(
        &p.request,
        &stamp,
        Zeroizing::new(b"bad\r\nheader".to_vec())
    )
    .is_err());
    for bad in [b"bad&query=key".to_vec(), vec![b'A'; 129]] {
        assert!(HeaderAuth::qweather_synthetic(&p.request, &stamp, Zeroizing::new(bad)).is_err());
    }
    let mut wrong = stamp.clone();
    wrong.binding.target = Target::Service("https://other.example".into());
    assert!(
        HeaderAuth::qweather_synthetic(&p.request, &wrong, Zeroizing::new(KEY.to_vec())).is_err()
    );
    Ok(())
}
#[test]
fn no_confirm_or_cancel_no_network_no_key_resolution() -> Result<()> {
    for cancelled in [false, true] {
        let (p, mut job, stamp, mut snap) = fixture(Product::Air)?;
        let l = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let addr = l.local_addr().unwrap();
        l.set_nonblocking(true).unwrap();
        let c = CancelHandle::default();
        if cancelled {
            c.cancel()
        } else {
            snap.confirmed = None
        }
        let result: Result<()> = transport::qweather_loopback(
            addr,
            &mut job,
            &p.request,
            &stamp,
            &|| Ok(snap.clone()),
            &c,
            Zeroizing::new(KEY.to_vec()),
            |_| panic!("must not publish"),
        );
        assert!(result.is_err());
        assert!(matches!(l.accept(),Err(e)if e.kind()==std::io::ErrorKind::WouldBlock));
    }
    Ok(())
}
#[test]
fn encoding_and_caps_are_qweather_only() -> Result<()> {
    let (p, _, stamp, _) = fixture(Product::Current)?;
    let auth = HeaderAuth::qweather_synthetic(&p.request, &stamp, Zeroizing::new(KEY.to_vec()))?;
    let bytes = response();
    let mut wire_bytes = format!(
        "HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\n\r\n",
        bytes.len()
    )
    .into_bytes();
    wire_bytes.extend(bytes);
    assert!(wire::read_response(&mut wire_bytes.as_slice()).is_err()); // existing OpenMeteo/AI NEVER gzip
    let decoded =
        wire::read_qweather_response(&mut wire_bytes.as_slice(), &p.request, &auth).unwrap();
    assert!(decoded.gzip);
    assert!(wire::read_response_for_request(&mut wire_bytes.as_slice(), &p.request).is_err());
    let header_echo = format!(
        "HTTP/1.1 200 OK\r\nX-Echo: {}\r\nContent-Length: 0\r\n\r\n",
        std::str::from_utf8(KEY).unwrap()
    );
    assert!(wire::read_qweather_response(&mut header_echo.as_bytes(), &p.request, &auth).is_err());
    for h in [
        "Content-Encoding: gzip\r\nContent-Encoding: gzip\r\nContent-Length: 0",
        "Content-Encoding: gzip, identity\r\nContent-Length: 0",
        "Content-Encoding: gzip\r\nContent-Length: 65537",
        "Content-Length: 131073",
    ] {
        let b = format!("HTTP/1.1 200 OK\r\n{h}\r\n\r\n");
        assert!(wire::read_qweather_response(&mut b.as_bytes(), &p.request, &auth).is_err());
    }
    let bomb = gzip(&vec![b'x'; qweather_wire::MAX_JSON_BYTES + 1]);
    let r = BoundedResponse {
        status: 200,
        gzip: true,
        body: Zeroizing::new(bomb),
    };
    assert!(matches!(p.decoded(r), Err(ec::AI_INCOMPATIBLE_RESPONSE)));
    Ok(())
}

#[test]
fn provider_echo_in_raw_gzip_and_json_escaped_fields_is_rejected() -> Result<()> {
    for raw in [
        format!(r#"{{"echo":"{}"}}"#, std::str::from_utf8(KEY).unwrap()),
        format!(
            r#"{{"echo":"\u0053{}"}}"#,
            std::str::from_utf8(&KEY[1..]).unwrap()
        ),
        format!(
            r#"{{"\u0053{}":"ignored"}}"#,
            std::str::from_utf8(&KEY[1..]).unwrap()
        ),
    ] {
        let (p, mut job, stamp, snap) = fixture(Product::Current)?;
        let (addr, h) = serve(&p, 200, gzip(raw.as_bytes()));
        let out: Result<()> = transport::qweather_loopback(
            addr,
            &mut job,
            &p.request,
            &stamp,
            &|| Ok(snap.clone()),
            &CancelHandle::default(),
            Zeroizing::new(KEY.to_vec()),
            |_| panic!("echo delivered"),
        );
        h.join().unwrap();
        assert_eq!(out, Err(ec::AI_INCOMPATIBLE_RESPONSE));
    }
    Ok(())
}
#[test]
fn late_cancel_after_actual_send_no_result() -> Result<()> {
    let (p, mut job, stamp, snap) = fixture(Product::Current)?;
    let c = CancelHandle::default();
    let server_cancel = c.clone();
    let (addr, h) = serve_with_hook(&p, 200, response(), move || server_cancel.cancel());
    let out: Result<()> = transport::qweather_loopback(
        addr,
        &mut job,
        &p.request,
        &stamp,
        &|| Ok(snap.clone()),
        &c,
        Zeroizing::new(KEY.to_vec()),
        |_| panic!("late cancel must withhold reply"),
    );
    h.join().unwrap();
    assert_eq!(out, Err(ec::AI_CANCELLED));
    Ok(())
}
#[test]
fn current_projection_rejects_dynamic_attribution_and_discards_metadata() -> Result<()> {
    let (p, _, _, _) = fixture(Product::Current)?;
    let now = chrono::Utc::now().format("%Y-%m-%dT%H:%MZ").to_string();
    let mut doc = json!({"metadata":{"tag":"untrusted-tag","attributions":["https://developer.qweather.com/attribution.html"]},"validTime":now,"temperature":{"value":12.3,"unit":"°C"}});
    let raw = |v: &serde_json::Value| BoundedResponse {
        status: 200,
        body: Zeroizing::new(v.to_string().into_bytes()),
        gzip: false,
    };
    let current = p.current(raw(&doc))?;
    assert_eq!(current.estimate.values.temperature_c, Some(12.3));
    assert!((0..1800).contains(&(current.received_at - current.valid_at)));
    doc["metadata"]["attributions"] = json!(["https://attacker.invalid/raw"]);
    assert!(matches!(
        p.current(raw(&doc)),
        Err(ec::AI_INCOMPATIBLE_RESPONSE)
    ));
    Ok(())
}

#[test]
fn failed_connect_never_resolves_key_or_debits_quota() -> Result<()> {
    let (p, mut job, stamp, snap) = fixture(Product::Current)?;
    let l = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let addr = l.local_addr().unwrap();
    drop(l);
    let r: Result<()> = transport::qweather_loopback_resolver(
        addr,
        &mut job,
        &p.request,
        &stamp,
        &|| Ok(snap.clone()),
        &CancelHandle::default(),
        |_, _, _, _| panic!("no authenticated transport; no quota or Key resolve"),
        |_| panic!("no reply"),
    );
    assert!(r.is_err());
    Ok(())
}
#[test]
fn wrong_provider_reservation_prevents_any_http_bytes() -> Result<()> {
    use crate::{
        p4_weather_credentials::WeatherCredentialProvider,
        p4_weather_providers::{quota, Provider},
    };
    struct Tmp(std::path::PathBuf);
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let tmp = Tmp(std::env::temp_dir().join(format!("hd-qw-receipt-test-{}", crate::id()?)));
    std::fs::create_dir(&tmp.0).unwrap();
    crate::network_policy::installation::initialize(&tmp.0)?;
    quota::activate_once(&tmp.0, || Ok(())).unwrap();
    let (p, mut job, stamp, snap) = fixture(Product::Current)?;
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let addr = listener.local_addr().unwrap();
    listener.set_nonblocking(true).unwrap();
    let server = thread::spawn(move || {
        let end = Instant::now() + Duration::from_secs(5);
        let mut socket = loop {
            match listener.accept() {
                Ok((s, _)) => break s,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < end => {
                    thread::sleep(Duration::from_millis(5))
                }
                Err(_) => panic!("missing test connection"),
            }
        };
        socket
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let mut b = [0; 1];
        assert_eq!(socket.read(&mut b).unwrap_or(0), 0);
    });
    let r: Result<()> = transport::qweather_loopback_resolver(
        addr,
        &mut job,
        &p.request,
        &stamp,
        &|| Ok(snap.clone()),
        &CancelHandle::default(),
        |permit, stamp, _, guard| {
            // Synthetic test intentionally uses another provider's durable receipt.
            let receipt = quota::prepare_reservation(&tmp.0, Provider::Weatherapi, guard).unwrap();
            let secret = crate::network_policy::credentials::WeatherSendSecret::synthetic_for_test(
                permit,
                stamp,
                WeatherCredentialProvider::Qweather,
                HOST,
                Zeroizing::new(KEY.to_vec()),
            )?;
            Ok((secret, receipt))
        },
        |_| panic!("wrong provider must not send"),
    );
    server.join().unwrap();
    assert_eq!(r, Err(ec::AI_AUTHORIZATION_CHANGED));
    Ok(())
}

#[test]
fn actual_first_write_guard_cannot_outlive_charged_start_grace() -> Result<()> {
    use crate::{
        p4_weather_credentials::WeatherCredentialProvider,
        p4_weather_providers::{quota, Provider},
    };
    struct Tmp(std::path::PathBuf);
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let tmp = Tmp(std::env::temp_dir().join(format!("hd-qw-write-fence-{}", crate::id()?)));
    std::fs::create_dir(&tmp.0).unwrap();
    crate::network_policy::installation::initialize(&tmp.0)?;
    quota::activate_once(&tmp.0, || Ok(())).unwrap();
    let (p, mut job, stamp, snap) = fixture(Product::Current)?;
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let addr = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let end = Instant::now() + Duration::from_secs(5);
        let mut socket = loop {
            match listener.accept() {
                Ok((s, _)) => break s,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < end => {
                    thread::sleep(Duration::from_millis(5))
                }
                Err(e) => panic!("fixture connection: {e}"),
            }
        };
        socket.set_nonblocking(false).unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        let mut b = [0; 1];
        assert_eq!(
            socket.read(&mut b).unwrap(),
            0,
            "no HTTP byte after write grace"
        );
    });
    let resolved = std::cell::Cell::new(false);
    let calls = std::cell::Cell::new(0u32);
    let live = || {
        if resolved.get() {
            calls.set(calls.get() + 1);
            // The first fresh lookup after resolver is stream check, the next
            // two validate the receipt. Block the actual socket write lookup.
            if calls.get() == 4 {
                thread::sleep(Duration::from_millis(5250));
            }
        }
        Ok(snap.clone())
    };
    let r: Result<()> = transport::qweather_loopback_resolver(
        addr,
        &mut job,
        &p.request,
        &stamp,
        &live,
        &CancelHandle::default(),
        |permit, stamp, _, guard| {
            let receipt = quota::prepare_reservation(&tmp.0, Provider::Qweather, guard).unwrap();
            let secret = crate::network_policy::credentials::WeatherSendSecret::synthetic_for_test(
                permit,
                stamp,
                WeatherCredentialProvider::Qweather,
                HOST,
                Zeroizing::new(KEY.to_vec()),
            )?;
            resolved.set(true);
            Ok((secret, receipt))
        },
        |_| panic!("expired write must not decode response"),
    );
    server.join().unwrap();
    assert!(calls.get() >= 4);
    assert_eq!(r, Err(ec::AI_TIMEOUT));
    assert_eq!(quota::status(&tmp.0).unwrap().used_24h, 1);
    Ok(())
}
