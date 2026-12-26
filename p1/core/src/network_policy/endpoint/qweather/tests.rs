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
        // Windows may inherit nonblocking mode from the listening fixture.
        s.set_nonblocking(false).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        s.set_write_timeout(Some(Duration::from_secs(2))).unwrap();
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
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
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
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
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
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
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
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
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
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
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
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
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
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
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
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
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
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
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
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    rejected_receipt_sends_no_bytes(crate::p4_weather_providers::Provider::Weatherapi, true)
}

#[test]
fn same_provider_wrong_installation_reservation_prevents_any_http_bytes() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    rejected_receipt_sends_no_bytes(crate::p4_weather_providers::Provider::Qweather, false)
}

fn rejected_receipt_sends_no_bytes(
    provider: crate::p4_weather_providers::Provider,
    same_installation: bool,
) -> Result<()> {
    use crate::{p4_weather_credentials::WeatherCredentialProvider, p4_weather_providers::quota};
    struct Tmp(std::path::PathBuf);
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let tmp = Tmp(std::env::temp_dir().join(format!("hd-qw-receipt-test-{}", crate::id()?)));
    std::fs::create_dir(&tmp.0).unwrap();
    let (p, mut job, stamp, snap) = fixture(Product::Current)?;
    let installation = if same_installation {
        stamp.binding.installation
    } else {
        stamp.binding.installation.checked_add(1).unwrap()
    };
    transport::qweather_test_installation(&tmp.0, installation)?;
    quota::activate_once(&tmp.0, || Ok(())).unwrap();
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
        socket.set_nonblocking(false).unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let mut b = [0; 1];
        assert_eq!(socket.read(&mut b).unwrap(), 0);
    });
    let r: Result<()> = transport::qweather_loopback_resolver(
        addr,
        &mut job,
        &p.request,
        &stamp,
        &|| Ok(snap.clone()),
        &CancelHandle::default(),
        |permit, stamp, _, guard| {
            // Only one identity is wrong in each test; both durable debits survive rejection.
            let receipt = quota::prepare_reservation(&tmp.0, provider, guard).unwrap();
            let secret = crate::network_policy::credentials::WeatherSendSecret::synthetic_for_test(
                permit,
                stamp,
                WeatherCredentialProvider::Qweather,
                HOST,
                Zeroizing::new(KEY.to_vec()),
            )?;
            Ok((secret, receipt))
        },
        |_| panic!("wrong provider or installation must not send"),
    );
    server.join().unwrap();
    assert_eq!(r, Err(ec::AI_AUTHORIZATION_CHANGED));
    assert_eq!(quota::status(&tmp.0).unwrap().used_24h, 1);
    Ok(())
}

#[test]
fn actual_first_write_guard_cannot_outlive_charged_start_grace() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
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
    let (p, mut job, stamp, snap) = fixture(Product::Current)?;
    transport::qweather_test_installation(&tmp.0, stamp.binding.installation)?;
    quota::activate_once(&tmp.0, || Ok(())).unwrap();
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

fn extended_document(product: Product) -> serde_json::Value {
    let now = chrono::Utc::now().timestamp();
    let at = |t| {
        chrono::DateTime::from_timestamp(t, 0)
            .unwrap()
            .format("%Y-%m-%dT%H:%MZ")
            .to_string()
    };
    let metadata =
        json!({"tag":"opaque-source-tag","attributions":[CurrentResult::ATTRIBUTION_URL]});
    match product {
        Product::Hourly24 => {
            let start = now - now.rem_euclid(3600) + 3600;
            json!({"metadata":metadata,"hours":[
                {"forecastTime":at(start),"temperature":{"value":12.3,"unit":"°C"}},
                {"forecastTime":at(start+3600),"temperature":null,"precipitation":{"amount":{"value":0,"unit":"mm"}}}
            ]})
        }
        Product::Daily7 => {
            let start = now - (now + 28800).rem_euclid(86400);
            json!({"metadata":metadata,"days":[
                {"forecastStartTime":at(start),"forecastEndTime":at(start+86400),"temperatureMin":{"value":0,"unit":"°C"},"temperatureMax":null}
            ]})
        }
        Product::Air => {
            json!({"metadata":metadata,"indexes":[{"code":"cn-mee","aqi":0},{"code":"cn-mee-1h","aqi":42}],"pollutants":[{"code":"pm2p5","concentration":{"value":10.2,"unit":"μg/m3"}},{"code":"pm10","concentration":null}]})
        }
        _ => panic!("not extended product"),
    }
}

#[test]
fn extended_prepare_requires_its_own_feature_and_never_current_or_alerts() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let host = DedicatedHost::parse(HOST).unwrap();
    for product in [Product::Current, Product::Alerts] {
        assert!(matches!(
            QWeatherPlan::prepare_extended(&host, PublicCity::Shenzhen, product),
            Err(ec::AI_PERMISSION_DENIED)
        ));
    }
    for (city, coordinates) in [
        (PublicCity::Shenzhen, "22.55/114.07"),
        (PublicCity::Beijing, "39.91/116.40"),
    ] {
        for (product, prefix, suffix) in [
            (
                Product::Hourly24,
                "/weather/v1/hourly/",
                "?hours=24&localTime=false",
            ),
            (
                Product::Daily7,
                "/weather/v1/daily/",
                "?days=7&localTime=false",
            ),
            (Product::Air, "/airquality/v1/current/", ""),
        ] {
            assert!(matches!(
                QWeatherPlan::prepare(&host, city, product),
                Err(ec::AI_PERMISSION_DENIED)
            ));
            let result = QWeatherPlan::prepare_extended(&host, city, product);
            if cfg!(all(
                debug_assertions,
                feature = "p4-weather-qweather-extended-candidate"
            )) {
                let plan = result?;
                assert_eq!(plan.origin(), format!("https://{HOST}"));
                assert_eq!(plan.target(), format!("{prefix}{coordinates}{suffix}"));
                assert!(plan.request.requires_authorized_writer());
                assert!(wire::write_request(&mut Vec::new(), &plan.request).is_err());
                let equivalent = QWeatherPlan::prepare_extended(&host, city, product)?;
                assert_ne!(plan.instance(), equivalent.instance());
            } else {
                assert!(matches!(result, Err(ec::AI_PERMISSION_DENIED)));
            }
        }
    }
    Ok(())
}

#[test]
fn extended_same_guarded_transport_returns_only_typed_partial_or_undated_projection() -> Result<()>
{
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    use crate::p4_weather::qweather_products::Payload;
    for product in [Product::Hourly24, Product::Daily7, Product::Air] {
        let (p, mut job, stamp, snap) = fixture(product)?;
        let (addr, h) = serve(
            &p,
            200,
            gzip(extended_document(product).to_string().as_bytes()),
        );
        let result = transport::qweather_loopback(
            addr,
            &mut job,
            &p.request,
            &stamp,
            &|| Ok(snap.clone()),
            &CancelHandle::default(),
            Zeroizing::new(KEY.to_vec()),
            |r| p.extended(r),
        );
        h.join().unwrap();
        let data = result?;
        assert_eq!(data.city(), PublicCity::Shenzhen);
        assert_eq!(data.product(), product.weather().unwrap());
        assert_eq!(data.issued_at(), None);
        let body = data.display_at(chrono::Utc::now().timestamp()).unwrap();
        match (product, body) {
            (Product::Hourly24, Payload::Hourly24 { rows }) => {
                assert_eq!(rows.len(), 2);
                assert_eq!(rows[1].at - rows[0].at, 3600);
                assert_eq!(rows[0].values.temperature_c, Some(12.3));
                assert_eq!(rows[1].values.temperature_c, None);
                assert_eq!(rows[1].values.precipitation_mm, Some(0.));
                let c = body.forecast_coverage().unwrap();
                assert_eq!((c.requested, c.returned), (24, 2));
            }
            (Product::Daily7, Payload::Daily7 { rows }) => {
                assert_eq!(rows.len(), 1);
                assert_eq!(rows[0].end_exclusive - rows[0].start_at, 86400);
                assert_eq!(rows[0].min_c, Some(0.));
                assert_eq!(rows[0].max_c, None);
                assert_eq!(rows[0].precipitation_mm, None);
                let c = body.forecast_coverage().unwrap();
                assert_eq!((c.requested, c.returned), (7, 1));
            }
            (Product::Air, Payload::AirUndated(a)) => {
                assert_eq!(a.cn_mee_aqi, Some(0.));
                assert_eq!(a.cn_mee_1h_aqi, Some(42.));
                assert_eq!(a.pm25_ug_m3, Some(10.2));
                assert_eq!(a.pm10_ug_m3, None);
                assert!(a.is_undated());
                assert_eq!(a.source_valid_at(), None);
                assert_eq!(a.pollen_grains_m3(), None);
                assert_eq!(a.qaqi(), None);
                assert_eq!(body.forecast_coverage(), None);
            }
            _ => panic!("wrong product payload"),
        }
        assert!(data.display_at(data.expires_at()).is_none());
    }
    Ok(())
}

#[test]
fn extended_rejects_wrong_product_stale_times_dynamic_attribution_and_echo() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    let mut stale = extended_document(Product::Hourly24);
    stale["hours"][0]["forecastTime"] = json!("2020-01-01T00:00Z");
    let mut attribution = extended_document(Product::Hourly24);
    attribution["metadata"]["attributions"] = json!([
        CurrentResult::ATTRIBUTION_URL,
        "https://attacker.invalid/raw"
    ]);
    let mut echo = extended_document(Product::Hourly24);
    echo["metadata"]["tag"] = json!(std::str::from_utf8(KEY).unwrap());
    // The tag is otherwise a valid opaque string; this proves the guarded reader,
    // not a malformed-product check, is what prevents supplier echo delivery.
    let (p, _, _, _) = fixture(Product::Hourly24)?;
    assert!(p
        .extended(BoundedResponse {
            status: 200,
            gzip: false,
            body: Zeroizing::new(echo.to_string().into_bytes())
        })
        .is_ok());
    for doc in [extended_document(Product::Daily7), stale, attribution, echo] {
        let (p, mut job, stamp, snap) = fixture(Product::Hourly24)?;
        let (addr, h) = serve(&p, 200, gzip(doc.to_string().as_bytes()));
        let out = transport::qweather_loopback(
            addr,
            &mut job,
            &p.request,
            &stamp,
            &|| Ok(snap.clone()),
            &CancelHandle::default(),
            Zeroizing::new(KEY.to_vec()),
            |r| p.extended(r),
        );
        h.join().unwrap();
        assert!(matches!(out, Err(ec::AI_INCOMPATIBLE_RESPONSE)));
    }
    let (p, mut job, stamp, snap) = fixture(Product::Air)?;
    let (addr, h) = serve(
        &p,
        429,
        gzip(extended_document(Product::Air).to_string().as_bytes()),
    );
    let out = transport::qweather_loopback(
        addr,
        &mut job,
        &p.request,
        &stamp,
        &|| Ok(snap.clone()),
        &CancelHandle::default(),
        Zeroizing::new(KEY.to_vec()),
        |r| p.extended(r),
    );
    h.join().unwrap();
    assert!(matches!(out, Err(ec::AI_RATE_LIMITED)));
    Ok(())
}

#[test]
fn extended_never_decodes_current_or_alerts() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    for product in [Product::Current, Product::Alerts] {
        let (p, _, _, _) = fixture(product)?;
        let response = BoundedResponse {
            status: 429,
            gzip: false,
            body: Zeroizing::new(Vec::new()),
        };
        assert!(matches!(
            p.extended(response),
            Err(ec::AI_PERMISSION_DENIED)
        ));
    }
    Ok(())
}

#[cfg(all(debug_assertions, feature = "p4-weather-qweather-extended-candidate"))]
#[test]
fn actual_extended_entry_denies_current_and_alerts_before_resolving_or_connecting() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    for product in [Product::Current, Product::Alerts] {
        let (p, mut job, stamp, snap) = fixture(product)?;
        let out = p.execute_extended(
            &mut job,
            &stamp,
            &|| Ok(snap.clone()),
            &CancelHandle::default(),
            |_, _, _, _| panic!("must not resolve Key"),
        );
        assert!(matches!(out, Err(ec::AI_PERMISSION_DENIED)));
    }
    for product in [Product::Hourly24, Product::Daily7, Product::Air] {
        let (p, mut job, stamp, snap) = fixture(product)?;
        let out = p.execute(
            &mut job,
            &stamp,
            &|| Ok(snap.clone()),
            &CancelHandle::default(),
            |_, _, _, _| panic!("must not resolve Key"),
        );
        assert!(matches!(out, Err(ec::AI_PERMISSION_DENIED)));
    }
    Ok(())
}

#[test]
fn extended_expired_authority_or_other_product_stamp_never_dials_or_resolves_key() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    for expired in [true, false] {
        let (hourly, mut job, stamp, mut snap) = fixture(Product::Hourly24)?;
        let host = DedicatedHost::parse(HOST).unwrap();
        let daily = QWeatherPlan::candidate(&host, PublicCity::Shenzhen, Product::Daily7)?;
        let plan = if expired {
            snap.authority_expires_at = Some(Instant::now());
            &hourly
        } else {
            // Even within one supplier/host/city, an hourly consent cannot send a daily request.
            &daily
        };
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        listener.set_nonblocking(true).unwrap();
        let result = transport::qweather_loopback_resolver(
            listener.local_addr().unwrap(),
            &mut job,
            &plan.request,
            &stamp,
            &|| Ok(snap.clone()),
            &CancelHandle::default(),
            |_, _, _, _| panic!("must never resolve Key or debit quota"),
            |r| plan.extended(r),
        );
        assert!(matches!(result, Err(ec::AI_AUTHORIZATION_CHANGED)));
        assert!(matches!(listener.accept(), Err(e) if e.kind() == std::io::ErrorKind::WouldBlock));
    }
    Ok(())
}

#[test]
fn extended_projection_final_live_lookup_expiry_or_rollback_never_completes_job() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    use crate::network_policy::jobs::State;
    for shift in [1, -1, 0] {
        let (p, mut job, stamp, snap) = fixture(Product::Air)?;
        let (addr, server) = serve(
            &p,
            200,
            gzip(extended_document(Product::Air).to_string().as_bytes()),
        );
        let clock = std::cell::Cell::new(0);
        let boundary = std::cell::Cell::new(None);
        let live = || {
            if let Some(at) = boundary.get() {
                // Fake wall clock reaches expiry or moves backwards while the final
                // authoritative live lookup runs, after successful product decode.
                clock.set(at);
            }
            Ok(snap.clone())
        };
        let out = transport::qweather_loopback_final_check(
            addr,
            &mut job,
            &p.request,
            &stamp,
            &live,
            &CancelHandle::default(),
            Zeroizing::new(KEY.to_vec()),
            |r| {
                let value = p.extended(r)?;
                clock.set(value.received_at());
                assert!(value.display_at(clock.get()).is_some());
                boundary.set(Some(match shift {
                    1 => value.expires_at(),
                    -1 => value.received_at() - 1,
                    _ => value.received_at(),
                }));
                Ok(value)
            },
            |value| QWeatherPlan::check_extended_display(value, clock.get()),
        );
        server.join().unwrap();
        if shift == 0 {
            assert!(out.is_ok());
            assert_eq!(job.state(), State::Completed);
        } else {
            assert!(matches!(out, Err(ec::AI_INCOMPATIBLE_RESPONSE)));
            assert_eq!(job.state(), State::Failed);
        }
    }
    Ok(())
}

#[test]
fn current_projection_final_live_lookup_expiry_or_rollback_never_completes_job() -> Result<()> {
    let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
    use crate::network_policy::jobs::State;
    for shift in [1, -1, 0] {
        let (p, mut job, stamp, snap) = fixture(Product::Current)?;
        let source_time = chrono::Utc::now().format("%Y-%m-%dT%H:%MZ").to_string();
        let doc = json!({"metadata":{"tag":"opaque","attributions":[CurrentResult::ATTRIBUTION_URL]},"validTime":source_time,"temperature":{"value":12.3,"unit":"°C"}});
        let (addr, server) = serve(&p, 200, gzip(doc.to_string().as_bytes()));
        let clock = std::cell::Cell::new(0);
        let boundary = std::cell::Cell::new(None);
        let live = || {
            if let Some(at) = boundary.get() {
                clock.set(at);
            }
            Ok(snap.clone())
        };
        let out = transport::qweather_loopback_final_check(
            addr,
            &mut job,
            &p.request,
            &stamp,
            &live,
            &CancelHandle::default(),
            Zeroizing::new(KEY.to_vec()),
            |r| {
                let value = p.current(r)?;
                clock.set(value.received_at);
                assert!(value.display_at(clock.get()).is_some());
                boundary.set(Some(match shift {
                    1 => value.expires_at(),
                    -1 => value.received_at - 1,
                    _ => value.received_at,
                }));
                Ok(value)
            },
            |value| QWeatherPlan::check_current_display(value, clock.get()),
        );
        server.join().unwrap();
        if shift == 0 {
            assert!(out.is_ok());
            assert_eq!(job.state(), State::Completed);
        } else {
            assert!(matches!(out, Err(ec::AI_INCOMPATIBLE_RESPONSE)));
            assert_eq!(job.state(), State::Failed);
        }
    }
    Ok(())
}
