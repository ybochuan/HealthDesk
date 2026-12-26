//! E1a: local scheduling only. No transport, callback, IO, secret or serialized ticket.
use super::grants::{check_stamp, Grant, PolicySnapshot, Purpose, RequestStamp, Scope};
use crate::{error_codes as ec, Result};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

const TOTAL: Duration = Duration::from_secs(120);
const CONNECT: Duration = Duration::from_secs(10);
const MAX_PUBLIC_RETRIES: u8 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum State {
    Created,
    AwaitingConsent,
    Authorized,
    Running,
    Validating,
    Completed,
    Cancelling,
    Cancelled,
    Failed,
    Revoked,
}

impl State {
    fn allows(self, next: Self) -> bool {
        use State::*;
        match self {
            Created => matches!(
                next,
                AwaitingConsent | Authorized | Cancelled | Failed | Revoked
            ),
            AwaitingConsent => matches!(next, Authorized | Cancelled | Failed | Revoked),
            Authorized => matches!(next, Running | Cancelled | Failed | Revoked),
            Running => matches!(next, Validating | Cancelling | Failed | Revoked),
            Validating => matches!(next, Completed | Cancelling | Failed | Revoked),
            Cancelling => matches!(next, Cancelled | Failed | Revoked),
            Completed | Cancelled | Failed | Revoked => false,
        }
    }
}

/// Every native issuer obtains a distinct process-local namespace. All grants and
/// jobs are memory-only and die on process exit. IDs are not bearer credentials.
pub(crate) struct JobIssuer {
    epoch: u64,
    last: u64,
}

impl JobIssuer {
    pub(crate) fn new() -> Result<Self> {
        static LAST_ISSUER: AtomicU64 = AtomicU64::new(0);
        let mut seen = LAST_ISSUER.load(Ordering::Relaxed);
        loop {
            let next = seen.checked_add(1).ok_or(ec::RECORD_STATE_CONFLICT)?;
            match LAST_ISSUER.compare_exchange_weak(
                seen,
                next,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => {
                    return Ok(Self {
                        epoch: next,
                        last: 0,
                    })
                }
                Err(observed) => seen = observed,
            }
        }
    }

    pub(crate) fn create(&mut self, purpose: Purpose, now: Instant) -> Result<Job> {
        let deadline = now.checked_add(TOTAL).ok_or(ec::AI_TIMEOUT)?;
        self.last = self.last.checked_add(1).ok_or(ec::RECORD_STATE_CONFLICT)?;
        Ok(Job {
            id: (u128::from(self.epoch) << 64) | u128::from(self.last),
            purpose,
            state: State::Created,
            deadline,
            last_seen: now,
            revoke_code: ec::AI_AUTHORIZATION_CHANGED,
            grant: None,
            serial: 0,
            max_retries: MAX_PUBLIC_RETRIES,
        })
    }
}

/// Correlation only; a copied receipt cannot authorize another send.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Attempt {
    job_id: u128,
    serial: u8,
    // Bound the connect phase by the remaining total job budget.
    connect_deadline: Instant,
    total_deadline: Instant,
}

/// Non-cloneable one-attempt permit. A future native transport consumes the
/// permit and keeps only its correlation receipt; never dispatch from Attempt.
pub(crate) struct Dispatch {
    attempt: Attempt,
    stamp: RequestStamp,
}
// Never write frozen business request identity to debug logs.
impl std::fmt::Debug for Dispatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Dispatch(redacted)")
    }
}
impl Dispatch {
    /// Only a matching actual frozen request can redeem this one-use permit.
    pub(crate) fn consume_for(self, actual: &RequestStamp) -> Result<Attempt> {
        if !actual.binding.purpose.legacy_weather_allowed() || self.stamp != *actual || actual.binding.purpose == Purpose::WeatherCredentialedQuery {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        Ok(self.attempt)
    }

    /// Credentialed weather is separate from the ordinary no-key/AI dispatch.
    /// Only network_policy transport can redeem this seal and it must retain
    /// the pending token through verified connect/TLS.
    pub(super) fn consume_weather_for(
        self,
        actual: &RequestStamp,
    ) -> Result<(Attempt, PendingWeatherKey)> {
        crate::require_legacy_weather_access()?;
        if self.stamp != *actual || actual.binding.purpose != Purpose::WeatherCredentialedQuery {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        if Instant::now() >= self.attempt.total_deadline {
            return Err(ec::AI_TIMEOUT);
        }
        Ok((
            self.attempt,
            PendingWeatherKey {
                stamp: self.stamp,
                attempt: self.attempt,
            },
        ))
    }
    #[cfg(test)]
    pub(crate) fn test_weather_permit(
        self,
        actual: &RequestStamp,
    ) -> Result<(Attempt, WeatherKeyPermit)> {
        let (attempt, pending) = self.consume_weather_for(actual)?;
        Ok((attempt, pending.after_connect(actual)?))
    }
    #[cfg(test)]
    pub(crate) fn into_attempt(self) -> Attempt {
        self.attempt
    }
}

/// Not a Key or OS read permission yet. Held exclusively inside transport until
/// the verified connection gate. Neither receipt nor attempt is convertible from IPC.
pub(super) struct PendingWeatherKey {
    stamp: RequestStamp,
    attempt: Attempt,
}
impl PendingWeatherKey {
    pub(super) fn after_connect(self, actual: &RequestStamp) -> Result<WeatherKeyPermit> {
        crate::require_legacy_weather_access()?;
        if self.stamp != *actual || self.attempt.job_id != actual.task_id {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        if Instant::now()
            >= self
                .attempt
                .connect_deadline
                .min(self.attempt.total_deadline)
        {
            return Err(ec::AI_TIMEOUT);
        }
        Ok(WeatherKeyPermit {
            stamp: self.stamp,
            deadline: self.attempt.total_deadline,
        })
    }
}
/// A one-use credential read authorization, carrying exact approved stamp and
/// bounded monotonic attempt deadline. Only PendingWeatherKey may construct it.
pub(crate) struct WeatherKeyPermit {
    stamp: RequestStamp,
    deadline: Instant,
}
impl WeatherKeyPermit {
    pub(crate) fn consume_for(self, actual: &RequestStamp) -> Result<Instant> {
        crate::require_legacy_weather_access()?;
        if self.stamp != *actual || actual.binding.purpose != Purpose::WeatherCredentialedQuery {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        let cap = self.deadline.min(actual.expires_at);
        if Instant::now() >= cap {
            return Err(ec::AI_TIMEOUT);
        }
        Ok(cap)
    }
}
impl Attempt {
    pub(crate) fn connect_deadline(&self) -> Instant {
        self.connect_deadline
    }
    pub(crate) fn total_deadline(&self) -> Instant {
        self.total_deadline
    }
}

#[derive(Clone, Copy)]
pub(crate) enum AttemptFailure {
    TransientBeforeSend,
    DeliveryUnknown,
    Permanent,
}

pub(crate) struct Job {
    id: u128,
    purpose: Purpose,
    state: State,
    deadline: Instant,
    last_seen: Instant,
    revoke_code: &'static str,
    grant: Option<Grant>,
    serial: u8,
    max_retries: u8,
}

impl Job {
    /// A manual consent covers one attempt, not automatic reconnects.
    pub(crate) fn disable_retries(&mut self) {
        self.max_retries = 0;
    }
    pub(crate) fn id(&self) -> u128 {
        self.id
    }
    pub(crate) fn state(&self) -> State {
        self.state
    }
    pub(crate) fn deadline(&self) -> Instant {
        self.deadline
    }

    fn move_to(&mut self, next: State) -> Result<()> {
        if !self.state.allows(next) {
            return Err(ec::RECORD_STATE_CONFLICT);
        }
        self.state = next;
        if matches!(
            next,
            State::Completed | State::Cancelled | State::Failed | State::Revoked
        ) {
            self.grant = None;
        }
        Ok(())
    }
    fn active_at(&mut self, now: Instant) -> Result<()> {
        match self.state {
            State::Revoked => return Err(self.revoke_code),
            State::Cancelled | State::Cancelling => return Err(ec::AI_CANCELLED),
            State::Completed | State::Failed => return Err(ec::RECORD_STATE_CONFLICT),
            _ => (),
        }
        if now < self.last_seen {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        self.last_seen = now;
        if now >= self.deadline {
            self.revoke_code = ec::AI_TIMEOUT;
            self.move_to(State::Revoked)?;
            return Err(ec::AI_TIMEOUT);
        }
        Ok(())
    }
    // A shorter live lease can only tighten the in-flight budget, never renew it.
    fn tighten_budget(&mut self, current: &PolicySnapshot) -> Result<()> {
        let grant = self.grant.as_ref().ok_or(ec::AI_PERMISSION_DENIED)?;
        let cap = match self.purpose.scope() {
            Scope::Device => grant.not_after(),
            Scope::Account | Scope::Member => current
                .authority_expires_at
                .ok_or(ec::AI_AUTHORIZATION_CHANGED)?
                .min(grant.not_after()),
        };
        self.deadline = self.deadline.min(cap);
        Ok(())
    }
    fn guard(&mut self, current: &PolicySnapshot) -> Result<()> {
        self.active_at(current.now)?;
        let grant = self.grant.as_ref().ok_or(ec::AI_PERMISSION_DENIED)?;
        if let Err(code) = check_stamp(grant, current) {
            self.revoke_code = code;
            self.move_to(State::Revoked)?;
            return Err(code);
        }
        self.tighten_budget(current)
    }

    pub(crate) fn await_consent(&mut self, now: Instant) -> Result<()> {
        self.active_at(now)?;
        self.move_to(State::AwaitingConsent)
    }
    pub(crate) fn authorize(&mut self, grant: Grant, current: &PolicySnapshot) -> Result<()> {
        self.active_at(current.now)?;
        if grant.task_id() != self.id || grant.purpose() != self.purpose {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        if !self.state.allows(State::Authorized) {
            return Err(ec::RECORD_STATE_CONFLICT);
        }
        if let Err(code) = check_stamp(&grant, current) {
            self.revoke_code = code;
            self.move_to(State::Revoked)?;
            return Err(code);
        }
        self.move_to(State::Authorized)?;
        self.grant = Some(grant);
        self.tighten_budget(current)
    }
    fn attempt(&self, now: Instant) -> Result<Attempt> {
        let limit = self
            .grant
            .as_ref()
            .ok_or(ec::AI_PERMISSION_DENIED)?
            .not_after()
            .min(self.deadline);
        Ok(Attempt {
            job_id: self.id,
            serial: self.serial,
            connect_deadline: now.checked_add(CONNECT).unwrap_or(limit).min(limit),
            total_deadline: limit,
        })
    }
    fn guard_request(&mut self, current: &PolicySnapshot, actual: &RequestStamp) -> Result<()> {
        self.guard(current)?;
        if let Err(code) = self
            .grant
            .as_ref()
            .ok_or(ec::AI_PERMISSION_DENIED)?
            .verify_request(actual)
        {
            self.revoke_code = code;
            self.move_to(State::Revoked)?;
            return Err(code);
        }
        Ok(())
    }
    fn start(&mut self, current: &PolicySnapshot, actual: &RequestStamp) -> Result<Attempt> {
        self.guard_request(current, actual)?;
        self.move_to(State::Running)?;
        self.serial = 1;
        self.attempt(current.now)
    }

    /// E1c must check AND register a transport attempt under the authoritative
    /// lifecycle gate, then release the gate before waiting on network IO.
    pub(crate) fn dispatch(
        &mut self,
        current: &PolicySnapshot,
        actual: &RequestStamp,
    ) -> Result<Dispatch> {
        if !matches!(
            self.purpose,
            Purpose::WeatherQuery
                | Purpose::WeatherCredentialedQuery
                | Purpose::AiModelTest
                | Purpose::AiAnalysis
        ) {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        self.start(current, actual).map(|attempt| Dispatch {
            attempt,
            stamp: actual.clone(),
        })
    }
    /// OS location/notification permission is NOT a network dispatch capability.
    pub(crate) fn start_local(
        &mut self,
        current: &PolicySnapshot,
        actual: &RequestStamp,
    ) -> Result<Attempt> {
        if !matches!(
            self.purpose,
            Purpose::WeatherLocation | Purpose::WeatherAlertNotification
        ) {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        self.start(current, actual)
    }
    fn current_attempt(&self, attempt: Attempt, expected: State) -> Result<()> {
        if self.state != expected || self.id != attempt.job_id || self.serial != attempt.serial {
            return Err(ec::RECORD_STATE_CONFLICT);
        }
        Ok(())
    }
    /// Consumes one failed attempt. None is a terminal failure (the caller
    /// reports the separately classified failure); never retry unknown delivery.
    pub(crate) fn after_failure(
        &mut self,
        attempt: Attempt,
        reason: AttemptFailure,
        current: &PolicySnapshot,
        actual: &RequestStamp,
    ) -> Result<Option<Dispatch>> {
        self.active_at(current.now)?;
        self.current_attempt(attempt, State::Running)?;
        self.guard(current)?;
        if matches!(self.purpose, Purpose::WeatherQuery)
            && matches!(reason, AttemptFailure::TransientBeforeSend)
            && self.serial <= self.max_retries
        {
            self.guard_request(current, actual)?;
            self.serial += 1;
            return self
                .attempt(current.now)
                .map(|attempt| Dispatch {
                    attempt,
                    stamp: actual.clone(),
                })
                .map(Some);
        }
        self.move_to(State::Failed)?;
        Ok(None)
    }
    pub(crate) fn begin_validation(
        &mut self,
        attempt: Attempt,
        current: &PolicySnapshot,
    ) -> Result<()> {
        self.active_at(current.now)?;
        self.current_attempt(attempt, State::Running)?;
        self.guard(current)?;
        self.move_to(State::Validating)
    }
    /// In the native lifecycle gate just before delivery. The caller supplies
    /// an already validated result; validation errors never yield a payload.
    pub(crate) fn publish<T>(
        &mut self,
        attempt: Attempt,
        validated: Result<T>,
        current: &PolicySnapshot,
    ) -> Result<T> {
        self.active_at(current.now)?;
        self.current_attempt(attempt, State::Validating)?;
        self.guard(current)?;
        match validated {
            Ok(value) => {
                self.move_to(State::Completed)?;
                Ok(value)
            }
            Err(code) => {
                self.move_to(State::Failed)?;
                Err(code)
            }
        }
    }
    pub(crate) fn cancel(&mut self) -> Result<()> {
        use State::*;
        match self.state {
            Cancelling | Cancelled => Ok(()),
            Running | Validating => self.move_to(Cancelling),
            _ => self.move_to(Cancelled),
        }
    }
    pub(crate) fn finish_cancel(&mut self) -> Result<()> {
        if self.state != State::Cancelling {
            return Err(ec::RECORD_STATE_CONFLICT);
        }
        self.move_to(State::Cancelled)
    }
    pub(crate) fn revoke(&mut self) -> Result<()> {
        if self.state == State::Revoked {
            return Ok(());
        }
        self.move_to(State::Revoked)
    }
    pub(crate) fn fail(&mut self) -> Result<()> {
        self.move_to(State::Failed)
    }
}

#[cfg(test)]
mod tests {
    use super::super::grants::{decide, test_request_for};
    use super::*;

    #[test]
    fn matches_every_e0_transition_including_self_and_terminal_edges() {
        use State::*;
        let states = [
            Created,
            AwaitingConsent,
            Authorized,
            Running,
            Validating,
            Completed,
            Cancelling,
            Cancelled,
            Failed,
            Revoked,
        ];
        let targets: &[&[State]] = &[
            &[AwaitingConsent, Authorized, Cancelled, Failed, Revoked],
            &[Authorized, Cancelled, Failed, Revoked],
            &[Running, Cancelled, Failed, Revoked],
            &[Validating, Cancelling, Failed, Revoked],
            &[Completed, Cancelling, Failed, Revoked],
            &[],
            &[Cancelled, Failed, Revoked],
            &[],
            &[],
            &[],
        ];
        for (from, row) in states.iter().zip(targets) {
            for to in &states {
                assert_eq!(from.allows(*to), row.contains(to), "{from:?} -> {to:?}");
            }
        }
    }

    fn issuer() -> JobIssuer {
        JobIssuer::new().unwrap()
    }
    fn ready(purpose: Purpose, now: Instant) -> (Job, PolicySnapshot, RequestStamp) {
        let mut job = issuer().create(purpose, now).unwrap();
        let (mut policy, mut stamp) = test_request_for(purpose, job.id());
        policy.now = now;
        policy.authority_expires_at = Some(now + TOTAL);
        stamp.expires_at = now + TOTAL;
        policy.confirmed = Some(stamp.clone());
        job.authorize(decide(&policy, &stamp).unwrap(), &policy)
            .unwrap();
        (job, policy, stamp)
    }
    #[test]
    fn transport_dispatch_cannot_be_used_for_a_different_frozen_stamp() {
        let now = Instant::now();
        let (mut job, p, approved) = ready(Purpose::AiModelTest, now);
        let d = job.dispatch(&p, &approved).unwrap();
        let mut changed = approved.clone();
        changed.request_digest[0] ^= 1;
        assert_eq!(d.consume_for(&changed), Err(ec::AI_AUTHORIZATION_CHANGED));
        let (mut job2, p2, approved2) = ready(Purpose::AiModelTest, now);
        let d2 = job2.dispatch(&p2, &approved2).unwrap();
        assert!(d2.consume_for(&approved2).is_ok());
    }
    #[test]
    fn replay_cannot_create_a_second_send_or_cross_task_or_purpose() {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let now = Instant::now();
        let mut ids = issuer();
        let mut job = ids.create(Purpose::AiAnalysis, now).unwrap();
        let (mut p, s) = test_request_for(Purpose::AiAnalysis, job.id());
        let (weather, w) = test_request_for(Purpose::WeatherQuery, job.id());
        p.now = weather.now;
        let mut sends = 0;
        assert!(job.dispatch(&p, &s).map(|_| sends += 1).is_err());
        job.await_consent(p.now).unwrap();
        assert!(job
            .authorize(decide(&weather, &w).unwrap(), &weather)
            .is_err());
        assert!(job.dispatch(&weather, &w).map(|_| sends += 1).is_err());
        let mut sibling = issuer().create(Purpose::AiAnalysis, now).unwrap();
        assert!(sibling.authorize(decide(&p, &s).unwrap(), &p).is_err());
        assert_eq!(sends, 0);
        job.authorize(decide(&p, &s).unwrap(), &p).unwrap();
        job.dispatch(&p, &s).map(|_| sends += 1).unwrap();
        assert!(job.dispatch(&p, &s).map(|_| sends += 1).is_err());
        assert!(job.authorize(decide(&p, &s).unwrap(), &p).is_err());
        p.set_paused(true).unwrap();
        assert!(job.dispatch(&p, &s).map(|_| sends += 1).is_err());
        assert_eq!(sends, 1);
    }
    #[test]
    fn late_policy_change_blocks_dispatch_and_publication() {
        let now = Instant::now();
        let (mut job, mut p, s) = ready(Purpose::AiAnalysis, now);
        p.set_paused(true).unwrap();
        let mut sends = 0;
        assert!(job.dispatch(&p, &s).map(|_| sends += 1).is_err());
        assert_eq!((sends, job.state()), (0, State::Revoked));
        p.set_paused(false).unwrap();
        assert!(job.dispatch(&p, &s).is_err());
        let (mut job, mut p, s) = ready(Purpose::AiAnalysis, now);
        let a = job.dispatch(&p, &s).unwrap().into_attempt();
        job.begin_validation(a, &p).unwrap();
        p.set_paused(true).unwrap();
        let mut outputs = 0;
        assert!(job.publish(a, Ok(17), &p).map(|_| outputs += 1).is_err());
        assert_eq!((outputs, job.state()), (0, State::Revoked));
    }
    #[test]
    fn changed_actual_business_stamp_never_yields_a_send_permit() {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let now = Instant::now();
        let (mut job, p, mut s) = ready(Purpose::WeatherQuery, now);
        s.request_digest[0] ^= 1;
        let mut sends = 0;
        assert!(job.dispatch(&p, &s).map(|_| sends += 1).is_err());
        assert_eq!((sends, job.state()), (0, State::Revoked));
        let (mut job, p, mut s) = ready(Purpose::WeatherQuery, now);
        let first = job.dispatch(&p, &s).unwrap().into_attempt();
        s.request_digest[0] ^= 1;
        assert!(job
            .after_failure(first, AttemptFailure::TransientBeforeSend, &p, &s)
            .is_err());
        assert_eq!(job.state(), State::Revoked);
    }
    #[test]
    fn validation_is_required_and_result_delivered_at_most_once() {
        let now = Instant::now();
        let (mut job, p, s) = ready(Purpose::AiAnalysis, now);
        let a = job.dispatch(&p, &s).unwrap().into_attempt();
        assert!(job.publish(a, Ok(17), &p).is_err());
        job.begin_validation(a, &p).unwrap();
        assert_eq!(job.publish(a, Ok(17), &p), Ok(17));
        assert!(job.publish(a, Ok(17), &p).is_err());
        assert_eq!(job.state(), State::Completed);
        let (mut invalid, p, s) = ready(Purpose::AiAnalysis, now);
        let a = invalid.dispatch(&p, &s).unwrap().into_attempt();
        invalid.begin_validation(a, &p).unwrap();
        assert_eq!(
            invalid.publish::<()>(a, Err(ec::INPUT_INVALID), &p),
            Err(ec::INPUT_INVALID)
        );
        assert_eq!(invalid.state(), State::Failed);
    }
    #[test]
    fn cancellation_drops_inflight_and_revocation_beats_unfinished_cancellation() {
        let now = Instant::now();
        let (mut early, p, s) = ready(Purpose::AiModelTest, now);
        early.cancel().unwrap();
        assert_eq!(early.dispatch(&p, &s).unwrap_err(), ec::AI_CANCELLED);
        for revoke in [false, true] {
            let (mut job, p, s) = ready(Purpose::AiModelTest, now);
            let a = job.dispatch(&p, &s).unwrap().into_attempt();
            job.cancel().unwrap();
            assert_eq!(job.begin_validation(a, &p), Err(ec::AI_CANCELLED));
            assert_eq!(job.publish(a, Ok(17), &p), Err(ec::AI_CANCELLED));
            if revoke {
                job.revoke().unwrap();
                assert!(job.finish_cancel().is_err());
                assert_eq!(job.state(), State::Revoked);
            } else {
                job.finish_cancel().unwrap();
                assert_eq!(job.state(), State::Cancelled);
            }
        }
    }
    #[test]
    fn stale_attempts_cannot_consume_another_retry_or_publish() {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let now = Instant::now();
        let (mut job, p, s) = ready(Purpose::WeatherQuery, now);
        let a = job.dispatch(&p, &s).unwrap().into_attempt();
        let b = job
            .after_failure(a, AttemptFailure::TransientBeforeSend, &p, &s)
            .unwrap()
            .unwrap()
            .into_attempt();
        assert!(job
            .after_failure(a, AttemptFailure::TransientBeforeSend, &p, &s)
            .is_err());
        assert!(job.begin_validation(a, &p).is_err());
        let c = job
            .after_failure(b, AttemptFailure::TransientBeforeSend, &p, &s)
            .unwrap()
            .unwrap()
            .into_attempt();
        assert!(job
            .after_failure(c, AttemptFailure::TransientBeforeSend, &p, &s)
            .unwrap()
            .is_none());
        assert_eq!(job.state(), State::Failed);
    }
    #[test]
    fn late_failed_attempt_cannot_publish_in_place_of_validated_attempt() {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let now = Instant::now();
        let (mut job, p, s) = ready(Purpose::WeatherQuery, now);
        let a = job.dispatch(&p, &s).unwrap().into_attempt();
        let b = job
            .after_failure(a, AttemptFailure::TransientBeforeSend, &p, &s)
            .unwrap()
            .unwrap()
            .into_attempt();
        job.begin_validation(b, &p).unwrap();
        assert!(job.publish(a, Ok(1), &p).is_err());
        assert_eq!(job.publish(b, Ok(2), &p), Ok(2));
    }
    #[test]
    fn no_retry_for_ai_or_unknown_delivery_or_permanent_failure() {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let now = Instant::now();
        for (purpose, cause) in [
            (Purpose::AiAnalysis, AttemptFailure::TransientBeforeSend),
            (Purpose::AiModelTest, AttemptFailure::TransientBeforeSend),
            (
                Purpose::WeatherCredentialedQuery,
                AttemptFailure::TransientBeforeSend,
            ),
            (Purpose::WeatherQuery, AttemptFailure::DeliveryUnknown),
            (Purpose::WeatherQuery, AttemptFailure::Permanent),
        ] {
            let (mut job, p, s) = ready(purpose, now);
            let a = job.dispatch(&p, &s).unwrap().into_attempt();
            assert!(job.after_failure(a, cause, &p, &s).unwrap().is_none());
            assert!(job.dispatch(&p, &s).is_err());
        }
    }
    #[test]
    fn local_permissions_do_not_become_requests() {
        let now = Instant::now();
        for purpose in [Purpose::WeatherLocation, Purpose::WeatherAlertNotification] {
            let (mut job, p, s) = ready(purpose, now);
            assert!(job.dispatch(&p, &s).is_err());
            assert_eq!(job.state(), State::Authorized);
            let attempt = job.start_local(&p, &s).unwrap();
            job.begin_validation(attempt, &p).unwrap();
            assert_eq!(job.publish(attempt, Ok(()), &p), Ok(()));
        }
    }
    #[test]
    fn connect_is_bounded_and_total_timeout_is_exclusive_and_not_extendable() {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let start = Instant::now();
        let (mut job, mut p, s) = ready(Purpose::WeatherQuery, start);
        let a = job.dispatch(&p, &s).unwrap().into_attempt();
        assert_eq!(a.connect_deadline(), start + Duration::from_secs(10));
        let near_end = start + Duration::from_secs(119);
        p.now = near_end;
        let b = job
            .after_failure(a, AttemptFailure::TransientBeforeSend, &p, &s)
            .unwrap()
            .unwrap()
            .into_attempt();
        assert_eq!(b.connect_deadline(), job.deadline());
        job.begin_validation(b, &p).unwrap();
        p.now = start + TOTAL;
        assert_eq!(job.publish(b, Ok(17), &p), Err(ec::AI_TIMEOUT));
        assert_eq!(job.state(), State::Revoked);
    }
    #[test]
    fn newly_shorter_authority_bounds_transport_and_cannot_be_renewed() {
        let now = Instant::now();
        let (mut job, mut p, s) = ready(Purpose::AiAnalysis, now);
        let short = now + Duration::from_secs(3);
        p.authority_expires_at = Some(short);
        let a = job.dispatch(&p, &s).unwrap().into_attempt();
        assert_eq!(a.connect_deadline(), short);
        assert_eq!(a.total_deadline(), short);
        p.authority_expires_at = Some(now + TOTAL);
        p.now = short;
        assert_eq!(job.begin_validation(a, &p), Err(ec::AI_TIMEOUT));
    }
    #[test]
    fn stale_snapshot_cannot_roll_back_last_observed_instant() {
        let now = Instant::now();
        let (mut job, mut current, s) = ready(Purpose::AiAnalysis, now);
        let older = current.clone();
        current.now = now + Duration::from_secs(1);
        let a = job.dispatch(&current, &s).unwrap().into_attempt();
        assert_eq!(
            job.begin_validation(a, &older),
            Err(ec::AI_AUTHORIZATION_CHANGED)
        );
        job.begin_validation(a, &current).unwrap();
        assert_eq!(
            job.publish(a, Ok(17), &older),
            Err(ec::AI_AUTHORIZATION_CHANGED)
        );
        assert_eq!(job.publish(a, Ok(17), &current), Ok(17));
    }
    #[test]
    fn task_ids_unique_within_and_across_dispatcher_epochs_and_never_wrap() {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let now = Instant::now();
        let mut first = issuer();
        let mut next = issuer();
        let a = first.create(Purpose::WeatherQuery, now).unwrap().id();
        let b = first.create(Purpose::WeatherQuery, now).unwrap().id();
        let c = next.create(Purpose::WeatherQuery, now).unwrap().id();
        assert!(a != b && b != c && a != c);
        first.last = u64::MAX;
        assert!(first.create(Purpose::WeatherQuery, now).is_err());
    }
}
