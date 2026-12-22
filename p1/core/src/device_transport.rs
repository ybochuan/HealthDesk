//! Explicit, ephemeral loopback candidate. No production enrollments, wildcard addresses,
//! WebView-supplied trust roots, startup hook, proxy support or arbitrary RPC dispatcher.
use rustls::{
    pki_types::{CertificateDer, PrivateKeyDer},
    server::WebPkiClientVerifier,
    RootCertStore, ServerConfig, ServerConnection, StreamOwned,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::VecDeque,
    io::{self, Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};
use zeroize::Zeroizing;

pub(crate) struct VerifiedPeer(String);
impl VerifiedPeer {
    pub(crate) fn fingerprint(&self) -> &str {
        &self.0
    }
    #[cfg(test)]
    pub(crate) fn synthetic(fingerprint: &str) -> Self {
        Self(fingerprint.into())
    }
}
const MAX_BODY: usize = 2 * 1024 * 1024;
const HEAD: usize = 8192;
const CONTROL: usize = 2048;

fn invalid() -> io::Error {
    io::Error::from(io::ErrorKind::InvalidData)
}
fn hash(b: &[u8]) -> String {
    Sha256::digest(b)
        .iter()
        .map(|v| format!("{v:02x}"))
        .collect()
}
fn hex(s: &str, n: usize) -> bool {
    s.len() == n
        && s.bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
}
/// Inputs must come from a native, explicitly provisioned candidate, not from RPC/HTTP.
/// The client trust root is mandatory and isolated; this never loads system web roots.
pub(crate) struct ServerIdentity {
    config: Arc<ServerConfig>,
    pub(crate) spki_sha256: String,
}
impl ServerIdentity {
    pub(crate) fn from_der(
        chain: Vec<CertificateDer<'static>>,
        key: PrivateKeyDer<'static>,
        client_ca: CertificateDer<'static>,
    ) -> io::Result<Self> {
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let spki = webpki::EndEntityCert::try_from(chain.first().ok_or_else(invalid)?)
            .map_err(|_| invalid())?
            .subject_public_key_info();
        let spki_sha256 = hash(spki.as_ref());
        let mut roots = RootCertStore::empty();
        roots.add(client_ca).map_err(|_| invalid())?;
        let verify = WebPkiClientVerifier::builder_with_provider(Arc::new(roots), provider.clone())
            .build()
            .map_err(|_| invalid())?;
        let mut config = ServerConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(|_| invalid())?
            .with_client_cert_verifier(verify)
            .with_single_cert(chain, key)
            .map_err(|_| invalid())?;
        config.max_early_data_size = 0;
        config.send_tls13_tickets = 0;
        config.alpn_protocols = vec![b"http/1.1".to_vec()];
        Ok(Self {
            config: Arc::new(config),
            spki_sha256,
        })
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Start {
    challenge: String,
    slot_id: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Complete {
    pairing_id: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Renew {
    binding_id: String,
    generation: u32,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lookup {
    batch_id: String,
    digest: String,
}
struct Binding {
    id: String,
    generation: u32,
    bearer: Zeroizing<String>,
}
enum Request {
    Start(Start),
    Complete(Complete),
    Renew(Renew),
    Upload(Binding, Zeroizing<Vec<u8>>),
    Lookup(Binding, Lookup),
}
enum Outcome {
    GenerationConflict(u32),
    Ok(u16, Vec<u8>),
    Error(u16),
}
impl Outcome {
    fn json<T: Serialize>(s: u16, v: &T) -> Self {
        match serde_json::to_vec(v) {
            Ok(b) if b.len() < 4096 => Self::Ok(s, b),
            _ => Self::Error(503),
        }
    }
}
// The sink, not its return value, represents publication. The authenticated native
// adapter holds the account lock through this bounded write, not during network reads.
type Publish<'a> = &'a mut dyn FnMut(Outcome) -> io::Result<()>;
type Dispatch =
    Arc<dyn Fn(&VerifiedPeer, Request, &mut Rate, Publish<'_>) -> io::Result<()> + Send + Sync>;
type Live = Arc<dyn Fn() -> bool + Send + Sync>;
struct Http {
    path: u8,
    length: usize,
    binding: Option<Binding>,
}
fn head(bytes: &[u8], addr: SocketAddr) -> Result<Http, u16> {
    let mut scratch = [httparse::EMPTY_HEADER; 16];
    let mut req = httparse::Request::new(&mut scratch);
    if req.parse(bytes).ok() != Some(httparse::Status::Complete(bytes.len()))
        || req.version != Some(1)
        || req.method != Some("POST")
    {
        return Err(400);
    }
    let path = match req.path {
        Some("/api/v1/pair/start") => 0,
        Some("/api/v1/pair/complete") => 1,
        Some("/api/v1/device/renew") => 2,
        Some("/api/v1/ingest/batches") => 3,
        Some("/api/v1/ingest/receipt") => 4,
        _ => return Err(404),
    };
    let mut fields = std::collections::BTreeMap::new();
    for h in req.headers.iter() {
        let k = h.name.to_ascii_lowercase();
        if !matches!(
            k.as_str(),
            "host"
                | "content-type"
                | "content-length"
                | "connection"
                | "authorization"
                | "x-hd-binding"
                | "x-hd-generation"
                | "accept"
                | "user-agent"
                | "accept-encoding"
        ) || fields
            .insert(k, std::str::from_utf8(h.value).map_err(|_| 400u16)?)
            .is_some()
        {
            return Err(400);
        }
    }
    if fields.get("host").copied() != Some(&addr.to_string())
        || fields.get("content-type").copied() != Some("application/json")
    {
        return Err(400);
    }
    let len = fields.get("content-length").ok_or(400u16)?;
    if !len.bytes().all(|x| x.is_ascii_digit()) || len.len() > 8 || len.starts_with('0') {
        return Err(400);
    }
    let length: usize = len.parse().map_err(|_| 400u16)?;
    if length > if path == 3 { MAX_BODY } else { CONTROL } {
        return Err(413);
    }
    let b = fields.get("x-hd-binding");
    let n = fields.get("x-hd-generation");
    let token = fields.get("authorization");
    let binding = if path >= 3 {
        let id = *b.ok_or(401u16)?;
        let digits = *n.ok_or(401u16)?;
        let s = token
            .and_then(|x| x.strip_prefix("Bearer "))
            .ok_or(401u16)?;
        if !hex(id, 32)
            || s.len() < 32
            || s.len() > 128
            || !s
                .bytes()
                .all(|x| x.is_ascii_alphanumeric() || matches!(x, b'-' | b'_'))
            || digits.is_empty()
            || digits.starts_with('0')
            || !digits.bytes().all(|x| x.is_ascii_digit())
        {
            return Err(401);
        }
        Some(Binding {
            id: id.into(),
            generation: digits.parse().map_err(|_| 401u16)?,
            bearer: Zeroizing::new(s.into()),
        })
    } else {
        if b.is_some() || n.is_some() || token.is_some() {
            return Err(400);
        }
        None
    };
    Ok(Http {
        path,
        length,
        binding,
    })
}
fn request(h: Http, body: Zeroizing<Vec<u8>>) -> Result<Request, u16> {
    fn parse<T: serde::de::DeserializeOwned>(b: &[u8]) -> Result<T, u16> {
        serde_json::from_slice(b).map_err(|_| 400)
    }
    match h.path {
        0 => {
            let x: Start = parse(&body)?;
            if !hex(&x.challenge, 32) || !hex(&x.slot_id, 32) {
                return Err(400);
            }
            Ok(Request::Start(x))
        }
        1 => {
            let x: Complete = parse(&body)?;
            if !hex(&x.pairing_id, 32) {
                return Err(400);
            }
            Ok(Request::Complete(x))
        }
        2 => {
            let x: Renew = parse(&body)?;
            if !hex(&x.binding_id, 32) || x.generation == 0 {
                return Err(400);
            }
            Ok(Request::Renew(x))
        }
        3 => Ok(Request::Upload(h.binding.ok_or(401u16)?, body)),
        4 => {
            let x: Lookup = parse(&body)?;
            if !hex(&x.digest, 64)
                || x.batch_id.is_empty()
                || x.batch_id.len() > 96
                || !x
                    .batch_id
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b":._-".contains(&c))
            {
                return Err(400);
            }
            Ok(Request::Lookup(h.binding.ok_or(401u16)?, x))
        }
        _ => Err(404),
    }
}
fn parse_req<R: Read>(mut io: R, addr: SocketAddr) -> Result<Request, u16> {
    let mut data = Zeroizing::new(Vec::new());
    let mut scratch = Zeroizing::new([0u8; 1024]);
    let end = loop {
        let n = io.read(scratch.as_mut()).map_err(|_| 400u16)?;
        if n == 0 {
            return Err(400);
        }
        let from = data.len().saturating_sub(3);
        data.extend_from_slice(&scratch[..n]);
        if let Some(off) = data[from..].windows(4).position(|s| s == b"\r\n\r\n") {
            break from + off + 4;
        }
        if data.len() >= HEAD {
            return Err(413);
        }
    };
    if end > HEAD {
        return Err(413);
    }
    let h = head(&data[..end], addr)?;
    let prefix = &data[end..];
    if prefix.len() > h.length {
        return Err(400);
    }
    let mut body = Zeroizing::new(vec![0; h.length]);
    body[..prefix.len()].copy_from_slice(prefix);
    io.read_exact(&mut body[prefix.len()..])
        .map_err(|_| 400u16)?;
    request(h, body)
}
/// Fixed-size sliding windows; no map of unverified user-supplied binding IDs.
/// Serial serving provides one in-flight write. Unknown IDs cannot grow memory.
#[derive(Default)]
struct Rate {
    recent: VecDeque<(Instant, String)>,
    handshakes: VecDeque<Instant>,
}
impl Rate {
    fn handshake(&mut self, t: Instant) -> bool {
        self.handshakes
            .retain(|v| t.saturating_duration_since(*v) < Duration::from_secs(60));
        if self.handshakes.len() >= 90 {
            return false;
        }
        self.handshakes.push_back(t);
        true
    }
    fn batch(&mut self, id: &str, t: Instant) -> bool {
        self.recent
            .retain(|(v, _)| t.saturating_duration_since(*v) < Duration::from_secs(60));
        if self.recent.len() >= 20 || self.recent.iter().filter(|(_, b)| b == id).count() >= 6 {
            return false;
        }
        self.recent.push_back((t, id.to_owned()));
        true
    }
}
fn error_body(c: u16, current: Option<u32>) -> io::Result<Zeroizing<Vec<u8>>> {
    let msg = match c {
        400 => "r3.badRequest",
        401 => "r3.unauthorized",
        403 => "r3.forbidden",
        404 => "r3.notFound",
        409 => "r3.conflict",
        413 => "r3.tooLarge",
        429 => "r3.rateLimited",
        _ => "r3.unavailable",
    };
    let trace = crate::id().map_err(|_| invalid())?;
    let mut body = serde_json::json!({"version":1,"error":msg,"traceId":trace});
    if let Some(n) = current {
        body["generation"] = n.into();
    }
    if c == 429 {
        body["retryAfter"] = 60.into();
    }
    Ok(Zeroizing::new(
        serde_json::to_vec(&body).map_err(|_| invalid())?,
    ))
}
fn response<W: Write>(mut w: W, out: Outcome) -> io::Result<()> {
    let (code, b) = match out {
        Outcome::Ok(c, b) => (c, Zeroizing::new(b)),
        Outcome::Error(c) => (c, error_body(c, None)?),
        Outcome::GenerationConflict(n) => (409, error_body(409, Some(n))?),
    };
    let retry = if code == 429 {
        "Retry-After: 60\r\n"
    } else {
        ""
    };
    write!(w,"HTTP/1.1 {code} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n{retry}\r\n",match code{200=>"OK",202=>"Accepted",400=>"Bad Request",401=>"Unauthorized",403=>"Forbidden",404=>"Not Found",409=>"Conflict",413=>"Content Too Large",429=>"Too Many Requests",_=>"Service Unavailable"},b.len())?;
    w.write_all(&b)?;
    w.flush()
}
struct WindowGate {
    closed: AtomicBool,
    end: Instant,
    live: Live,
}
impl WindowGate {
    fn ok(&self) -> bool {
        !self.closed.load(Ordering::Acquire) && Instant::now() < self.end && (self.live)()
    }
}
/// Absolute connection deadline, rechecked for every syscall. Dribbling bytes cannot
/// extend the window. No client-facing health response has a generic Debug/log path.
struct BoundedSocket<'a> {
    s: TcpStream,
    gate: &'a WindowGate,
    end: Instant,
}
impl BoundedSocket<'_> {
    fn check(&self) -> io::Result<()> {
        if self.gate.ok() && Instant::now() < self.end {
            Ok(())
        } else {
            Err(io::ErrorKind::TimedOut.into())
        }
    }
}
impl Read for BoundedSocket<'_> {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        self.check()?;
        self.s.read(b)
    }
}
impl Write for BoundedSocket<'_> {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        self.check()?;
        self.s.write(b)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.check()?;
        self.s.flush()
    }
}
fn serve(
    s: TcpStream,
    addr: SocketAddr,
    cfg: Arc<ServerConfig>,
    g: &WindowGate,
    run: &Dispatch,
    rates: &mut Rate,
) -> io::Result<()> {
    s.set_nonblocking(false)?;
    s.set_read_timeout(Some(Duration::from_secs(1)))?;
    s.set_write_timeout(Some(Duration::from_secs(1)))?;
    let mut socket = BoundedSocket {
        s,
        gate: g,
        end: Instant::now() + Duration::from_secs(6),
    };
    let mut tls = ServerConnection::new(cfg).map_err(|_| invalid())?;
    while tls.is_handshaking() {
        tls.complete_io(&mut socket)?;
    }
    let cert = tls
        .peer_certificates()
        .and_then(|v| v.first())
        .ok_or_else(invalid)?;
    let peer = VerifiedPeer(hash(cert.as_ref()));
    let mut stream = StreamOwned::new(tls, socket);
    let parsed = parse_req(&mut stream, addr);
    let mut publish = |outcome| {
        if !g.ok() {
            return Err(invalid());
        }
        response(&mut stream, outcome)
    };
    match parsed {
        Ok(req) if g.ok() => (run)(&peer, req, rates, &mut publish)?,
        Ok(_) => return Err(invalid()),
        Err(c) => publish(Outcome::Error(c))?,
    }
    // Only the non-sensitive TLS shutdown alert follows the publication boundary.
    stream.conn.send_close_notify();
    stream.flush()
}
pub(crate) struct LoopbackWindow {
    pub(crate) addr: SocketAddr,
    gate: Arc<WindowGate>,
    worker: Option<thread::JoinHandle<()>>,
}
impl LoopbackWindow {
    #[cfg(any(feature = "mobile-r3-candidate", test))]
    fn start(
        identity: ServerIdentity,
        ttl: Duration,
        live: Live,
        run: Dispatch,
    ) -> io::Result<Self> {
        if ttl.is_zero() || ttl > Duration::from_secs(900) || !live() {
            return Err(invalid());
        }
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        listener.set_nonblocking(true)?;
        let addr = listener.local_addr()?;
        let gate = Arc::new(WindowGate {
            closed: AtomicBool::new(false),
            end: Instant::now() + ttl,
            live,
        });
        let g = gate.clone();
        let worker = thread::Builder::new()
            .name("hd-r3-loopback".into())
            .spawn(move || {
                let mut rates = Rate::default();
                while g.ok() {
                    match listener.accept() {
                        Ok((s, peer))
                            if peer.ip().is_loopback() && rates.handshake(Instant::now()) =>
                        {
                            let _ = serve(s, addr, identity.config.clone(), &g, &run, &mut rates);
                        }
                        Ok(_) => (),
                        Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                            thread::sleep(Duration::from_millis(20))
                        }
                        Err(_) => break,
                    }
                }
            })?;
        Ok(Self {
            addr,
            gate,
            worker: Some(worker),
        })
    }
}
impl Drop for LoopbackWindow {
    fn drop(&mut self) {
        self.gate.closed.store(true, Ordering::Release);
        if let Some(w) = self.worker.take() {
            let _ = w.join();
        }
    }
}
#[cfg(any(feature = "mobile-r3-candidate", test))]
mod adapter;
#[cfg(test)]
mod tests;
