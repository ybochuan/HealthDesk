use super::*;
use rcgen::{
    BasicConstraints, Certificate, CertificateParams, DistinguishedName, DnType,
    ExtendedKeyUsagePurpose, IsCa, KeyPair, KeyUsagePurpose,
};
use rustls::{
    pki_types::{PrivatePkcs8KeyDer, ServerName},
    ClientConfig, ClientConnection,
};
use serde_json::{json, Value};
struct Pki {
    ca: Certificate,
    ca_key: KeyPair,
}
struct Leaf {
    cert: Certificate,
    key: KeyPair,
}
impl Leaf {
    fn key(&self) -> PrivateKeyDer<'static> {
        PrivatePkcs8KeyDer::from(self.key.serialize_der()).into()
    }
}
impl Pki {
    fn new(cn: &str) -> Self {
        let key = KeyPair::generate().unwrap();
        let mut p = CertificateParams::new(vec![]).unwrap();
        p.distinguished_name = DistinguishedName::new();
        p.distinguished_name.push(DnType::CommonName, cn);
        p.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        p.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
        Self {
            ca: p.self_signed(&key).unwrap(),
            ca_key: key,
        }
    }
    fn leaf(&self, server: bool) -> Leaf {
        let key = KeyPair::generate().unwrap();
        let mut p = CertificateParams::new(if server {
            vec!["127.0.0.1".into()]
        } else {
            vec![]
        })
        .unwrap();
        p.distinguished_name = DistinguishedName::new();
        p.distinguished_name.push(
            DnType::CommonName,
            if server {
                "Synthetic desktop"
            } else {
                "Synthetic phone"
            },
        );
        p.key_usages = vec![KeyUsagePurpose::DigitalSignature];
        p.extended_key_usages = vec![if server {
            ExtendedKeyUsagePurpose::ServerAuth
        } else {
            ExtendedKeyUsagePurpose::ClientAuth
        }];
        Leaf {
            cert: p.signed_by(&key, &self.ca, &self.ca_key).unwrap(),
            key,
        }
    }
}
fn config(ca: &Pki, client: Option<&Leaf>) -> Arc<ClientConfig> {
    let mut roots = RootCertStore::empty();
    roots.add(ca.ca.der().clone()).unwrap();
    let p = ClientConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .with_root_certificates(roots);
    let cfg = match client {
        Some(c) => p
            .with_client_auth_cert(vec![c.cert.der().clone()], c.key())
            .unwrap(),
        None => p.with_no_client_auth(),
    };
    Arc::new(cfg)
}
fn pack(addr: SocketAddr, path: &str, body: &[u8], headers: &str) -> Vec<u8> {
    let mut r=format!("POST {path} HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{headers}\r\n",body.len()).into_bytes();
    r.extend(body);
    r
}
/// The reference client performs standard hostname+chain checks AND an explicit QR SPKI match.
/// Never send challenge or health bytes before both succeed.
fn send(
    addr: SocketAddr,
    cfg: Arc<ClientConfig>,
    pin: &str,
    req: Vec<u8>,
) -> io::Result<(u16, Value)> {
    let ch = request_stream(addr, cfg, pin, req)?;
    read_reply(ch)
}
fn request_stream(
    addr: SocketAddr,
    cfg: Arc<ClientConfig>,
    pin: &str,
    req: Vec<u8>,
) -> io::Result<StreamOwned<ClientConnection, TcpStream>> {
    let host = ServerName::IpAddress(Ipv4Addr::LOCALHOST.into());
    let mut conn = ClientConnection::new(cfg, host).map_err(|_| invalid())?;
    let mut sock = TcpStream::connect_timeout(&addr, Duration::from_secs(2))?;
    sock.set_read_timeout(Some(Duration::from_secs(3)))?;
    sock.set_write_timeout(Some(Duration::from_secs(3)))?;
    while conn.is_handshaking() {
        conn.complete_io(&mut sock)?;
    }
    let leaf = conn
        .peer_certificates()
        .and_then(|v| v.first())
        .ok_or_else(invalid)?;
    let spki = webpki::EndEntityCert::try_from(leaf)
        .map_err(|_| invalid())?
        .subject_public_key_info();
    if hash(spki.as_ref()) != pin {
        return Err(invalid());
    }
    let mut ch = StreamOwned::new(conn, sock);
    ch.write_all(&req)?;
    ch.flush()?;
    Ok(ch)
}
fn read_reply(ch: StreamOwned<ClientConnection, TcpStream>) -> io::Result<(u16, Value)> {
    let mut r = Vec::new();
    ch.take(8192).read_to_end(&mut r)?;
    let i = r
        .windows(4)
        .position(|s| s == b"\r\n\r\n")
        .ok_or_else(invalid)?;
    let status = std::str::from_utf8(&r[..i])
        .ok()
        .and_then(|s| s.lines().next()?.split_whitespace().nth(1)?.parse().ok())
        .ok_or_else(invalid)?;
    Ok((
        status,
        serde_json::from_slice(&r[i + 4..]).map_err(|_| invalid())?,
    ))
}
// New TLS request after losing the first 202: only original public locators are returned.
fn assert_start_replay(first: &Value, (status, replay): (u16, Value)) {
    assert_eq!(status, 202);
    for key in ["pairingId", "bindingId", "generation"] {
        assert_eq!(first[key], replay[key]);
    }
    assert_eq!(replay.as_object().unwrap().len(), 4);
    assert!(
        replay["expiresInSeconds"].as_u64().unwrap() <= first["expiresInSeconds"].as_u64().unwrap()
    );
}
fn identity(ca: &Pki, server: &Leaf) -> ServerIdentity {
    ServerIdentity::from_der(
        vec![server.cert.der().clone()],
        server.key(),
        ca.ca.der().clone(),
    )
    .unwrap()
}
#[test]
fn real_tls13_requires_both_authenticated_peers_and_matching_qr_pin() {
    use std::sync::atomic::AtomicUsize;
    let ca = Pki::new("test-root");
    let other = Pki::new("unrelated-root");
    let cert = ca.leaf(true);
    let phone = ca.leaf(false);
    let wrong = other.leaf(false);
    let identity = identity(&ca, &cert);
    let pin = identity.spki_sha256.clone();
    let expected = hash(phone.cert.der());
    let gate = Arc::new(AtomicBool::new(true));
    let open = gate.clone();
    let calls = Arc::new(AtomicUsize::new(0));
    let k = calls.clone();
    let w = LoopbackWindow::start(
        identity,
        Duration::from_secs(20),
        Arc::new(move || open.load(Ordering::Acquire)),
        Arc::new(move |peer, req, _rates, publish| {
            assert_eq!(peer.fingerprint(), expected);
            assert!(matches!(req, Request::Start(_)));
            k.fetch_add(1, Ordering::SeqCst);
            publish(Outcome::json(202, &json!({"status":"pending"})))
        }),
    )
    .unwrap();
    let addr = w.addr;
    assert!(addr.ip().is_loopback());
    let raw = json!({"slot_id":"a".repeat(32),"challenge":"b".repeat(32)}).to_string();
    let req = || pack(addr, "/api/v1/pair/start", raw.as_bytes(), "");
    assert!(send(addr, config(&other, Some(&phone)), &pin, req()).is_err());
    assert!(send(addr, config(&ca, Some(&wrong)), &pin, req()).is_err());
    assert!(send(addr, config(&ca, None), &pin, req()).is_err());
    assert!(send(addr, config(&ca, Some(&phone)), &"0".repeat(64), req()).is_err());
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert_eq!(
        send(addr, config(&ca, Some(&phone)), &pin, req()).unwrap(),
        (202, json!({"status":"pending"}))
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    gate.store(false, Ordering::Release);
    drop(w);
    assert!(TcpStream::connect(addr).is_err());
}
#[test]
fn bounded_single_request_routes_closed_shapes_and_anonymous_retry() {
    let addr = "127.0.0.1:12345".parse().unwrap();
    let body = br#"{"pairing_id":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}"#;
    let ok = pack(addr, "/api/v1/pair/complete", body, "");
    assert!(matches!(parse_req(&ok[..], addr), Ok(Request::Complete(_))));
    let invalid=[
        pack(addr,"/api/v1/members",body,""),
        pack(addr,"/api/v1/sync/writeback",body,""),
        pack(addr,"/api/v1/ingest/batches?member=wrong",body,""),
        pack(addr,"/api/v1/pair/complete",body,"Transfer-Encoding: chunked\r\n"),
        pack(addr,"/api/v1/pair/complete",body,"Content-Length: 2\r\n"),
        pack(addr,"/api/v1/pair/complete",br#"{"pairing_id":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","member_id":"self"}"#,""),
        pack(addr,"/api/v1/pair/complete",br#"{"pairing_id":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","pairing_id":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"}"#,""),
    ];
    for raw in invalid {
        assert!(parse_req(&raw[..], addr).is_err())
    }
    let no_auth = pack(addr, "/api/v1/ingest/batches", b"{}", "");
    assert!(matches!(parse_req(&no_auth[..], addr), Err(401)));
    let large=format!("POST /api/v1/ingest/batches HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",MAX_BODY+1);
    assert!(matches!(parse_req(large.as_bytes(), addr), Err(413)));
    let mut out = Vec::new();
    response(&mut out, Outcome::Error(429)).unwrap();
    let s = String::from_utf8(out).unwrap();
    assert!(s.contains("Retry-After: 60"));
    let b: Value = serde_json::from_str(s.split("\r\n\r\n").nth(1).unwrap()).unwrap();
    assert_eq!(b["error"], "r3.rateLimited");
    assert_eq!(b["retryAfter"], 60);
    assert!(hex(b["traceId"].as_str().unwrap(), 32));
    let mut rate = Rate::default();
    let t = Instant::now();
    for _ in 0..6 {
        assert!(rate.batch("a", t))
    }
    assert!(!rate.batch("a", t));
    for i in 0..14 {
        assert!(rate.batch(&format!("x{i}"), t))
    }
    assert!(!rate.batch("other", t));
    assert!(rate.batch("a", t + Duration::from_secs(60)));
}
#[cfg(test)]
mod accounts;
