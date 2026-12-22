use super::*;
use crate::error_codes as ec;

// Optional per-vault extension, independent of private-space schema versions.
pub(super) const CREATE: &str = "CREATE TABLE IF NOT EXISTS body_profiles(
    revision INTEGER PRIMARY KEY, recorded TEXT NOT NULL, payload TEXT NOT NULL)";

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BodyProfile {
    pub revision: i64,
    pub sex: String,
    pub height: String,
    pub chest: String,
    pub waist: String,
    pub hips: String,
}

impl BodyProfile {
    fn validate(&self) -> Result<()> {
        if !matches!(self.sex.as_str(), "" | "female" | "male")
            || [&self.height, &self.chest, &self.waist, &self.hips]
                .iter()
                .any(|v| {
                    !v.is_empty()
                        && (!decimal(v) || !v.parse::<f64>().is_ok_and(|n| n > 0. && n <= 500.))
                })
        {
            return Err(ec::INPUT_INVALID);
        }
        Ok(())
    }
}

pub(super) fn history(
    db: &Connection,
    target: Option<&Connection>,
) -> Result<Vec<(String, BodyProfile)>> {
    let mut rows = Vec::new();
    if !db.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='body_profiles')", [], |r| r.get::<_,bool>(0)).storage()? {
        return Ok(rows);
    }
    if let Some(to) = target {
        to.execute_batch(CREATE).storage()?;
    }
    let mut query = db
        .prepare("SELECT revision, recorded, payload FROM body_profiles ORDER BY revision")
        .storage()?;
    let mut result = query.query([]).storage()?;
    while let Some(row) = result.next().storage()? {
        let rev: i64 = row.get(0).storage()?;
        let stamp: String = row.get(1).storage()?;
        let raw: String = row.get(2).storage()?;
        let data: BodyProfile = serde_json::from_str(&raw).map_err(|_| ec::INPUT_INVALID)?;
        if data.revision != rev
            || rev != rows.len() as i64 + 1
            || data.validate().is_err()
            || chrono::DateTime::parse_from_rfc3339(&stamp).is_err()
        {
            return Err(ec::INPUT_INVALID);
        }
        if let Some(to) = target {
            to.execute(
                "INSERT INTO body_profiles VALUES(?,?,?)",
                params![rev, stamp, raw],
            )
            .storage()?;
        }
        rows.push((stamp, data));
    }
    Ok(rows)
}

impl Vault {
    pub fn body_profile(
        &mut self,
        token: &str,
        change: Option<BodyProfile>,
    ) -> Result<BodyProfile> {
        let guard = self.operation_guard(token)?;
        let tx = self
            .db(token)?
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .storage()?;
        let current = history(&tx, None)?.pop().map(|r| r.1).unwrap_or_default();
        let Some(mut value) = change else {
            guard.check()?;
            return Ok(current);
        };
        value.validate()?;
        if current.revision != value.revision {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        if value == current {
            guard.check()?;
            return Ok(current);
        }
        value.revision += 1;
        tx.execute_batch(CREATE).storage()?;
        tx.execute(
            "INSERT INTO body_profiles VALUES(?,strftime('%Y-%m-%dT%H:%M:%fZ','now'),?)",
            params![
                value.revision,
                serde_json::to_string(&value).map_err(|_| ec::INPUT_INVALID)?
            ],
        )
        .storage()?;
        guard.check()?;
        tx.commit().storage()?;
        guard.check()?;
        Ok(value)
    }
}

#[test]
fn body_profile_isolated_versioned_and_restored() -> Result<()> {
    let dir = std::env::temp_dir().join(format!("hd-body-{}", id()?));
    let mut v = Vault::new(dir.clone())?;
    let pass = "synthetic-body-pass";
    let s = v.unlock(None, pass)?;
    let mut data = v.body_profile(&s.token, None)?;
    data.waist = "-1".into();
    assert!(v.body_profile(&s.token, Some(data.clone())).is_err());
    data.waist = "68.20".into();
    let saved = v.body_profile(&s.token, Some(data.clone()))?;
    assert_eq!(saved.revision, 1);
    assert!(v.body_profile(&s.token, Some(data)).is_err());
    let archive = v.backup(&s.token, pass)?;
    let second = v.unlock(None, pass)?;
    assert!(v.body_profile(&s.token, None).is_err());
    assert_eq!(v.body_profile(&second.token, None)?, BodyProfile::default());
    v.lock();
    let copy = v.restore(&archive, pass, pass)?;
    let restored = v.unlock(Some(copy), pass)?;
    assert_eq!(v.body_profile(&restored.token, None)?, saved);
    v.lock();
    fs::remove_dir_all(dir).storage()
}
