//! Windows location candidate owner. The only result of a completed fix is a
//! city proposal; normal settings CAS remains the only path to persist a city.
use crate::{
    accounts::AccountNetworkAuthority,
    error_codes as ec,
    network_policy::{grants::Authority, installation},
    p4_device_settings::City,
    p4_weather::location::{
        LocationContext, LocationFlow, LocationIssue, LocationScope, LocationTicket, OsAccess,
        PositionFix,
    },
    Accounts, Result,
};
use serde::Serialize;
use std::{
    sync::Mutex,
    time::{Duration, Instant, SystemTime},
};

const PREPARE_LIMIT: Duration = Duration::from_secs(15);
const TASK_LIMIT: Duration = Duration::from_secs(90);
const RECEIPT_LIMIT: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
enum Status {
    Proposed,
    PermissionDenied,
    Unavailable,
    UnsupportedVicinity,
    Timeout,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct P4LocationProposal {
    status: Status,
    city: Option<City>,
    revision: u64,
    #[serde(skip)]
    expires: Instant,
}
impl P4LocationProposal {
    pub fn check_current(&self, current: &crate::P4DeviceSettings) -> Result<()> {
        if Instant::now() >= self.expires {
            return Err(ec::AI_TIMEOUT);
        }
        if current.location_revision() != Some(self.revision) {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        Ok(())
    }
}
#[derive(Serialize)]
pub struct P4LocationPreview {
    ticket: String,
    revision: u64,
}
enum Phase {
    Prepared,
    Prompt(LocationTicket),
    Fix(LocationTicket),
    Delivered(P4LocationProposal),
}

struct Task {
    ticket: String,
    token: String,
    auth: AccountNetworkAuthority,
    scope: LocationScope,
    prepare_by: Instant,
    expires: Instant,
    flow: LocationFlow,
    phase: Phase,
}

impl Task {
    fn context(&self, a: &mut Accounts, token: &str, epoch: u64) -> Result<LocationContext> {
        if token != self.token || epoch != self.scope.device_epoch {
            return Err(ec::SESSION_LOCKED);
        }
        if Instant::now() >= self.expires {
            return Err(ec::AI_TIMEOUT);
        }
        a.revalidate_account(&self.auth)?;
        let revision = a
            .p4_device_settings(token, None)?
            .location_revision()
            .ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
        if revision != self.scope.settings_revision
            || installation::read(a.network_root())? != Some(self.scope.installation)
        {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        let (Authority::Account { generation, .. }, deadline) =
            a.network_account_binding(&self.auth, revision)?
        else {
            return Err(ec::SESSION_LOCKED);
        };
        if generation != self.scope.session_generation {
            return Err(ec::SESSION_LOCKED);
        }
        Ok(LocationContext {
            scope: self.scope,
            weather_enabled: true,
            auto_locate: true,
            network_paused: false,
            session_deadline: deadline.min(self.expires),
        })
    }
    fn finish(&mut self, status: Status, city: Option<City>) -> Progress {
        self.flow.invalidate();
        // A watchdog cleans up OS resources, but cannot define the deadline:
        // a delayed worker must not extend native authority to deliver a city.
        let now = Instant::now();
        self.expires = self
            .expires
            .min(now.checked_add(RECEIPT_LIMIT).unwrap_or(now));
        let result = P4LocationProposal {
            status,
            city,
            revision: self.scope.settings_revision,
            expires: self.expires,
        };
        self.phase = Phase::Delivered(result.clone());
        Progress::Complete(result)
    }
    fn failure(&mut self, issue: LocationIssue) -> Result<Progress> {
        match issue {
            LocationIssue::PermissionDenied => Ok(self.finish(Status::PermissionDenied, None)),
            LocationIssue::PermissionUnavailable => Ok(self.finish(Status::Unavailable, None)),
            LocationIssue::InvalidFix
            | LocationIssue::StaleFix
            | LocationIssue::UnsupportedVicinity => {
                Ok(self.finish(Status::UnsupportedVicinity, None))
            }
            LocationIssue::Expired => Ok(self.finish(Status::Timeout, None)),
            LocationIssue::NotForeground => Err(ec::APP_WINDOW_UNAVAILABLE),
            LocationIssue::Disabled
            | LocationIssue::Busy
            | LocationIssue::Revoked
            | LocationIssue::OutOfSequence => Err(ec::AI_AUTHORIZATION_CHANGED),
        }
    }
}

enum Step {
    Begin(bool),
    Prompt,
    Access(OsAccess),
    Fix(OsAccess),
    Position(OsAccess, PositionFix, SystemTime),
    Failed(Status),
}
enum Progress {
    Pending(Instant),
    Complete(P4LocationProposal),
}

#[derive(Default)]
pub struct P4LocationRuntime(Mutex<Option<Task>>);
impl P4LocationRuntime {
    pub fn prepare(
        &self,
        accounts: &Mutex<Accounts>,
        token: &str,
        expected_revision: u64,
        epoch: u64,
        guard: &dyn Fn() -> Result<()>,
    ) -> Result<P4LocationPreview> {
        guard()?;
        let mut a = accounts.lock().map_err(|_| ec::STORAGE_FAILED)?;
        let auth = a.capture_account(token)?;
        let revision = a
            .p4_device_settings(token, None)?
            .location_revision()
            .ok_or(ec::AI_PERMISSION_DENIED)?;
        if revision != expected_revision {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        // Use the common missing-installation/credential-metadata guard. This
        // only checks SQLCipher metadata; location never reads or stores a Key.
        const LOCATION_SERVICE: u128 = u128::from_be_bytes(*b"p4-location-v1  ");
        a.with_credential_scope(&auth, LOCATION_SERVICE, true, |_, _, g| g.check())?;
        let install = installation::read(a.network_root())?.ok_or(ec::STORAGE_FAILED)?;
        let (Authority::Account { generation, .. }, deadline) =
            a.network_account_binding(&auth, revision)?
        else {
            return Err(ec::SESSION_LOCKED);
        };
        let now = Instant::now();
        let mut active = self.0.lock().map_err(|_| ec::STORAGE_FAILED)?;
        guard()?;
        // Do not silently supersede a running OS operation.
        if active
            .as_ref()
            .is_some_and(|t| t.expires > now && matches!(t.phase, Phase::Prompt(_) | Phase::Fix(_)))
        {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        let ticket = crate::id()?;
        *active = Some(Task {
            ticket: ticket.clone(),
            token: token.to_owned(),
            auth,
            scope: LocationScope {
                installation: install,
                device_epoch: epoch,
                settings_revision: revision,
                session_generation: generation,
            },
            prepare_by: now
                .checked_add(PREPARE_LIMIT)
                .ok_or(ec::AI_TIMEOUT)?
                .min(deadline),
            expires: now
                .checked_add(TASK_LIMIT)
                .ok_or(ec::AI_TIMEOUT)?
                .min(deadline),
            flow: LocationFlow::default(),
            phase: Phase::Prepared,
        });
        Ok(P4LocationPreview { ticket, revision })
    }

    fn advance(
        &self,
        accounts: &Mutex<Accounts>,
        token: &str,
        ticket: &str,
        epoch: u64,
        guard: &dyn Fn() -> Result<()>,
        step: Step,
    ) -> Result<Progress> {
        guard()?;
        let mut a = accounts.try_lock().map_err(|_| ec::STORAGE_FAILED)?;
        let mut active = self.0.lock().map_err(|_| ec::STORAGE_FAILED)?;
        if !active
            .as_ref()
            .is_some_and(|t| t.ticket == ticket && t.token == token)
        {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        let mut task = active.take().ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
        let c = task.context(&mut a, token, epoch)?;
        let now = Instant::now();
        let result = match (&task.phase, step) {
            (Phase::Prepared, Step::Begin(foreground)) => {
                if now >= task.prepare_by {
                    return Err(ec::AI_TIMEOUT);
                }
                match task.flow.begin(c, now, foreground) {
                    Ok(id) => {
                        task.phase = Phase::Prompt(id);
                        task.flow
                            .access_prompt_deadline(id, c, now)
                            .map(Progress::Pending)
                    }
                    Err(e) => Err(e),
                }
            }
            (Phase::Prompt(id), Step::Prompt) => task
                .flow
                .access_prompt_deadline(*id, c, now)
                .map(Progress::Pending),
            (Phase::Prompt(id), Step::Access(access)) => {
                let id = *id;
                match task.flow.access_result(id, c, now, access) {
                    Ok(()) => {
                        task.phase = Phase::Fix(id);
                        task.flow
                            .position_deadline(id, c, now, access)
                            .map(Progress::Pending)
                    }
                    Err(e) => Err(e),
                }
            }
            (Phase::Fix(id), Step::Fix(access)) => task
                .flow
                .position_deadline(*id, c, now, access)
                .map(Progress::Pending),
            (Phase::Fix(id), Step::Position(access, fix, wall_now)) => {
                match task
                    .flow
                    .position_result(*id, c, now, wall_now, access, fix)
                {
                    Ok(city) => Ok(task.finish(Status::Proposed, Some(city))),
                    Err(e) => Err(e),
                }
            }
            (Phase::Prompt(_) | Phase::Fix(_), Step::Failed(status))
                if status != Status::Proposed =>
            {
                Ok(task.finish(status, None))
            }
            _ => Err(LocationIssue::OutOfSequence),
        };
        let progress = match result {
            Ok(p) => p,
            Err(e) => task.failure(e)?,
        };
        a.revalidate_account(&task.auth)?;
        guard()?;
        *active = Some(task);
        Ok(progress)
    }

    /// A matching native result is withheld if any account, settings or OS
    /// barrier changed while it queued for IPC. Consume the receipt only once.
    pub fn validate_delivery(
        &self,
        accounts: &Mutex<Accounts>,
        token: &str,
        ticket: &str,
        epoch: u64,
        proposal: &P4LocationProposal,
        guard: &dyn Fn() -> Result<()>,
    ) -> Result<()> {
        guard()?;
        let mut a = accounts.try_lock().map_err(|_| ec::STORAGE_FAILED)?;
        let mut active = self.0.lock().map_err(|_| ec::STORAGE_FAILED)?;
        if !active
            .as_ref()
            .is_some_and(|t| t.token == token && t.ticket == ticket)
        {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        let task = active.take().ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
        task.context(&mut a, token, epoch)?;
        if !matches!(&task.phase,Phase::Delivered(p) if p==proposal) {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        guard()
    }
    pub fn cancel(
        &self,
        accounts: &Mutex<Accounts>,
        token: &str,
        ticket: &str,
        epoch: u64,
    ) -> Result<()> {
        let mut a = accounts.lock().map_err(|_| ec::STORAGE_FAILED)?;
        let mut active = self.0.lock().map_err(|_| ec::STORAGE_FAILED)?;
        let task = active
            .as_ref()
            .filter(|t| t.token == token && t.ticket == ticket)
            .ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
        task.context(&mut a, token, epoch)?;
        *active = None;
        Ok(())
    }
    fn abort_matching(&self, ticket: &str) {
        if let Ok(mut active) = self.0.lock() {
            if active.as_ref().is_some_and(|t| t.ticket == ticket) {
                *active = None;
            }
        }
    }
    pub fn invalidate(&self) {
        if let Ok(mut active) = self.0.lock() {
            *active = None;
        }
    }
    pub fn prune_expired(&self) {
        if let Ok(mut active) = self.0.lock() {
            let now = Instant::now();
            if active.as_ref().is_some_and(|t| {
                t.expires <= now || (matches!(t.phase, Phase::Prepared) && t.prepare_by <= now)
            }) {
                *active = None;
            }
        }
    }
}

#[cfg(all(windows, debug_assertions, feature = "p4-location-candidate"))]
#[path = "p4_location_runtime/windows.rs"]
mod windows;

#[cfg(test)]
mod tests;
