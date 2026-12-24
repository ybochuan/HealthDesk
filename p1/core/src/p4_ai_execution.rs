//! Native model-test owner, scoped to one immutable, confirmed service configuration.
//! No WebView route, background checks, fallback model, or automatic retry. The application
//! must invalidate the owner on configuration/session changes and read/deliver its view under
//! the same native lifecycle lock. No lock is held across DNS, TLS or HTTP.
use crate::{
    accounts::AccountNetworkAuthority,
    error_codes as ec,
    network_policy::{
        credentials::Protocol,
        endpoint::{FrozenRequest, ProbeStage},
        grants::{decide, Authority, Binding, PolicySnapshot, Purpose, RequestStamp, Target},
        jobs::{Job, JobIssuer, State},
        transport::{self, CancelHandle},
    },
    p4_ai_probe::{validate_inference, validate_model_page, ListEvidence},
    p4_ai_registry::{AuthKind, ServiceTarget},
    Accounts, Result,
};
use std::{
    sync::{Arc, Mutex},
    time::Instant,
};

// Only the explicit inference action may spend provider credit. Selecting/testing a model,
// listing models or successful authentication never silently triggers an inference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExplicitProbeAction {
    CheckTransport,
    CheckModels,
    ConfirmPotentiallyBillableInference,
}
impl ExplicitProbeAction {
    fn stage(self) -> ProbeStage {
        match self {
            Self::CheckTransport => ProbeStage::Reachability,
            Self::CheckModels => ProbeStage::ListModels,
            Self::ConfirmPotentiallyBillableInference => ProbeStage::SyntheticInference,
        }
    }
}
fn index(stage: ProbeStage) -> usize {
    match stage {
        ProbeStage::Reachability => 0,
        ProbeStage::ListModels => 1,
        ProbeStage::SyntheticInference => 2,
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ProbeEvidence {
    TransportReached,
    SelectedOnPage,
    SelectedNotOnPage,
    ExactSyntheticReply,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StageStatus {
    NotRun,
    UnavailableForProfile, // No discovery adapter for this preset; never a remote HTTP result.
    Running {
        task: u128,
    },
    Passed {
        task: u128,
        elapsed_ms: u64,
        evidence: ProbeEvidence,
    },
    Failed {
        task: u128,
        elapsed_ms: u64,
        code: &'static str,
    },
    Unsupported {
        task: u128,
        elapsed_ms: u64,
    },
    Cancelled {
        task: u128,
        elapsed_ms: u64,
    },
}
// Unsupported is a *validated* service capability observation, not a successful model match.
enum Evidence {
    Observed(ProbeEvidence),
    Unsupported,
}
fn validated(
    stage: ProbeStage,
    protocol: Protocol,
    model: &str,
    status: u16,
    body: &[u8],
) -> Result<Evidence> {
    match stage {
        ProbeStage::Reachability => Err(ec::RECORD_STATE_CONFLICT), // never consumes HTTP data
        ProbeStage::ListModels => validate_model_page(protocol, model, status, body)
            .map(|v| match v {
                ListEvidence::Unsupported => Evidence::Unsupported,
                ListEvidence::SelectedOnPage => Evidence::Observed(ProbeEvidence::SelectedOnPage),
                ListEvidence::NotOnThisPage => Evidence::Observed(ProbeEvidence::SelectedNotOnPage),
            })
            .map_err(|e| e.code()),
        ProbeStage::SyntheticInference => validate_inference(protocol, model, status, body)
            .map(|()| Evidence::Observed(ProbeEvidence::ExactSyntheticReply))
            .map_err(|e| e.code()),
    }
}
fn safe_code(code: &'static str) -> &'static str {
    match code {
        ec::AI_AUTHENTICATION_FAILED
        | ec::AI_PERMISSION_DENIED
        | ec::AI_AUTHORIZATION_CHANGED
        | ec::AI_TIMEOUT
        | ec::AI_CANCELLED
        | ec::AI_NETWORK_UNAVAILABLE
        | ec::AI_TLS_INVALID
        | ec::AI_INCOMPATIBLE_RESPONSE
        | ec::AI_ENDPOINT_NOT_FOUND
        | ec::AI_MODEL_UNAVAILABLE
        | ec::AI_INVALID_PARAMETERS
        | ec::AI_RATE_LIMITED
        | ec::AI_QUOTA_EXCEEDED
        | ec::AI_SERVICE_UNAVAILABLE
        | ec::AI_REQUEST_REJECTED
        | ec::RECORD_STATE_CONFLICT
        | ec::STORAGE_FAILED
        | ec::INPUT_INVALID => code,
        ec::SESSION_LOCKED => ec::AI_AUTHORIZATION_CHANGED,
        _ => ec::INTERNAL_UNAVAILABLE,
    }
}
fn millis(start: Instant, end: Instant) -> u64 {
    u64::try_from(end.saturating_duration_since(start).as_millis()).unwrap_or(u64::MAX)
}
struct Slot {
    task: u128,
    stage: ProbeStage,
    cancel: CancelHandle,
    started: Option<Instant>,
}
/// Instance lifetime is one account/principal generation + service/revision + model.
/// JobIssuer namespaces its IDs, so even a delayed receipt from a replaced owner cannot collide.
pub(crate) struct ProbeOwner {
    target: Arc<ServiceTarget>,
    model: Arc<str>,
    binding: Binding,
    issuer: JobIssuer,
    active: Option<Slot>,
    states: [StageStatus; 3],
    retired: bool,
}
/// Preview only; not an authorization. Non-cloneable, internal, cannot be deserialized.
pub(crate) struct PreparedStage {
    stage: ProbeStage,
    job: Job,
    request: FrozenRequest,
    stamp: RequestStamp,
}
impl PreparedStage {
    pub(crate) fn stamp(&self) -> &RequestStamp {
        &self.stamp
    }
}
pub(crate) struct RunningStage {
    target: Arc<ServiceTarget>,
    model: Arc<str>,
    stage: ProbeStage,
    job: Job,
    request: FrozenRequest,
    stamp: RequestStamp,
    cancel: CancelHandle,
    initial_expiry: Instant,
}
pub(crate) struct StageDelivery {
    stage: ProbeStage,
    stamp: RequestStamp,
    initial_expiry: Instant,
    result: Result<Evidence>,
}
impl ProbeOwner {
    pub(crate) fn new(target: ServiceTarget, model: &str, binding: Binding) -> Result<Self> {
        if binding.purpose != Purpose::AiModelTest
            || !matches!(&binding.actor,Authority::Account{account,principal,..} if *account!=0 && *principal!=0)
            || binding.installation == 0
            || binding.service == 0
            || !matches!(&binding.target,Target::Service(origin) if origin==target.origin())
        {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        // All three frozen stages share the native model-ID validation; this allocates
        // no credentials and never sends a probe.
        FrozenRequest::service_probe(&target, ProbeStage::Reachability, model)?;
        let mut states = [StageStatus::NotRun; 3];
        if !FrozenRequest::supports_model_list(&target) {
            states[index(ProbeStage::ListModels)] = StageStatus::UnavailableForProfile;
        }
        Ok(Self {
            target: Arc::new(target),
            model: Arc::from(model),
            binding,
            issuer: JobIssuer::new()?,
            active: None,
            states,
            retired: false,
        })
    }
    pub(crate) fn prepare(
        &mut self,
        stage: ProbeStage,
        now: Instant,
        expires_at: Instant,
    ) -> Result<PreparedStage> {
        if self.retired {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        if self.active.is_some() {
            return Err(ec::RECORD_STATE_CONFLICT);
        }
        if expires_at <= now {
            return Err(ec::AI_TIMEOUT);
        }
        let mut job = self.issuer.create(Purpose::AiModelTest, now)?;
        job.await_consent(now)?;
        let request = FrozenRequest::service_probe(&self.target, stage, &self.model)?;
        let stamp = request.stamp(&self.binding, job.id(), expires_at.min(job.deadline()))?;
        self.active = Some(Slot {
            task: job.id(),
            stage,
            cancel: CancelHandle::default(),
            started: None,
        });
        Ok(PreparedStage {
            stage,
            job,
            request,
            stamp,
        })
    }
    pub(crate) fn start(
        &mut self,
        mut p: PreparedStage,
        action: ExplicitProbeAction,
        current: &PolicySnapshot,
    ) -> Result<RunningStage> {
        let Some(slot) = self
            .active
            .as_ref()
            .filter(|a| a.task == p.job.id() && a.started.is_none() && !self.retired)
        else {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        };
        let result = (|| {
            if action.stage() != p.stage {
                return Err(ec::AI_PERMISSION_DENIED);
            }
            p.job.authorize(decide(current, &p.stamp)?, current)?;
            let expiry = p.stamp.expires_at.min(
                current
                    .authority_expires_at
                    .ok_or(ec::AI_AUTHORIZATION_CHANGED)?,
            );
            Ok((slot.cancel.clone(), expiry))
        })();
        let (cancel, initial_expiry) = match result {
            Ok(v) => v,
            Err(e) => {
                self.active = None;
                return Err(e);
            }
        };
        if let Some(slot) = self.active.as_mut() {
            slot.started = Some(current.now);
        }
        self.states[index(p.stage)] = StageStatus::Running { task: p.job.id() };
        Ok(RunningStage {
            target: self.target.clone(),
            model: self.model.clone(),
            stage: p.stage,
            job: p.job,
            request: p.request,
            stamp: p.stamp,
            cancel,
            initial_expiry,
        })
    }
    /// No fresh IPC/network access; caller supplies authoritative native context. Do not reuse
    /// a view after lock/disable/rebind. An empty preview never implies a successful test.
    pub(crate) fn statuses(&self, current: &PolicySnapshot) -> Result<[StageStatus; 3]> {
        if self.retired
            || !current.enabled
            || current.binding.as_ref() != Some(&self.binding)
            || current.pause.epoch() != self.binding.device_epoch
            || current
                .authority_expires_at
                .is_none_or(|e| e <= current.now.max(Instant::now()))
        {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        Ok(self.states)
    }
    /// A stale cancel control must not abort a newer stage/owner. Only an actual lifecycle
    /// change is allowed to cancel whatever is current, through invalidate().
    pub(crate) fn cancel(&mut self, task: u128) -> Result<()> {
        if !self.active.as_ref().is_some_and(|s| s.task == task) {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        self.cancel_current();
        Ok(())
    }
    /// Native deadline receipt, not a cancellation or acceptance of a late service response.
    /// The caller must have verified an unchanged live authority and the exact expired stamp.
    pub(crate) fn timeout_running(&mut self, task: u128, now: Instant) -> Result<()> {
        let s = self
            .active
            .as_ref()
            .filter(|s| s.task == task && !self.retired)
            .ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
        let start = s.started.ok_or(ec::RECORD_STATE_CONFLICT)?;
        s.cancel.cancel();
        self.states[index(s.stage)] = StageStatus::Failed {
            task,
            elapsed_ms: millis(start, now),
            code: ec::AI_TIMEOUT,
        };
        self.active = None;
        Ok(())
    }
    fn cancel_current(&mut self) {
        if let Some(s) = self.active.take() {
            s.cancel.cancel();
            if let Some(start) = s.started {
                self.states[index(s.stage)] = StageStatus::Cancelled {
                    task: s.task,
                    elapsed_ms: millis(start, Instant::now()),
                };
            }
        }
    }
    pub(crate) fn invalidate(&mut self) {
        self.cancel_current();
        self.retired = true;
        self.states = [StageStatus::NotRun; 3];
    }
    /// Accounts and the native policy/profile owner must already be short-locked in a
    /// consistent order. Recheck actual account, installation and current credential metadata
    /// without reading the password/key. A replaced owner's receipt cannot clear a new task.
    pub(crate) fn finish(
        &mut self,
        d: StageDelivery,
        current: &PolicySnapshot,
        accounts: &mut Accounts,
        auth: &AccountNetworkAuthority,
    ) -> Result<()> {
        if !self
            .active
            .as_ref()
            .is_some_and(|s| s.task == d.stamp.task_id && s.stage == d.stage && s.started.is_some())
        {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        let mut fresh = current.clone();
        let validate = (|| {
            bind_account(&mut fresh, accounts, auth, &d.stamp)?;
            if d.stage != ProbeStage::Reachability && self.target.auth_kind() != AuthKind::NoKey {
                accounts.network_credential_probe_still_current(auth, &self.target, &d.stamp)?;
            }
            accounts.revalidate_account(auth)
        })();
        if validate.is_err() {
            self.invalidate();
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        self.finish_current(d, &fresh)
    }
    /// Gate the *actual* owner-visible write. Call under a short lifecycle + owner lock
    /// with a fresh snapshot. Reject late, old-principal, superseded and duplicate delivery.
    fn finish_current(&mut self, d: StageDelivery, current: &PolicySnapshot) -> Result<()> {
        let s = self
            .active
            .as_ref()
            .filter(|s| s.task == d.stamp.task_id && s.stage == d.stage && !self.retired)
            .ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
        let start = s.started.ok_or(ec::RECORD_STATE_CONFLICT)?;
        let mut fresh = current.clone();
        fresh.now = fresh.now.max(Instant::now());
        let decision = decide(&fresh, &d.stamp);
        // Clock may cross the explicit job deadline between the coordinator's sweep and this
        // final gate. Only a still-live, matching policy may observe a local timeout receipt.
        if fresh.now >= start
            && fresh.now >= d.stamp.expires_at
            && fresh.authority_expires_at.is_some_and(|t| t > fresh.now)
            && matches!(decision, Err(ec::AI_TIMEOUT))
        {
            return self.timeout_running(d.stamp.task_id, fresh.now);
        }
        if fresh.now < start || fresh.now >= d.initial_expiry || decision.is_err() {
            self.invalidate();
            return Err(if fresh.now >= d.initial_expiry {
                ec::AI_TIMEOUT
            } else {
                ec::AI_AUTHORIZATION_CHANGED
            });
        }
        let elapsed_ms = millis(start, fresh.now);
        let task = s.task;
        let state = match d.result {
            Ok(Evidence::Observed(evidence)) => StageStatus::Passed {
                task,
                elapsed_ms,
                evidence,
            },
            Ok(Evidence::Unsupported) => StageStatus::Unsupported { task, elapsed_ms },
            Err(ec::AI_CANCELLED) => StageStatus::Cancelled { task, elapsed_ms },
            Err(ec::AI_AUTHORIZATION_CHANGED | ec::SESSION_LOCKED) => {
                self.invalidate();
                return Err(ec::AI_AUTHORIZATION_CHANGED);
            }
            Err(code) => StageStatus::Failed {
                task,
                elapsed_ms,
                code: safe_code(code),
            },
        };
        self.states[index(d.stage)] = state;
        self.active = None;
        Ok(())
    }
}
impl Drop for ProbeOwner {
    fn drop(&mut self) {
        self.cancel_current();
    }
}
// Revalidate the actual authenticated menu/member lease, not only a captured policy object.
// No account lock is held while obtaining the independent live snapshot or during I/O.
fn bind_account(
    p: &mut PolicySnapshot,
    accounts: &mut Accounts,
    auth: &AccountNetworkAuthority,
    stamp: &RequestStamp,
) -> Result<()> {
    let Authority::Account {
        policy_revision, ..
    } = &stamp.binding.actor
    else {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    };
    if p.binding.as_ref() != Some(&stamp.binding) {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    let (actor, deadline) = accounts
        .network_account_binding(auth, *policy_revision)
        .map_err(|_| ec::AI_AUTHORIZATION_CHANGED)?;
    if actor != stamp.binding.actor
        || crate::network_policy::installation::read(accounts.network_root())?
            != Some(stamp.binding.installation)
    {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    p.authority_expires_at = Some(
        p.authority_expires_at
            .ok_or(ec::AI_AUTHORIZATION_CHANGED)?
            .min(deadline),
    );
    Ok(())
}
fn account_reachability_policy(
    live: &dyn Fn() -> Result<PolicySnapshot>,
    accounts: &Mutex<Accounts>,
    auth: &AccountNetworkAuthority,
    stamp: &RequestStamp,
) -> Result<PolicySnapshot> {
    let mut p = live()?;
    let mut guard = accounts.lock().map_err(|_| ec::INTERNAL_UNAVAILABLE)?;
    bind_account(&mut p, &mut guard, auth, stamp)?;
    Ok(p)
}
impl RunningStage {
    /// Sole production execution. No generic URL/body/secret/validator is supplied by UI.
    /// The concrete account bridge does not hold Accounts locks while waiting for network IO.
    pub(crate) fn run(
        mut self,
        live: &dyn Fn() -> Result<PolicySnapshot>,
        accounts: &Mutex<Accounts>,
        auth: &AccountNetworkAuthority,
    ) -> StageDelivery {
        let result = match self.stage {
            ProbeStage::Reachability => transport::probe_reachability(
                &mut self.job,
                &self.request,
                &self.stamp,
                &|| account_reachability_policy(live, accounts, auth, &self.stamp),
                &self.cancel,
            )
            .map(|()| Evidence::Observed(ProbeEvidence::TransportReached)),
            stage => {
                let protocol = self.target.protocol();
                transport::execute_service_probe(
                    &mut self.job,
                    &self.request,
                    &self.stamp,
                    live,
                    &self.cancel,
                    accounts,
                    auth,
                    &self.target,
                    |r| validated(stage, protocol, &self.model, r.status, &r.body),
                )
            }
        };
        self.delivery(result)
    }
    fn delivery(self, mut result: Result<Evidence>) -> StageDelivery {
        if result.is_ok() && self.job.state() != State::Completed {
            result = Err(ec::RECORD_STATE_CONFLICT);
        }
        StageDelivery {
            stage: self.stage,
            stamp: self.stamp,
            initial_expiry: self.initial_expiry,
            result,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        network_policy::{
            credentials::Protocol,
            endpoint::NetworkClass,
            grants::{test_request_for, Target},
        },
        p4_ai_registry::{configure_target, AuthKind, EndpointInput, CATALOG_VERSION},
    };
    use std::time::Duration;

    fn fixture() -> (ProbeOwner, PolicySnapshot) {
        let (mut p, mut seed) = test_request_for(Purpose::AiModelTest, 99);
        let t = configure_target(
            CATALOG_VERSION,
            "custom",
            Protocol::ChatCompletions,
            AuthKind::NoKey,
            EndpointInput::Custom {
                origin: "http://127.0.0.1:11434",
                prefix: "/v1",
                class: NetworkClass::LoopbackHttp,
            },
        )
        .unwrap();
        seed.binding.target = Target::Service(t.origin().to_owned());
        p.binding = Some(seed.binding.clone());
        p.confirmed = None;
        (
            ProbeOwner::new(t, "fixture-model", seed.binding).unwrap(),
            p,
        )
    }
    fn prepare(owner: &mut ProbeOwner, p: &mut PolicySnapshot, stage: ProbeStage) -> PreparedStage {
        let pending = owner
            .prepare(stage, p.now, p.now + Duration::from_secs(9))
            .unwrap();
        p.confirmed = Some(pending.stamp().clone());
        pending
    }
    fn run_fixture(r: RunningStage, p: &PolicySnapshot, status: u16, body: &[u8]) -> StageDelivery {
        let mut r = r;
        let a = r
            .job
            .dispatch(p, &r.stamp)
            .unwrap()
            .consume_for(&r.stamp)
            .unwrap();
        r.job.begin_validation(a, p).unwrap();
        let payload = match r.stage {
            ProbeStage::Reachability => Ok(Evidence::Observed(ProbeEvidence::TransportReached)),
            stage => validated(stage, r.target.protocol(), &r.model, status, body),
        };
        let res = r.job.publish(a, payload, p);
        r.delivery(res)
    }
    #[test]
    fn no_implicit_authority_and_no_charged_fallback_from_check_or_listing() {
        let (mut o, mut p) = fixture();
        let a = prepare(&mut o, &mut p, ProbeStage::SyntheticInference);
        assert!(o.start(a, ExplicitProbeAction::CheckModels, &p).is_err());
        let a = prepare(&mut o, &mut p, ProbeStage::SyntheticInference);
        p.confirmed = None;
        assert!(o
            .start(
                a,
                ExplicitProbeAction::ConfirmPotentiallyBillableInference,
                &p
            )
            .is_err());
        assert_eq!(o.statuses(&p).unwrap(), [StageStatus::NotRun; 3]);
    }
    #[test]
    fn stages_independent_no_page_or_unsupported_inference_claim() {
        let (mut o, mut p) = fixture();
        let a = prepare(&mut o, &mut p, ProbeStage::ListModels);
        let r = o.start(a, ExplicitProbeAction::CheckModels, &p).unwrap();
        let d = run_fixture(r, &p, 200, br#"{"object":"list","data":[]}"#);
        o.finish_current(d, &p).unwrap();
        assert!(matches!(
            o.statuses(&p).unwrap(),
            [
                StageStatus::NotRun,
                StageStatus::Passed {
                    evidence: ProbeEvidence::SelectedNotOnPage,
                    ..
                },
                StageStatus::NotRun
            ]
        ));
        let a = prepare(&mut o, &mut p, ProbeStage::ListModels);
        let r = o.start(a, ExplicitProbeAction::CheckModels, &p).unwrap();
        o.finish_current(run_fixture(r, &p, 405, b"provider secret prose"), &p)
            .unwrap();
        assert!(matches!(
            o.statuses(&p).unwrap()[1],
            StageStatus::Unsupported { .. }
        ));
    }
    #[test]
    fn cancellation_and_new_task_or_other_owner_prevent_cross_publication() {
        let (mut o, mut p) = fixture();
        let a = prepare(&mut o, &mut p, ProbeStage::Reachability);
        let r = o.start(a, ExplicitProbeAction::CheckTransport, &p).unwrap();
        let d = run_fixture(r, &p, 0, b"");
        let old_task = d.stamp.task_id;
        o.cancel(old_task).unwrap();
        let a = prepare(&mut o, &mut p, ProbeStage::Reachability);
        let r = o.start(a, ExplicitProbeAction::CheckTransport, &p).unwrap();
        assert_eq!(o.cancel(old_task), Err(ec::AI_AUTHORIZATION_CHANGED));
        assert_eq!(o.finish_current(d, &p), Err(ec::AI_AUTHORIZATION_CHANGED));
        let (mut other, _) = fixture();
        let d = run_fixture(r, &p, 0, b"");
        assert_eq!(
            other.finish_current(d, &p),
            Err(ec::AI_AUTHORIZATION_CHANGED)
        );
        assert!(matches!(
            o.statuses(&p).unwrap()[0],
            StageStatus::Running { .. }
        ));
    }
    #[test]
    fn final_native_check_rejects_revoked_or_expired_results_and_hides_old_rows() {
        let (mut o, mut p) = fixture();
        let a = prepare(&mut o, &mut p, ProbeStage::ListModels);
        let r = o.start(a, ExplicitProbeAction::CheckModels, &p).unwrap();
        let d = run_fixture(r, &p, 401, b"<secret text>");
        p.set_paused(true).unwrap();
        assert!(o.finish_current(d, &p).is_err());
        assert!(o.statuses(&p).is_err());
        o.invalidate();
        p.set_paused(false).unwrap();
        assert!(o
            .prepare(
                ProbeStage::ListModels,
                p.now,
                p.now + Duration::from_secs(2)
            )
            .is_err());
    }
    fn configure_fixture_socket(s: &std::net::TcpStream) -> std::io::Result<()> {
        // Winsock accept may inherit listener nonblocking; the test server uses
        // bounded blocking reads, independent of the native client poller.
        s.set_nonblocking(false)?;
        s.set_read_timeout(Some(Duration::from_secs(3)))?;
        s.set_write_timeout(Some(Duration::from_secs(3)))
    }

    #[test]
    fn synthetic_fixture_accept_resets_inherited_nonblocking_before_split_body() {
        use std::{io::{Read, Write}, net::{TcpListener, TcpStream}, thread};
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (mut server, _) = listener.accept().unwrap();
        // Force Winsock-style inheritance on every host. Body is deliberately delayed.
        server.set_nonblocking(true).unwrap();
        configure_fixture_socket(&server).unwrap();
        let writer = thread::spawn(move || {
            thread::sleep(Duration::from_millis(80));
            client.write_all(b"BODY").unwrap();
        });
        let mut buf = [0; 4];
        let result = server.read_exact(&mut buf);
        writer.join().unwrap();
        result.unwrap();
        assert_eq!(&buf, b"BODY");
    }
    #[test]
    fn actual_native_owner_separates_handshake_list_and_confirmed_inference_and_rejects_post_io_logout(
    ) -> Result<()> {
        use std::{
            fs,
            io::{BufRead, BufReader, Read, Write},
            net::TcpListener,
            path::PathBuf,
            thread,
        };
        struct Temp(PathBuf);
        impl Drop for Temp {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        let tmp = Temp(std::env::temp_dir().join(format!("hd-p4-probe-owner-{}", crate::id()?)));
        let mut accounts = Accounts::new(tmp.0.clone())?;
        let family =
            accounts.authenticate("Synthetic probe owner", "Synthetic-only owner pass!", true)?;
        let auth = accounts.capture_account(&family.token)?;
        let installation =
            crate::network_policy::installation::initialize(accounts.network_root())?;
        let (actor, end) = accounts.network_account_binding(&auth, 7)?;
        let accounts = Mutex::new(accounts);
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let target = configure_target(
            CATALOG_VERSION,
            "custom",
            Protocol::ChatCompletions,
            AuthKind::NoKey,
            EndpointInput::Custom {
                origin: &origin,
                prefix: "/v1",
                class: NetworkClass::LoopbackHttp,
            },
        )?;
        let (mut p, seed) = test_request_for(Purpose::AiModelTest, 99);
        let binding = Binding {
            actor,
            installation,
            target: Target::Service(origin),
            ..seed.binding
        };
        p.binding = Some(binding.clone());
        p.authority_expires_at = Some(end);
        let mut owner = ProbeOwner::new(target, "fixture-model", binding)?;
        // Real loopback only. Bounded listener so a denied request doesn't hang CI.
        listener.set_nonblocking(true).unwrap();
        let server = thread::spawn(move || {
            for i in 0..4 {
                let until = Instant::now() + Duration::from_secs(10);
                let mut s = loop {
                    match listener.accept() {
                        Ok((s, _)) => break s,
                        Err(e)
                            if e.kind() == std::io::ErrorKind::WouldBlock
                                && Instant::now() < until =>
                        {
                            thread::sleep(Duration::from_millis(3))
                        }
                        Err(e) => panic!("synthetic fixture accept failed: {e}"),
                    }
                };
                configure_fixture_socket(&s).unwrap();
                let mut r = BufReader::new(&s);
                if matches!(i, 0 | 3) {
                    assert_eq!(
                        r.read(&mut [0u8; 1]).unwrap(),
                        0,
                        "transport checks must send zero HTTP bytes"
                    );
                    continue;
                }
                let mut line = String::new();
                r.read_line(&mut line).unwrap();
                let mut hdr = String::new();
                let mut len = 0;
                loop {
                    hdr.clear();
                    assert!(r.read_line(&mut hdr).unwrap() > 0);
                    if hdr == "\r\n" {
                        break;
                    }
                    assert!(
                        !hdr.to_ascii_lowercase().starts_with("authorization:")
                            && !hdr.to_ascii_lowercase().starts_with("x-api-key:")
                    );
                    if let Some(v) = hdr.strip_prefix("Content-Length: ") {
                        len = v.trim().parse::<usize>().unwrap();
                    }
                }
                let (status, body) = if i == 1 {
                    assert_eq!(line, "GET /v1/models HTTP/1.1\r\n");
                    assert_eq!(len, 0);
                    (
                        "401 Unauthorized",
                        r#"{"error":{"message":"SYNTHETIC_PRIVATE_PROSE"}}"#,
                    )
                } else {
                    assert_eq!(line, "POST /v1/chat/completions HTTP/1.1\r\n");
                    let mut buf = vec![0u8; len];
                    r.read_exact(&mut buf).unwrap();
                    assert_eq!(
                        serde_json::from_slice::<serde_json::Value>(&buf).unwrap(),
                        serde_json::json!({"model":"fixture-model","max_tokens":8,"messages":[{"role":"user","content":"Reply only TEST_OK."}]})
                    );
                    (
                        "200 OK",
                        r#"{"object":"chat.completion","model":"fixture-model","choices":[{"index":0,"finish_reason":"stop","message":{"role":"assistant","content":"TEST_OK"}}]}"#,
                    )
                };
                write!(s,"HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
            }
        });
        for action in [
            ExplicitProbeAction::CheckTransport,
            ExplicitProbeAction::CheckModels,
            ExplicitProbeAction::ConfirmPotentiallyBillableInference,
        ] {
            p.now = Instant::now();
            let ready = prepare(&mut owner, &mut p, action.stage());
            let run = owner.start(ready, action, &p)?;
            let delivered = run.run(&|| Ok(p.clone()), &accounts, &auth);
            owner.finish(delivered, &p, &mut accounts.lock().unwrap(), &auth)?;
        }
        let states = owner.statuses(&p)?;
        assert!(matches!(
            states,
            [
                StageStatus::Passed {
                    evidence: ProbeEvidence::TransportReached,
                    ..
                },
                StageStatus::Failed {
                    code: ec::AI_AUTHENTICATION_FAILED,
                    ..
                },
                StageStatus::Passed {
                    evidence: ProbeEvidence::ExactSyntheticReply,
                    ..
                }
            ]
        ));
        assert!(!format!("{states:?}").contains("SYNTHETIC_PRIVATE_PROSE"));
        p.now = Instant::now();
        let ready = prepare(&mut owner, &mut p, ProbeStage::Reachability);
        let delivered = owner
            .start(ready, ExplicitProbeAction::CheckTransport, &p)?
            .run(&|| Ok(p.clone()), &accounts, &auth);
        let mut guard = accounts.lock().unwrap();
        guard.logout();
        // Auth changed after successful network result; even the stale policy+ticket cannot publish.
        assert_eq!(
            owner.finish(delivered, &p, &mut guard, &auth),
            Err(ec::AI_AUTHORIZATION_CHANGED)
        );
        assert!(owner.statuses(&p).is_err());
        server.join().unwrap();
        Ok(())
    }
    #[test]
    fn no_list_adapter_is_not_a_source_of_network_failures_or_inference_authority() {
        let (_, mut seed) = test_request_for(Purpose::AiModelTest, 100);
        let target = configure_target(
            CATALOG_VERSION,
            "kimi",
            Protocol::ChatCompletions,
            AuthKind::Bearer,
            EndpointInput::Preset,
        )
        .unwrap();
        seed.binding.target = Target::Service(target.origin().into());
        let mut owner = ProbeOwner::new(target, "manually-selected", seed.binding.clone()).unwrap();
        assert_eq!(owner.states[1], StageStatus::UnavailableForProfile);
        let now = Instant::now();
        assert!(owner
            .prepare(ProbeStage::ListModels, now, now + Duration::from_secs(3))
            .is_err());
        assert!(owner.active.is_none());
        assert!(owner
            .prepare(
                ProbeStage::SyntheticInference,
                now,
                now + Duration::from_secs(3)
            )
            .is_ok());
    }
}
