//! Installation-local commercial weather budget. No IPC, network, account or secret access.
//! Combined, conservative UTC rolling windows: switching provider never restores allowance.
//! These are local request-start limits, not a vendor invoice/account quota guarantee.
use super::*;
use crate::network_policy::installation::{self, CommercialWeather};
use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};

const STATE: &str = "p4-weather-quota-v1.json";
const LOCK: &str = "p4-weather-quota-v1.lock";
// Separate from pre-existing E1b identity, disposable cache, lock and budget data.
const ENROLLMENT: &str = "p4-weather-quota-enrollment-v1";
const ENROLLED: &str = "healthdesk.p4.weather.quota.enrolled:v2:";
const FORMAT: &str = "healthdesk.p4.weather.request-budget";
const HOUR: i64 = 3600;
const DAY: i64 = 24 * HOUR;
const MONTH: i64 = 31 * DAY;
const DAY_LIMIT: u32 = 120;
const MONTH_LIMIT: u32 = 3600;
const START_GRACE: i64 = 5;
// Upper bound of the native weather job. Even in uncertain delivery, do not
// reclaim the charged hour until this transport margin has fully elapsed.
const REQUEST_JOB_MAX_SECS: i64 = 120;
const MAX_BUCKETS: usize = (MONTH / HOUR) as usize + 2;
const MAX_BYTES: u64 = 64 * 1024;
type QR<T> = std::result::Result<T, QuotaError>;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum QuotaError {
    Unavailable,
    UnsupportedProvider,
    ClockRollback,
    DayLimit,
    MonthLimit,
    Revoked,
    Expired,
}
fn storage<T, E>(r: std::result::Result<T, E>) -> QR<T> {
    r.map_err(|_| QuotaError::Unavailable)
}
fn live(guard: &impl Fn() -> Result<()>) -> QR<()> {
    guard().map_err(|_| QuotaError::Revoked)
}
fn valid_time(t: i64) -> bool {
    (946684800..4102444800).contains(&t)
}
fn now() -> QR<i64> {
    let t = storage(SystemTime::now().duration_since(UNIX_EPOCH))?.as_secs();
    let t = storage(i64::try_from(t))?;
    if !valid_time(t) {
        return Err(QuotaError::Unavailable);
    }
    Ok(t)
}
// Keep the entire cutoff hour, the bounded transport job's full allowance,
// dispatch grace and a second of truncation. An uncertain arrival must not
// release a local debit prematurely; this does not extend the start deadline.
fn cutoff(t: i64, window: i64) -> i64 {
    (t - window - REQUEST_JOB_MAX_SECS - START_GRACE - 1).div_euclid(HOUR)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Bucket {
    hour: i64,
    attempts: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Ledger {
    format: String,
    schema_version: u8,
    revision: u64,
    last_seen: i64,
    installation_id: String,
    buckets: Vec<Bucket>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Disk {
    ledger: Ledger,
    digest: [u8; 32], // detect accidental content damage, not hostile local disk modifications
}
impl Ledger {
    fn new(t: i64, id: u128) -> Self {
        Self {
            format: FORMAT.into(),
            schema_version: 2,
            revision: 1,
            last_seen: t,
            installation_id: format!("{id:032x}"),
            buckets: vec![],
        }
    }
    fn count_since(&self, from: i64) -> u64 {
        self.buckets
            .iter()
            .filter(|b| b.hour >= from)
            .map(|b| u64::from(b.attempts))
            .sum()
    }
    fn valid(&self) -> bool {
        self.format == FORMAT
            && self.schema_version == 2
            && self.installation_id.len() == 32
            && (1..u64::MAX).contains(&self.revision)
            && valid_time(self.last_seen)
            && self.buckets.len() <= MAX_BUCKETS
            && self
                .buckets
                .windows(2)
                .all(|pair| pair[0].hour < pair[1].hour)
            && self.buckets.iter().all(|b| {
                b.attempts > 0
                    && b.attempts <= DAY_LIMIT
                    && (cutoff(self.last_seen, MONTH)..=self.last_seen.div_euclid(HOUR))
                        .contains(&b.hour)
            })
            && self.count_since(i64::MIN) <= u64::from(MONTH_LIMIT)
            && self.count_since(cutoff(self.last_seen, DAY)) <= u64::from(DAY_LIMIT)
    }
    fn digest(&self) -> QR<[u8; 32]> {
        Ok(Sha256::digest(storage(serde_json::to_vec(self))?).into())
    }
    // Even a denied quota read advances the persisted high-water clock. Never lower
    // it, and never prune without a successful durable atomic publication.
    fn update(&mut self, t: i64) -> QR<()> {
        if !valid_time(t) {
            return Err(QuotaError::Unavailable);
        }
        if t < self.last_seen {
            return Err(QuotaError::ClockRollback);
        }
        self.last_seen = t;
        self.buckets.retain(|b| b.hour >= cutoff(t, MONTH));
        if self.count_since(i64::MIN) >= u64::from(MONTH_LIMIT) {
            return Err(QuotaError::MonthLimit);
        }
        if self.count_since(cutoff(t, DAY)) >= u64::from(DAY_LIMIT) {
            return Err(QuotaError::DayLimit);
        }
        let h = t.div_euclid(HOUR);
        if let Some(b) = self.buckets.last_mut().filter(|b| b.hour == h) {
            b.attempts += 1;
        } else {
            self.buckets.push(Bucket {
                hour: h,
                attempts: 1,
            });
        }
        Ok(())
    }
}
fn read_ledger(root: &Path) -> QR<Ledger> {
    let path = root.join(STATE);
    let meta = storage(file_meta(&path))?.ok_or(QuotaError::Unavailable)?;
    if meta.len() == 0 || meta.len() > MAX_BYTES {
        return Err(QuotaError::Unavailable);
    }
    let f = storage(options().open(&path))?;
    storage(verify_handle(&path, &f))?;
    let mut bytes = vec![];
    storage(f.take(MAX_BYTES + 1).read_to_end(&mut bytes))?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(QuotaError::Unavailable);
    }
    let disk: Disk = storage(serde_json::from_slice(&bytes))?;
    if !disk.ledger.valid()
        || disk.ledger.installation_id != format!("{:032x}", claimed_id(root)?)
        || disk.ledger.digest()? != disk.digest
    {
        return Err(QuotaError::Unavailable);
    }
    Ok(disk.ledger)
}
fn claimed_id(root: &Path) -> QR<u128> {
    match storage(installation::commercial_weather(root))? {
        CommercialWeather::Claimed(id) => Ok(id),
        _ => Err(QuotaError::Unavailable),
    }
}
fn enrollment_text(root: &Path) -> QR<String> {
    Ok(format!("{ENROLLED}{:032x}", claimed_id(root)?))
}
fn enrolled(root: &Path) -> QR<()> {
    let expected = enrollment_text(root)?;
    let path = root.join(ENROLLMENT);
    if storage(file_meta(&path))?.is_none_or(|m| m.len() != expected.len() as u64) {
        return Err(QuotaError::Unavailable);
    }
    let mut f = storage(options().open(&path))?;
    storage(verify_handle(&path, &f))?;
    let mut bytes = vec![];
    storage(
        (&mut f)
            .take(expected.len() as u64 + 1)
            .read_to_end(&mut bytes),
    )?;
    if bytes != expected.as_bytes() {
        return Err(QuotaError::Unavailable);
    }
    Ok(())
}
fn mark_enrolled(root: &Path, serial: &File, guard: &impl Fn() -> Result<()>) -> QR<()> {
    storage(checked_root(root))?;
    storage(verify_handle(&root.join(LOCK), serial))?;
    live(guard)?;
    let path = root.join(ENROLLMENT);
    let mut f = storage(options().write(true).create_new(true).open(&path))?;
    storage(verify_handle(&path, &f))?;
    let expected = enrollment_text(root)?;
    storage(f.write_all(expected.as_bytes()))?;
    storage(f.sync_all())?;
    // Keep the distinct durable first-activation evidence before saving allowance.
    #[cfg(unix)]
    storage(File::open(root).and_then(|f| f.sync_all()))?;
    enrolled(root)?;
    live(guard)?;
    Ok(())
}
fn checked_marker(root: &Path) -> QR<()> {
    let path = root.join(LOCK);
    if storage(file_meta(&path))?.is_none_or(|m| m.len() != 0) {
        return Err(QuotaError::Unavailable);
    }
    let f = storage(options().open(&path))?;
    storage(verify_handle(&path, &f))
}
fn save(
    root: &Path,
    serial: &File,
    old: Option<&Ledger>,
    next: Ledger,
    guard: &impl Fn() -> Result<()>,
) -> QR<()> {
    if !next.valid() || next.installation_id != format!("{:032x}", claimed_id(root)?) {
        return Err(QuotaError::Unavailable);
    }
    let digest = next.digest()?;
    let bytes = storage(serde_json::to_vec(&Disk {
        ledger: next,
        digest,
    }))?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(QuotaError::Unavailable);
    }
    let temp = root.join(format!(".p4-weather-quota-{}.tmp", storage(crate::id())?));
    let mut f = storage(options().write(true).create_new(true).open(&temp))?;
    let result = (|| {
        storage(verify_handle(&temp, &f))?;
        storage(f.write_all(&bytes))?;
        storage(f.sync_all())?;
        storage(checked_root(root))?;
        if let Some(old) = old {
            if &read_ledger(root)? != old {
                return Err(QuotaError::Unavailable);
            }
        } else if storage(file_meta(&root.join(STATE)))?.is_some() {
            return Err(QuotaError::Unavailable);
        }
        storage(verify_handle(&root.join(LOCK), serial))?;
        enrolled(root)?;
        storage(verify_handle(&temp, &f))?;
        live(guard)?;
        storage(publish(&temp, &root.join(STATE)))?;
        // After publication, even if this caller's authority expired, the debit stays.
        live(guard)?;
        Ok(())
    })();
    if result.is_err() && verify_handle(&temp, &f).is_ok() {
        let _ = fs::remove_file(temp);
    }
    result
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum QuotaActivation {
    NeedsActivation,
    Ready,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct QuotaStatus {
    pub activation: QuotaActivation,
    pub used_24h: u32,
    pub used_31d: u32,
}
fn any_quota_file(root: &Path) -> QR<bool> {
    let mut found = false;
    for name in [STATE, LOCK, ENROLLMENT] {
        found |= storage(file_meta(&root.join(name)))?.is_some();
    }
    Ok(found)
}
/// Read-only, installation-wide conservative rolling counts. No defaults for broken
/// claimed state, no initialization, expiry pruning or durable clock advance on a poll.
pub(crate) fn status(root: &Path) -> QR<QuotaStatus> {
    status_at(root, now()?)
}
fn status_at(root: &Path, t: i64) -> QR<QuotaStatus> {
    storage(checked_root(root))?;
    if !valid_time(t) {
        return Err(QuotaError::Unavailable);
    }
    match storage(installation::commercial_weather(root))? {
        CommercialWeather::NoInstallation | CommercialWeather::NeverActivated(_) => {
            if any_quota_file(root)? {
                return Err(QuotaError::Unavailable);
            }
            Ok(QuotaStatus {
                activation: QuotaActivation::NeedsActivation,
                used_24h: 0,
                used_31d: 0,
            })
        }
        CommercialWeather::Claimed(_) => {
            enrolled(root)?;
            checked_marker(root)?;
            let ledger = read_ledger(root)?;
            if t < ledger.last_seen {
                return Err(QuotaError::ClockRollback);
            }
            Ok(QuotaStatus {
                activation: QuotaActivation::Ready,
                used_24h: ledger.count_since(cutoff(t, DAY)) as u32,
                used_31d: ledger.count_since(cutoff(t, MONTH)) as u32,
            })
        }
    }
}
/// Dedicated explicit native activation. Caller supplies current account/OS guard
/// and never invokes this for polling, automatic request, cache clear or credential
/// changes. Existing credential initialization must already have established a
/// trusted identity. Claim is durable first, so every interruption remains blocked.
pub(crate) fn activate_once(root: &Path, guard: impl Fn() -> Result<()>) -> QR<QuotaStatus> {
    if !crate::legacy_weather_access_available() { return Err(QuotaError::Unavailable); }
    activate_at(root, now()?, guard)
}
fn activate_at(root: &Path, t: i64, guard: impl Fn() -> Result<()>) -> QR<QuotaStatus> {
    if !crate::legacy_weather_access_available() { return Err(QuotaError::Unavailable); }
    live(&guard)?;
    if status_at(root, t)?.activation != QuotaActivation::NeedsActivation {
        return Err(QuotaError::Unavailable);
    }
    let revoked = std::cell::Cell::new(false);
    let claim = installation::claim_commercial_weather(root, || {
        let checked = guard();
        if checked.is_err() {
            revoked.set(true);
        }
        checked
    });
    let id = if revoked.get() {
        return Err(QuotaError::Revoked);
    } else {
        storage(claim)?
    };
    live(&guard)?;
    if any_quota_file(root)? {
        return Err(QuotaError::Unavailable);
    }
    let (serial, created) = storage(writer_lock_at(root, LOCK))?;
    if !created {
        return Err(QuotaError::Unavailable);
    }
    mark_enrolled(root, &serial, &guard)?;
    save(root, &serial, None, Ledger::new(t, id), &guard)?;
    let ready = status_at(root, t)?;
    live(&guard)?;
    Ok(ready)
}
#[cfg(test)]
fn provision_at(root: &Path, t: i64, guard: impl Fn() -> Result<()>) -> QR<()> {
    activate_at(root, t, guard).map(|_| ())
}

/// Single start receipt: never cloneable, deserializable or refundable. Transport owner
/// consumes it immediately before **one** request (not one batch); no redirects or retry loops.
#[derive(Debug)]
#[must_use]
pub(crate) struct Reservation {
    provider: Provider,
    charged_at: i64,
    deadline: Instant,
    root: std::path::PathBuf,
    installation: u128,
    revision: u64,
    attempts: u32,
}
impl Reservation {
    /// The transport owner also fences every actual outgoing fragment with this
    /// same immutable five-second deadline; resolving a key cannot renew it.
    pub(crate) fn write_deadline(&self) -> Instant {
        self.deadline
    }
    /// Bind the charged installation to the independently validated native
    /// request approval. A receipt from another installation is never a valid
    /// authorization to start, even for the same provider and within five seconds.
    /// Mismatching receipts remain debited in their original ledger.
    pub(crate) fn start_one_bound<T>(
        self,
        provider: Provider,
        expected_installation: u128,
        guard: impl Fn() -> Result<()>,
        send_once: impl FnOnce() -> T,
    ) -> QR<T> {
        if self.installation != expected_installation {
            return Err(QuotaError::Revoked);
        }
        self.consume_before_write(provider, guard)?;
        Ok(send_once())
    }
    #[cfg(test)]
    pub(crate) fn start_one<T>(
        self,
        provider: Provider,
        guard: impl Fn() -> Result<()>,
        send_once: impl FnOnce() -> T,
    ) -> QR<T> {
        self.consume_before_write(provider, guard)?;
        Ok(send_once())
    }
    /// Native transport can move the permit into the one-shot key resolver and
    /// consume it immediately before writing one actual HTTP request.
    fn consume_before_write(self, provider: Provider, guard: impl Fn() -> Result<()>) -> QR<()> {
        if !crate::legacy_weather_access_available() { return Err(QuotaError::Unavailable); }
        self.check_start(provider, now()?, Instant::now())?;
        live(&guard)?;
        self.check_charge(now)?;
        live(&guard)?;
        // Another provider/process can advance the installation clock while the
        // owner checks authority. Re-read the durable debit and clock after it.
        self.check_charge(now)?;
        // Re-sample after disk and authority checks; neither may extend grace.
        self.check_start(provider, now()?, Instant::now())
    }
    fn check_charge(&self, wall: impl FnOnce() -> QR<i64>) -> QR<()> {
        if claimed_id(&self.root)? != self.installation {
            return Err(QuotaError::Unavailable);
        }
        enrolled(&self.root)?;
        checked_marker(&self.root)?;
        let ledger = read_ledger(&self.root)?;
        // Read wall time AFTER the ledger read so the sampled clock cannot
        // precede a high-water advance that was observed during disk I/O.
        if wall()? < ledger.last_seen {
            return Err(QuotaError::ClockRollback);
        }
        if ledger.revision < self.revision
            || ledger.last_seen < self.charged_at
            || !ledger
                .buckets
                .iter()
                .any(|b| b.hour == self.charged_at.div_euclid(HOUR) && b.attempts >= self.attempts)
        {
            return Err(QuotaError::Unavailable);
        }
        Ok(())
    }
    fn check_start(&self, provider: Provider, wall: i64, monotonic: Instant) -> QR<()> {
        if self.provider != provider {
            return Err(QuotaError::UnsupportedProvider);
        }
        if wall < self.charged_at {
            return Err(QuotaError::ClockRollback);
        }
        if monotonic >= self.deadline || wall - self.charged_at > START_GRACE {
            return Err(QuotaError::Expired);
        }
        Ok(())
    }
    #[cfg(test)]
    fn start_at<T>(
        self,
        provider: Provider,
        wall: i64,
        monotonic: Instant,
        guard: impl Fn() -> Result<()>,
        send_once: impl FnOnce() -> T,
    ) -> QR<T> {
        self.check_start(provider, wall, monotonic)?;
        live(&guard)?;
        self.check_charge(|| Ok(wall))?;
        live(&guard)?;
        self.check_charge(|| Ok(wall))?;
        self.check_start(provider, wall, monotonic)?;
        Ok(send_once())
    }
}

/// Reserve after final native request validation and before any request-specific I/O.
/// The durable debit is independent of success/failure/cancel/delivery uncertainty.
pub(crate) fn prepare_reservation(
    root: &Path,
    provider: Provider,
    guard: impl Fn() -> Result<()>,
) -> QR<Reservation> {
    if !crate::legacy_weather_access_available() { return Err(QuotaError::Unavailable); }
    reserve_at(root, provider, now()?, guard)
}
fn reserve_at(
    root: &Path,
    provider: Provider,
    t: i64,
    guard: impl Fn() -> Result<()>,
) -> QR<Reservation> {
    if !crate::legacy_weather_access_available() { return Err(QuotaError::Unavailable); }
    if !matches!(provider, Provider::Qweather | Provider::Weatherapi) {
        return Err(QuotaError::UnsupportedProvider);
    }
    let deadline = Instant::now() + Duration::from_secs(START_GRACE as u64);
    live(&guard)?;
    storage(checked_root(root))?;
    if !valid_time(t) {
        return Err(QuotaError::Unavailable);
    }
    // A missing or corrupt state is not a fresh budget, even on completely missing layout.
    enrolled(root)?;
    checked_marker(root)?;
    read_ledger(root)?;
    let (serial, created) = storage(writer_lock_at(root, LOCK))?;
    if created {
        return Err(QuotaError::Unavailable);
    }
    enrolled(root)?;
    let id = claimed_id(root)?;
    let old = read_ledger(root)?;
    let mut next = old.clone();
    let result = next.update(t);
    let mut revision = old.revision;
    let attempts = next.buckets.last().map(|b| b.attempts).unwrap_or(0);
    match &result {
        Ok(()) | Err(QuotaError::DayLimit | QuotaError::MonthLimit) => {
            if next != old {
                next.revision = next
                    .revision
                    .checked_add(1)
                    .ok_or(QuotaError::Unavailable)?;
                revision = next.revision;
                save(root, &serial, Some(&old), next, &guard)?;
            }
        }
        Err(_) => {}
    }
    result?;
    if Instant::now() >= deadline {
        return Err(QuotaError::Expired);
    }
    Ok(Reservation {
        provider,
        charged_at: t,
        deadline,
        root: root.to_owned(),
        installation: id,
        revision,
        attempts,
    })
}

#[cfg(test)]
#[path = "quota/tests.rs"]
mod tests;
