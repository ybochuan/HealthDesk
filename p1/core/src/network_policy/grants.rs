//! Native E1a policy. These are internal inputs, not commands or wire DTOs. The
//! owner supplies a fresh snapshot under its lock at dispatch AND publication.
//! No clocks are read implicitly, no credentials leave their owner, and granting
//! does not itself consume a task id (the jobs registry does that exactly once).
use crate::{error_codes as ec, Result};
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Purpose {
    WeatherQuery,
    WeatherCredentialedQuery,
    WeatherLocation,
    WeatherAlertNotification,
    ReferenceUpdate,
    AppUpdate,
    AiModelTest,
    AiAnalysis,
    MobileSync,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Scope {
    Device,
    Account,
    Member,
}
impl Purpose {
    pub(crate) fn legacy_weather_allowed(self) -> bool {
        !matches!(self, Self::WeatherQuery | Self::WeatherCredentialedQuery)
            || crate::legacy_weather_access_available()
    }
    pub(crate) fn id(self) -> &'static str {
        match self {
            Self::WeatherQuery => "weather.query",
            Self::WeatherCredentialedQuery => "weather.credentialedQuery",
            Self::WeatherLocation => "weather.location",
            Self::WeatherAlertNotification => "weather.alertNotification",
            Self::ReferenceUpdate => "reference.update",
            Self::AppUpdate => "app.update",
            Self::AiModelTest => "ai.modelTest",
            Self::AiAnalysis => "ai.analysis",
            Self::MobileSync => "mobile.sync",
        }
    }
    pub(crate) fn scope(self) -> Scope {
        match self {
            Self::AiModelTest | Self::MobileSync | Self::WeatherCredentialedQuery => Scope::Account,
            Self::AiAnalysis => Scope::Member,
            _ => Scope::Device,
        }
    }
}
// Private-space authority has no admissible representation in this policy domain.
// Native 32-hex identity values may be losslessly carried as u128; never accept a WebView principal.
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum Authority {
    Device,
    Account {
        account: u128,
        principal: u128,
        generation: u64,
        policy_revision: u64,
    },
    Member {
        account: u128,
        principal: u128,
        member: u128,
        generation: u64,
        policy_revision: u64,
    },
}
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum Target {
    LocalAction,
    /// Canonical origin resolved from a trusted service profile, never a URL supplied by a command.
    /// DNS, path-prefix, peer and protocol validation belong to the later transport gate.
    Service(String),
}
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Binding {
    pub(crate) purpose: Purpose,
    pub(crate) actor: Authority,
    pub(crate) installation: u128,
    pub(crate) device_epoch: u64,
    pub(crate) service: u128,
    pub(crate) endpoint_revision: u64,
    pub(crate) secret_revision: u64,
    pub(crate) consent_revision: u64,
    pub(crate) target: Target,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Payload {
    PublicCity,
    LocalAction,
    SyntheticProbe,
    ConfirmedFacts,
    Private,
}
/// Frozen by trusted producers from the exact outgoing bytes; unvalidated payloads must not be relabeled.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct RequestStamp {
    pub(crate) binding: Binding,
    pub(crate) task_id: u128,
    pub(crate) request_digest: [u8; 32],
    pub(crate) payload: Payload,
    pub(crate) expires_at: Instant,
}
#[derive(Clone, Default)]
pub(crate) struct PauseGate {
    paused: bool,
    epoch: u64,
}
impl PauseGate {
    pub(crate) fn from_native_revision(paused: bool, epoch: u64) -> Self {
        Self { paused, epoch }
    }

    pub(crate) fn epoch(&self) -> u64 {
        self.epoch
    }
    /// Advance on lock/suspend/revocation even if the user's pause preference is unchanged.
    pub(crate) fn invalidate(&mut self) -> Result<()> {
        let Some(next) = self.epoch.checked_add(1) else {
            self.paused = true;
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        };
        self.epoch = next;
        Ok(())
    }
    pub(crate) fn set(&mut self, paused: bool) -> Result<()> {
        if paused != self.paused {
            self.invalidate()?;
            self.paused = paused;
        }
        Ok(())
    }
}
/// One purpose, one current principal and one currently confirmed task. No global authorize-all flag.
#[derive(Clone)]
pub(crate) struct PolicySnapshot {
    pub(crate) now: Instant,
    pub(crate) pause: PauseGate,
    pub(crate) enabled: bool,
    pub(crate) binding: Option<Binding>,
    pub(crate) confirmed: Option<RequestStamp>,
    pub(crate) authority_expires_at: Option<Instant>,
    pub(crate) os_location_allowed: bool,
}
impl PolicySnapshot {
    pub(crate) fn unconfigured(now: Instant) -> Self {
        Self {
            now,
            pause: PauseGate::default(),
            enabled: false,
            binding: None,
            confirmed: None,
            authority_expires_at: None,
            os_location_allowed: false,
        }
    }
    pub(crate) fn invalidate_device(&mut self) -> Result<()> {
        self.pause.invalidate()
    }
    pub(crate) fn set_paused(&mut self, paused: bool) -> Result<()> {
        self.pause.set(paused)
    }
}
/// Only decide() can construct it. Deliberately neither Clone nor serializable.
pub(crate) struct Grant {
    stamp: RequestStamp,
    issued_at: Instant,
    not_after: Instant,
}
impl Grant {
    pub(crate) fn purpose(&self) -> Purpose {
        self.stamp.binding.purpose
    }
    pub(crate) fn not_after(&self) -> Instant {
        self.not_after
    }
    pub(crate) fn task_id(&self) -> u128 {
        self.stamp.task_id
    }
}

impl Authority {
    fn matches(&self, scope: Scope) -> bool {
        match (self, scope) {
            (Self::Device, Scope::Device) => true,
            (
                Self::Account {
                    account, principal, ..
                },
                Scope::Account,
            ) => *account != 0 && *principal != 0,
            (
                Self::Member {
                    account,
                    principal,
                    member,
                    ..
                },
                Scope::Member,
            ) => *account != 0 && *principal != 0 && *member != 0,
            _ => false,
        }
    }
}

fn valid_request(s: &PolicySnapshot, r: &RequestStamp) -> bool {
    let b = &r.binding;
    if !b.purpose.legacy_weather_allowed() {
        return false;
    }
    if !s.enabled
        || s.pause.paused
        || b.device_epoch != s.pause.epoch()
        || s.binding.as_ref() != Some(b)
        || !b.actor.matches(b.purpose.scope())
        || b.installation == 0
        || b.service == 0
        || r.task_id == 0
    {
        return false;
    }
    // The writer supplies the *current* canonical target from the native registry.
    // This is an identity comparison, not a transport verifier or URL parser.
    let service = matches!(&b.target,Target::Service(origin) if !origin.is_empty() && !origin.chars().any(|c| c.is_control() || c.is_whitespace()));
    let local = b.target == Target::LocalAction;
    let explicit = s.confirmed.as_ref() == Some(r);
    match b.purpose {
        Purpose::WeatherQuery => service && r.payload == Payload::PublicCity,
        Purpose::WeatherCredentialedQuery => {
            service
                && explicit
                && r.payload == Payload::PublicCity
                && b.endpoint_revision > 0
                && b.secret_revision > 0
                && b.consent_revision > 0
                && r.request_digest != [0; 32]
                && matches!(b.actor, Authority::Account {policy_revision,..} if policy_revision==b.consent_revision)
        }
        Purpose::WeatherLocation => {
            local && r.payload == Payload::LocalAction && s.os_location_allowed
        }
        Purpose::WeatherAlertNotification => local && r.payload == Payload::LocalAction,
        Purpose::AiModelTest => service && explicit && r.payload == Payload::SyntheticProbe,
        Purpose::AiAnalysis => service && explicit && r.payload == Payload::ConfirmedFacts,
        // The delivery paths for existing updaters remain independent. No mobile listener.
        Purpose::ReferenceUpdate | Purpose::AppUpdate | Purpose::MobileSync => false,
    }
}

// Device work has no account session. Other work also expires at the native authority deadline.
fn deadline(s: &PolicySnapshot, r: &RequestStamp) -> Option<Instant> {
    match r.binding.purpose.scope() {
        Scope::Device => Some(r.expires_at),
        Scope::Account | Scope::Member => s.authority_expires_at.map(|d| d.min(r.expires_at)),
    }
}

pub(crate) fn decide(s: &PolicySnapshot, r: &RequestStamp) -> Result<Grant> {
    if !valid_request(s, r) {
        return Err(ec::AI_PERMISSION_DENIED);
    }
    let not_after = deadline(s, r).ok_or(ec::AI_PERMISSION_DENIED)?;
    if s.now >= not_after {
        return Err(ec::AI_TIMEOUT);
    }
    Ok(Grant {
        stamp: r.clone(),
        issued_at: s.now,
        not_after,
    })
}

/// A later/longer session deadline must never renew an existing permit.
pub(crate) fn check_stamp(g: &Grant, s: &PolicySnapshot) -> Result<()> {
    if !valid_request(s, &g.stamp) || s.now < g.issued_at {
        return Err(ec::AI_AUTHORIZATION_CHANGED);
    }
    let not_after = deadline(s, &g.stamp).ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
    if s.now >= not_after.min(g.not_after) {
        return Err(ec::AI_TIMEOUT);
    }
    Ok(())
}

impl Grant {
    /// Future transport must present its *actual* stamped business bytes before sending;
    /// this confirms identity, not freshness. check_stamp still needs a fresh policy snapshot.
    pub(crate) fn verify_request(&self, actual: &RequestStamp) -> Result<()> {
        if !actual.binding.purpose.legacy_weather_allowed() || self.stamp != *actual {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) fn test_request_for(purpose: Purpose, task_id: u128) -> (PolicySnapshot, RequestStamp) {
    use std::time::Duration;
    let now = Instant::now();
    let actor = match purpose.scope() {
        Scope::Device => Authority::Device,
        Scope::Account => Authority::Account {
            account: 11,
            principal: 12,
            generation: 13,
            policy_revision: 14,
        },
        Scope::Member => Authority::Member {
            account: 11,
            principal: 12,
            member: 15,
            generation: 13,
            policy_revision: 14,
        },
    };
    let local = matches!(
        purpose,
        Purpose::WeatherLocation | Purpose::WeatherAlertNotification
    );
    let binding = Binding {
        purpose,
        actor,
        installation: 77,
        device_epoch: 0,
        service: 31,
        endpoint_revision: 32,
        secret_revision: if purpose == Purpose::WeatherCredentialedQuery {
            10
        } else {
            0
        },
        consent_revision: if purpose == Purpose::WeatherCredentialedQuery {
            14
        } else {
            33
        },
        target: if local {
            Target::LocalAction
        } else {
            Target::Service("https://p4.invalid".into())
        },
    };
    let payload = match purpose {
        Purpose::AiModelTest => Payload::SyntheticProbe,
        Purpose::AiAnalysis => Payload::ConfirmedFacts,
        Purpose::WeatherLocation | Purpose::WeatherAlertNotification => Payload::LocalAction,
        _ => Payload::PublicCity,
    };
    let req = RequestStamp {
        binding: binding.clone(),
        task_id,
        request_digest: [43; 32],
        payload,
        expires_at: now + Duration::from_secs(30),
    };
    let mut snapshot = PolicySnapshot::unconfigured(now);
    snapshot.enabled = true;
    snapshot.binding = Some(binding);
    snapshot.os_location_allowed = true;
    snapshot.confirmed = Some(req.clone());
    snapshot.authority_expires_at = Some(now + Duration::from_secs(12));
    (snapshot, req)
}

#[cfg(test)]
pub(crate) fn test_request(p: Purpose) -> (PolicySnapshot, RequestStamp) {
    test_request_for(p, 123)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn fresh_snapshot_and_reserved_or_existing_routes_cannot_issue() {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        for p in [
            Purpose::WeatherQuery,
            Purpose::WeatherCredentialedQuery,
            Purpose::WeatherLocation,
            Purpose::WeatherAlertNotification,
            Purpose::ReferenceUpdate,
            Purpose::AppUpdate,
            Purpose::AiModelTest,
            Purpose::AiAnalysis,
            Purpose::MobileSync,
        ] {
            let (s, req) = test_request(p);
            assert!(decide(&PolicySnapshot::unconfigured(s.now), &req).is_err());
        }
        for p in [
            Purpose::ReferenceUpdate,
            Purpose::AppUpdate,
            Purpose::MobileSync,
        ] {
            let (s, r) = test_request(p);
            assert!(decide(&s, &r).is_err());
        }
    }
    #[test]
    fn weather_confers_no_ai_and_os_location_is_independent() {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let (mut s, req) = test_request(Purpose::WeatherQuery);
        s.confirmed = None;
        assert!(decide(&s, &req).is_ok());
        let (_, ai) = test_request(Purpose::AiAnalysis);
        assert!(decide(&s, &ai).is_err());
        let (mut loc, r) = test_request(Purpose::WeatherLocation);
        loc.os_location_allowed = false;
        assert!(decide(&loc, &r).is_err());
        loc.os_location_allowed = true;
        assert_eq!(
            decide(&loc, &r).unwrap().purpose(),
            Purpose::WeatherLocation
        );
    }
    #[test]
    fn pause_resume_invalidates_old_work_and_does_not_enable_anything() {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let (mut s, mut req) = test_request(Purpose::WeatherQuery);
        let g = decide(&s, &req).unwrap();
        s.pause.set(true).unwrap();
        assert!(check_stamp(&g, &s).is_err());
        s.pause.set(false).unwrap();
        assert!(check_stamp(&g, &s).is_err());
        req.binding.device_epoch = s.pause.epoch();
        s.binding = Some(req.binding.clone());
        assert!(decide(&s, &req).is_ok());
        s.enabled = false;
        assert!(decide(&s, &req).is_err());
    }
    #[test]
    fn ai_requires_matching_immutable_confirmation_even_on_loopback() {
        let (mut s, mut r) = test_request(Purpose::AiAnalysis);
        r.binding.target = Target::Service("http://127.0.0.1:11434".into());
        s.binding = Some(r.binding.clone());
        s.confirmed = None;
        assert!(decide(&s, &r).is_err());
        s.confirmed = Some(r.clone());
        let g = decide(&s, &r).unwrap();
        assert_eq!(g.task_id(), 123);
        assert!(check_stamp(&g, &s).is_ok());
        r.request_digest[0] ^= 1;
        assert!(decide(&s, &r).is_err());
        s.confirmed = Some(r);
        assert!(check_stamp(&g, &s).is_err());
    }
    #[test]
    fn probe_cannot_be_health_payload_and_private_scope_never_allowed() {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        for (p, payload) in [
            (Purpose::AiModelTest, Payload::ConfirmedFacts),
            (Purpose::AiAnalysis, Payload::Private),
            (Purpose::WeatherQuery, Payload::ConfirmedFacts),
            (Purpose::WeatherAlertNotification, Payload::PublicCity),
        ] {
            let (mut s, mut r) = test_request(p);
            r.payload = payload;
            s.confirmed = Some(r.clone());
            assert!(decide(&s, &r).is_err());
        }
        let (mut s, r) = test_request(Purpose::AiModelTest);
        s.confirmed = None;
        assert!(decide(&s, &r).is_err());
    }
    #[test]
    fn every_binding_field_is_rechecked_before_delivery() {
        let (s, r) = test_request(Purpose::AiAnalysis);
        let grant = decide(&s, &r).unwrap();
        let mut edits: Vec<fn(&mut Binding)> = vec![
            |b| b.installation += 1,
            |b| b.device_epoch += 1,
            |b| b.service += 1,
            |b| b.endpoint_revision += 1,
            |b| b.secret_revision += 1,
            |b| b.consent_revision += 1,
            |b| b.target = Target::Service("https://changed.invalid".into()),
            |b| b.purpose = Purpose::AiModelTest,
        ];
        edits.extend([
            (|b: &mut Binding| {
                if let Authority::Member { account, .. } = &mut b.actor {
                    *account += 1
                }
            }) as fn(&mut Binding),
            |b| {
                if let Authority::Member { principal, .. } = &mut b.actor {
                    *principal += 1
                }
            },
            |b| {
                if let Authority::Member { member, .. } = &mut b.actor {
                    *member += 1
                }
            },
            |b| {
                if let Authority::Member { generation, .. } = &mut b.actor {
                    *generation += 1
                }
            },
            |b| {
                if let Authority::Member {
                    policy_revision, ..
                } = &mut b.actor
                {
                    *policy_revision += 1
                }
            },
        ]);
        for edit in edits {
            let mut s2 = s.clone();
            edit(s2.binding.as_mut().unwrap());
            assert!(check_stamp(&grant, &s2).is_err());
        }
        let mut switched = s.clone();
        switched.binding = None;
        assert!(check_stamp(&grant, &switched).is_err());
        let mut changed = s.clone();
        changed.confirmed.as_mut().unwrap().task_id += 1;
        assert!(check_stamp(&grant, &changed).is_err());
    }
    #[test]
    fn missing_session_and_exact_expiry_never_extend_preview() {
        let (mut s, r) = test_request(Purpose::AiAnalysis);
        let g = decide(&s, &r).unwrap();
        s.authority_expires_at = None;
        assert!(check_stamp(&g, &s).is_err());
        s.authority_expires_at = Some(s.now + Duration::from_secs(200));
        s.now = r.expires_at;
        assert_eq!(check_stamp(&g, &s), Err(crate::error_codes::AI_TIMEOUT));
        let (mut s, r) = test_request(Purpose::AiModelTest);
        s.now = s.authority_expires_at.unwrap();
        assert!(decide(&s, &r).is_err());
    }
    #[test]
    fn local_actions_cannot_become_requests_and_zero_ids_are_not_authority() {
        for p in [Purpose::WeatherLocation, Purpose::WeatherAlertNotification] {
            let (mut s, mut r) = test_request(p);
            r.binding.target = Target::Service("https://p4.invalid".into());
            s.binding = Some(r.binding.clone());
            assert!(decide(&s, &r).is_err());
        }
        let (mut s, mut r) = test_request(Purpose::AiAnalysis);
        r.task_id = 0;
        s.confirmed = Some(r.clone());
        assert!(decide(&s, &r).is_err());
        r.task_id = 10;
        r.binding.actor = Authority::Device;
        s.binding = Some(r.binding.clone());
        s.confirmed = Some(r.clone());
        assert!(decide(&s, &r).is_err());
    }

    #[test]
    fn original_native_lease_cannot_be_extended_and_actual_bytes_must_match() {
        let (mut s, mut r) = test_request_for(Purpose::AiAnalysis, 892);
        let g = decide(&s, &r).unwrap();
        assert!(g.verify_request(&r).is_ok());
        r.request_digest[1] ^= 1;
        assert!(g.verify_request(&r).is_err());
        s.now = s.authority_expires_at.unwrap();
        s.authority_expires_at = Some(s.now + Duration::from_secs(5));
        assert_eq!(check_stamp(&g, &s), Err(crate::error_codes::AI_TIMEOUT));
    }
    #[test]
    fn pause_overflow_remains_closed() {
        let mut gate = PauseGate {
            paused: false,
            epoch: u64::MAX,
        };
        assert!(gate.set(true).is_err());
        assert!(gate.paused);
        assert!(gate.set(false).is_err());
        assert!(gate.paused);
    }

    #[test]
    fn device_invalidation_does_not_flip_preference_or_authorize_a_new_target() {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let (mut s, mut r) = test_request(Purpose::WeatherQuery);
        let g = decide(&s, &r).unwrap();
        s.invalidate_device().unwrap();
        assert!(s.enabled);
        assert!(check_stamp(&g, &s).is_err());
        assert!(decide(&s, &r).is_err());
        r.binding.device_epoch = s.pause.epoch();
        s.binding = Some(r.binding.clone());
        assert!(decide(&s, &r).is_ok());
        r.binding.target = Target::Service("https://not-the-configured-service.invalid".into());
        assert!(decide(&s, &r).is_err());
    }
}
