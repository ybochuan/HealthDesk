//! E1c native-only, restricted transport. No Tauri commands, credential retrieval,
//! external service configuration, or health-data export are introduced here.
//! The caller's live callback must capture current native authority under a short lock,
//! returning immediately. No Accounts lock may be held while network I/O waits.
use super::{
    dial::{self, BoundedStream},
    endpoint::{EndpointPolicy, FrozenRequest},
    grants::{decide, PolicySnapshot, RequestStamp, Scope},
    jobs::{Attempt, AttemptFailure, Dispatch, Job, State},
    wire::{self, BoundedResponse, WireError},
};
use crate::{error_codes as ec, Result};
use std::{
    cell::Cell,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Instant,
};

/// Cancellation only narrows permission. It is never reset or reused for another task.
#[derive(Default, Clone)]
pub(crate) struct CancelHandle(Arc<AtomicBool>);
impl CancelHandle {
    pub(crate) fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }
    fn check(&self) -> Result<()> {
        if self.0.load(Ordering::SeqCst) {
            Err(ec::AI_CANCELLED)
        } else {
            Ok(())
        }
    }
}

type LivePolicy<'a> = dyn Fn() -> Result<PolicySnapshot> + 'a;
fn fresh(live: &LivePolicy<'_>, cancel: &CancelHandle) -> Result<PolicySnapshot> {
    cancel.check()?;
    let mut policy = live().map_err(|code| {
        if code == ec::SESSION_LOCKED {
            ec::AI_AUTHORIZATION_CHANGED
        } else {
            code
        }
    })?;
    // Native monotonic time is sampled after the fresh authority lookup; a caller-supplied
    // old clock cannot extend the transport budget.
    policy.now = Instant::now();
    cancel.check()?;
    Ok(policy)
}
fn bounded_fresh(
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
    stamp: &RequestStamp,
    cap: &Cell<Instant>,
) -> Result<PolicySnapshot> {
    let mut current = fresh(live, cancel)?;
    let mut limit = cap.get().min(stamp.expires_at);
    if stamp.binding.purpose.scope() != Scope::Device {
        limit = limit.min(
            current
                .authority_expires_at
                .ok_or(ec::AI_AUTHORIZATION_CHANGED)?,
        );
        current.authority_expires_at = Some(limit);
    }
    cap.set(limit);
    if current.now >= limit {
        return Err(ec::AI_TIMEOUT);
    }
    Ok(current)
}
fn actual_gate(
    stamp: &RequestStamp,
    attempt: Attempt,
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
    cap: &Cell<Instant>,
) -> Result<()> {
    cap.set(cap.get().min(attempt.total_deadline()));
    let current = bounded_fresh(live, cancel, stamp, cap)?;
    decide(&current, stamp).map(|_| ()).map_err(|code| {
        if code == ec::AI_PERMISSION_DENIED {
            ec::AI_AUTHORIZATION_CHANGED
        } else {
            code
        }
    })
}
struct Failure {
    code: &'static str,
    disposition: AttemptFailure,
}
fn failure(code: &'static str, may_have_sent: bool) -> Failure {
    let disposition = if may_have_sent {
        AttemptFailure::DeliveryUnknown
    } else if code == ec::AI_NETWORK_UNAVAILABLE {
        AttemptFailure::TransientBeforeSend
    } else {
        AttemptFailure::Permanent
    };
    Failure { code, disposition }
}
fn wire_failure(err: WireError, code: Option<&'static str>, may_have_sent: bool) -> Failure {
    let code = code.unwrap_or(match err {
        WireError::Io(_) => ec::AI_NETWORK_UNAVAILABLE,
        WireError::Incompatible | WireError::Redirect => ec::AI_INCOMPATIBLE_RESPONSE,
    });
    failure(code, may_have_sent)
}
type AttemptResult = std::result::Result<BoundedResponse, Failure>;
type Connector<'a> = dyn for<'g> Fn(
        &EndpointPolicy,
        Instant,
        Instant,
        &'g dyn Fn() -> Result<()>,
    ) -> Result<BoundedStream<'g>>
    + 'a;

fn once(
    dispatch: Dispatch,
    request: &FrozenRequest,
    actual: &RequestStamp,
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
    cap: &Cell<Instant>,
    connect: &Connector<'_>,
) -> Result<(Attempt, AttemptResult)> {
    // The permit is consumed once, and must match the stamp recomputed from exact bytes.
    let attempt = dispatch.consume_for(actual)?;
    let guard = || actual_gate(actual, attempt, live, cancel, cap);
    if let Err(code) = guard() {
        return Ok((attempt, Err(failure(code, false))));
    }
    let mut stream = match connect(
        request.endpoint(),
        attempt.connect_deadline(),
        attempt.total_deadline(),
        &guard,
    ) {
        Ok(stream) => stream,
        Err(code) => return Ok((attempt, Err(failure(code, false)))),
    };
    // TLS handshake completed. This is the final explicit pre-write authorization point;
    // BoundedStream also checks each operation. In-flight data cannot be recalled.
    if let Err(code) = stream.check() {
        return Ok((attempt, Err(failure(code, stream.may_have_sent()))));
    }
    if let Err(error) = wire::write_request(&mut stream, request) {
        return Ok((
            attempt,
            Err(wire_failure(
                error,
                stream.io_code(),
                stream.may_have_sent(),
            )),
        ));
    }
    let response = match wire::read_response(&mut stream) {
        Ok(response) => response,
        Err(error) => {
            return Ok((
                attempt,
                Err(wire_failure(
                    error,
                    stream.io_code(),
                    stream.may_have_sent(),
                )),
            ))
        }
    };
    if let Err(code) = stream.check() {
        return Ok((attempt, Err(failure(code, true))));
    }
    Ok((attempt, Ok(response)))
}
fn stop(job: &mut Job, code: &'static str) {
    if code == ec::AI_CANCELLED {
        let _ = job.cancel();
        if job.state() == State::Cancelling {
            let _ = job.finish_cancel();
        }
    } else if matches!(
        code,
        ec::AI_AUTHORIZATION_CHANGED
            | ec::AI_PERMISSION_DENIED
            | ec::AI_TIMEOUT
            | ec::SESSION_LOCKED
    ) {
        let _ = job.revoke();
    } else {
        let _ = job.fail();
    }
}

/// A trusted native adapter validates the response; no raw upstream text or result is exposed by IPC.
/// E2/E3 adapters supply typed response validation before publication.
/// No credential/auth header is read or constructed here.
pub(crate) fn execute<T>(
    job: &mut Job,
    request: &FrozenRequest,
    approved: &RequestStamp,
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
    validate: impl FnOnce(BoundedResponse) -> Result<T>,
) -> Result<T> {
    execute_with(
        job,
        request,
        approved,
        live,
        cancel,
        validate,
        &dial::connect,
    )
}

fn execute_with<T>(
    job: &mut Job,
    request: &FrozenRequest,
    approved: &RequestStamp,
    live: &LivePolicy<'_>,
    cancel: &CancelHandle,
    validate: impl FnOnce(BoundedResponse) -> Result<T>,
    connect: &Connector<'_>,
) -> Result<T> {
    // An unrelated ticket cannot mutate this job. For the current job a changed
    // purpose, origin, or digest invalidates the old preview and its dispatch.
    if approved.task_id != job.id() {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    let actual = match request.stamp(&approved.binding, approved.task_id, approved.expires_at) {
        Ok(stamp) => stamp,
        Err(code) => {
            stop(job, code);
            return Err(code);
        }
    };
    if actual != *approved {
        stop(job, ec::AI_AUTHORIZATION_CHANGED);
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    let cap = Cell::new(job.deadline().min(actual.expires_at));
    let current = match bounded_fresh(live, cancel, &actual, &cap) {
        Ok(p) => p,
        Err(code) => {
            stop(job, code);
            return Err(code);
        }
    };
    let mut dispatch = job.dispatch(&current, &actual)?;
    loop {
        let (attempt, result) = match once(dispatch, request, &actual, live, cancel, &cap, connect)
        {
            Ok(v) => v,
            Err(code) => {
                stop(job, code);
                return Err(code);
            }
        };
        match result {
            Ok(response) => {
                let current = match bounded_fresh(live, cancel, &actual, &cap) {
                    Ok(p) => p,
                    Err(code) => {
                        stop(job, code);
                        return Err(code);
                    }
                };
                job.begin_validation(attempt, &current)?;
                // Adapter decoding/validation cannot publish a result until after this gate.
                let validated = validate(response);
                let current = match bounded_fresh(live, cancel, &actual, &cap) {
                    Ok(p) => p,
                    Err(code) => {
                        stop(job, code);
                        return Err(code);
                    }
                };
                return job.publish(attempt, validated, &current);
            }
            Err(err) => {
                if matches!(
                    err.code,
                    ec::AI_CANCELLED
                        | ec::AI_AUTHORIZATION_CHANGED
                        | ec::AI_PERMISSION_DENIED
                        | ec::AI_TIMEOUT
                        | ec::SESSION_LOCKED
                ) {
                    stop(job, err.code);
                    return Err(err.code);
                }
                let current = match bounded_fresh(live, cancel, &actual, &cap) {
                    Ok(p) => p,
                    Err(code) => {
                        stop(job, code);
                        return Err(code);
                    }
                };
                match job.after_failure(attempt, err.disposition, &current, &actual)? {
                    Some(next) => {
                        dispatch = next;
                    }
                    None => return Err(err.code),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network_policy::{
        endpoint::{NetworkClass, ProbeProtocol, WeatherProduct},
        grants::{test_request_for, Target},
        jobs::JobIssuer,
    };
    use std::{
        cell::RefCell,
        io::{Read, Write},
        net::{TcpListener, TcpStream},
        thread,
        time::Duration,
    };

    fn local(listener: &TcpListener, tls: bool) -> EndpointPolicy {
        EndpointPolicy::new(
            &format!(
                "{}://{}",
                if tls { "https" } else { "http" },
                listener.local_addr().unwrap()
            ),
            "/v1",
            if tls {
                NetworkClass::LoopbackHttps
            } else {
                NetworkClass::LoopbackHttp
            },
        )
        .unwrap()
    }
    fn prepared(req: &FrozenRequest) -> (Job, PolicySnapshot, RequestStamp) {
        let mut job = JobIssuer::new()
            .unwrap()
            .create(req.purpose(), Instant::now())
            .unwrap();
        let (mut p, mut raw) = test_request_for(req.purpose(), job.id());
        raw.binding.target = Target::Service(req.endpoint().origin().to_owned());
        let stamp = req
            .stamp(
                &raw.binding,
                job.id(),
                Instant::now() + Duration::from_secs(8),
            )
            .unwrap();
        p.now = Instant::now();
        p.binding = Some(stamp.binding.clone());
        p.confirmed = Some(stamp.clone());
        p.authority_expires_at = Some(stamp.expires_at);
        job.authorize(decide(&p, &stamp).unwrap(), &p).unwrap();
        (job, p, stamp)
    }
    fn bytes(req: &FrozenRequest) -> Vec<u8> {
        let mut expected = Vec::new();
        wire::write_request(&mut expected, req).unwrap();
        expected
    }
    fn read_expected<S: Read>(socket: &mut S, expected: &[u8]) {
        let mut got = vec![0; expected.len()];
        socket.read_exact(&mut got).unwrap();
        assert_eq!(got, expected);
    }
    fn reply<S: Write>(socket: &mut S) {
        socket
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nOK")
            .unwrap();
        socket.flush().unwrap();
    }
    fn checked(reply: BoundedResponse) -> Result<bool> {
        if reply.status == 200 && reply.body.as_slice() == b"OK" {
            Ok(true)
        } else {
            Err(ec::AI_INCOMPATIBLE_RESPONSE)
        }
    }
    fn accept_bounded(listener: &TcpListener) -> TcpStream {
        listener.set_nonblocking(true).unwrap();
        let until = Instant::now() + Duration::from_secs(4);
        loop {
            match listener.accept() {
                Ok((socket, _)) => {
                    socket.set_nonblocking(false).unwrap();
                    return socket;
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < until => {
                    thread::sleep(Duration::from_millis(5))
                }
                Err(e) => panic!("synthetic accept failed: {:?}", e.kind()),
            }
        }
    }
    fn configure(socket: &TcpStream) {
        socket
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        socket
            .set_write_timeout(Some(Duration::from_secs(3)))
            .unwrap();
    }

    #[test]
    fn exact_frozen_request_sent_once_to_synthetic_loopback_and_validated() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let req = FrozenRequest::model_probe(
            &local(&listener, false),
            ProbeProtocol::ChatCompletions,
            "test-model",
        )
        .unwrap();
        let expected = bytes(&req);
        let server = thread::spawn(move || {
            let mut s = accept_bounded(&listener);
            configure(&s);
            read_expected(&mut s, &expected);
            reply(&mut s);
        });
        let (mut job, p, stamp) = prepared(&req);
        assert_eq!(
            execute(
                &mut job,
                &req,
                &stamp,
                &|| Ok(p.clone()),
                &CancelHandle::default(),
                checked
            ),
            Ok(true)
        );
        assert_eq!(job.state(), State::Completed);
        assert!(execute(
            &mut job,
            &req,
            &stamp,
            &|| Ok(p.clone()),
            &CancelHandle::default(),
            checked
        )
        .is_err());
        server.join().unwrap();
    }
    #[test]
    fn frozen_model_change_and_revoked_permission_make_no_http_connection() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        listener.set_nonblocking(true).unwrap();
        let e = local(&listener, false);
        let original =
            FrozenRequest::model_probe(&e, ProbeProtocol::ChatCompletions, "model-one").unwrap();
        let alternate =
            FrozenRequest::model_probe(&e, ProbeProtocol::ChatCompletions, "model-two").unwrap();
        let (mut job, p, stamp) = prepared(&original);
        assert_eq!(
            execute(
                &mut job,
                &alternate,
                &stamp,
                &|| Ok(p.clone()),
                &CancelHandle::default(),
                checked
            ),
            Err(ec::AI_AUTHORIZATION_CHANGED)
        );
        assert_eq!(job.state(), State::Revoked);
        assert_eq!(
            listener.accept().err().unwrap().kind(),
            std::io::ErrorKind::WouldBlock
        );
        let (mut other, mut current, other_stamp) = prepared(&original);
        current.invalidate_device().unwrap();
        assert!(execute(
            &mut other,
            &original,
            &other_stamp,
            &|| Ok(current.clone()),
            &CancelHandle::default(),
            checked
        )
        .is_err());
        assert_eq!(
            listener.accept().err().unwrap().kind(),
            std::io::ErrorKind::WouldBlock
        );
    }
    #[test]
    fn another_tasks_ticket_rejected_without_mutating_correct_task() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        listener.set_nonblocking(true).unwrap();
        let req = FrozenRequest::model_probe(
            &local(&listener, false),
            ProbeProtocol::ChatCompletions,
            "test-model",
        )
        .unwrap();
        let (mut job, p, _) = prepared(&req);
        let (_, _, other_stamp) = prepared(&req);
        assert_eq!(
            execute(
                &mut job,
                &req,
                &other_stamp,
                &|| Ok(p.clone()),
                &CancelHandle::default(),
                checked
            ),
            Err(ec::AI_AUTHORIZATION_CHANGED)
        );
        assert_eq!(job.state(), State::Authorized);
        assert_eq!(
            listener.accept().err().unwrap().kind(),
            std::io::ErrorKind::WouldBlock
        );
    }
    #[test]
    fn shortened_native_authority_deadline_never_reextends() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let req = FrozenRequest::model_probe(
            &local(&listener, false),
            ProbeProtocol::ChatCompletions,
            "test-model",
        )
        .unwrap();
        let (_, mut p, stamp) = prepared(&req);
        let cap = Cell::new(stamp.expires_at);
        let shorter = Instant::now() + Duration::from_secs(2);
        p.authority_expires_at = Some(shorter);
        assert_eq!(
            bounded_fresh(&|| Ok(p.clone()), &CancelHandle::default(), &stamp, &cap)
                .unwrap()
                .authority_expires_at,
            Some(shorter)
        );
        p.authority_expires_at = Some(stamp.expires_at);
        assert_eq!(
            bounded_fresh(&|| Ok(p.clone()), &CancelHandle::default(), &stamp, &cap)
                .unwrap()
                .authority_expires_at,
            Some(shorter)
        );
        assert_eq!(cap.get(), shorter);
    }
    #[test]
    fn revocation_after_connect_before_first_http_write_sends_zero_business_bytes() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let req = FrozenRequest::model_probe(
            &local(&listener, false),
            ProbeProtocol::ChatCompletions,
            "test-model",
        )
        .unwrap();
        let server = thread::spawn(move || {
            let mut s = accept_bounded(&listener);
            configure(&s);
            let mut one = [0u8; 1];
            assert_eq!(s.read(&mut one).unwrap(), 0);
        });
        let (mut job, p, stamp) = prepared(&req);
        let live = RefCell::new(p);
        let result = execute_with(
            &mut job,
            &req,
            &stamp,
            &|| Ok(live.borrow().clone()),
            &CancelHandle::default(),
            checked,
            &|ep, cd, td, guard| {
                let stream = dial::connect(ep, cd, td, guard)?;
                live.borrow_mut().invalidate_device()?;
                Ok(stream)
            },
        );
        assert_eq!(result, Err(ec::AI_AUTHORIZATION_CHANGED));
        assert_eq!(job.state(), State::Revoked);
        server.join().unwrap();
    }
    #[test]
    fn cancellation_during_response_withholds_result() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let req = FrozenRequest::model_probe(
            &local(&listener, false),
            ProbeProtocol::Responses,
            "test-model",
        )
        .unwrap();
        let expected = bytes(&req);
        let cancel = CancelHandle::default();
        let c = cancel.clone();
        let server = thread::spawn(move || {
            let mut s = accept_bounded(&listener);
            configure(&s);
            read_expected(&mut s, &expected);
            c.cancel();
            let _ = s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nOK");
        });
        let (mut job, p, stamp) = prepared(&req);
        let called = Cell::new(false);
        let result = execute(&mut job, &req, &stamp, &|| Ok(p.clone()), &cancel, |_| {
            called.set(true);
            Ok(true)
        });
        assert_eq!(result, Err(ec::AI_CANCELLED));
        assert_eq!(job.state(), State::Cancelled);
        assert!(!called.get());
        server.join().unwrap();
    }
    #[test]
    fn revocation_during_native_validation_withholds_valid_late_value() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let req = FrozenRequest::model_probe(
            &local(&listener, false),
            ProbeProtocol::Responses,
            "test-model",
        )
        .unwrap();
        let expected = bytes(&req);
        let server = thread::spawn(move || {
            let mut s = accept_bounded(&listener);
            configure(&s);
            read_expected(&mut s, &expected);
            reply(&mut s);
        });
        let (mut job, p, stamp) = prepared(&req);
        let current = RefCell::new(p);
        let result = execute(
            &mut job,
            &req,
            &stamp,
            &|| Ok(current.borrow().clone()),
            &CancelHandle::default(),
            |response| {
                checked(response)?;
                current.borrow_mut().invalidate_device()?;
                Ok(true)
            },
        );
        assert_eq!(result, Err(ec::AI_AUTHORIZATION_CHANGED));
        assert_eq!(job.state(), State::Revoked);
        server.join().unwrap();
    }
    #[test]
    fn unknown_delivery_never_retries_weather_after_a_real_request() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let second = listener.try_clone().unwrap();
        let req = FrozenRequest::weather(
            &local(&listener, false),
            "101280601",
            &[WeatherProduct::Current],
        )
        .unwrap();
        let expected = bytes(&req);
        let server = thread::spawn(move || {
            let mut s = accept_bounded(&listener);
            configure(&s);
            read_expected(&mut s, &expected); /* close without response */
        });
        let (mut job, p, stamp) = prepared(&req);
        assert!(execute(
            &mut job,
            &req,
            &stamp,
            &|| Ok(p.clone()),
            &CancelHandle::default(),
            checked
        )
        .is_err());
        server.join().unwrap();
        second.set_nonblocking(true).unwrap();
        assert_eq!(
            second.accept().err().unwrap().kind(),
            std::io::ErrorKind::WouldBlock
        );
        assert_eq!(job.state(), State::Failed);
    }
    #[test]
    fn public_weather_before_send_retries_at_most_twice_and_ai_never_retries() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let ep = local(&listener, false);
        use std::sync::atomic::AtomicUsize;
        static CALLS: AtomicUsize = AtomicUsize::new(0);
        fn unavailable<'g>(
            _: &EndpointPolicy,
            _: Instant,
            _: Instant,
            _: &'g dyn Fn() -> Result<()>,
        ) -> Result<BoundedStream<'g>> {
            CALLS.fetch_add(1, Ordering::Relaxed);
            Err(ec::AI_NETWORK_UNAVAILABLE)
        }
        for (req, want) in [
            (
                FrozenRequest::weather(&ep, "101280601", &[WeatherProduct::Current]).unwrap(),
                3,
            ),
            (
                FrozenRequest::model_probe(&ep, ProbeProtocol::ChatCompletions, "test-model")
                    .unwrap(),
                1,
            ),
            (FrozenRequest::analysis_fixture(&ep), 1),
        ] {
            let (mut job, p, stamp) = prepared(&req);
            CALLS.store(0, Ordering::Relaxed);
            let r = execute_with(
                &mut job,
                &req,
                &stamp,
                &|| Ok(p.clone()),
                &CancelHandle::default(),
                checked,
                &unavailable,
            );
            assert_eq!(r, Err(ec::AI_NETWORK_UNAVAILABLE));
            assert_eq!(CALLS.load(Ordering::Relaxed), want);
            assert_eq!(job.state(), State::Failed);
        }
    }
    #[test]
    fn trusted_synthetic_tls_end_to_end_keeps_frozen_payload_and_validation() {
        use rustls::{pki_types::PrivatePkcs8KeyDer, ServerConfig, ServerConnection, StreamOwned};
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let req = FrozenRequest::model_probe(
            &local(&listener, true),
            ProbeProtocol::ChatCompletions,
            "test-model",
        )
        .unwrap();
        let expected = bytes(&req);
        let synthetic = rcgen::generate_simple_self_signed(vec!["127.0.0.1".into()]).unwrap();
        let certificate = synthetic.cert.der().clone();
        let trust = certificate.clone();
        let key = PrivatePkcs8KeyDer::from(synthetic.key_pair.serialize_der());
        let server_config =
            ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
                .with_safe_default_protocol_versions()
                .unwrap()
                .with_no_client_auth()
                .with_single_cert(vec![certificate], key.into())
                .unwrap();
        let server = thread::spawn(move || {
            let socket = accept_bounded(&listener);
            configure(&socket);
            let conn = ServerConnection::new(Arc::new(server_config)).unwrap();
            let mut s = StreamOwned::new(conn, socket);
            read_expected(&mut s, &expected);
            reply(&mut s);
            s.conn.send_close_notify();
            let _ = s.flush();
        });
        let (mut job, p, stamp) = prepared(&req);
        let result = execute_with(
            &mut job,
            &req,
            &stamp,
            &|| Ok(p.clone()),
            &CancelHandle::default(),
            checked,
            &|ep, cd, td, g| dial::connect_with_test_ca(ep, cd, td, g, trust.clone()),
        );
        assert_eq!(result, Ok(true));
        assert_eq!(job.state(), State::Completed);
        server.join().unwrap();
    }
}
