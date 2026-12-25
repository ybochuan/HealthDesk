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
    let mut job = issuer.create(Purpose::WeatherQuery, Instant::now())?;
    let (mut snap, raw) = test_request_for(Purpose::WeatherQuery, job.id());
    let mut binding = raw.binding;
    binding.target = Target::Service(plan.origin().into());
    binding.secret_revision = 1;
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
        write!(s,"HTTP/1.1 {status} TEST\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",body.len()).unwrap();
        s.write_all(&body).unwrap();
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
    assert!(QWeatherPlan::prepare(&host, PublicCity::Shenzhen, Product::Current).is_err());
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
    let (p, _, _, _) = fixture(Product::Current)?;
    let bytes = response();
    let mut wire_bytes = format!(
        "HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\n\r\n",
        bytes.len()
    )
    .into_bytes();
    wire_bytes.extend(bytes);
    assert!(wire::read_response(&mut wire_bytes.as_slice()).is_err()); // existing OpenMeteo/AI NEVER gzip
    let decoded = wire::read_response_for_request(&mut wire_bytes.as_slice(), &p.request).unwrap();
    assert!(decoded.gzip);
    for h in [
        "Content-Encoding: gzip\r\nContent-Encoding: gzip\r\nContent-Length: 0",
        "Content-Encoding: gzip, identity\r\nContent-Length: 0",
        "Content-Encoding: gzip\r\nContent-Length: 65537",
        "Content-Length: 131073",
    ] {
        let b = format!("HTTP/1.1 200 OK\r\n{h}\r\n\r\n");
        assert!(wire::read_response_for_request(&mut b.as_bytes(), &p.request).is_err());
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
