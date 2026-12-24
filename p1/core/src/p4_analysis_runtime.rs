//! E3b-2. Single selected-report analysis, separately authorized from E3b-1's offline preview.
//! A saved profile and a successful synthetic inference are prerequisites, never consent to send.
use crate::{
    accounts::AccountNetworkAuthority,
    error_codes as ec,
    network_policy::{
        endpoint::{FrozenRequest, NetworkClass},
        grants::{self, Binding, PauseGate, PolicySnapshot, Purpose, RequestStamp, Target},
        jobs::{Job, JobIssuer, State},
        transport::{self, CancelHandle},
    },
    p4_ai_registry::{AuthKind, Route, ServiceTarget},
    p4_analysis_output::{ClinicianQuestion, Limitation, ValidatedAnalysis},
    p4_analysis_preview::AnalysisReferenceStamp,
    p4_evidence::{
        EvidenceFact, EvidenceOmission, EvidenceOrigin, EvidenceSelection, FactBundleV1,
    },
    p4_runtime::P4ProbeRuntime,
    p4_service_settings::ProbeProfile,
    Accounts, MemberAuthority, Result,
};
use serde::{Deserialize, Serialize};
use std::{
    sync::{Arc, Mutex, MutexGuard},
    time::{Duration, Instant},
};
const CHANGED: &str = ec::AI_AUTHORIZATION_CHANGED;
const TTL: Duration = Duration::from_secs(120);
fn lock<T>(m: &Mutex<T>) -> Result<MutexGuard<'_, T>> {
    m.lock().map_err(|_| ec::INTERNAL_UNAVAILABLE)
}
fn check_reference(
    read: &dyn Fn() -> Result<AnalysisReferenceStamp>,
) -> Result<AnalysisReferenceStamp> {
    let stamp = read()?;
    if stamp.version == 0 {
        Err(ec::REFERENCE_UPDATE_STALE)
    } else {
        Ok(stamp)
    }
}
fn id(n: u128) -> String {
    format!("{n:032x}")
}
fn digest_text(d: &[u8; 32]) -> String {
    d.iter().map(|v| format!("{v:02x}")).collect()
}
fn disclosure(p: &ServiceTarget) -> Result<&'static str> {
    match (p.preset().route, p.network_class()) {
        (Route::NamedService, NetworkClass::PublicHttps) => Ok("namedService"),
        (
            Route::LoopbackMayForward | Route::UnknownUpstream,
            NetworkClass::LoopbackHttp | NetworkClass::LoopbackHttps,
        ) => Ok("loopbackMayForward"),
        _ => Err(ec::AI_PERMISSION_DENIED),
    }
}
fn profile_ready(p: &ProbeProfile) -> Result<()> {
    if p.paused || (p.target.auth_kind() != AuthKind::NoKey && !p.key.has_key) {
        return Err(ec::AI_PERMISSION_DENIED);
    }
    if p.needs_revoke || p.key.cleanup_pending || p.installation.is_none() {
        return Err(CHANGED);
    }
    disclosure(&p.target).map(|_| ())
}
fn bind(a: &mut Accounts, m: &MemberAuthority, p: &ProbeProfile) -> Result<(Binding, Instant)> {
    profile_ready(p)?;
    let (actor, deadline) = a.network_member_binding(m, p.revision)?;
    Ok((
        Binding {
            purpose: Purpose::AiAnalysis,
            actor,
            installation: p.installation.ok_or(CHANGED)?,
            device_epoch: p.device_revision,
            service: p.service,
            endpoint_revision: p.endpoint_revision,
            secret_revision: if p.target.auth_kind() == AuthKind::NoKey {
                0
            } else {
                p.key.revision
            },
            consent_revision: 1,
            target: Target::Service(p.target.origin().to_owned()),
        },
        deadline,
    ))
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct P4AnalysisSendPreview {
    task_id: String,
    digest: String,
    recipient: String,
    method: &'static str,
    model_id: String,
    route_disclosure: &'static str,
    reference_version: u32,
    expires_in_seconds: u64,
    payload_json: String,
    origins: Vec<EvidenceOrigin>,
    omitted: Vec<EvidenceOmission>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct P4AnalysisSendConsent {
    send_sensitive_data: bool,
    accept_possible_charge: bool,
    acknowledge_forwarding: bool,
}
pub(crate) mod archive;
#[derive(Clone,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
pub struct AnalysisPair {
    from: EvidenceFact,
    to: EvidenceFact,
}
#[derive(Clone,Deserialize,Serialize)]
#[serde(rename_all = "camelCase",deny_unknown_fields)]
pub struct P4AnalysisResult {
    task_id: String,
    #[serde(skip)]
    receipt: String,
    observations: Vec<EvidenceFact>,
    comparisons: Vec<AnalysisPair>,
    limitations: Vec<String>,
    clinician_questions: Vec<String>,
}
impl P4AnalysisResult {
    fn from_validated(task: u128, validated: ValidatedAnalysis<'_>) -> Result<Self> {
        let facts = validated.observations;
        let find = |key: &str| {
            facts
                .iter()
                .copied()
                .find(|f| f.evidence_id == key)
                .cloned()
                .ok_or(ec::AI_EVIDENCE_REJECTED)
        };
        let comparisons = validated
            .comparisons
            .into_iter()
            .map(|p| {
                Ok(AnalysisPair {
                    from: find(&p.from_evidence_id)?,
                    to: find(&p.to_evidence_id)?,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Self {
            task_id: id(task),
            receipt: crate::id()?,
            observations: facts.into_iter().cloned().collect(),
            comparisons,
            limitations: validated
                .limitations
                .into_iter()
                .map(|v| match v {
                    Limitation::SelectedRecordsOnly => "selectedRecordsOnly",
                    Limitation::NotDiagnostic => "notDiagnostic",
                }).map(String::from)
                .collect(),
            clinician_questions: validated
                .clinician_questions
                .into_iter()
                .map(|v| match v {
                    ClinicianQuestion::MeasurementConditions => "measurementConditions",
                    ClinicianQuestion::ReferenceApplicability => "referenceApplicability",
                }).map(String::from)
                .collect(),
        })
    }
}
// Immutable registered receipt with the actual member authority and selected rows, not caller claims.
struct Context {
    origins: Vec<EvidenceOrigin>,
    auth: AccountNetworkAuthority,
    member: MemberAuthority,
    service_id: String,
    revision: u64,
    model: String,
    target: ServiceTarget,
    key_revision: u64,
    has_key: bool,
    probe_task: u128,
    selection: EvidenceSelection,
    evidence: [u8; 32],
    reference: AnalysisReferenceStamp,
    stamp: RequestStamp,
}
struct Work {
    job: Job,
    request: FrozenRequest,
    facts: FactBundleV1,
}
enum Stage {
    Pending(Box<Work>),
    Running,
    Delivered(String),
}
struct Slot {
    ctx: Arc<Context>,
    cancel: CancelHandle,
    stage: Stage,
}
impl Drop for Slot {
    fn drop(&mut self) {
        self.cancel.cancel()
    }
}
#[derive(Default)]
struct Inner {
    pending: Option<(Arc<Context>,P4AnalysisResult)>,
    permit: Option<archive::Permit>,
    generation: u64,
    active: Option<Slot>,
}
/// Retain one validated result only until save, replacement, expiry or invalidation.
#[derive(Default)]
pub struct P4AnalysisRuntime(Mutex<Inner>);
impl P4AnalysisRuntime {
    pub fn invalidate(&self) -> Result<()> {
        let mut s = lock(&self.0)?;
        s.active = None;
        s.pending=None; s.permit=None;
        s.generation = s.generation.saturating_add(1);
        if s.generation == u64::MAX {
            Err(ec::INTERNAL_UNAVAILABLE)
        } else {
            Ok(())
        }
    }
    pub fn prune_expired(&self) -> Result<()> {
        let mut s = lock(&self.0)?;
        if s.permit.as_ref().is_some_and(|p|Instant::now()>=p.expires){s.permit=None;}
        s.pending=s.pending.take().filter(|(c,_)| Instant::now()<c.stamp.expires_at);
        if s.active
            .as_ref()
            .is_some_and(|p| Instant::now() >= p.ctx.stamp.expires_at)
        {
            s.active = None
        }
        Ok(())
    }
    fn active(&self, task: &str) -> Result<Arc<Context>> {
        if !crate::is_id(task) {
            return Err(ec::INPUT_INVALID);
        }
        Ok(lock(&self.0)?
            .active
            .as_ref()
            .filter(|s| id(s.ctx.stamp.task_id) == task)
            .ok_or(CHANGED)?
            .ctx
            .clone())
    }
    // Short local reads only. Do not expose database paths, secrets or arbitrary archives.
    fn fresh(
        a: &mut Accounts,
        probes: &P4ProbeRuntime,
        token: &str,
        c: &Context,
        read: &dyn Fn() -> Result<AnalysisReferenceStamp>,
    ) -> Result<PolicySnapshot> {
        if Instant::now() >= c.stamp.expires_at {
            return Err(ec::AI_TIMEOUT);
        }
        let caller = a.capture_member(token)?;
        if a.network_member_binding(&caller, c.revision)?.0 != c.stamp.binding.actor {
            return Err(CHANGED);
        }
        a.revalidate_member(&c.member)?;
        a.revalidate_account(&c.auth)?;
        if check_reference(read)? != c.reference {
            return Err(ec::REFERENCE_UPDATE_STALE);
        }
        if probes.require_verified_analysis_model(a, &c.auth, &c.service_id, c.revision)?
            != c.probe_task
        {
            return Err(CHANGED);
        }
        let p = a.saved_probe_profile(&c.auth, &c.service_id, c.revision)?;
        let (binding, deadline) = bind(a, &c.member, &p)?;
        if binding != c.stamp.binding
            || p.revision != c.revision
            || p.model != c.model
            || p.key.revision != c.key_revision
            || p.key.has_key != c.has_key
            || !p.target.same_recipient(&c.target)
        {
            return Err(CHANGED);
        }
        if a.collect_p4_evidence(token, &c.selection)?
            .native_fingerprint()?
            != c.evidence
        {
            return Err(CHANGED);
        }
        if check_reference(read)? != c.reference {
            return Err(ec::REFERENCE_UPDATE_STALE);
        }
        a.revalidate_member(&c.member)?;
        let now = Instant::now();
        if now >= deadline.min(c.stamp.expires_at) {
            return Err(ec::AI_TIMEOUT);
        }
        Ok(PolicySnapshot {
            now,
            pause: PauseGate::from_native_revision(false, binding.device_epoch),
            enabled: true,
            binding: Some(binding),
            confirmed: Some(c.stamp.clone()),
            authority_expires_at: Some(deadline),
            os_location_allowed: false,
        })
    }
    #[allow(clippy::too_many_arguments)]
    pub fn prepare(
        &self,
        accounts: &Mutex<Accounts>,
        probes: &P4ProbeRuntime,
        token: &str,
        service_id: &str,
        expected_revision: u64,
        selection: EvidenceSelection,
        reference: &dyn Fn() -> Result<AnalysisReferenceStamp>,
    ) -> Result<P4AnalysisSendPreview> {
        let mut a = lock(accounts)?;
        let member = a.capture_member(token)?;
        let auth = a.capture_account(token)?;
        let generation = {
            let mut s = lock(&self.0)?;
            s.active = None;
            s.pending=None;
            if s.generation == u64::MAX {
                return Err(CHANGED);
            }
            s.generation
        };
        let ref_stamp = check_reference(reference)?;
        let probe_task =
            probes.require_verified_analysis_model(&mut a, &auth, service_id, expected_revision)?;
        let profile = a.saved_probe_profile(&auth, service_id, expected_revision)?;
        let (binding, deadline) = bind(&mut a, &member, &profile)?;
        let data = a.collect_p4_evidence(token, &selection)?;
        let evidence = data.native_fingerprint()?;
        let frozen = data.freeze()?;
        if !frozen.can_confirm {
            return Err(ec::AI_EVIDENCE_REJECTED);
        }
        let req = FrozenRequest::service_analysis(&profile.target, &profile.model, &frozen.bundle)?;
        let now = Instant::now();
        let mut job = JobIssuer::new()?.create(Purpose::AiAnalysis, now)?;
        job.await_consent(now)?;
        let expires = job.deadline().min(deadline).min(now + TTL);
        let stamp = req.stamp(&binding, job.id(), expires)?;
        let ctx = Arc::new(Context {
            origins: frozen.origins.clone(),
            auth,
            member,
            service_id: service_id.to_owned(),
            revision: expected_revision,
            model: profile.model,
            target: profile.target,
            key_revision: profile.key.revision,
            has_key: profile.key.has_key,
            probe_task,
            selection,
            evidence,
            reference: ref_stamp,
            stamp,
        });
        Self::fresh(&mut a, probes, token, &ctx, reference)?;
        let mut s = lock(&self.0)?;
        if s.generation != generation || s.active.is_some() {
            return Err(CHANGED);
        }
        let remaining = expires
            .checked_duration_since(Instant::now())
            .filter(|r| !r.is_zero())
            .ok_or(ec::AI_TIMEOUT)?;
        let preview = P4AnalysisSendPreview {
            task_id: id(job.id()),
            digest: digest_text(&ctx.stamp.request_digest),
            recipient: format!("{}{}", ctx.target.origin(), req.request_target()),
            method: req.method(),
            model_id: ctx.model.clone(),
            route_disclosure: disclosure(&ctx.target)?,
            reference_version: ref_stamp.version,
            expires_in_seconds: remaining.as_secs() + u64::from(remaining.subsec_nanos() != 0),
            payload_json: std::str::from_utf8(req.body())
                .map_err(|_| ec::INTERNAL_UNAVAILABLE)?
                .to_owned(),
            origins: frozen.origins,
            omitted: frozen.omitted,
        };
        s.active = Some(Slot {
            ctx,
            cancel: CancelHandle::default(),
            stage: Stage::Pending(Box::new(Work {
                job,
                request: req,
                facts: frozen.bundle,
            })),
        });
        Ok(preview)
    }
    pub fn validate_preview_delivery(
        &self,
        accounts: &Mutex<Accounts>,
        probes: &P4ProbeRuntime,
        token: &str,
        preview: &P4AnalysisSendPreview,
        reference: &dyn Fn() -> Result<AnalysisReferenceStamp>,
        guard: &dyn Fn() -> Result<()>,
    ) -> Result<()> {
        guard()?;
        let mut a = lock(accounts)?;
        let c = self.active(&preview.task_id)?;
        Self::fresh(&mut a, probes, token, &c, reference)?;
        let s = lock(&self.0)?;
        if !s
            .active
            .as_ref()
            .is_some_and(|v| Arc::ptr_eq(&c, &v.ctx) && matches!(v.stage, Stage::Pending(_)))
        {
            return Err(CHANGED);
        }
        guard()
    }
    #[allow(clippy::too_many_arguments)]
    pub fn start(
        &self,
        accounts: &Mutex<Accounts>,
        probes: &P4ProbeRuntime,
        token: &str,
        task_id: &str,
        digest: &str,
        service_id: &str,
        expected_revision: u64,
        selection: &EvidenceSelection,
        consent: P4AnalysisSendConsent,
        reference: &dyn Fn() -> Result<AnalysisReferenceStamp>,
        guard: &dyn Fn() -> Result<()>,
    ) -> Result<P4AnalysisResult> {
        guard()?;
        let (c, mut work, cancel) = {
            let mut a = lock(accounts)?;
            let c = self.active(task_id)?;
            let caller = a.capture_member(token)?;
            if a.network_member_binding(&caller, c.revision)?.0 != c.stamp.binding.actor {
                return Err(CHANGED);
            }
            // A genuine owner claiming a pending task consumes it, including rejected consent/details.
            let mut s = lock(&self.0)?;
            let v = s
                .active
                .as_mut()
                .filter(|v| Arc::ptr_eq(&c, &v.ctx) && matches!(v.stage, Stage::Pending(_)))
                .ok_or(CHANGED)?;
            let Stage::Pending(work) = std::mem::replace(&mut v.stage, Stage::Running) else {
                unreachable!()
            };
            (c, work, v.cancel.clone())
        };
        let run = (|| {
            if c.service_id != service_id
                || expected_revision != c.revision
                || selection != &c.selection
                || digest != digest_text(&c.stamp.request_digest)
            {
                return Err(CHANGED);
            }
            if !consent.send_sensitive_data
                || !consent.accept_possible_charge
                || disclosure(&c.target)? == "loopbackMayForward" && !consent.acknowledge_forwarding
            {
                return Err(ec::AI_PERMISSION_DENIED);
            }
            let live =
                || {
                    guard()?;
                    let mut a = lock(accounts)?;
                    let policy = Self::fresh(&mut a, probes, token, &c, reference)?;
                    let s = lock(&self.0)?;
                    if !s.active.as_ref().is_some_and(|v| {
                        Arc::ptr_eq(&c, &v.ctx) && matches!(v.stage, Stage::Running)
                    }) {
                        return Err(CHANGED);
                    }
                    guard()?;
                    Ok(policy)
                };
            let policy = live()?;
            work.job
                .authorize(grants::decide(&policy, &c.stamp)?, &policy)?;
            let req = &work.request;
            let facts = &work.facts;
            let result = transport::execute_service_analysis(
                &mut work.job,
                req,
                &c.stamp,
                &live,
                &cancel,
                accounts,
                &c.auth,
                &c.member,
                &c.target,
                c.key_revision,
                |r| {
                    if r.status != 200 {
                        return Err(crate::p4_ai_probe::classify_http_error(
                            c.target.protocol(),
                            r.status,
                            &r.body,
                        ));
                    }
                    P4AnalysisResult::from_validated(
                        c.stamp.task_id,
                        req.validate_analysis_response(&r.body, facts)?,
                    )
                },
            )?;
            if work.job.state() != State::Completed {
                return Err(CHANGED);
            }
            live()?;
            let mut s = lock(&self.0)?;
            let v = s
                .active
                .as_mut()
                .filter(|v| Arc::ptr_eq(&v.ctx, &c) && matches!(v.stage, Stage::Running))
                .ok_or(CHANGED)?;
            guard()?;
            v.stage = Stage::Delivered(result.receipt.clone());
            Ok(result)
        })();
        if run.is_err() {
            self.remove(&c)?
        }
        run
    }
    fn remove(&self, c: &Arc<Context>) -> Result<()> {
        let mut s = lock(&self.0)?;
        if s.active.as_ref().is_some_and(|v| Arc::ptr_eq(&v.ctx, c)) {
            s.active = None
        }
        Ok(())
    }
    #[allow(clippy::too_many_arguments)]
    pub fn validate_delivery(
        &self,
        accounts: &Mutex<Accounts>,
        probes: &P4ProbeRuntime,
        token: &str,
        task_id: &str,
        result: &P4AnalysisResult,
        reference: &dyn Fn() -> Result<AnalysisReferenceStamp>,
        guard: &dyn Fn() -> Result<()>,
    ) -> Result<()> {
        guard()?;
        let mut a = lock(accounts)?;
        let c = self.active(task_id)?;
        Self::fresh(&mut a, probes, token, &c, reference)?;
        let mut s = lock(&self.0)?;
        if result.task_id != task_id
            || !s.active.as_ref().is_some_and(|v| {
                Arc::ptr_eq(&v.ctx, &c)
                    && matches!(&v.stage,Stage::Delivered(ticket) if *ticket==result.receipt)
            })
        {
            return Err(CHANGED);
        }
        guard()?;
        s.pending=Some((c,result.clone()));
        s.active = None;
        Ok(())
    }
    pub fn cancel(&self, accounts: &Mutex<Accounts>, token: &str, task_id: &str) -> Result<()> {
        let mut a = lock(accounts)?;
        a.validate_member(token)?;
        let pending=lock(&self.0)?.pending.as_ref()
            .filter(|(_,r)|r.task_id==task_id).map(|(c,_)|Arc::clone(c));
        if let Some(c)=pending {
            a.revalidate_member(&c.member)?;
            let mut s=lock(&self.0)?;
            if !s.pending.as_ref().is_some_and(|(ctx,_)|Arc::ptr_eq(ctx,&c)){return Err(CHANGED)}
            s.pending=None;
            return Ok(())
        }
        let c = self.active(task_id)?;
        let caller = a.capture_member(token)?;
        if a.network_member_binding(&caller, c.revision)?.0 != c.stamp.binding.actor {
            return Err(CHANGED);
        }
        self.remove(&c)
    }
}
#[cfg(test)]
mod tests;
