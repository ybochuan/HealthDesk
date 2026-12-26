//! Isolated W-S4b loopback experiment. Compiled only as part of broker tests.
//! One exact TLS 1.3 connection / HTTP/1.1 message in each direction; synthetic
//! CA, fixed .invalid service identity, no DNS, ALPN fallback, proxy, redirect,
//! supplier sender, public listener or production registration. A TLS close_notify
//! half-close frames each message before handling. Not a general HTTP server.
use super::*;
use ring::signature::Ed25519KeyPair;
use rustls::{
    pki_types::{CertificateDer, PrivatePkcs8KeyDer, ServerName},
    ClientConfig, ClientConnection, RootCertStore, ServerConfig, ServerConnection, StreamOwned,
};
use std::{
    io::{self, Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

const HOST: &str = "weather.healthdesk.invalid";
const HEAD_LIMIT: usize = 16 * 1024;
const RESPONSE_LIMIT: usize = 64 * 1024;
const DEADLINE: Duration = Duration::from_secs(4);
const SIGNATURE_HEADER: &str = "x-hd-fixture-response-proof";
const RESPONSE_PROFILE: &str = "healthdesk.weather.response.v1.fixture";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WireFailure {
    Malformed,
    Oversize,
    Tls,
    Io,
    Denied,
}
type WireResult<T> = std::result::Result<T, WireFailure>;

fn new_key() -> WireResult<Ed25519KeyPair> {
    Ed25519KeyPair::from_pkcs8(
        Ed25519KeyPair::generate_pkcs8(&SystemRandom::new())
            .map_err(|_| WireFailure::Tls)?
            .as_ref(),
    )
    .map_err(|_| WireFailure::Tls)
}
struct DeadlineIo {
    socket: TcpStream,
    deadline: Instant,
}
impl DeadlineIo {
    fn remaining(&self) -> io::Result<Duration> {
        self.deadline
            .checked_duration_since(Instant::now())
            .filter(|v| !v.is_zero())
            .ok_or_else(|| io::Error::from(io::ErrorKind::TimedOut))
    }
}
impl Read for DeadlineIo {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        self.socket.set_read_timeout(Some(self.remaining()?))?;
        self.socket.read(b)
    }
}
impl Write for DeadlineIo {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        self.socket.set_write_timeout(Some(self.remaining()?))?;
        self.socket.write(b)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.socket.set_write_timeout(Some(self.remaining()?))?;
        self.socket.flush()
    }
}
fn receive(s: &mut impl Read, max: usize) -> WireResult<Vec<u8>> {
    let mut out = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        let n = s.read(&mut buf).map_err(|_| WireFailure::Io)?;
        if n == 0 {
            break;
        }
        if out.len().checked_add(n).is_none_or(|v| v > max) {
            return Err(WireFailure::Oversize);
        }
        out.extend_from_slice(&buf[..n]);
    }
    Ok(out)
}
// Existing native pinned ring profile; no post-quantum compatibility claim.
#[allow(deprecated)]
fn tls_provider() -> Arc<rustls::crypto::CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

struct LoopbackTls {
    ca: CertificateDer<'static>,
    server: Arc<ServerConfig>,
}
impl LoopbackTls {
    fn new(cert_name: &str) -> WireResult<Self> {
        let mut params =
            rcgen::CertificateParams::new(Vec::<String>::new()).map_err(|_| WireFailure::Tls)?;
        params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Constrained(0));
        params.key_usages = vec![
            rcgen::KeyUsagePurpose::KeyCertSign,
            rcgen::KeyUsagePurpose::CrlSign,
        ];
        let ca_key = rcgen::KeyPair::generate().map_err(|_| WireFailure::Tls)?;
        let ca = params.self_signed(&ca_key).map_err(|_| WireFailure::Tls)?;
        let mut leaf =
            rcgen::CertificateParams::new(vec![cert_name.into()]).map_err(|_| WireFailure::Tls)?;
        leaf.key_usages = vec![rcgen::KeyUsagePurpose::DigitalSignature];
        leaf.extended_key_usages = vec![rcgen::ExtendedKeyUsagePurpose::ServerAuth];
        let leaf_key = rcgen::KeyPair::generate().map_err(|_| WireFailure::Tls)?;
        let leaf = leaf
            .signed_by(&leaf_key, &ca, &ca_key)
            .map_err(|_| WireFailure::Tls)?;
        let mut server = ServerConfig::builder_with_provider(tls_provider())
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(|_| WireFailure::Tls)?
            .with_no_client_auth()
            .with_single_cert(
                vec![leaf.der().clone(), ca.der().clone()],
                PrivatePkcs8KeyDer::from(leaf_key.serialize_der()).into(),
            )
            .map_err(|_| WireFailure::Tls)?;
        server.alpn_protocols = vec![b"http/1.1".to_vec()];
        server.max_early_data_size = 0;
        server.send_tls13_tickets = 0;
        Ok(Self {
            ca: ca.der().clone(),
            server: Arc::new(server),
        })
    }
    fn exchange(
        &self,
        ca: &CertificateDer<'static>,
        name: &str,
        request: &[u8],
        last_local_gate: impl FnOnce() -> WireResult<()>,
        handler: impl FnOnce(&[u8]) -> WireResult<Vec<u8>> + Send,
    ) -> WireResult<Vec<u8>> {
        // Port is selected by OS; no caller-supplied address, DNS or open listener.
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(|_| WireFailure::Io)?;
        let addr = listener.local_addr().map_err(|_| WireFailure::Io)?;
        if !addr.ip().is_loopback() {
            return Err(WireFailure::Denied);
        }
        listener
            .set_nonblocking(true)
            .map_err(|_| WireFailure::Io)?;
        let deadline = Instant::now() + DEADLINE;
        let mut roots = RootCertStore::empty();
        roots.add(ca.clone()).map_err(|_| WireFailure::Tls)?;
        let mut client = ClientConfig::builder_with_provider(tls_provider())
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(|_| WireFailure::Tls)?
            .with_root_certificates(roots)
            .with_no_client_auth();
        client.alpn_protocols = vec![b"http/1.1".to_vec()];
        client.enable_early_data = false;
        client.resumption = rustls::client::Resumption::disabled();
        let name = ServerName::try_from(name.to_owned()).map_err(|_| WireFailure::Tls)?;
        thread::scope(|scope| {
            let h = scope.spawn(move || -> WireResult<()> {
                let socket = loop {
                    match listener.accept() {
                        Ok((s, peer)) if peer.ip().is_loopback() => break s,
                        Ok(_) => return Err(WireFailure::Denied),
                        Err(e)
                            if e.kind() == io::ErrorKind::WouldBlock
                                && Instant::now() < deadline =>
                        {
                            thread::sleep(Duration::from_millis(1))
                        }
                        Err(_) => return Err(WireFailure::Io),
                    }
                };
                socket.set_nonblocking(false).map_err(|_| WireFailure::Io)?;
                drop(listener); // single accept; no background or second client
                let conn =
                    ServerConnection::new(self.server.clone()).map_err(|_| WireFailure::Tls)?;
                let mut stream = StreamOwned::new(conn, DeadlineIo { socket, deadline });
                while stream.conn.is_handshaking() {
                    stream
                        .conn
                        .complete_io(&mut stream.sock)
                        .map_err(|_| WireFailure::Tls)?;
                }
                if stream.conn.server_name() != Some(HOST)
                    || stream.conn.alpn_protocol() != Some(b"http/1.1")
                    || stream.conn.protocol_version() != Some(rustls::ProtocolVersion::TLSv1_3)
                {
                    return Err(WireFailure::Tls);
                }
                // A complete, bounded TLS close_notify-delimited request is required.
                // An unclean EOF from an aborted sender is rejected by rustls.
                let raw = receive(&mut stream, HEAD_LIMIT + contract::MAX_QUERY_BYTES)?;
                if raw.is_empty() {
                    return Err(WireFailure::Malformed);
                }
                let response = handler(&raw)?;
                if response.len() > HEAD_LIMIT + RESPONSE_LIMIT {
                    return Err(WireFailure::Oversize);
                }
                stream.write_all(&response).map_err(|_| WireFailure::Io)?;
                stream.conn.send_close_notify();
                stream.flush().map_err(|_| WireFailure::Io)?;
                Ok(())
            });
            let client_result = (|| -> WireResult<Vec<u8>> {
                let socket = TcpStream::connect_timeout(
                    &SocketAddr::from((Ipv4Addr::LOCALHOST, addr.port())),
                    deadline
                        .checked_duration_since(Instant::now())
                        .ok_or(WireFailure::Io)?,
                )
                .map_err(|_| WireFailure::Io)?;
                let conn =
                    ClientConnection::new(Arc::new(client), name).map_err(|_| WireFailure::Tls)?;
                let mut stream = StreamOwned::new(conn, DeadlineIo { socket, deadline });
                while stream.conn.is_handshaking() {
                    stream
                        .conn
                        .complete_io(&mut stream.sock)
                        .map_err(|_| WireFailure::Tls)?;
                }
                if stream.conn.alpn_protocol() != Some(b"http/1.1")
                    || stream.conn.protocol_version() != Some(rustls::ProtocolVersion::TLSv1_3)
                {
                    return Err(WireFailure::Tls);
                }
                last_local_gate()?; // after TLS authentication, immediately before HTTP write
                stream.write_all(request).map_err(|_| WireFailure::Io)?;
                stream.conn.send_close_notify();
                stream.flush().map_err(|_| WireFailure::Io)?;
                receive(&mut stream, HEAD_LIMIT + RESPONSE_LIMIT)
            })();
            let server_result = h.join().map_err(|_| WireFailure::Io)?;
            let body = client_result?;
            server_result?;
            Ok(body)
        })
    }
}

fn header_end(raw: &[u8]) -> WireResult<usize> {
    let n = raw
        .windows(4)
        .position(|v| v == b"\r\n\r\n")
        .ok_or(WireFailure::Malformed)?
        + 4;
    if n > HEAD_LIMIT {
        return Err(WireFailure::Oversize);
    }
    let h = &raw[..n];
    if h.iter().enumerate().any(|(i, b)| {
        (*b == b'\n' && (i == 0 || h[i - 1] != b'\r'))
            || (*b == b'\r' && h.get(i + 1) != Some(&b'\n'))
    }) {
        return Err(WireFailure::Malformed);
    }
    Ok(n)
}
fn header_pairs(headers: &[httparse::Header<'_>]) -> WireResult<Vec<(String, String)>> {
    let mut out: Vec<(String, String)> = Vec::new();
    for h in headers {
        let name = h.name.to_ascii_lowercase();
        let value = std::str::from_utf8(h.value).map_err(|_| WireFailure::Malformed)?;
        if name.len() > 64
            || value.len() > 256
            || value.bytes().any(|c| !(0x20..=0x7e).contains(&c))
            || out.iter().any(|(k, _)| k == &name)
        {
            return Err(WireFailure::Malformed);
        }
        out.push((name, value.into()));
    }
    Ok(out)
}
fn value<'a>(pairs: &'a [(String, String)], name: &str) -> WireResult<&'a str> {
    pairs
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_str())
        .ok_or(WireFailure::Malformed)
}
fn frame_body<'a>(
    raw: &'a [u8],
    end: usize,
    pairs: &[(String, String)],
    limit: usize,
) -> WireResult<&'a [u8]> {
    if value(pairs, "connection")? != "close" {
        return Err(WireFailure::Malformed);
    }
    let n = value(pairs, "content-length")?;
    if n.is_empty() || !n.bytes().all(|c| c.is_ascii_digit()) || (n.len() > 1 && n.starts_with('0'))
    {
        return Err(WireFailure::Malformed);
    }
    let n = n.parse::<usize>().map_err(|_| WireFailure::Oversize)?;
    if n > limit {
        return Err(WireFailure::Oversize);
    }
    if raw.len().checked_sub(end) != Some(n) {
        return Err(WireFailure::Malformed);
    }
    Ok(&raw[end..])
}
struct WireRequest<'a> {
    method: &'a str,
    path: &'a str,
    headers: Vec<(String, String)>,
    body: &'a [u8],
}
fn decode_request(raw: &[u8]) -> WireResult<WireRequest<'_>> {
    let end = header_end(raw)?;
    let mut storage = [httparse::EMPTY_HEADER; 64];
    let mut req = httparse::Request::new(&mut storage);
    if !matches!(req.parse(&raw[..end]),Ok(httparse::Status::Complete(n)) if n==end)
        || req.version != Some(1)
    {
        return Err(WireFailure::Malformed);
    }
    let method = req.method.ok_or(WireFailure::Malformed)?;
    let path = req.path.ok_or(WireFailure::Malformed)?;
    let mut headers = header_pairs(req.headers)?;
    if value(&headers, "host")? != HOST {
        return Err(WireFailure::Denied);
    }
    let body = frame_body(raw, end, &headers, contract::MAX_QUERY_BYTES)?;
    headers.retain(|(k, _)| !["host", "connection", "content-length"].contains(&k.as_str()));
    if (method == "GET" && path == CAPS && (!headers.is_empty() || !body.is_empty()))
        || (method == "POST"
            && [QUERY, CANCEL].contains(&path)
            && (headers.len() != 3
                || headers.iter().any(|(k, _)| {
                    !["content-type", "x-hd-fixture-nonce", "x-hd-fixture-proof"]
                        .contains(&k.as_str())
                })))
    {
        return Err(WireFailure::Malformed);
    }
    // Unknown routes have no handler; reject extra headers consistently.
    if !((method == "GET" && path == CAPS) || (method == "POST" && [QUERY, CANCEL].contains(&path)))
    {
        return Err(WireFailure::Denied);
    }
    Ok(WireRequest {
        method,
        path,
        headers,
        body,
    })
}
fn caps_frame() -> Vec<u8> {
    format!("GET {CAPS} HTTP/1.1\r\nHost: {HOST}\r\nConnection: close\r\nContent-Length: 0\r\n\r\n")
        .into_bytes()
}
fn query_frame(c: &Challenge, k: &Ed25519KeyPair, raw: &[u8], cancel: bool) -> Vec<u8> {
    let path = if cancel { CANCEL } else { QUERY };
    let signature = hex(k.sign(&c.bytes(cancel)).as_ref());
    let mut out=format!("POST {path} HTTP/1.1\r\nHost: {HOST}\r\nConnection: close\r\nContent-Length: {}\r\nContent-Type: application/json\r\nX-HD-Fixture-Nonce: {}\r\nX-HD-Fixture-Proof: {signature}\r\n\r\n",raw.len(),c.nonce).into_bytes();
    out.extend_from_slice(raw);
    out
}
#[derive(Clone, Debug)]
struct WireReply {
    status: u16,
    body: Vec<u8>,
    signature: Option<Vec<u8>>,
}
fn response_frame(status: u16, body: &[u8], signature: Option<&[u8]>) -> Vec<u8> {
    let reason = match status {
        200 => "OK",
        204 => "No Content",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        410 => "Gone",
        413 => "Payload Too Large",
        429 => "Too Many Requests",
        _ => "Service Unavailable",
    };
    let mut s = format!(
        "HTTP/1.1 {status} {reason}\r\nConnection: close\r\nContent-Length: {}\r\n",
        body.len()
    );
    if !body.is_empty() {
        s.push_str("Content-Type: application/json\r\n")
    }
    if let Some(sig) = signature {
        s.push_str(&format!("{SIGNATURE_HEADER}: {}\r\n", hex(sig)))
    }
    s.push_str("\r\n");
    let mut out = s.into_bytes();
    out.extend_from_slice(body);
    out
}
fn decode_reply(raw: &[u8]) -> WireResult<WireReply> {
    let end = header_end(raw)?;
    let mut storage = [httparse::EMPTY_HEADER; 64];
    let mut resp = httparse::Response::new(&mut storage);
    if !matches!(resp.parse(&raw[..end]),Ok(httparse::Status::Complete(n)) if n==end)
        || resp.version != Some(1)
    {
        return Err(WireFailure::Malformed);
    }
    let status = resp
        .code
        .filter(|v| [200, 204, 400, 403, 404, 410, 413, 429, 503].contains(v))
        .ok_or(WireFailure::Denied)?;
    let pairs = header_pairs(resp.headers)?;
    if pairs.iter().any(|(k, _)| {
        ![
            "connection",
            "content-length",
            "content-type",
            SIGNATURE_HEADER,
        ]
        .contains(&k.as_str())
    }) {
        return Err(WireFailure::Malformed);
    }
    let body = frame_body(raw, end, &pairs, RESPONSE_LIMIT)?;
    let ct = pairs
        .iter()
        .find(|(k, _)| k == "content-type")
        .map(|(_, v)| v.as_str());
    if (!body.is_empty() && ct != Some("application/json"))
        || (body.is_empty() && ct.is_some())
        || (status == 204 && !body.is_empty())
        || (status == 200 && body.is_empty())
    {
        return Err(WireFailure::Malformed);
    }
    let signature = pairs
        .iter()
        .find(|(k, _)| k == SIGNATURE_HEADER)
        .map(|(_, v)| proof(v).ok_or(WireFailure::Malformed))
        .transpose()?;
    if signature.is_some() && status != 200 {
        return Err(WireFailure::Denied);
    }
    Ok(WireReply {
        status,
        body: body.to_vec(),
        signature,
    })
}
fn response_input(c: &Challenge, status: u16, body: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    for x in [
        RESPONSE_PROFILE.as_bytes(),
        c.bytes(false).as_slice(),
        status.to_be_bytes().as_slice(),
        hash(body).as_slice(),
    ] {
        out.extend_from_slice(&(x.len() as u32).to_be_bytes());
        out.extend_from_slice(x)
    }
    out
}
fn verify_success(
    r: &WireReply,
    c: &Challenge,
    raw: &[u8],
    issuer: &[u8],
    now: i64,
) -> WireResult<Vec<u8>> {
    if r.status != 200
        || r.body.is_empty()
        || r.body.len() > RESPONSE_LIMIT
        || c.raw_digest != hash(raw)
        || now < c.issued_at
        || now >= c.expires_at
        || issuer.len() != 32
    {
        return Err(WireFailure::Denied);
    }
    let q = Query::parse(raw).map_err(|_| WireFailure::Denied)?;
    if q.digest().map_err(|_| WireFailure::Denied)? != c.typed_digest
        || q.request_id() != c.request_id
        || q.provider().id() != c.provider
        || q.revision() != c.policy_revision
    {
        return Err(WireFailure::Denied);
    }
    let sig = r.signature.as_deref().ok_or(WireFailure::Denied)?;
    UnparsedPublicKey::new(&ED25519, issuer)
        .verify(&response_input(c, r.status, &r.body), sig)
        .map_err(|_| WireFailure::Denied)?;
    Ok(r.body.clone())
}
fn serve(
    router: &TransportFixture,
    issuer: &Ed25519KeyPair,
    raw: &[u8],
    before_publish: impl FnOnce(),
    sender: impl FnOnce() -> Result<FixtureObservation>,
) -> Vec<u8> {
    let req = match decode_request(raw) {
        Ok(v) => v,
        Err(WireFailure::Oversize) => return response_frame(413, &[], None),
        Err(WireFailure::Denied) => return response_frame(404, &[], None),
        Err(_) => return response_frame(400, &[], None),
    };
    let admitted = match router.handle(req.method, req.path, &req.headers, req.body) {
        Outcome::Reply { status, body } => return response_frame(status, &body, None),
        Outcome::Admitted(v) => v,
    };
    let result = (|| -> Result<(Challenge, Vec<u8>)> {
        // A trusted stored grant, not caller's account or proof fields, supplies
        // exact response association. S4a already atomically verified raw query.
        let (nonce, sig) = headers(&req.headers)?;
        let q = Query::parse(req.body)?;
        let c = router.broker.transaction(|db, _| {
            let s = stored(db, nonce)?;
            verify_packet(&s, &q, req.body, &sig, false, &router.epoch)?;
            Ok(s.challenge)
        })?;
        let prepared = match admitted {
            Admission::Flight(f) => router
                .send_fake(nonce, f, || {}, || {}, sender)?
                .ok_or(ErrorCode::PermissionRevoked)?,
            Admission::Ready(v) => router.prepare_cached(nonce, req.body, v)?,
        };
        before_publish();
        let body = router.publish(prepared)?;
        Ok((c, body))
    })();
    match result {
        Ok((c, body)) => response_frame(
            200,
            &body,
            Some(issuer.sign(&response_input(&c, 200, &body)).as_ref()),
        ),
        Err(e) => match error(e, None) {
            Outcome::Reply { status, body } => response_frame(status, &body, None),
            _ => response_frame(503, &[], None),
        },
    }
}
#[path = "transport_tls_tests.rs"]
mod tests;

// This is a test-only adapter joining the existing desktop application's real
// wire parser and native session runtime to the loopback broker. The caller's
// trusted synthetic fixture supplies both the CA and the independent issuer
// verification key. Never use the request body/response to choose trust.
#[allow(clippy::too_many_arguments)]
fn native_query(
    tls: &LoopbackTls,
    ca: &CertificateDer<'static>,
    issuer_key: &[u8],
    signer: &Ed25519KeyPair,
    challenge: &Challenge,
    runtime: &crate::native_fixture::runtime::Runtime,
    ticket: &crate::native_fixture::runtime::Ticket,
    dispatch: crate::native_fixture::runtime::Dispatch,
    sample_fixture_authority_time: impl Fn() -> i64,
    after_tls: impl FnOnce(),
    handler: impl FnOnce(&[u8]) -> WireResult<Vec<u8>> + Send,
    after_response: impl FnOnce(),
    before_delivery: impl FnOnce(),
) -> WireResult<crate::native_fixture::contract::Display> {
    use ring::signature::KeyPair;
    let result = (|| {
        if dispatch.route() != ("POST", QUERY)
            || challenge.request_id != dispatch.request_id()
            || challenge.raw_digest != hash(dispatch.body())
            || challenge.key_digest != hash(signer.public_key().as_ref())
        {
            return Err(WireFailure::Denied);
        }
        runtime
            .validate_dispatch(&dispatch)
            .map_err(|_| WireFailure::Denied)?;
        let packet = query_frame(challenge, signer, dispatch.body(), false);
        let received = tls.exchange(
            ca,
            HOST,
            &packet,
            || {
                after_tls();
                runtime
                    .validate_dispatch(&dispatch)
                    .map_err(|_| WireFailure::Denied)
            },
            handler,
        )?;
        after_response();
        runtime
            .validate_dispatch(&dispatch)
            .map_err(|_| WireFailure::Denied)?;
        let response = decode_reply(&received)?;
        let verified_at = sample_fixture_authority_time();
        let body = verify_success(
            &response,
            challenge,
            dispatch.body(),
            issuer_key,
            verified_at,
        )?;
        // This first positive response profile accepts only a signed 200/ok.
        // A signed error body paired with success status must not drive the
        // native error state machine. Full native typed, bounded JSON decoding
        // still follows; this discriminator does not replace it.
        #[derive(serde::Deserialize)]
        struct PositiveStatus {
            status: String,
        }
        let status: PositiveStatus =
            serde_json::from_slice(&body).map_err(|_| WireFailure::Malformed)?;
        if status.status != "ok" {
            return Err(WireFailure::Denied);
        }
        runtime
            .finish(dispatch, &body)
            .map_err(|_| WireFailure::Denied)?;
        before_delivery();
        // Do not let local processing extend a shorter service challenge.
        // These observations come from the shared synthetic test clock; a
        // real cross-host time proof and protected floor remain future work.
        let before = sample_fixture_authority_time();
        if before < verified_at || before >= challenge.expires_at {
            return Err(WireFailure::Denied);
        }
        let display = runtime
            .validate_delivery(ticket)
            .map_err(|_| WireFailure::Denied)?;
        let after = sample_fixture_authority_time();
        if after < before || after >= challenge.expires_at {
            return Err(WireFailure::Denied);
        }
        Ok(display)
    })();
    if result.is_err() {
        // Discard only this exact local ticket. No retry, fallback or trusted
        // remote success inferred from unbound errors/disconnects.
        let _ = runtime.cancel(ticket);
    }
    result
}
