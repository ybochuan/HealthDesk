//! Private synthetic operator. Never linked into normal builds.
use super::*;
use crate::{City, CostUnit, Product};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
const BAD: ErrorCode = ErrorCode::SourceUnavailable;
const DENY: ErrorCode = ErrorCode::LicensePending;
#[path = "operator_tests.rs"]
pub(super) mod tests;
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
enum Region {
    Unknown,
    FixtureChinaPublicCities,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
enum Plan {
    Unknown,
    HostedPersonalNonCommercial,
    FixtureCommercialNoOverage,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
enum BillingWindow {
    Unknown,
    FixtureUtcDayMonth,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
enum Attribution {
    Unknown,
    FixtureProvider,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
enum CredentialKind {
    ProjectKeyReference,
    ApplicationIdentity,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Right {
    state: Capability,
    evidence: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Rights {
    display: Right,
    operational_cache: Right,
    archive_new: Right,
    retain_existing: Right,
    private_backup: Right,
    authorized_family_restore: Right,
    derived_export: Right,
    raw_redistribution: Right,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CredentialBinding {
    kind: CredentialKind,
    generation: i64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Billing {
    unit: CostUnit,
    window: BillingWindow,
    hard_stop_evidence: Option<String>,
    paid_fallback: bool,
    daily_cap: i64,
    monthly_cap: i64,
    product_daily_cap: i64,
    product_monthly_cap: i64,
    worst_cost: i64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ApprovedPolicy {
    provider: Provider,
    product: Product,
    endpoint_id: String,
    region: Region,
    account_ref: String,
    credential: CredentialBinding,
    revision: String,
    plan: Plan,
    terms_revision: String,
    license_revision: String,
    source_evidence: String,
    expires_at: i64,
    attribution: Attribution,
    ttl_seconds: i64,
    cities: Vec<City>,
    rights: Rights,
    billing: Billing,
}
// Only versioned service handles cross this boundary. No secret or client key API.
#[allow(dead_code)]
trait SecretStore {
    type Handle;
    fn resolve(
        &self,
        provider: Provider,
        account: &str,
        binding: &CredentialBinding,
    ) -> Result<Self::Handle>;
}
fn catalog_endpoint(p: Provider, t: Product) -> Option<String> {
    use Product::*;
    let reviewed = match p {
        Provider::Weatherapi => t == Forecast3,
        Provider::Qweather | Provider::OpenMeteo => t != Forecast3,
        Provider::MetNorway | Provider::VisualCrossing => matches!(t, Current | Hourly24 | Daily7),
    };
    reviewed.then(|| format!("fixture-route-{}-{}", p.id(), t.id()))
}
fn evidence(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit()) && s.bytes().any(|c| c != b'0')
}
impl Right {
    fn allowed(&self) -> bool {
        self.state == Capability::Allow && self.evidence.as_deref().is_some_and(evidence)
    }
}
impl ApprovedPolicy {
    fn project(&self, active: bool) -> Result<FixturePolicy> {
        // The frozen wire has only two synthetic positive controls. All other routes stay closed.
        let meter = match (self.provider, self.product) {
            (Provider::VisualCrossing, Product::Current) => (CostUnit::Record, 3),
            (Provider::Qweather, Product::Current) => (CostUnit::Request, 1),
            _ => return Err(DENY),
        };
        let b = &self.billing;
        let r = &self.rights;
        if catalog_endpoint(self.provider, self.product).as_ref() != Some(&self.endpoint_id)
            || self.region != Region::FixtureChinaPublicCities
            || self.account_ref != format!("fixture-account-{}", self.provider.id())
            || self.credential.kind != CredentialKind::ProjectKeyReference
            || self.credential.generation < 1
            || self.plan != Plan::FixtureCommercialNoOverage
            || self.terms_revision != "fixture-terms-r1"
            || self.license_revision
                != format!(
                    "fixture-license-{}",
                    self.revision.trim_start_matches("fixture-")
                )
            || !evidence(&self.source_evidence)
            || self.attribution != Attribution::FixtureProvider
            || self.ttl_seconds < 1
            || self.cities.is_empty()
            || !r.display.allowed()
            || r.raw_redistribution.state != Capability::Deny
            || [
                &r.display,
                &r.operational_cache,
                &r.archive_new,
                &r.retain_existing,
                &r.private_backup,
                &r.authorized_family_restore,
                &r.derived_export,
                &r.raw_redistribution,
            ]
            .iter()
            .any(|x| {
                if x.state == Capability::Allow {
                    !x.allowed()
                } else {
                    x.evidence.is_some()
                }
            })
            || (r.private_backup.allowed() && !r.retain_existing.allowed())
            || (r.authorized_family_restore.allowed() && !r.private_backup.allowed())
            || b.window != BillingWindow::FixtureUtcDayMonth
            || b.paid_fallback
            || !b.hard_stop_evidence.as_deref().is_some_and(evidence)
            || (b.unit, b.worst_cost) != meter
            || [
                b.daily_cap,
                b.monthly_cap,
                b.product_daily_cap,
                b.product_monthly_cap,
            ]
            .iter()
            .any(|c| *c < b.worst_cost)
        {
            return Err(DENY);
        }
        let p = FixturePolicy {
            provider: self.provider,
            revision: self.revision.clone(),
            expires_at: self.expires_at,
            daily_cap: b.daily_cap,
            monthly_cap: b.monthly_cap,
            product_daily_cap: b.product_daily_cap,
            product_monthly_cap: b.product_monthly_cap,
            worst_cost: b.worst_cost,
            ttl_seconds: self.ttl_seconds,
            display: if active {
                Capability::Allow
            } else {
                Capability::Deny
            },
            operational_cache: if active {
                r.operational_cache.state
            } else {
                Capability::Deny
            },
            hard_stop_verified: true,
            cost_unit: b.unit,
            territory_confirmed: true,
            terms_confirmed: true,
            billing_timezone: "UTC".into(),
            cities: self.cities.clone(),
        };
        p.structural_check()?;
        Ok(p)
    }
}

const TABLES:[&str;3]=[
"CREATE TABLE fixture_operator_meta(version INTEGER PRIMARY KEY CHECK(version=2))",
"CREATE TABLE fixture_operator_current(provider TEXT PRIMARY KEY,generation INTEGER NOT NULL,state TEXT NOT NULL,body BLOB NOT NULL,digest BLOB NOT NULL)",
"CREATE TABLE fixture_operator_audit(provider TEXT NOT NULL,generation INTEGER NOT NULL,state TEXT NOT NULL,digest BLOB NOT NULL,PRIMARY KEY(provider,generation))"];
pub(super) fn layout(db: &Connection, n: i64) -> Result<bool> {
    if n != 3 {
        return Ok(false);
    }
    for ddl in TABLES {
        if !db.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND sql=?1)",
            [ddl],
            |r| r.get::<_, bool>(0),
        )? {
            return Ok(false);
        }
    }
    Ok(count(db, "fixture_operator_meta")? == 1)
}
pub(super) fn managed(db: &Connection) -> Result<bool> {
    Ok(db.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))? == 2)
}
/// A shared account cannot incur another charge until its earlier spend is
/// settled. A lost consumed ticket becomes indeterminate at its deadline.
/// A month rollover or policy rotation is not evidence of reconciliation.
pub(super) fn ensure_spend_known(db: &Connection, p: Provider, now: i64) -> Result<()> {
    if managed(db)?
        && db.query_row(
            "SELECT EXISTS(SELECT 1 FROM provider_dispatch WHERE provider=?1
         AND (state='unknown' OR (state='consumed' AND deadline<=?2)))",
            params![p.id(), now],
            |r| r.get::<_, bool>(0),
        )?
    {
        return Err(BAD);
    }
    Ok(())
}
pub(super) struct Current {
    generation: i64,
    state: String,
    config: ApprovedPolicy,
}
pub(super) fn verified(
    db: &Connection,
    p: Provider,
    pair: &Option<(i64, FixturePolicy)>,
) -> Result<Option<Current>> {
    let row = db
        .query_row(
            "SELECT generation,state,body,digest FROM fixture_operator_current WHERE provider=?1",
            [p.id()],
            |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Vec<u8>>(2)?,
                    r.get::<_, Vec<u8>>(3)?,
                ))
            },
        )
        .optional()?;
    let history: i64 = db.query_row(
        "SELECT count(*) FROM fixture_operator_audit WHERE provider=?1",
        [p.id()],
        |r| r.get(0),
    )?;
    // Each activation creates exactly one immutable revision marker; a revoke
    // shares the preceding revision. Missing history cannot reopen an old ID.
    let markers_match: bool = db.query_row(
        "SELECT (SELECT count(*) FROM fixture_policy_revision WHERE provider=?1)
          = (SELECT count(*) FROM fixture_operator_audit WHERE provider=?1 AND state='active')",
        [p.id()],
        |r| r.get(0),
    )?;
    if !markers_match {
        return Err(BAD);
    }
    let Some((generation, state, body, digest)) = row else {
        return if pair.is_none() && history == 0 {
            Ok(None)
        } else {
            Err(BAD)
        };
    };
    let config: ApprovedPolicy = serde_json::from_slice(&body).map_err(|_| BAD)?;
    let audit:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM fixture_operator_audit WHERE provider=?1 AND generation=?2 AND state=?3 AND digest=?4)",params![p.id(),generation,state,digest],|r|r.get(0))?;
    let indexed: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM fixture_policy p JOIN fixture_policy_revision r
         ON r.provider=p.provider AND r.revision=p.revision
         WHERE p.provider=?1 AND p.revision=?2)",
        params![p.id(), config.revision],
        |r| r.get(0),
    )?;
    if !indexed
        || history != generation
        || !audit
        || !matches!(state.as_str(), "active" | "revoked")
        || digest != Sha256::digest(&body).to_vec()
        || config.provider != p
        || pair != &Some((generation, config.project(state == "active")?))
    {
        return Err(BAD);
    }
    Ok(Some(Current {
        generation,
        state,
        config,
    }))
}
fn record(db: &Connection, c: &ApprovedPolicy, g: i64, state: &str) -> Result<i64> {
    let body = serde_json::to_vec(c)?;
    let digest = Sha256::digest(&body).to_vec();
    let p = c.provider.id();
    db.execute(
        "UPDATE authorized_nonce SET cancelled=1 WHERE provider=?1",
        [p],
    )?;
    if db.table_exists(None, "fixture_transport_grant")? {
        db.execute(
            "UPDATE fixture_transport_grant SET cancelled=1 WHERE provider=?1",
            [p],
        )?;
    }
    db.execute(
        "INSERT OR REPLACE INTO fixture_operator_current VALUES(?1,?2,?3,?4,?5)",
        params![p, g, state, body, digest],
    )?;
    db.execute(
        "INSERT INTO fixture_operator_audit VALUES(?1,?2,?3,?4)",
        params![p, g, state, digest],
    )?;
    policy(db, c.provider)?.ok_or(BAD)?;
    Ok(g)
}
pub(super) fn stop(db: &Connection, p: Provider, expected: Option<i64>) -> Result<i64> {
    if !managed(db)? {
        return Err(BAD);
    }
    let old = verified(db, p, &raw_policy(db, p)?)?.ok_or(DENY)?;
    if expected.is_some_and(|g| g != old.generation) {
        return Err(DENY);
    }
    if old.state == "revoked" {
        return Ok(old.generation);
    }
    Broker::stop_tx(db, p)?;
    record(
        db,
        &old.config,
        old.generation.checked_add(1).ok_or(BAD)?,
        "revoked",
    )
}
struct OperatorFixture(Broker);
impl OperatorFixture {
    fn initialize(b: Broker) -> Result<Self> {
        b.transaction(|db, _| {
            if managed(db)? {
                return Err(BAD);
            }
            for t in [
                "fixture_policy",
                "fixture_policy_revision",
                "authorized_nonce",
                "provider_dispatch",
                "provider_budget_window",
                "normalized_result",
            ] {
                if count(db, t)? != 0 {
                    return Err(BAD);
                }
            }
            for ddl in TABLES {
                db.execute_batch(ddl)?;
            }
            db.execute("INSERT INTO fixture_operator_meta VALUES(2)", [])?;
            db.pragma_update(None, "user_version", 2)?;
            Ok(())
        })?;
        Self::open(b)
    }
    fn open(b: Broker) -> Result<Self> {
        if !managed(&open_connection(&b.path)?)? {
            return Err(BAD);
        }
        Ok(Self(b))
    }
    fn status(&self, p: Provider) -> Result<Option<Current>> {
        let mut conn = open_connection(&self.0.path)?;
        let db = conn.transaction()?;
        if !managed(&db)? || !valid_schema(&db, 2)? {
            return Err(BAD);
        }
        verified(&db, p, &raw_policy(&db, p)?)
    }
    fn revoke(&self, p: Provider, g: i64) -> Result<i64> {
        self.0.negative_transaction(|db| stop(db, p, Some(g)))
    }
    fn apply(&self, expected: Option<i64>, raw: &[u8]) -> Result<i64> {
        if raw.len() > 16384 {
            return Err(DENY);
        }
        let c: ApprovedPolicy = serde_json::from_slice(raw).map_err(|_| DENY)?;
        let p = c.provider;
        let projection = c.project(true)?;
        self.0.transaction(|db,now|{
 if !managed(db)?||c.expires_at<=now{return Err(DENY)}
 let old=verified(db,p,&raw_policy(db,p)?)?;
 if old.as_ref().map(|o|o.generation)!=expected{return Err(DENY)}
 let prev=old.as_ref().map_or(0,|o|o.config.credential.generation);
 if c.credential.generation<prev||c.credential.generation>prev.checked_add(1).ok_or(BAD)?{return Err(DENY)}
 let blocked:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM provider_dispatch WHERE provider=?1 AND month_start=?2 AND state!='done')",params![p.id(),Windows::at(now)?.month],|r|r.get(0))?;
 if blocked||old.is_some_and(|o|o.config.revision==c.revision){return Err(DENY)}
 Broker::install_tx(db,projection)?;
 record(db,&c,expected.unwrap_or(0).checked_add(1).ok_or(BAD)?,"active")
 })
    }
}
