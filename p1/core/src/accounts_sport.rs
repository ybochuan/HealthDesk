//! Test-only T02 owner-bound FIT preview. No writes, IPC, migration, file access or transport.
use super::*;
use std::collections::HashMap;
use zeroize::Zeroizing;

#[path = "sport/parsers/fit.rs"]
mod fit;
#[path = "accounts_sport_tests.rs"]
mod tests;

const MAX_FILE_BYTES: usize = 4 * 1024 * 1024;
const MAX_STAGE_BYTES: usize = 16 * 1024 * 1024;
const MAX_TICKETS: usize = 20;
const MAX_POINTS: usize = 4096;
const MAX_STAGE_POINTS: usize = 16384;
const TTL: Duration = Duration::from_secs(300);

// No inferred local timezone or renderer-provided offset. This slice accepts only
// explicit UTC confirmation and never offers a persisted or committable operation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DayConfirmation {
    Unknown,
    ConfirmedUtc,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct SportPreview {
    ticket: String,
    version: u8,
    day: DayConfirmation,
    source_id: [u8; 32],
    file_hash: [u8; 32],
    fact_hash: [u8; 32],
    history_hash: [u8; 32],
    start_utc_ms: u64,
    end_utc_ms: u64,
    elapsed_ms: u64,
    timer_ms: u64,
    distance_cm: Option<u32>,
    points: usize,
}

struct Held {
    authority: MemberAuthority,
    deadline: Instant,
    raw: Zeroizing<Vec<u8>>,
    preview: SportPreview,
}
impl Held {
    fn check_delivery(&self, now: Instant) -> Result<()> {
        if now >= self.deadline { return Err(ec::SESSION_LOCKED); }
        self.authority.check()
    }
}

// This belongs to one synthetic candidate Opened, not Accounts or a standalone
// scratch database. The Opened lifetime drops it on lock, exit and member change.
#[derive(Default)]
pub(crate) struct SportPending {
    tickets: HashMap<String, Held>,
}

impl SportPending {
    pub(crate) fn prune(&mut self) {
        let now = Instant::now();
        self.tickets.retain(|_, held| {
            held.check_delivery(now).is_ok()
        });
    }

    fn check_room(&self, bytes: usize, points: usize) -> Result<()> {
        let staged_bytes: usize = self.tickets.values().map(|p| p.raw.len()).sum();
        let staged_points: usize = self.tickets.values().map(|p| p.preview.points).sum();
        if bytes == 0
            || bytes > MAX_FILE_BYTES
            || points > MAX_POINTS
            || self.tickets.len() >= MAX_TICKETS
            || staged_bytes.checked_add(bytes).is_none_or(|n| n > MAX_STAGE_BYTES)
            || staged_points.checked_add(points).is_none_or(|n| n > MAX_STAGE_POINTS)
        {
            return Err(ec::INPUT_INVALID);
        }
        Ok(())
    }
}

fn hash(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

fn activity_history_hash(db: &Connection) -> Result<[u8; 32]> {
    // Reuse the original validated ActivityEvent replay. Do not write derived
    // indexes or make a persistent source duplicate judgement in T02.
    Ok(hash(&serde_json::to_vec(&activity::list(db, None)?).storage()?))
}

fn same_authority(a: &MemberAuthority, b: &MemberAuthority) -> bool {
    a.account == b.account
        && a.actor == b.actor
        && a.member == b.member
        && a.epoch == b.epoch
        && a.token == b.token
}

fn inspect_bytes(
    a: &MemberAuthority,
    raw: &[u8],
    day: DayConfirmation,
    history_hash: [u8; 32],
    ticket: String,
) -> Result<SportPreview> {
    if day != DayConfirmation::ConfirmedUtc || raw.is_empty() || raw.len() > MAX_FILE_BYTES {
        return Err(ec::INPUT_INVALID);
    }
    let session = fit::parse(raw).ok_or(ec::INPUT_INVALID)?;
    if session.samples.len() > MAX_POINTS {
        return Err(ec::INPUT_INVALID);
    }
    let file_hash = hash(raw);
    let fact_hash = hash(fit::canonical(&session).as_bytes());
    // Stable only in the current native owner scope. A volatile ticket, actor,
    // member epoch or device claim must not become persistent origin identity.
    // A future authorized restore needs its own provenance mapping.
    let source_id = hash(&serde_json::to_vec(&(
        "healthdesk-sport-file-v1",
        &a.account,
        &a.member,
        "FIT",
        "session/0",
        file_hash,
    )).storage()?);
    Ok(SportPreview {
        ticket,
        version: 1,
        day,
        source_id,
        file_hash,
        fact_hash,
        history_hash,
        start_utc_ms: session.span.start_ms,
        end_utc_ms: session.span.end_ms,
        elapsed_ms: session.span.end_ms.checked_sub(session.span.start_ms).ok_or(ec::INPUT_INVALID)?,
        timer_ms: session.span.timer_ms,
        distance_cm: session.distance_cm,
        points: session.samples.len(),
    })
}

impl Accounts {
    fn sport_preview_utc(&mut self, token: &str, raw: &[u8], day: DayConfirmation) -> Result<SportPreview> {
        self.sport_preview_with_hook(token, raw, day, || {})
    }

    // This hook is emitted only in the candidate test module; it lets a real
    // AccessBarrier invalidate across threads between decode and delivery.
    fn sport_preview_with_hook(
        &mut self,
        token: &str,
        raw: &[u8],
        day: DayConfirmation,
        after_decode: impl FnOnce(),
    ) -> Result<SportPreview> {
        let authority = self.capture_member(token)?;
        self.revalidate_member(&authority)?;
        let deadline = Instant::now() + TTL;
        let history_hash = {
            let opened = self.current()?.checked(token)?;
            opened.sport_pending.prune();
            opened.sport_pending.check_room(raw.len(), 0)?;
            activity_history_hash(&opened.db)?
        };
        let preview = inspect_bytes(&authority, raw, day, history_hash, id()?)?;
        after_decode();
        self.revalidate_member(&authority)?;
        let opened = self.current()?.checked(token)?;
        if activity_history_hash(&opened.db)? != history_hash {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        opened.sport_pending.prune();
        opened.sport_pending.check_room(raw.len(), preview.points)?;
        if Instant::now() >= deadline || opened.sport_pending.tickets.contains_key(&preview.ticket) {
            return Err(ec::SESSION_LOCKED);
        }
        authority.check()?;
        let held = Held {
            authority,
            deadline,
            raw: Zeroizing::new(raw.to_vec()),
            preview: preview.clone(),
        };
        // Recheck after copying raw bytes, immediately before delivering.
        held.check_delivery(Instant::now())?;
        opened.sport_pending.tickets.insert(preview.ticket.clone(), held);
        let checked = opened.sport_pending.tickets.get(&preview.ticket)
            .ok_or(ec::SESSION_LOCKED)?.check_delivery(Instant::now());
        if let Err(e) = checked {
            opened.sport_pending.tickets.remove(&preview.ticket);
            return Err(e);
        }
        Ok(preview)
    }

    fn sport_inspect(&mut self, token: &str, ticket: &str) -> Result<SportPreview> {
        let authority = self.capture_member(token)?;
        self.revalidate_member(&authority)?;
        let (preview, deadline) = {
            let opened = self.current()?.checked(token)?;
            opened.sport_pending.prune();
            let checked = (|| {
                let held = opened.sport_pending.tickets.get(ticket).ok_or(ec::SESSION_LOCKED)?;
                held.check_delivery(Instant::now())?;
                if !same_authority(&held.authority, &authority) || held.preview.ticket != ticket {
                    return Err(ec::SESSION_LOCKED);
                }
                let history = activity_history_hash(&opened.db)?;
                if history != held.preview.history_hash {
                    return Err(ec::RECORD_REVISION_CONFLICT);
                }
                let rebuilt = inspect_bytes(&held.authority, &held.raw, held.preview.day, history, ticket.to_owned())?;
                if rebuilt != held.preview {
                    return Err(ec::INPUT_INVALID);
                }
                held.check_delivery(Instant::now())?;
                Ok((rebuilt, held.deadline))
            })();
            if checked.is_err() {
                // Corrupt, stale or unauthorized work must not retain raw bytes.
                opened.sport_pending.tickets.remove(ticket);
            }
            checked?
        };
        self.revalidate_member(&authority)?;
        if Instant::now() >= deadline {
            self.current()?.checked(token)?.sport_pending.tickets.remove(ticket);
            return Err(ec::SESSION_LOCKED);
        }
        authority.check()?;
        Ok(preview)
    }

    fn sport_cancel(&mut self, token: &str, ticket: &str) -> Result<()> {
        let authority = self.capture_member(token)?;
        self.revalidate_member(&authority)?;
        {
            let opened = self.current()?.checked(token)?;
            opened.sport_pending.prune();
            let held = opened.sport_pending.tickets.get(ticket).ok_or(ec::SESSION_LOCKED)?;
            held.authority.check()?;
            if !same_authority(&held.authority, &authority) {
                return Err(ec::SESSION_LOCKED);
            }
            opened.sport_pending.tickets.remove(ticket);
        }
        self.revalidate_member(&authority)
    }
}
