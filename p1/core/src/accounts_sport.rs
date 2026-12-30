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

// No inferred local timezone, unknown zero-offset, DST or renderer-derived evidence.
// Fixed offsets are a native confirmation of the actual local start date;
// this test-only slice never offers a persisted or committable operation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DayConfirmation {
    Unknown,
    ConfirmedUtc,
    ConfirmedFixed { offset_minutes: i32, local_start: chrono::NaiveDate },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct DayProjection {
    rule_version: u8,
    offset_minutes: i32,
    start_minute: i64,
    end_minute: i64,
    start_local_date: String,
    end_local_date: String,
    exact_start_local_date: String,
    exact_end_local_date: String,
    midnight_utc_minutes: Vec<i64>,
    distance_km: Option<String>,
}

fn project_day(start_ms: u64, end_ms: u64, distance_cm: Option<u32>, day: DayConfirmation) -> Result<DayProjection> {
    let elapsed = end_ms.checked_sub(start_ms).filter(|n| (1..=604800000).contains(n)).ok_or(ec::INPUT_INVALID)?;
    if distance_cm.is_some_and(|n| n > 1000000000) { return Err(ec::INPUT_INVALID); }
    let (offset, confirmed) = match day {
        DayConfirmation::ConfirmedUtc => (0, None),
        DayConfirmation::ConfirmedFixed { offset_minutes, local_start }
            if (-840..=840).contains(&offset_minutes) && offset_minutes != 0 =>
            (offset_minutes, Some(local_start)),
        _ => return Err(ec::INPUT_INVALID),
    };
    let local_date = |ms: u64| -> Result<chrono::NaiveDate> {
        let utc = chrono::DateTime::<chrono::Utc>::from_timestamp_millis(
            i64::try_from(ms).map_err(|_| ec::INPUT_INVALID)?
        ).ok_or(ec::INPUT_INVALID)?;
        utc.naive_utc().checked_add_signed(chrono::TimeDelta::minutes(i64::from(offset)))
            .map(|dt| dt.date()).ok_or(ec::INPUT_INVALID)
    };
    let exact_start = local_date(start_ms)?;
    let exact_end = local_date(end_ms)?;
    if confirmed.is_some_and(|date| date != exact_start) {
        return Err(ec::INPUT_INVALID);
    }
    // Keep the existing TCX display projection, not the source's exact duration.
    let start_minute = i64::try_from(start_ms / 60000).map_err(|_| ec::INPUT_INVALID)?;
    let rounded_minutes = i64::try_from(((elapsed + 30000) / 60000).max(1)).map_err(|_| ec::INPUT_INVALID)?;
    let end_minute = start_minute.checked_add(rounded_minutes).ok_or(ec::INPUT_INVALID)?;
    let projected_date = |minute: i64| -> Result<String> {
        let ms = minute.checked_mul(60000).and_then(|v| u64::try_from(v).ok()).ok_or(ec::INPUT_INVALID)?;
        Ok(local_date(ms)?.format("%Y-%m-%d").to_string())
    };
    let first = start_minute.checked_add(i64::from(offset)).ok_or(ec::INPUT_INVALID)?.div_euclid(1440);
    let last = end_minute.checked_add(i64::from(offset)).ok_or(ec::INPUT_INVALID)?.div_euclid(1440);
    let midnight_utc_minutes = ((first + 1)..=last).map(|d| {
        d.checked_mul(1440).and_then(|v| v.checked_sub(i64::from(offset))).ok_or(ec::INPUT_INVALID)
    }).collect::<Result<Vec<_>>>()?;
    // Keep missing distance separate from zero, and round exact cm to display metres.
    let distance_km = distance_cm.map(|cm| {
        let m = (u64::from(cm) + 50) / 100;
        format!("{}.{:03}", m / 1000, m % 1000)
    });
    Ok(DayProjection {
        rule_version: 1, offset_minutes: offset, start_minute, end_minute,
        start_local_date: projected_date(start_minute)?,
        end_local_date: projected_date(end_minute)?,
        exact_start_local_date: exact_start.format("%Y-%m-%d").to_string(),
        exact_end_local_date: exact_end.format("%Y-%m-%d").to_string(),
        midnight_utc_minutes, distance_km,
    })
}

// No persisted sport source table or restore provenance exists in this layout.
// This deliberately cannot represent a positive persisted duplicate/commit proof.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PersistedFitReview { Unknown }

#[derive(Clone, Debug, Eq, PartialEq)]
struct SportReview {
    exact_staged_duplicate: bool,
    staged_source_conflict: bool,
    possible_staged_duplicate: bool,
    staged_projection_overlap: bool,
    legacy_projection_overlap: bool,
    persisted_fit: PersistedFitReview,
}

fn overlaps(a: (i64, i64), b: (i64, i64)) -> bool {
    a.0 < b.1 && b.0 < a.1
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
    projection: DayProjection,
    projection_digest: [u8; 32],
    start_utc_ms: u64,
    end_utc_ms: u64,
    elapsed_ms: u64,
    timer_ms: u64,
    distance_cm: Option<u32>,
    points: usize,
}

// T03-A staged proof vocabulary, not a durable ActivityEvent/source ref.
// Never serialized by production, accepted by the old ActivityEvent, or used
// to authorize commit/retry. Persistent source reconciliation remains Unknown.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StagedSportRef {
    schema_version: u8,
    source_revision: u32,
    parser_version: u8,
    source_kind: String,
    locator: String,
    source_id: [u8; 32],
    file_hash: [u8; 32],
    fact_hash: [u8; 32],
    projection_digest: [u8; 32],
}
impl StagedSportRef {
    fn from_preview(p: &SportPreview) -> Self {
        Self {
            schema_version: 1, source_revision: 1, parser_version: p.version,
            source_kind: "FIT".into(), locator: "session/0".into(),
            source_id: p.source_id, file_hash: p.file_hash, fact_hash: p.fact_hash,
            projection_digest: p.projection_digest,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RefProbeMode { ProofOnly, RejectLegacyPayload }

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
    if day == DayConfirmation::Unknown || raw.is_empty() || raw.len() > MAX_FILE_BYTES {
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
    let projection = project_day(session.span.start_ms, session.span.end_ms, session.distance_cm, day)?;
    let projection_digest = hash(&serde_json::to_vec(&(
        "healthdesk-sport-day-projection-v1", source_id, file_hash, fact_hash, &projection,
    )).storage()?);
    Ok(SportPreview {
        ticket,
        version: 1,
        day,
        source_id,
        file_hash,
        fact_hash,
        history_hash,
        projection,
        projection_digest,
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

    fn sport_review(&mut self, token: &str, ticket: &str) -> Result<SportReview> {
        self.sport_review_with_hook(token, ticket, |_| Ok(()))
    }

    fn sport_review_with_hook(
        &mut self, token: &str, ticket: &str,
        after_comparison: impl FnOnce(&mut Accounts) -> Result<()>,
    ) -> Result<SportReview> {
        let preview = self.sport_inspect(token, ticket)?;
        let authority = self.capture_member(token)?;
        self.revalidate_member(&authority)?;
        let (review, compared, selected_deadline) = {
            let opened = self.current()?.checked(token)?;
            opened.sport_pending.prune();
            let events = activity::list(&opened.db, None)?;
            let history = hash(&serde_json::to_vec(&events).storage()?);
            // Old history is no longer a valid review ticket. Only ephemeral,
            // zeroizing stage entries are affected; the actual journal is untouched.
            opened.sport_pending.tickets.retain(|_, held| held.preview.history_hash == history);
            if history != preview.history_hash {
                return Err(ec::RECORD_REVISION_CONFLICT);
            }
            let selected_deadline = {
                let held = opened.sport_pending.tickets.get(ticket).ok_or(ec::SESSION_LOCKED)?;
                held.check_delivery(Instant::now())?;
                if !same_authority(&held.authority, &authority) || held.preview != preview {
                    return Err(ec::SESSION_LOCKED);
                }
                held.deadline
            };
            let range = (preview.projection.start_minute, preview.projection.end_minute);
            let mut review = SportReview {
                exact_staged_duplicate: false,
                staged_source_conflict: false,
                possible_staged_duplicate: false,
                staged_projection_overlap: false,
                legacy_projection_overlap: false,
                persisted_fit: PersistedFitReview::Unknown,
            };
            for row in activity::ordinary_export_records(&events)? {
                if overlaps(range, (row.start.minute()?, row.end.minute()?)) {
                    review.legacy_projection_overlap = true;
                }
            }
            // All comparison tickets are bounded by MAX_TICKETS and the
            // existing byte/point budget. Keep exact immutable stamps and the
            // earliest deadline, rather than treating an old result as valid.
            let other_ids: Vec<_> = opened.sport_pending.tickets.keys()
                .filter(|id| id.as_str() != ticket).cloned().collect();
            let mut compared = Vec::new();
            for other_id in other_ids {
                let checked = (|| {
                    let held = opened.sport_pending.tickets.get(&other_id).ok_or(ec::SESSION_LOCKED)?;
                    held.check_delivery(Instant::now())?;
                    if !same_authority(&held.authority, &authority) || held.preview.ticket != other_id {
                        return Err(ec::SESSION_LOCKED);
                    }
                    let other = inspect_bytes(&held.authority, &held.raw, held.preview.day, history, other_id.clone())?;
                    if other != held.preview { return Err(ec::INPUT_INVALID); }
                    held.check_delivery(Instant::now())?;
                    Ok((other, held.deadline))
                })();
                let (other, deadline) = match checked {
                    Ok(v) => v,
                    Err(e) => {
                        opened.sport_pending.tickets.remove(&other_id);
                        return Err(e);
                    }
                };
                let projected_overlap = overlaps(range, (other.projection.start_minute, other.projection.end_minute));
                review.staged_projection_overlap |= projected_overlap;
                if other.source_id == preview.source_id {
                    if other.version == preview.version && other.file_hash == preview.file_hash
                        && other.fact_hash == preview.fact_hash && other.projection_digest == preview.projection_digest {
                        review.exact_staged_duplicate = true;
                    } else {
                        review.staged_source_conflict = true;
                    }
                } else if other.fact_hash == preview.fact_hash || projected_overlap
                    || (preview.start_utc_ms < other.end_utc_ms && other.start_utc_ms < preview.end_utc_ms) {
                    // Distinct bytes/source never become an exact duplicate.
                    review.possible_staged_duplicate = true;
                }
                compared.push((other_id, other, deadline));
            }
            (review, compared, selected_deadline)
        };
        after_comparison(self)?;
        self.revalidate_member(&authority)?;
        let opened = self.current()?.checked(token)?;
        let history = activity_history_hash(&opened.db)?;
        opened.sport_pending.tickets.retain(|_, held| held.preview.history_hash == history);
        if history != preview.history_hash {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        // An expired/pruned or changed ticket cannot deliver a stale duplicate
        // or a false clean result. A newly staged ticket also requires a rereview.
        if opened.sport_pending.tickets.len() != compared.len() + 1 {
            return Err(ec::SESSION_LOCKED);
        }
        let selected = (|| {
            let held = opened.sport_pending.tickets.get(ticket).ok_or(ec::SESSION_LOCKED)?;
            if !same_authority(&held.authority, &authority) || held.deadline != selected_deadline { return Err(ec::SESSION_LOCKED); }
            if held.preview != preview || hash(&held.raw) != preview.file_hash {
                return Err(ec::INPUT_INVALID);
            }
            held.check_delivery(Instant::now())?;
            Ok(held.deadline)
        })();
        let mut earliest = match selected {
            Ok(deadline) => deadline,
            Err(e) => {
                opened.sport_pending.tickets.remove(ticket);
                return Err(e);
            }
        };
        for (other_id, stamp, deadline) in &compared {
            let checked = (|| {
                let held = opened.sport_pending.tickets.get(other_id).ok_or(ec::SESSION_LOCKED)?;
                if !same_authority(&held.authority, &authority) || held.deadline != *deadline {
                    return Err(ec::SESSION_LOCKED);
                }
                if held.preview != *stamp || hash(&held.raw) != stamp.file_hash {
                    return Err(ec::INPUT_INVALID);
                }
                held.check_delivery(Instant::now())
            })();
            if let Err(e) = checked {
                opened.sport_pending.tickets.remove(other_id);
                return Err(e);
            }
            earliest = earliest.min(*deadline);
        }
        // Rehashing bounded raw bytes can consume time. One final check against
        // the minimum ORIGINAL deadline covers every compared ticket.
        authority.check()?;
        if Instant::now() >= earliest {
            opened.sport_pending.prune();
            return Err(ec::SESSION_LOCKED);
        }
        Ok(review)
    }

    // T03-A deliberately has no commit variant. The only attempted insert
    // below is an illegal old-layout synthetic payload; every path rolls back.
    fn sport_ref_probe(
        &mut self, token: &str, ticket: &str, claim: Option<&StagedSportRef>,
        legacy_tcx_present: bool, mode: RefProbeMode,
    ) -> Result<()> {
        self.sport_ref_probe_with_hook(token, ticket, claim, legacy_tcx_present, mode, || {})
    }

    fn sport_ref_probe_with_hook(
        &mut self, token: &str, ticket: &str, claim: Option<&StagedSportRef>,
        legacy_tcx_present: bool, mode: RefProbeMode, before_rollback: impl FnOnce(),
    ) -> Result<()> {
        // Validate the actual bounded owner ticket before considering a claim.
        let preview = self.sport_inspect(token, ticket)?;
        let authority = self.capture_member(token)?;
        self.revalidate_member(&authority)?;
        let claim = claim.ok_or(ec::INPUT_INVALID)?;
        if legacy_tcx_present { return Err(ec::INPUT_INVALID); }

        let (result, original_deadline) = {
            let opened = self.current()?.checked(token)?;
            let held = opened.sport_pending.tickets.get(ticket).ok_or(ec::SESSION_LOCKED)?;
            held.check_delivery(Instant::now())?;
            if !same_authority(&held.authority, &authority) || held.preview != preview {
                return Err(ec::SESSION_LOCKED);
            }
            let deadline = held.deadline;
            let tx = opened.db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).storage()?;
            let result = (|| {
                if tx.is_autocommit() { return Err(ec::RECORD_STATE_CONFLICT); }
                authority.check()?;
                held.check_delivery(Instant::now())?;
                let events = activity::list(&tx, None)?;
                let history = hash(&serde_json::to_vec(&events).storage()?);
                if history != preview.history_hash { return Err(ec::RECORD_REVISION_CONFLICT); }
                let rebuilt = inspect_bytes(&held.authority, &held.raw, held.preview.day, history, ticket.to_owned())?;
                if rebuilt != held.preview || StagedSportRef::from_preview(&rebuilt) != *claim {
                    return Err(ec::INPUT_INVALID);
                }
                held.check_delivery(Instant::now())?;
                if mode == RefProbeMode::RejectLegacyPayload {
                    // Controlled negative test only: duplicate an actual legacy
                    // fixture payload with one prohibited extra field. It must be
                    // rejected before old ActivityEvent replay, and never commit.
                    let original = events.first().ok_or(ec::INPUT_INVALID)?;
                    let mut bad = serde_json::to_value(original).storage()?;
                    bad.as_object_mut().ok_or(ec::INPUT_INVALID)?
                        .insert("sportRef".into(), serde_json::to_value(claim).storage()?);
                    if serde_json::from_value::<activity::ActivityEvent>(bad.clone()).is_ok() {
                        return Err(ec::RECORD_STATE_CONFLICT);
                    }
                    let before: i64 = tx.query_row("SELECT count(*) FROM activity_events", [], |r| r.get(0)).storage()?;
                    tx.execute("INSERT INTO activity_events(payload) VALUES (?)",
                        [serde_json::to_string(&bad).storage()?]).storage()?;
                    let after: i64 = tx.query_row("SELECT count(*) FROM activity_events", [], |r| r.get(0)).storage()?;
                    if after != before + 1 || activity::list(&tx, None).err() != Some(ec::INPUT_INVALID) {
                        return Err(ec::RECORD_STATE_CONFLICT);
                    }
                }
                before_rollback();
                held.check_delivery(Instant::now())?;
                authority.check()?;
                Ok(())
            })();
            // Even the expected schema rejection above is only a proof inside
            // this transaction. No success or error path commits anything.
            tx.rollback().storage()?;
            (result, deadline)
        };
        // Revalidate also after unsuccessful proof so real revocation locks
        // the member normally. Do not turn any rejection into an OK receipt.
        self.revalidate_member(&authority)?;
        if let Err(e) = result {
            if e == ec::RECORD_REVISION_CONFLICT {
                self.current()?.checked(token)?.sport_pending.tickets.remove(ticket);
            }
            return Err(e);
        }
        let opened = self.current()?.checked(token)?;
        if activity_history_hash(&opened.db)? != preview.history_hash {
            opened.sport_pending.tickets.remove(ticket);
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        let held = opened.sport_pending.tickets.get(ticket).ok_or(ec::SESSION_LOCKED)?;
        if !same_authority(&held.authority, &authority) || held.deadline != original_deadline
            || held.preview != preview {
            return Err(ec::SESSION_LOCKED);
        }
        held.check_delivery(Instant::now())?;
        authority.check()?;
        Ok(())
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

// B3 test-only readproof. The current effective primary is not evidence that
// TCX never existed: both live and retired legacy source counts remain visible
// to the native history review. No positive persisted reference/authorization.
#[derive(Debug,PartialEq,Eq)]
struct LegacyHistoryReadproof {
    revision:usize, active:bool, selected_tcx:bool, live_tcx:usize, retired_tcx:usize,
    persisted_fit:PersistedFitReview,
}
impl Accounts {
    fn sport_history_probe(&mut self, token:&str, ticket:&str, claim:&StagedSportRef, target:&str, expected:usize) -> Result<LegacyHistoryReadproof> {
        let preview=self.sport_inspect(token,ticket)?;
        let authority=self.capture_member(token)?;
        self.revalidate_member(&authority)?;
        let (result,deadline)={
            let opened=self.current()?.checked(token)?;
            let held=opened.sport_pending.tickets.get(ticket).ok_or(ec::SESSION_LOCKED)?;
            held.check_delivery(Instant::now())?;
            if !same_authority(&held.authority,&authority)||held.preview!=preview{return Err(ec::SESSION_LOCKED);}
            let deadline=held.deadline;
            let tx=opened.db.transaction_with_behavior(rusqlite::TransactionBehavior::Deferred).storage()?;
            let result=(||{
                authority.check()?;
                held.check_delivery(Instant::now())?;
                let events=activity::list(&tx,None)?;
                let history=hash(&serde_json::to_vec(&events).storage()?);
                if history!=preview.history_hash{return Err(ec::RECORD_REVISION_CONFLICT);}
                let rebuilt=inspect_bytes(&held.authority,&held.raw,held.preview.day,history,ticket.to_owned())?;
                if rebuilt!=held.preview||StagedSportRef::from_preview(&rebuilt)!=*claim{return Err(ec::INPUT_INVALID);}
                let (revision,active,selected_tcx,live_tcx,retired_tcx)=activity::sport_legacy_history(&events,target,expected)?;
                held.check_delivery(Instant::now())?;
                authority.check()?;
                Ok(LegacyHistoryReadproof{revision,active,selected_tcx,live_tcx,retired_tcx,
                    persisted_fit:PersistedFitReview::Unknown})
            })();
            // Never persist, including on failure: this is a read-only snapshot.
            tx.rollback().storage()?;
            (result,deadline)
        };
        self.revalidate_member(&authority)?;
        let opened=self.current()?.checked(token)?;
        if activity_history_hash(&opened.db)?!=preview.history_hash{
            opened.sport_pending.tickets.remove(ticket);
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        let held=opened.sport_pending.tickets.get(ticket).ok_or(ec::SESSION_LOCKED)?;
        if !same_authority(&held.authority,&authority)||held.deadline!=deadline||held.preview!=preview{
            return Err(ec::SESSION_LOCKED);
        }
        held.check_delivery(Instant::now())?;
        authority.check()?;
        result
    }
}
