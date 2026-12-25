//! Installation-local commercial weather budget. No IPC, network, account or secret access.
//! Combined, conservative UTC rolling windows: switching provider never restores allowance.
//! These are local request-start limits, not a vendor invoice/account quota guarantee.
use super::*;
use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};

const STATE: &str = "p4-weather-quota-v1.json";
const LOCK: &str = "p4-weather-quota-v1.lock";
// Separate from pre-existing E1b identity, disposable cache, lock and budget data.
const ENROLLMENT: &str = "p4-weather-quota-enrollment-v1";
const ENROLLED: &[u8] = b"healthdesk.p4.weather.quota.enrolled:v1";
const FORMAT: &str = "healthdesk.p4.weather.request-budget";
const HOUR: i64 = 3600;
const DAY: i64 = 24 * HOUR;
const MONTH: i64 = 31 * DAY;
const DAY_LIMIT: u32 = 120;
const MONTH_LIMIT: u32 = 3600;
const START_GRACE: i64 = 5;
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
// Count the entire cutoff hour, plus dispatch grace (and one second for truncation),
// so hourly quantization cannot drop an attempt prematurely.
fn cutoff(t: i64, window: i64) -> i64 {
    (t - window - START_GRACE - 1).div_euclid(HOUR)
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
    buckets: Vec<Bucket>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Disk {
    ledger: Ledger,
    digest: [u8; 32], // detect accidental content damage, not hostile local disk modifications
}
impl Ledger {
    fn new(t: i64) -> Self {
        Self {
            format: FORMAT.into(),
            schema_version: 1,
            revision: 1,
            last_seen: t,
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
            && self.schema_version == 1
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
    if !disk.ledger.valid() || disk.ledger.digest()? != disk.digest {
        return Err(QuotaError::Unavailable);
    }
    Ok(disk.ledger)
}
fn enrolled(root: &Path) -> QR<()> {
    let path = root.join(ENROLLMENT);
    if storage(file_meta(&path))?.is_none_or(|m| m.len() != ENROLLED.len() as u64) {
        return Err(QuotaError::Unavailable);
    }
    let mut f = storage(options().open(&path))?;
    storage(verify_handle(&path, &f))?;
    let mut bytes = vec![];
    storage(
        (&mut f)
            .take(ENROLLED.len() as u64 + 1)
            .read_to_end(&mut bytes),
    )?;
    if bytes != ENROLLED {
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
    storage(f.write_all(ENROLLED))?;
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
    if !next.valid() {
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

/// Explicit first activation only. The native enrolment owner must independently attest
/// that no prior commercial-weather request was possible on this installation. Never call
/// in a retry, migration without proof, credential change, cache clear or missing-state branch.
/// No runtime currently calls it. An interrupted initial marker permanently blocks until reviewed.
pub(crate) fn initialize_for_attested_first_activation(
    root: &Path,
    guard: impl Fn() -> Result<()>,
) -> QR<()> {
    provision_at(root, now()?, guard)
}
fn provision_at(root: &Path, t: i64, guard: impl Fn() -> Result<()>) -> QR<()> {
    live(&guard)?;
    storage(checked_root(root))?;
    if !valid_time(t)
        || storage(file_meta(&root.join(LOCK)))?.is_some()
        || storage(file_meta(&root.join(STATE)))?.is_some()
        || storage(file_meta(&root.join(ENROLLMENT)))?.is_some()
    {
        return Err(QuotaError::Unavailable);
    }
    let (serial, created) = storage(writer_lock_at(root, LOCK))?;
    if !created {
        return Err(QuotaError::Unavailable);
    }
    mark_enrolled(root, &serial, &guard)?;
    save(root, &serial, None, Ledger::new(t), &guard)
}

/// Single start receipt: never cloneable, deserializable or refundable. Transport owner
/// consumes it immediately before **one** request (not one batch); no redirects or retry loops.
#[derive(Debug)]
#[must_use]
pub(crate) struct Reservation {
    provider: Provider,
    charged_at: i64,
    deadline: Instant,
}
impl Reservation {
    pub(crate) fn start_one<T>(
        self,
        provider: Provider,
        guard: impl Fn() -> Result<()>,
        send_once: impl FnOnce() -> T,
    ) -> QR<T> {
        self.check_start(provider, now()?, Instant::now())?;
        live(&guard)?;
        // Re-sample after the caller's native authority check; a blocked guard
        // cannot extend a charged receipt past the five-second start grace.
        self.check_start(provider, now()?, Instant::now())?;
        Ok(send_once())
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
    reserve_at(root, provider, now()?, guard)
}
fn reserve_at(
    root: &Path,
    provider: Provider,
    t: i64,
    guard: impl Fn() -> Result<()>,
) -> QR<Reservation> {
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
    let old = read_ledger(root)?;
    let mut next = old.clone();
    let result = next.update(t);
    match &result {
        Ok(()) | Err(QuotaError::DayLimit | QuotaError::MonthLimit) => {
            if next != old {
                next.revision = next
                    .revision
                    .checked_add(1)
                    .ok_or(QuotaError::Unavailable)?;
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
    })
}

#[cfg(test)]
#[path = "quota/tests.rs"]
mod tests;
