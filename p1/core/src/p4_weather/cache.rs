//! Disposable device-local PUBLIC cache; no member/archive handle, arbitrary path or IPC.
//! The future device owner supplies a dedicated preopened database, licensed native
//! source retention, and serializes authority changes with final publication.
use super::model::*;
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use std::{
    collections::HashMap,
    sync::{Arc, Weak},
};
const APP_ID: i64 = 0x48445758; // HDWX
const SCHEMA: i64 = 1;
const MAX_ROWS: i64 = 256;
const MAX_IN_FLIGHT: usize = 8;
const CREATE:&str="CREATE TABLE weather_v1 (provider TEXT NOT NULL, city TEXT NOT NULL, zone TEXT NOT NULL, product INTEGER NOT NULL, basis INTEGER NOT NULL, day TEXT NOT NULL, source_at INTEGER NOT NULL, fetched INTEGER NOT NULL, retain_until INTEGER NOT NULL, notice TEXT NOT NULL, attribution TEXT NOT NULL, body BLOB NOT NULL CHECK(length(body) BETWEEN 1 AND 131072), PRIMARY KEY(provider,city,product,basis,day))";
#[derive(Debug)]
pub(crate) struct RefreshTicket {
    key: CacheKey,
    nonce: Arc<()>,
}
/// The native source catalogue supplies an immutable attribution/terms revision and
/// provider-specific retention permission. No default, no decision from server JSON.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct SourcePolicy {
    notice: String,
    attribution: String,
    retention_secs: i64,
}
impl SourcePolicy {
    pub(crate) fn new(
        notice: &str,
        attribution: &str,
        retention_secs: i64,
    ) -> Result<Self, WeatherError> {
        valid(
            token(notice, 80)
                && text(attribution, 512)
                && (0..=31 * 86400).contains(&retention_secs),
        )?;
        Ok(Self {
            notice: notice.into(),
            attribution: attribution.into(),
            retention_secs,
        })
    }
}
pub(crate) struct WeatherCache {
    db: Connection,
    selected: Option<(String, String, String, SourcePolicy)>,
    pending: HashMap<CacheKey, Weak<()>>,
}
trait Store<T> {
    fn stored(self) -> Result<T, WeatherError>;
}
impl<T> Store<T> for rusqlite::Result<T> {
    fn stored(self) -> Result<T, WeatherError> {
        self.map_err(|_| WeatherError::Storage)
    }
}
impl WeatherCache {
    pub(crate) fn attach(mut db: Connection) -> Result<Self, WeatherError> {
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .stored()?;
        let other:i64=tx.query_row("SELECT (SELECT count(*) FROM pragma_database_list WHERE name NOT IN ('main','temp'))+(SELECT count(*) FROM sqlite_temp_schema)",[],|r|r.get(0)).stored()?;
        if other != 0 {
            return Err(WeatherError::ForeignCache);
        }
        let (id,version,count):(i64,i64,i64)=tx.query_row("SELECT (SELECT application_id FROM pragma_application_id),(SELECT user_version FROM pragma_user_version),(SELECT count(*) FROM sqlite_schema WHERE substr(name,1,7)!='sqlite_')",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).stored()?;
        if (id, version, count) == (0, 0, 0) {
            tx.execute_batch(CREATE).stored()?;
            tx.pragma_update(None, "application_id", APP_ID).stored()?;
            tx.pragma_update(None, "user_version", SCHEMA).stored()?;
        } else {
            let exact: Option<String> = tx
                .query_row(
                    "SELECT sql FROM sqlite_schema WHERE type='table' AND name='weather_v1'",
                    [],
                    |r| r.get(0),
                )
                .optional()
                .stored()?;
            if (id, version, count) != (APP_ID, SCHEMA, 1) || exact.as_deref() != Some(CREATE) {
                return Err(WeatherError::ForeignCache);
            }
        }
        tx.commit().stored()?;
        Ok(Self {
            db,
            selected: None,
            pending: HashMap::new(),
        })
    }
    /// Native selection, NOT a grant. A new selection or change of licence limit cancels outstanding fetches.
    /// Zero retention disables use of this persistent cache for the source.
    pub(crate) fn select(
        &mut self,
        provider: &str,
        city: &str,
        zone: &str,
        policy: SourcePolicy,
        now: i64,
    ) -> Result<(), WeatherError> {
        valid(
            ids(provider, city)
                && supported(now)
                && zone.len() <= 64
                && jiff_tzdb::get(zone).is_some_and(|(canonical, _)| canonical == zone),
        )?;
        let selected = Some((
            provider.to_owned(),
            city.to_owned(),
            zone.to_owned(),
            policy.clone(),
        ));
        if self.selected != selected {
            self.invalidate();
            self.selected = None;
            let tx = self
                .db
                .transaction_with_behavior(TransactionBehavior::Immediate)
                .stored()?;
            // Never resurrect old data by loosening policy after a downgrade. Purge
            // every city for this source if permission/attribution has been withdrawn.
            tx.execute("DELETE FROM weather_v1 WHERE provider=?1 AND (notice!=?2 OR ?3=0 OR attribution!=?4)",params![provider,policy.notice,policy.retention_secs,policy.attribution]).stored()?;
            tx.execute(
                "DELETE FROM weather_v1 WHERE provider=?1 AND city=?2 AND zone!=?3",
                params![provider, city, zone],
            )
            .stored()?;
            tx.execute(
                "UPDATE weather_v1 SET retain_until=min(retain_until,fetched+?2) WHERE provider=?1",
                params![provider, policy.retention_secs],
            )
            .stored()?;
            tx.execute("DELETE FROM weather_v1 WHERE retain_until<=?1", [now])
                .stored()?;
            tx.commit().stored()?;
            self.selected = selected;
        }
        Ok(())
    }
    /// Startup/resume/housekeeping hook; an app that is closed cannot run physical expiry.
    pub(crate) fn purge_expired(&mut self, now: i64) -> Result<(), WeatherError> {
        valid(supported(now))?;
        self.db
            .execute("DELETE FROM weather_v1 WHERE retain_until<=?1", [now])
            .stored()?;
        Ok(())
    }
    #[cfg(test)]
    pub(super) fn row_count_for_test(&self) -> i64 {
        self.db
            .query_row("SELECT count(*) FROM weather_v1", [], |r| r.get(0))
            .unwrap()
    }
    pub(crate) fn invalidate(&mut self) {
        self.pending.clear()
    }
    pub(crate) fn clear(&mut self) -> Result<(), WeatherError> {
        self.invalidate();
        self.db.execute("DELETE FROM weather_v1", []).stored()?;
        Ok(())
    }
    fn policy(&self, key: &CacheKey) -> Result<(String, SourcePolicy), WeatherError> {
        self.selected
            .as_ref()
            .and_then(|(p, c, zone, r)| {
                (*p == key.provider && *c == key.city && r.retention_secs > 0)
                    .then(|| (zone.clone(), r.clone()))
            })
            .ok_or(WeatherError::Revoked)
    }
    pub(crate) fn begin(&mut self, key: &CacheKey) -> Result<RefreshTicket, WeatherError> {
        self.policy(key)?;
        self.pending.retain(|_, ref_| ref_.strong_count() > 0);
        if self.pending.contains_key(key) {
            return Err(WeatherError::Busy);
        }
        if self.pending.len() >= MAX_IN_FLIGHT {
            return Err(WeatherError::Capacity);
        }
        let nonce = Arc::new(());
        self.pending.insert(key.clone(), Arc::downgrade(&nonce));
        Ok(RefreshTicket {
            key: key.clone(),
            nonce,
        })
    }
    /// Consumes the exact selection/flight, never publishes failed/late work. The callback
    /// revalidates E1's actual device lease; the owner must serialize revocation with commit.
    pub(crate) fn publish(
        &mut self,
        t: RefreshTicket,
        s: Snapshot,
        mut live: impl FnMut() -> bool,
    ) -> Result<(), WeatherError> {
        let k = &t.key;
        let (zone, policy) = self.policy(k)?;
        if !self
            .pending
            .get(k)
            .and_then(Weak::upgrade)
            .is_some_and(|n| Arc::ptr_eq(&n, &t.nonce))
        {
            return Err(WeatherError::Revoked);
        }
        self.pending.remove(k);
        if k != s.key() || s.zone() != zone || !live() {
            return Err(WeatherError::Revoked);
        }
        let body = s.encoded()?;
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .stored()?;
        let changed=tx.execute("INSERT INTO weather_v1(provider,city,product,basis,day,source_at,fetched,retain_until,notice,attribution,body,zone) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)
            ON CONFLICT(provider,city,product,basis,day) DO UPDATE SET source_at=excluded.source_at,fetched=excluded.fetched,retain_until=excluded.retain_until,notice=excluded.notice,attribution=excluded.attribution,body=excluded.body,zone=excluded.zone
            WHERE excluded.source_at>=weather_v1.source_at AND excluded.fetched>=weather_v1.fetched AND (excluded.source_at>weather_v1.source_at OR excluded.body=weather_v1.body)",
            params![k.provider,k.city,k.product.id(),k.basis_id(),k.day,s.source_at(),s.fetched_at(),s.fetched_at()+policy.retention_secs,policy.notice,policy.attribution,body,zone]).stored()?;
        if changed != 1 {
            return Err(WeatherError::Conflict);
        }
        tx.execute(
            "DELETE FROM weather_v1 WHERE retain_until<=?1",
            [s.fetched_at()],
        )
        .stored()?;
        tx.execute("DELETE FROM weather_v1 WHERE rowid IN (SELECT rowid FROM weather_v1 ORDER BY fetched DESC, rowid DESC LIMIT -1 OFFSET ?1)",[MAX_ROWS]).stored()?;
        if !live() {
            return Err(WeatherError::Revoked);
        }
        tx.commit().stored()?;
        Ok(())
    }
    /// Local only, even when stale; active retention may only shorten persisted retention.
    pub(crate) fn read(
        &mut self,
        k: &CacheKey,
        now: i64,
    ) -> Result<Option<CacheView>, WeatherError> {
        valid(supported(now))?;
        let (zone, policy) = self.policy(k)?;
        let tx = self.db.transaction().stored()?;
        tx.execute(
            "DELETE FROM weather_v1 WHERE retain_until<=?1 OR (provider=?2 AND fetched<=?3)",
            params![now, k.provider, now - policy.retention_secs],
        )
        .stored()?;
        let view = Self::lookup(&tx, k, &zone, &policy, now);
        tx.commit().stored()?;
        view
    }

    fn lookup(
        tx: &Connection,
        k: &CacheKey,
        zone: &str,
        policy: &SourcePolicy,
        now: i64,
    ) -> Result<Option<CacheView>, WeatherError> {
        let row=tx.query_row("SELECT source_at,fetched,length(body),CASE WHEN length(body) BETWEEN 1 AND 131072 THEN body END FROM weather_v1 WHERE provider=?1 AND city=?2 AND product=?3 AND basis=?4 AND day=?5 AND notice=?6 AND attribution=?7",
          params![k.provider,k.city,k.product.id(),k.basis_id(),k.day,policy.notice,policy.attribution],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,i64>(1)?,r.get::<_,i64>(2)?,r.get::<_,Option<Vec<u8>>>(3)?))).optional().stored()?;
        row.map(|(source_at, fetched, len, body)| {
            let body = body
                .filter(|v| v.len() as i64 == len)
                .ok_or(WeatherError::Storage)?;
            let snapshot =
                Snapshot::decode(k, &body, fetched).map_err(|_| WeatherError::Storage)?;
            if snapshot.source_at() != source_at || snapshot.zone() != zone {
                return Err(WeatherError::Storage);
            }
            let freshness = snapshot.freshness(now);
            Ok(CacheView {
                snapshot,
                freshness,
                attribution: policy.attribution.clone(),
            })
        })
        .transpose()
    }
}

/// Indexes reference a single immutable, validated source edition per product.
/// Never patch a missing hour with another edition or a model estimate.
pub(crate) struct ForecastSlice {
    pub view: CacheView,
    pub indices: Vec<usize>,
}
pub(crate) struct ForecastDay {
    pub hourly: Option<ForecastSlice>,
    pub daily: Option<ForecastSlice>,
}
impl WeatherCache {
    /// The key is the start date of a bundle, not necessarily the requested day.
    /// Read overlapping bundles under one policy and one SQLite snapshot.
    pub(crate) fn forecast_day(
        &mut self,
        local_day: &str,
        now: i64,
    ) -> Result<ForecastDay, WeatherError> {
        valid(supported(now))?;
        let day = date(local_day)?;
        let (provider, city, zone, policy) = self.selected.as_ref().ok_or(WeatherError::Revoked)?;
        if policy.retention_secs == 0 {
            return Err(WeatherError::Revoked);
        }
        let (_, bytes) = jiff_tzdb::get(zone).ok_or(WeatherError::Invalid)?;
        let tz = tz::TimeZone::from_tz_data(bytes).map_err(|_| WeatherError::Invalid)?;
        let tx = self.db.transaction().stored()?;
        tx.execute(
            "DELETE FROM weather_v1 WHERE retain_until<=?1 OR (provider=?2 AND fetched<=?3)",
            params![now, provider, now - policy.retention_secs],
        )
        .stored()?;
        let pick = |product: Product| -> Result<Option<ForecastSlice>, WeatherError> {
            let mut best: Option<ForecastSlice> = None;
            for offset in 0..=6 {
                let start = day
                    .checked_sub_days(chrono::Days::new(offset))
                    .ok_or(WeatherError::Invalid)?;
                let key = CacheKey::new(provider, city, product, &start.to_string())?;
                let Some(view) = Self::lookup(&tx, &key, zone, policy, now)? else {
                    continue;
                };
                let mut indices = Vec::new();
                match view.snapshot.data() {
                    Data::Hourly(rows) => {
                        for (i, row) in rows.iter().enumerate() {
                            if day_at(&tz, row.at)? == day {
                                indices.push(i)
                            }
                        }
                    }
                    Data::Daily(rows) => {
                        indices.extend(
                            rows.iter()
                                .enumerate()
                                .filter(|(_, row)| row.local_day == local_day)
                                .map(|(i, _)| i),
                        );
                    }
                    _ => return Err(WeatherError::Storage),
                }
                if indices.is_empty() {
                    continue;
                }
                let rank = |v: &CacheView| {
                    (
                        v.freshness == Freshness::Fresh,
                        v.snapshot.source_at(),
                        v.snapshot.fetched_at(),
                    )
                };
                if best
                    .as_ref()
                    .is_none_or(|old| rank(&view) > rank(&old.view))
                {
                    best = Some(ForecastSlice { view, indices });
                }
            }
            Ok(best)
        };
        let result = ForecastDay {
            hourly: pick(Product::Hourly)?,
            daily: pick(Product::Daily)?,
        };
        tx.commit().stored()?;
        Ok(result)
    }
}
