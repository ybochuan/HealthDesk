//! Bounded, direct transport for E1c. No HTTP client defaults, environment
//! proxies, redirect support, OS trust overrides or ambient credentials.
use super::endpoint::EndpointPolicy;
use crate::{error_codes as ec, Result};
#[cfg(test)]
use rustls::pki_types::CertificateDer;
use rustls::{pki_types::ServerName, ClientConfig, ClientConnection, RootCertStore, StreamOwned};
use std::{
    io::{self, Read, Write},
    net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs},
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc, Arc,
    },
    time::{Duration, Instant},
};

const POLL: Duration = Duration::from_millis(75);
const IO_CHUNK: usize = 16 * 1024;
const MAX_ADDRESSES: usize = 32;
const DNS_WORKERS: usize = 4;
type Guard<'a> = &'a dyn Fn() -> Result<()>;

fn remaining(deadline: Instant, guard: Guard<'_>) -> Result<Duration> {
    guard()?; // internal, typed lifecycle guard; never an upstream error message
    deadline
        .checked_duration_since(Instant::now())
        .filter(|d| !d.is_zero())
        .ok_or(ec::AI_TIMEOUT)
}

struct ResolverLease;
static RESOLVERS: AtomicUsize = AtomicUsize::new(0);
impl ResolverLease {
    fn acquire() -> Result<Self> {
        RESOLVERS
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |n| {
                (n < DNS_WORKERS).then_some(n + 1)
            })
            .map(|_| Self)
            .map_err(|_| ec::AI_NETWORK_UNAVAILABLE)
    }
}
impl Drop for ResolverLease {
    fn drop(&mut self) {
        RESOLVERS.fetch_sub(1, Ordering::AcqRel);
    }
}

/// The platform resolver itself cannot be cancelled. A worker owns *only*
/// public host/port, a capacity slot and its reply channel, never a socket,
/// grant, credentials or payload. A retired job cannot receive a late answer.
fn resolve_with<F>(deadline: Instant, guard: Guard<'_>, lookup: F) -> Result<Vec<SocketAddr>>
where
    F: FnOnce() -> Result<Vec<SocketAddr>> + Send + 'static,
{
    remaining(deadline, guard)?;
    let lease = ResolverLease::acquire()?;
    let (tx, rx) = mpsc::sync_channel(1);
    std::thread::Builder::new()
        .name("hd-resolve".into())
        .spawn(move || {
            let _lease = lease;
            let _ = tx.send(lookup());
        })
        .map_err(|_| ec::AI_NETWORK_UNAVAILABLE)?;
    loop {
        let budget = remaining(deadline, guard)?;
        match rx.recv_timeout(budget.min(POLL)) {
            Ok(result) => {
                remaining(deadline, guard)?;
                return result;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err(ec::AI_NETWORK_UNAVAILABLE),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
    }
}

fn addresses(ep: &EndpointPolicy, deadline: Instant, guard: Guard<'_>) -> Result<Vec<SocketAddr>> {
    remaining(deadline, guard)?;
    let port = ep.port();
    let host = ep.host();
    let answers = if let Ok(ip) = host.parse::<IpAddr>() {
        vec![SocketAddr::new(ip, port)]
    } else if host == "localhost" {
        // A loopback name is native configuration, not an OS DNS query.
        vec![
            SocketAddr::from(([127, 0, 0, 1], port)),
            SocketAddr::from((std::net::Ipv6Addr::LOCALHOST, port)),
        ]
    } else {
        // An absolute resolver name prevents local DNS search-suffix expansion.
        // Certificate verification and HTTP Host retain the canonical host.
        let name = format!("{host}.");
        resolve_with(deadline, guard, move || {
            let answers = (name.as_str(), port)
                .to_socket_addrs()
                .map_err(|_| ec::AI_NETWORK_UNAVAILABLE)?
                .take(MAX_ADDRESSES + 1)
                .collect::<Vec<_>>();
            if answers.is_empty() || answers.len() > MAX_ADDRESSES {
                return Err(ec::AI_NETWORK_UNAVAILABLE);
            }
            Ok(answers)
        })?
    };
    checked_answers(ep, answers)
}

fn checked_answers(ep: &EndpointPolicy, answers: Vec<SocketAddr>) -> Result<Vec<SocketAddr>> {
    if answers.is_empty() || answers.len() > MAX_ADDRESSES {
        return Err(ec::AI_NETWORK_UNAVAILABLE);
    }
    // Check the entire set before dialing even one address. Never re-resolve
    // the host after this point, including for TLS.
    ep.validate_answers(&answers)?;
    Ok(answers)
}

/// Poll a single numeric socket. No lingering connect worker: on timeout,
/// revocation or cancellation the caller drops the only in-flight handle.
fn poll_connection(selected: SocketAddr, deadline: Instant, guard: Guard<'_>) -> Result<TcpStream> {
    let network = |_: io::Error| ec::AI_NETWORK_UNAVAILABLE;
    let mut poll = mio::Poll::new().map_err(network)?;
    remaining(deadline, guard)?;
    let mut socket = mio::net::TcpStream::connect(selected).map_err(network)?;
    poll.registry()
        .register(&mut socket, mio::Token(0), mio::Interest::WRITABLE)
        .map_err(network)?;
    let mut events = mio::Events::with_capacity(4);
    loop {
        let timeout = remaining(deadline, guard)?.min(POLL);
        if let Err(e) = poll.poll(&mut events, Some(timeout)) {
            if e.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(ec::AI_NETWORK_UNAVAILABLE);
        }
        remaining(deadline, guard)?;
        if !events
            .iter()
            .any(|e| e.is_writable() || e.is_write_closed() || e.is_error())
        {
            continue;
        }
        if socket.take_error().map_err(network)?.is_some() {
            return Err(ec::AI_NETWORK_UNAVAILABLE);
        }
        match socket.peer_addr() {
            Ok(_) => {
                // checked against selected below and before the first TLS/application byte
                poll.registry().deregister(&mut socket).map_err(network)?;
                let stream: TcpStream = socket.into();
                stream.set_nonblocking(false).map_err(network)?;
                remaining(deadline, guard)?;
                return Ok(stream);
            }
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::NotConnected
                ) => {}
            Err(_) => return Err(ec::AI_NETWORK_UNAVAILABLE),
        }
    }
}

fn dial_vetted<'a>(
    ep: &EndpointPolicy,
    answers: &[SocketAddr],
    deadline: Instant,
    guard: Guard<'a>,
) -> Result<Socket<'a>> {
    let mut tried = Vec::with_capacity(answers.len());
    for &addr in answers {
        if !tried.contains(&addr) {
            tried.push(addr);
        }
    }
    let mut failure = ec::AI_NETWORK_UNAVAILABLE;
    for (i, &selected) in tried.iter().enumerate() {
        let now = Instant::now();
        let budget = remaining(deadline, guard)?;
        // A single address gets the entire remaining connection phase; multiple
        // addresses share that same budget without re-resolving or duplicating.
        let slice = budget / ((tried.len() - i) as u32);
        let attempt_deadline = if i + 1 == tried.len() {
            deadline
        } else {
            now + slice
        };
        let stream = match poll_connection(selected, attempt_deadline, guard) {
            Ok(s) => s,
            Err(code) if code == ec::AI_NETWORK_UNAVAILABLE || code == ec::AI_TIMEOUT => {
                failure = code;
                continue;
            }
            Err(code) => return Err(code),
        };
        remaining(deadline, guard)?;
        let actual = stream.peer_addr().map_err(|_| ec::AI_NETWORK_UNAVAILABLE)?;
        ep.validate_peer(selected, actual)?;
        return Ok(Socket {
            stream,
            guard,
            deadline,
            failure: None,
        });
    }
    remaining(deadline, guard)?;
    Err(failure)
}

struct Socket<'a> {
    stream: TcpStream,
    guard: Guard<'a>,
    deadline: Instant,
    failure: Option<&'static str>,
}
fn opaque(code: &'static str) -> io::Error {
    let kind = if code == ec::AI_TIMEOUT {
        io::ErrorKind::TimedOut
    } else if code == ec::AI_NETWORK_UNAVAILABLE {
        io::ErrorKind::NotConnected
    } else {
        io::ErrorKind::PermissionDenied
    };
    io::Error::from(kind)
}

impl Socket<'_> {
    fn fail(&mut self, code: &'static str) -> io::Error {
        opaque(*self.failure.get_or_insert(code))
    }
    fn check(&mut self) -> Result<Duration> {
        if let Some(code) = self.failure {
            return Err(code);
        }
        remaining(self.deadline, self.guard).inspect_err(|code| {
            self.failure = Some(*code);
        })
    }
    fn io<T>(
        &mut self,
        write: bool,
        mut do_io: impl FnMut(&mut TcpStream) -> io::Result<T>,
    ) -> io::Result<T> {
        loop {
            let timeout = Some(self.check().map_err(opaque)?.min(POLL));
            let set = if write {
                self.stream.set_write_timeout(timeout)
            } else {
                self.stream.set_read_timeout(timeout)
            };
            if set.is_err() {
                return Err(self.fail(ec::AI_NETWORK_UNAVAILABLE));
            }
            let result = do_io(&mut self.stream);
            self.check().map_err(opaque)?;
            match result {
                Ok(value) => return Ok(value),
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::Interrupted
                            | io::ErrorKind::TimedOut
                            | io::ErrorKind::WouldBlock
                    ) => {}
                Err(_) => return Err(self.fail(ec::AI_NETWORK_UNAVAILABLE)),
            }
        }
    }
}
impl Read for Socket<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let len = buf.len().min(IO_CHUNK);
        self.io(false, |s| s.read(&mut buf[..len]))
    }
}
impl Write for Socket<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.io(true, |s| s.write(&buf[..buf.len().min(IO_CHUNK)]))
    }
    fn flush(&mut self) -> io::Result<()> {
        self.io(true, |s| s.flush())
    }
}

enum Channel<'a> {
    Plain(Socket<'a>),
    Tls(Box<StreamOwned<ClientConnection, Socket<'a>>>),
}
pub(crate) struct BoundedStream<'a> {
    channel: Channel<'a>,
    application_write_started: bool,
    authenticated_origin: Option<String>,
}
impl<'a> BoundedStream<'a> {
    fn socket(&mut self) -> &mut Socket<'a> {
        match &mut self.channel {
            Channel::Plain(s) => s,
            Channel::Tls(t) => &mut t.sock,
        }
    }
    pub(crate) fn io_code(&self) -> Option<&'static str> {
        match &self.channel {
            Channel::Plain(s) => s.failure,
            Channel::Tls(t) => t.sock.failure,
        }
    }
    pub(in crate::network_policy) fn exact_tls_origin(&self, origin:&str) -> bool {
        matches!(&self.channel,Channel::Tls(_)) && self.authenticated_origin.as_deref()==Some(origin)
    }
    pub(crate) fn may_have_sent(&self) -> bool {
        self.application_write_started
    }
    pub(crate) fn check(&mut self) -> Result<()> {
        self.socket().check().map(|_| ())
    }
    fn complete<T>(&mut self, result: io::Result<T>) -> io::Result<T> {
        self.check().map_err(opaque)?;
        result.map_err(|e| {
            let code = if e.kind() == io::ErrorKind::InvalidData
                && matches!(self.channel, Channel::Tls(_))
            {
                ec::AI_TLS_INVALID
            } else {
                ec::AI_NETWORK_UNAVAILABLE
            };
            self.socket().fail(code)
        })
    }
}
impl Read for BoundedStream<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.check().map_err(opaque)?;
        let n = buf.len().min(IO_CHUNK);
        if n == 0 {
            return Ok(0);
        }
        let result = match &mut self.channel {
            Channel::Plain(s) => s.read(&mut buf[..n]),
            Channel::Tls(t) => t.read(&mut buf[..n]),
        };
        #[cfg(test)]
        if matches!(&result, Ok(n) if *n > 0) {
            crate::pre_p5_perf::mark_first_response_read();
        }
        let result = self.complete(result);
        if result.is_err() {
            buf[..n].fill(0);
        }
        result
    }
}
impl Write for BoundedStream<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.check().map_err(opaque)?;
        if buf.is_empty() {
            return Ok(0);
        }
        // Even a partial write or failure may have delivered bytes. No retry may
        // rely on "no response" as proof of non-delivery.
        self.application_write_started = true;
        let buf = &buf[..buf.len().min(IO_CHUNK)];
        let result = match &mut self.channel {
            Channel::Plain(s) => s.write(buf),
            Channel::Tls(t) => t.write(buf),
        };
        self.complete(result)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.check().map_err(opaque)?;
        let result = match &mut self.channel {
            Channel::Plain(s) => s.flush(),
            Channel::Tls(t) => t.flush(),
        };
        self.complete(result)
    }
}

pub(crate) fn connect<'a>(
    ep: &EndpointPolicy,
    connect_deadline: Instant,
    total_deadline: Instant,
    guard: Guard<'a>,
) -> Result<BoundedStream<'a>> {
    connect_inner(ep, connect_deadline, total_deadline, guard, || {
        Ok(RootCertStore::from_iter(
            webpki_roots::TLS_SERVER_ROOTS.iter().cloned(),
        ))
    })
}
#[cfg(test)]
pub(crate) fn connect_with_test_ca<'a>(
    ep: &EndpointPolicy,
    connect_deadline: Instant,
    total_deadline: Instant,
    guard: Guard<'a>,
    ca: CertificateDer<'static>,
) -> Result<BoundedStream<'a>> {
    connect_inner(ep, connect_deadline, total_deadline, guard, move || {
        let mut roots = RootCertStore::empty();
        roots.add(ca).map_err(|_| ec::AI_TLS_INVALID)?;
        Ok(roots)
    })
}
/// The exact provider SAN is authenticated with a test-only trust root; only
/// the synthetic loopback peer may receive application bytes. No DNS override,
/// trust override or alternate provider origin is compiled into production.
#[cfg(all(test, feature = "p4-weatherapi-live-candidate"))]
pub(crate) fn connect_weatherapi_fixture<'a>(
    addr: SocketAddr,
    connect_deadline: Instant,
    total_deadline: Instant,
    guard: Guard<'a>,
    ca: Option<CertificateDer<'static>>,
) -> Result<BoundedStream<'a>> {
    use super::endpoint::NetworkClass;
    if !addr.ip().is_loopback() {
        return Err(ec::AI_PERMISSION_DENIED);
    }
    let loopback = EndpointPolicy::new(
        &format!("https://{addr}"),
        "/v1",
        NetworkClass::LoopbackHttps,
    )?;
    let fixed = EndpointPolicy::new(
        "https://api.weatherapi.com",
        "/v1",
        NetworkClass::PublicHttps,
    )?;
    let deadline = connect_deadline.min(total_deadline);
    let checked = addresses(&loopback, deadline, guard)?;
    let sock = dial_vetted(&loopback, &checked, deadline, guard)?;
    connect_socket(&fixed, sock, total_deadline, move || {
        if let Some(ca) = ca {
            let mut roots = RootCertStore::empty();
            roots.add(ca).map_err(|_| ec::AI_TLS_INVALID)?;
            Ok(roots)
        } else {
            Ok(RootCertStore::from_iter(
                webpki_roots::TLS_SERVER_ROOTS.iter().cloned(),
            ))
        }
    })
}
fn connect_inner<'a>(
    ep: &EndpointPolicy,
    connect_deadline: Instant,
    total_deadline: Instant,
    guard: Guard<'a>,
    roots: impl FnOnce() -> Result<RootCertStore>,
) -> Result<BoundedStream<'a>> {
    let deadline = connect_deadline.min(total_deadline);
    let checked = addresses(ep, deadline, guard)?;
    let sock = dial_vetted(ep, &checked, deadline, guard)?;
    connect_socket(ep, sock, total_deadline, roots)
}

/// Production always supplies the socket vetted against this exact endpoint.
/// The only exceptional caller is the test-only fixed-name synthetic TLS helper.
fn connect_socket<'a>(
    ep: &EndpointPolicy,
    mut sock: Socket<'a>,
    total_deadline: Instant,
    roots: impl FnOnce() -> Result<RootCertStore>,
) -> Result<BoundedStream<'a>> {
    let channel = if ep.tls() {
        sock.check()?;
        let mut config =
            ClientConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
                .with_safe_default_protocol_versions()
                .map_err(|_| ec::AI_TLS_INVALID)?
                .with_root_certificates(roots()?)
                .with_no_client_auth();
        config.alpn_protocols = vec![b"http/1.1".to_vec()];
        let name = ServerName::try_from(ep.host().to_owned()).map_err(|_| ec::AI_TLS_INVALID)?;
        let mut client =
            ClientConnection::new(Arc::new(config), name).map_err(|_| ec::AI_TLS_INVALID)?;
        while client.is_handshaking() || client.wants_write() {
            sock.check()?;
            if let Err(e) = client.complete_io(&mut sock) {
                sock.check()?;
                return Err(if e.kind() == io::ErrorKind::InvalidData {
                    ec::AI_TLS_INVALID
                } else {
                    ec::AI_NETWORK_UNAVAILABLE
                });
            }
        }
        sock.check()?;
        sock.deadline = total_deadline;
        Channel::Tls(Box::new(StreamOwned::new(client, sock)))
    } else {
        sock.check()?;
        sock.deadline = total_deadline;
        Channel::Plain(sock)
    };
    let mut stream = BoundedStream {
        channel,
        application_write_started: false,
        authenticated_origin: ep.tls().then(||ep.origin().to_owned()),
    };
    stream.check()?;
    Ok(stream)
}

#[cfg(test)]
mod tests {
    use super::super::endpoint::NetworkClass;
    use super::*;
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicBool, Ordering};
    fn endpoint(addr: SocketAddr, tls: bool) -> EndpointPolicy {
        let (scheme, class) = if tls {
            ("https", NetworkClass::LoopbackHttps)
        } else {
            ("http", NetworkClass::LoopbackHttp)
        };
        EndpointPolicy::new(&format!("{scheme}://{addr}"), "/v1", class).unwrap()
    }
    fn deadline() -> Instant {
        Instant::now() + Duration::from_secs(4)
    }
    fn allowed() -> Result<()> {
        Ok(())
    }

    #[test]
    fn public_anchors_reject_untrusted_and_wrong_identity_is_rejected_even_when_trusted() {
        for (identity, trust, expect) in [
            ("127.0.0.1", false, false),
            ("wrong.test", true, false),
            ("127.0.0.1", true, true),
        ] {
            let identity = rcgen::generate_simple_self_signed(vec![identity.into()]).unwrap();
            let cert = identity.cert.der().clone();
            let pkey =
                rustls::pki_types::PrivatePkcs8KeyDer::from(identity.key_pair.serialize_der());
            let config = rustls::ServerConfig::builder_with_provider(Arc::new(
                rustls::crypto::ring::default_provider(),
            ))
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![cert.clone()], pkey.into())
            .unwrap();
            let server = TcpListener::bind(("127.0.0.1", 0)).unwrap();
            let ep = endpoint(server.local_addr().unwrap(), true);
            let handle = std::thread::spawn(move || {
                let (socket, _) = server.accept().unwrap();
                socket
                    .set_read_timeout(Some(Duration::from_secs(2)))
                    .unwrap();
                socket
                    .set_write_timeout(Some(Duration::from_secs(2)))
                    .unwrap();
                let session = rustls::ServerConnection::new(Arc::new(config)).unwrap();
                let mut stream = rustls::StreamOwned::new(session, socket);
                let mut byte = [0; 1];
                if stream.read_exact(&mut byte).is_ok() {
                    stream.write_all(b"Y").unwrap();
                    stream.flush().unwrap();
                    Some(byte[0])
                } else {
                    None
                }
            });
            let result = if trust {
                connect_with_test_ca(&ep, deadline(), deadline(), &allowed, cert)
            } else {
                connect(&ep, deadline(), deadline(), &allowed)
            };
            if expect {
                let mut stream = result.unwrap();
                assert!(!stream.may_have_sent());
                assert!(stream.exact_tls_origin(ep.origin()));
                assert!(!stream.exact_tls_origin("https://wrong.test"));
                stream.write_all(b"X").unwrap();
                stream.flush().unwrap();
                let mut byte = [0; 1];
                stream.read_exact(&mut byte).unwrap();
                assert_eq!(&byte, b"Y");
                assert!(stream.may_have_sent());
                assert_eq!(handle.join().unwrap(), Some(b'X'));
            } else {
                assert_eq!(result.err(), Some(ec::AI_TLS_INVALID));
                assert_eq!(handle.join().unwrap(), None);
            }
        }
    }
    #[test]
    fn deadline_and_revocation_stop_blocked_reads_without_returning_late_data() {
        for cancel in [false, true] {
            let server = TcpListener::bind(("127.0.0.1", 0)).unwrap();
            let marker = Arc::new(AtomicBool::new(false));
            let ep = endpoint(server.local_addr().unwrap(), false);
            let guard = || {
                if marker.load(Ordering::SeqCst) {
                    Err(ec::AI_CANCELLED)
                } else {
                    Ok(())
                }
            };
            let total = if cancel {
                deadline()
            } else {
                Instant::now() + Duration::from_millis(200)
            };
            let mut stream = connect(&ep, deadline(), total, &guard).unwrap();
            assert!(!stream.exact_tls_origin(ep.origin()));
            let (_peer, _) = server.accept().unwrap();
            let flag = Arc::clone(&marker);
            let toggle = std::thread::spawn(move || {
                if cancel {
                    std::thread::sleep(Duration::from_millis(60));
                    flag.store(true, Ordering::SeqCst)
                }
            });
            let start = Instant::now();
            assert!(stream.read(&mut [0_u8; 8]).is_err());
            assert!(start.elapsed() < Duration::from_secs(2));
            assert_eq!(
                stream.io_code(),
                Some(if cancel {
                    ec::AI_CANCELLED
                } else {
                    ec::AI_TIMEOUT
                })
            );
            assert!(!stream.may_have_sent());
            assert!(stream.write(b"x").is_err());
            assert!(!stream.may_have_sent());
            toggle.join().unwrap();
        }
    }
    #[test]
    fn cancelled_dns_result_is_never_delivered() {
        let stop = Arc::new(AtomicBool::new(false));
        let signal = Arc::clone(&stop);
        let (release, wait) = mpsc::channel();
        let (done, worker_done) = mpsc::channel();
        let guard = || {
            if stop.load(Ordering::Acquire) {
                Err(ec::AI_AUTHORIZATION_CHANGED)
            } else {
                Ok(())
            }
        };
        let result = resolve_with(deadline(), &guard, move || {
            signal.store(true, Ordering::Release);
            let _ = wait.recv_timeout(Duration::from_secs(3));
            let _ = done.send(());
            Ok(vec![SocketAddr::from(([127, 0, 0, 1], 1234))])
        });
        assert_eq!(result.err(), Some(ec::AI_AUTHORIZATION_CHANGED));
        let _ = release.send(());
        worker_done.recv_timeout(Duration::from_secs(2)).unwrap();
    }

    #[test]
    fn tcp_connect_revalidates_before_returning_an_established_socket() {
        let server = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let addr = server.local_addr().unwrap();
        let seen = std::cell::Cell::new(0);
        let guard = || {
            let n = seen.get() + 1;
            seen.set(n);
            if n >= 3 {
                Err(ec::AI_AUTHORIZATION_CHANGED)
            } else {
                Ok(())
            }
        };
        assert_eq!(
            poll_connection(addr, deadline(), &guard).err(),
            Some(ec::AI_AUTHORIZATION_CHANGED)
        );
        assert_eq!(
            poll_connection(addr, Instant::now(), &allowed).err(),
            Some(ec::AI_TIMEOUT)
        );
    }
    #[test]
    fn mixed_dns_set_denied_before_any_connection() {
        let server = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let same = server.local_addr().unwrap();
        let ep = endpoint(same, false);
        assert!(checked_answers(
            &ep,
            vec![same, SocketAddr::from(([192, 0, 2, 1], same.port()))]
        )
        .is_err());
    }
}
