//! Candidate only: a bounded, in-memory coordinator for precisely one visible profile.
//! Capture/validate native SQLCipher, device, installation and account state; no caller-supplied
//! policy grants, recipient, prompt, arbitrary request bytes or key. Never lock across I/O.
use crate::{
    accounts::AccountNetworkAuthority,
    error_codes as ec,
    network_policy::{
        endpoint::{FrozenRequest, NetworkClass, ProbeProtocol, ProbeStage},
        grants::{Binding, PauseGate, PolicySnapshot, Purpose, RequestStamp, Target},
    },
    p4_ai_execution::{ExplicitProbeAction, PreparedStage, ProbeEvidence, ProbeOwner, StageStatus},
    p4_ai_registry::AuthKind,
    p4_service_settings::ProbeProfile,
    Accounts, Result,
};
use serde::{Deserialize, Serialize};
use std::{
    sync::{Mutex, MutexGuard},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum P4ProbeStage {
    Reachability,
    ListModels,
    SyntheticInference,
}
const STAGES: [P4ProbeStage; 3] = [
    P4ProbeStage::Reachability,
    P4ProbeStage::ListModels,
    P4ProbeStage::SyntheticInference,
];
impl From<P4ProbeStage> for ProbeStage {
    fn from(s: P4ProbeStage) -> Self {
        match s {
            P4ProbeStage::Reachability => Self::Reachability,
            P4ProbeStage::ListModels => Self::ListModels,
            P4ProbeStage::SyntheticInference => Self::SyntheticInference,
        }
    }
}
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum P4ProbeAction {
    CheckTransport,
    CheckModels,
    ConfirmPotentiallyBillableInference,
}
impl From<P4ProbeAction> for ExplicitProbeAction {
    fn from(s: P4ProbeAction) -> Self {
        match s {
            P4ProbeAction::CheckTransport => Self::CheckTransport,
            P4ProbeAction::CheckModels => Self::CheckModels,
            P4ProbeAction::ConfirmPotentiallyBillableInference => {
                Self::ConfirmPotentiallyBillableInference
            }
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct P4ProbePreview {
    task_id: String,
    stage: P4ProbeStage,
    profile_id: String,
    profile_revision: u64,
    model_id: String,
    origin: String,
    path_prefix: String,
    uses_key: bool,
    may_charge: bool,
}
#[derive(Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct P4ProbeStatus {
    profile_id: String,
    profile_revision: u64,
    stages: [StageView; 3],
}
#[derive(Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct StageView {
    stage: P4ProbeStage,
    state: ViewState,
    task_id: Option<String>,
    elapsed_ms: Option<u64>,
    evidence: Option<ViewEvidence>,
    code: Option<&'static str>,
    trace_id: Option<String>,
    safe_action_key: Option<&'static str>,
    requested_model: String,
    actual_model_if_verified: Option<String>,
}
#[derive(Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
enum ViewState {
    NotRun,
    Unavailable,
    Running,
    Passed,
    Failed,
    Unsupported,
    Cancelled,
}
#[derive(Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
enum ViewEvidence {
    TransportReached,
    SelectedOnPage,
    SelectedNotOnPage,
    ExactSyntheticReply,
}

fn task_text(task: u128) -> String {
    format!("{task:032x}")
}
fn parse_task(id: &str) -> Result<u128> {
    if !crate::is_id(id) || id.bytes().any(|b| b.is_ascii_uppercase()) {
        return Err(ec::INPUT_INVALID);
    }
    u128::from_str_radix(id, 16)
        .ok()
        .filter(|v| *v != 0)
        .ok_or(ec::INPUT_INVALID)
}
fn lock<T>(m: &Mutex<T>) -> Result<MutexGuard<'_, T>> {
    m.lock().map_err(|_| ec::INTERNAL_UNAVAILABLE)
}

#[derive(PartialEq, Eq)]
struct Identity {
    binding: Binding,
    // For NoKey, even after explicit revoke, outgoing binding.secret_revision must be zero.
    // Compare the actual tombstone revision and flags independently.
    slot_revision: u64,
    has_key: bool,
    cleanup_pending: bool,
    needs_revoke: bool,
    model: String,
    // Match the complete recipient even if persistence is inconsistent with a revision.
    preset: &'static str,
    catalog: u32,
    prefix: String,
    protocol: ProbeProtocol,
    auth_kind: AuthKind,
    class: NetworkClass,
}
fn identity(
    a: &mut Accounts,
    auth: &AccountNetworkAuthority,
    p: &ProbeProfile,
) -> Result<(Identity, Instant)> {
    let (actor, deadline) = a.network_account_binding(auth, p.revision)?;
    Ok((
        Identity {
            binding: Binding {
                purpose: Purpose::AiModelTest,
                actor,
                installation: p.installation.ok_or(ec::AI_AUTHORIZATION_CHANGED)?,
                device_epoch: p.device_revision,
                service: p.service,
                endpoint_revision: p.endpoint_revision,
                secret_revision: if p.target.auth_kind() == AuthKind::NoKey {
                    0
                } else {
                    p.key.revision
                },
                // No persistent or broad consent. Each memory-only one-shot is distinguished by
                // its independent task, stage and digest; revocation drops that confirmation.
                consent_revision: 1,
                target: Target::Service(p.target.origin().to_owned()),
            },
            slot_revision: p.key.revision,
            has_key: p.key.has_key,
            cleanup_pending: p.key.cleanup_pending,
            needs_revoke: p.needs_revoke,
            model: p.model.clone(),
            preset: p.target.preset().id,
            catalog: p.target.catalog_version(),
            prefix: p.target.path_prefix().into(),
            protocol: p.target.protocol(),
            auth_kind: p.target.auth_kind(),
            class: p.target.network_class(),
        },
        deadline,
    ))
}
fn snapshot(id: &Identity, deadline: Instant, confirmed: Option<&RequestStamp>) -> PolicySnapshot {
    PolicySnapshot {
        now: Instant::now(),
        pause: PauseGate::from_native_revision(false, id.binding.device_epoch),
        enabled: true,
        binding: Some(id.binding.clone()),
        confirmed: confirmed.cloned(),
        authority_expires_at: Some(deadline),
        os_location_allowed: false,
    }
}

struct Active {
    id: String,
    revision: u64,
    identity: Identity,
    lease_deadline: Instant,
    latest_task: u128,
    owner: ProbeOwner,
    prepared: Option<PreparedStage>,
    confirmed: Option<RequestStamp>,
    traces: [Option<(u128, String)>; 3],
}
impl Active {
    fn task(&self) -> Option<u128> {
        self.confirmed
            .as_ref()
            .or_else(|| self.prepared.as_ref().map(|p| p.stamp()))
            .map(|s| s.task_id)
    }
    fn expire(&mut self) -> Result<()> {
        let now = Instant::now();
        if let Some(stamp) = self.confirmed.as_ref().filter(|s| now >= s.expires_at) {
            let task = stamp.task_id;
            self.owner.timeout_running(task, now)?;
            self.confirmed = None;
            self.log_failure_once(task)?;
        } else if let Some(stamp) = self
            .prepared
            .as_ref()
            .map(|s| s.stamp())
            .filter(|s| now >= s.expires_at)
        {
            // Never dispatched: there is no provider result, elapsed attempt or failure to invent.
            self.owner.cancel(stamp.task_id)?;
            self.prepared = None;
        }
        Ok(())
    }
    fn log_failure_once(&mut self, task: u128) -> Result<()> {
        let states = self
            .owner
            .statuses(&snapshot(&self.identity, self.lease_deadline, None))?;
        for (i, st) in states.iter().enumerate() {
            if let StageStatus::Failed { task: t, code, .. } = st {
                if *t == task && !self.traces[i].as_ref().is_some_and(|(t, _)| *t == task) {
                    let err =
                        crate::command_result::<()>("p4_probe_start", Err(*code)).unwrap_err();
                    self.traces[i] = Some((task, err.trace_id));
                }
            }
        }
        Ok(())
    }
    fn rows(&self, deadline: Instant) -> Result<P4ProbeStatus> {
        let states = self.owner.statuses(&snapshot(
            &self.identity,
            deadline.min(self.lease_deadline),
            None,
        ))?;
        Ok(to_view(
            &self.id,
            self.revision,
            &self.identity.model,
            states,
            &self.traces,
        ))
    }
}
fn to_view(
    id: &str,
    rev: u64,
    model: &str,
    states: [StageStatus; 3],
    traces: &[Option<(u128, String)>; 3],
) -> P4ProbeStatus {
    let stages = std::array::from_fn(|i| {
        let (state, task, elapsed, evidence, code) = match states[i] {
            StageStatus::NotRun => (ViewState::NotRun, None, None, None, None),
            StageStatus::UnavailableForProfile => (ViewState::Unavailable, None, None, None, None),
            StageStatus::Running { task } => (ViewState::Running, Some(task), None, None, None),
            StageStatus::Passed {
                task,
                elapsed_ms,
                evidence,
            } => (
                ViewState::Passed,
                Some(task),
                Some(elapsed_ms),
                Some(match evidence {
                    ProbeEvidence::TransportReached => ViewEvidence::TransportReached,
                    ProbeEvidence::SelectedOnPage => ViewEvidence::SelectedOnPage,
                    ProbeEvidence::SelectedNotOnPage => ViewEvidence::SelectedNotOnPage,
                    ProbeEvidence::ExactSyntheticReply => ViewEvidence::ExactSyntheticReply,
                }),
                None,
            ),
            StageStatus::Failed {
                task,
                elapsed_ms,
                code,
            } => (
                ViewState::Failed,
                Some(task),
                Some(elapsed_ms),
                None,
                Some(code),
            ),
            StageStatus::Unsupported { task, elapsed_ms } => (
                ViewState::Unsupported,
                Some(task),
                Some(elapsed_ms),
                None,
                None,
            ),
            StageStatus::Cancelled { task, elapsed_ms } => (
                ViewState::Cancelled,
                Some(task),
                Some(elapsed_ms),
                None,
                None,
            ),
        };
        let verified = matches!(evidence, Some(ViewEvidence::ExactSyntheticReply));
        StageView {
            stage: STAGES[i],
            state,
            task_id: task.map(task_text),
            elapsed_ms: elapsed,
            evidence,
            code,
            trace_id: traces[i]
                .as_ref()
                .filter(|(t, _)| Some(*t) == task && code.is_some())
                .map(|(_, s)| s.clone()),
            safe_action_key: code,
            requested_model: model.into(),
            actual_model_if_verified: verified.then(|| model.to_owned()),
        }
    });
    P4ProbeStatus {
        profile_id: id.into(),
        profile_revision: rev,
        stages,
    }
}
/// Single application-owned, initially empty, nonpersistent; Accounts -> runtime is the *only*
/// nested lock order. Caller must never hold Accounts when invoking these methods.
#[derive(Default)]
pub struct P4ProbeRuntime(Mutex<Option<Active>>);
impl P4ProbeRuntime {
    /// The analysis coordinator already holds Accounts. The only nested lock
    /// order is Accounts -> probe owner; this reads no Key and never dials.
    /// A transport handshake or model list is not evidence of exact inference.
    pub(crate) fn require_verified_analysis_model(
        &self,
        a: &mut Accounts,
        auth: &AccountNetworkAuthority,
        id: &str,
        expected_revision: u64,
    ) -> Result<u128> {
        let p = a.saved_probe_profile(auth, id, expected_revision)?;
        if p.paused || p.needs_revoke || p.key.cleanup_pending
            || (p.target.auth_kind() != AuthKind::NoKey && !p.key.has_key) {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        let (key, deadline) = identity(a, auth, &p)?;
        let mut current = lock(&self.0)?;
        let active = current.as_mut().filter(|s| s.identity == key
            && Instant::now() < s.lease_deadline).ok_or(ec::AI_PERMISSION_DENIED)?;
        active.expire()?;
        if active.task().is_some() {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        let states = active.owner.statuses(&snapshot(&active.identity, deadline, None))?;
        match states[2] {
            StageStatus::Passed { task, evidence: ProbeEvidence::ExactSyntheticReply, .. } => {
                a.revalidate_account(auth)?;
                Ok(task)
            }
            _ => Err(ec::AI_PERMISSION_DENIED),
        }
    }
    pub fn status(
        &self,
        accounts: &Mutex<Accounts>,
        token: &str,
        id: &str,
        expected_revision: u64,
    ) -> Result<P4ProbeStatus> {
        let mut a = lock(accounts)?;
        let auth = a.capture_account(token)?;
        let p = a.saved_probe_profile(&auth, id, expected_revision)?;
        if p.paused {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        // Not even an installation marker is created by polling or opening settings.
        let mut current = lock(&self.0)?;
        if current
            .as_ref()
            .is_some_and(|s| Instant::now() >= s.lease_deadline)
        {
            *current = None;
        }
        if p.installation.is_some() {
            let (key, deadline) = identity(&mut a, &auth, &p)?;
            if let Some(s) = current.as_mut().filter(|s| s.identity == key) {
                s.expire()?;
                return s.rows(deadline);
            }
        }
        let list = if FrozenRequest::supports_model_list(&p.target) {
            StageStatus::NotRun
        } else {
            StageStatus::UnavailableForProfile
        };
        Ok(to_view(
            id,
            p.revision,
            &p.model,
            [StageStatus::NotRun, list, StageStatus::NotRun],
            &[None, None, None],
        ))
    }
    pub fn prepare(
        &self,
        accounts: &Mutex<Accounts>,
        token: &str,
        id: &str,
        expected_revision: u64,
        stage: P4ProbeStage,
    ) -> Result<P4ProbePreview> {
        self.prepare_with_budget(
            accounts,
            token,
            id,
            expected_revision,
            stage,
            Duration::from_secs(120),
        )
    }
    fn prepare_with_budget(
        &self,
        accounts: &Mutex<Accounts>,
        token: &str,
        id: &str,
        expected_revision: u64,
        stage: P4ProbeStage,
        budget: Duration,
    ) -> Result<P4ProbePreview> {
        let mut a = lock(accounts)?;
        let auth = a.capture_account(token)?;
        let mut p = a.saved_probe_profile(&auth, id, expected_revision)?;
        Self::can_prepare(&p, stage)?;
        if p.installation.is_none() {
            // Explicit test setup only. install_scope rejects missing identity over existing
            // credential metadata; passive reads and any dispatch never repair/create an ID.
            a.with_credential_scope(&auth, p.service, true, |_, scope, _| {
                scope.map(|_| ()).ok_or(ec::AI_AUTHORIZATION_CHANGED)
            })?;
            p = a.saved_probe_profile(&auth, id, expected_revision)?;
            Self::can_prepare(&p, stage)?;
        }
        let (key, deadline) = identity(&mut a, &auth, &p)?;
        let preview = (
            p.model.clone(),
            p.target.origin().to_owned(),
            p.target.path_prefix().to_owned(),
            stage != P4ProbeStage::Reachability && p.target.auth_kind() != AuthKind::NoKey,
        );
        let mut c = lock(&self.0)?;
        if !c
            .as_ref()
            .is_some_and(|s| s.identity == key && Instant::now() < s.lease_deadline)
        {
            *c = Some(Active {
                id: id.into(),
                revision: p.revision,
                owner: ProbeOwner::new(p.target, &p.model, key.binding.clone())?,
                identity: key,
                lease_deadline: deadline,
                latest_task: 0,
                prepared: None,
                confirmed: None,
                traces: [None, None, None],
            });
        }
        let s = c.as_mut().ok_or(ec::INTERNAL_UNAVAILABLE)?;
        s.expire()?;
        let now = Instant::now();
        let ready = s.owner.prepare(
            stage.into(),
            now,
            (now + budget).min(deadline).min(s.lease_deadline),
        )?;
        s.latest_task = ready.stamp().task_id;
        let task_id = task_text(s.latest_task);
        s.prepared = Some(ready);
        Ok(P4ProbePreview {
            task_id,
            stage,
            profile_id: id.into(),
            profile_revision: p.revision,
            model_id: preview.0,
            origin: preview.1,
            path_prefix: preview.2,
            uses_key: preview.3,
            may_charge: stage == P4ProbeStage::SyntheticInference,
        })
    }
    fn can_prepare(p: &ProbeProfile, stage: P4ProbeStage) -> Result<()> {
        if p.paused {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        if stage == P4ProbeStage::ListModels && !FrozenRequest::supports_model_list(&p.target) {
            return Err(ec::AI_INVALID_PARAMETERS);
        }
        if stage != P4ProbeStage::Reachability && (p.needs_revoke || p.key.cleanup_pending) {
            return Err(ec::OPERATION_CONFLICT);
        }
        if stage != P4ProbeStage::Reachability
            && p.target.auth_kind() != AuthKind::NoKey
            && !p.key.has_key
        {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        Ok(())
    }
    fn fresh(a: &mut Accounts, auth: &AccountNetworkAuthority, s: &Active) -> Result<Instant> {
        let p = a
            .saved_probe_profile(auth, &s.id, s.revision)
            .map_err(|_| ec::AI_AUTHORIZATION_CHANGED)?;
        if p.paused {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        let (key, limit) = identity(a, auth, &p).map_err(|_| ec::AI_AUTHORIZATION_CHANGED)?;
        if key != s.identity || Instant::now() >= s.lease_deadline {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        Ok(limit.min(s.lease_deadline))
    }
    pub fn start(
        &self,
        accounts: &Mutex<Accounts>,
        token: &str,
        task_id: &str,
        action: P4ProbeAction,
        guard: &dyn Fn() -> Result<()>,
    ) -> Result<P4ProbeStatus> {
        let task = parse_task(task_id)?;
        guard()?;
        let (auth, running) = {
            let mut a = lock(accounts)?;
            let auth = a.capture_account(token)?;
            let mut c = lock(&self.0)?;
            let s = c
                .as_mut()
                .filter(|s| {
                    s.prepared
                        .as_ref()
                        .is_some_and(|p| p.stamp().task_id == task)
                })
                .ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
            let limit = Self::fresh(&mut a, &auth, s)?;
            let ready = s.prepared.take().ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
            let stamp = ready.stamp().clone();
            let run = s.owner.start(
                ready,
                action.into(),
                &snapshot(&s.identity, limit, Some(&stamp)),
            )?;
            s.confirmed = Some(stamp);
            (auth, run)
        };
        let live = || {
            guard()?;
            let mut a = lock(accounts)?;
            let c = lock(&self.0)?;
            let s = c
                .as_ref()
                .filter(|s| s.confirmed.as_ref().is_some_and(|v| v.task_id == task))
                .ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
            let limit = Self::fresh(&mut a, &auth, s)?;
            guard()?;
            Ok(snapshot(&s.identity, limit, s.confirmed.as_ref()))
        };
        let delivery = running.run(&live, accounts, &auth);
        let mut a = lock(accounts)?;
        let mut c = lock(&self.0)?;
        let s = c
            .as_mut()
            .filter(|s| s.latest_task == task)
            .ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
        let finish = (|| {
            guard()?;
            let limit = Self::fresh(&mut a, &auth, s)?;
            s.expire()?;
            if s.confirmed.as_ref().is_some_and(|v| v.task_id == task) {
                let policy = snapshot(&s.identity, limit, s.confirmed.as_ref());
                s.owner.finish(delivery, &policy, &mut a, &auth)?;
                s.confirmed = None;
            } else {
                // Already terminated locally while the worker was in I/O; never accept its bytes.
                let st = s.owner.statuses(&snapshot(&s.identity, limit, None))?;
                if !st.iter().any(|v| matches!(v,StageStatus::Failed{task:t, code:ec::AI_TIMEOUT,..}|StageStatus::Cancelled{task:t,..} if *t==task)) {
                    return Err(ec::AI_AUTHORIZATION_CHANGED);
                }
            }
            guard()?;
            let end = Self::fresh(&mut a, &auth, s)?;
            s.log_failure_once(task)?;
            let rows = s.rows(end)?;
            guard()?;
            Ok(rows)
        })();
        if finish.is_err() {
            *c = None;
        }
        finish
    }
    /// Last synchronous gate after the IPC worker join, never substitute a new profile's view.
    pub fn validate_delivery(
        &self,
        accounts: &Mutex<Accounts>,
        token: &str,
        task_id: &str,
        delivered: &P4ProbeStatus,
    ) -> Result<()> {
        let task = parse_task(task_id)?;
        let mut a = lock(accounts)?;
        let auth = a.capture_account(token)?;
        let c = lock(&self.0)?;
        let s = c
            .as_ref()
            .filter(|s| s.latest_task == task)
            .ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
        let deadline = Self::fresh(&mut a, &auth, s)?;
        let current = s.rows(deadline)?;
        let committed = current.stages.iter().any(|row| {
            row.task_id.as_deref() == Some(task_id)
                && matches!(
                    row.state,
                    ViewState::Passed
                        | ViewState::Failed
                        | ViewState::Unsupported
                        | ViewState::Cancelled
                )
        });
        if !committed || current != *delivered {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        Ok(())
    }
    /// Cancellation disallows other sessions but remains possible after pause/revision change.
    pub fn cancel(&self, accounts: &Mutex<Accounts>, token: &str, task_id: &str) -> Result<()> {
        let task = parse_task(task_id)?;
        let mut a = lock(accounts)?;
        let auth = a.capture_account(token)?;
        let mut c = lock(&self.0)?;
        let s = c
            .as_mut()
            .filter(|s| s.task() == Some(task))
            .ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
        if a.network_account_binding(&auth, s.revision)?.0 != s.identity.binding.actor {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        s.owner.cancel(task)?;
        s.prepared = None;
        s.confirmed = None;
        Ok(())
    }
}
#[cfg(test)]
mod tests;
