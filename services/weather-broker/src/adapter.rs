//! Synthetic observations only; there is deliberately no HTTP client or real provider adapter.
use crate::{
    contract::{self, Normalized, Source, Values},
    City, ErrorCode, Product, Provider, Query, Result,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Capability {
    Allow,
    Deny,
    Pending,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CostUnit {
    Request,
    Record,
    Unknown,
}
impl CostUnit {
    pub(crate) fn id(self) -> &'static str {
        match self {
            Self::Request => "request",
            Self::Record => "record",
            Self::Unknown => "unknown",
        }
    }
}
/// Explicit fixture operator data, not a production licence assertion.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FixturePolicy {
    pub provider: Provider,
    pub revision: String,
    pub expires_at: i64,
    pub daily_cap: i64,
    pub monthly_cap: i64,
    pub product_daily_cap: i64,
    pub product_monthly_cap: i64,
    pub worst_cost: i64,
    pub ttl_seconds: i64,
    pub display: Capability,
    pub operational_cache: Capability,
    pub hard_stop_verified: bool,
    pub cost_unit: CostUnit,
    pub territory_confirmed: bool,
    pub terms_confirmed: bool,
    pub billing_timezone: String,
    pub cities: Vec<City>,
}
impl FixturePolicy {
    /// For offline tests only. Opened ledgers have no approved policy by default.
    pub fn allowed(provider: Provider, revision: &str, expires_at: i64, daily_cap: i64) -> Self {
        Self {
            provider,
            revision: revision.into(),
            expires_at,
            daily_cap,
            monthly_cap: daily_cap.saturating_mul(31),
            product_daily_cap: daily_cap,
            product_monthly_cap: daily_cap.saturating_mul(31),
            worst_cost: 1,
            ttl_seconds: 900,
            display: Capability::Allow,
            operational_cache: Capability::Allow,
            hard_stop_verified: true,
            cost_unit: CostUnit::Request,
            territory_confirmed: true,
            terms_confirmed: true,
            billing_timezone: "UTC".into(),
            cities: vec![City::Shenzhen, City::Beijing],
        }
    }
    pub(crate) fn structural_check(&self) -> Result<()> {
        if !contract::identifier(&self.revision)
            || !self.revision.starts_with("fixture-")
            || self.cities.len() > 2
            || (self.cities.len() == 2 && self.cities[0] == self.cities[1])
            || self.billing_timezone.len() > 32
            || !(0..=1_000_000_000).contains(&self.daily_cap)
            || !(0..=1_000_000_000).contains(&self.monthly_cap)
            || !(0..=1_000_000_000).contains(&self.product_daily_cap)
            || !(0..=1_000_000_000).contains(&self.product_monthly_cap)
            || !(0..=1_000_000_000).contains(&self.worst_cost)
            || !(0..=900).contains(&self.ttl_seconds)
        {
            return Err(ErrorCode::ContractInvalid);
        }
        Ok(())
    }
    pub(crate) fn admit(&self, q: &Query, now: i64) -> Result<()> {
        // No history, alerts, forecasts or actual licensed adapter are implemented in S0-A.
        // Only explicit fixture policy + current + reviewed synthetic UTC windows allows dispatch.
        if self.provider != q.provider()
            || self.revision != q.revision()
            || self.expires_at <= now
            || self.display != Capability::Allow
            || !self.hard_stop_verified
            || !self.terms_confirmed
            || !self.territory_confirmed
            || !self.cities.contains(&q.city())
            || q.product() != Product::Current
            || self.billing_timezone != "UTC"
            || self.cost_unit == CostUnit::Unknown
            || self.worst_cost <= 0
            || self.ttl_seconds <= 0
        {
            return Err(ErrorCode::LicensePending);
        }
        Ok(())
    }
}
#[derive(Debug)]
pub struct FixtureObservation {
    pub provider: Provider,
    pub city: City,
    pub source_at: i64,
    pub received_at: i64,
    pub expires_at: i64,
    pub temperature_c: Option<f64>,
    pub relative_humidity_pct: Option<f64>,
}
impl FixtureObservation {
    pub(crate) fn normalize(
        self,
        q: &Query,
        p: &FixturePolicy,
        now: i64,
        flight_id: i64,
    ) -> Result<(Normalized, i64)> {
        let valid =
            |v: Option<f64>, low, high| v.is_none_or(|x| x.is_finite() && x >= low && x <= high);
        if q.provider() != self.provider
            || q.city() != self.city
            || q.product() != Product::Current
            || self.source_at > self.received_at
            || self.received_at > now
            || self.expires_at <= self.received_at
            || (self.temperature_c.is_none() && self.relative_humidity_pct.is_none())
            || !valid(self.temperature_c, -100., 100.)
            || !valid(self.relative_humidity_pct, 0., 100.)
        {
            return Err(ErrorCode::ContractInvalid);
        }
        // The frozen r1 synthetic observation has a 30-minute lifetime
        // from observation time, independently of the receipt-based TTL.
        // Real provider rules remain unapproved.
        if self.source_at < 946684800 {
            return Err(ErrorCode::Expired);
        }
        let source_limit = self
            .source_at
            .checked_add(1800)
            .ok_or(ErrorCode::ContractInvalid)?;
        let expiry = self
            .expires_at
            .min(
                self.received_at
                    .checked_add(p.ttl_seconds)
                    .ok_or(ErrorCode::ContractInvalid)?,
            )
            .min(source_limit)
            .min(p.expires_at);
        if expiry <= now {
            return Err(ErrorCode::Expired);
        }
        let source = Source {
            kind: "observation".into(),
            timezone: "Asia/Shanghai".into(),
            source_at: contract::iso(self.source_at)?,
            received_at: contract::iso(self.received_at)?,
            expires_at: contract::iso(expiry)?,
            // Fixed reviewed maximum for the W-S0 current rule. A stricter
            // policy TTL narrows expiry but must not invent a different wire
            // rule or extend the reviewed 900-second cap.
            freshness_rule: "fixture-current-900s".into(),
            attribution: "Fixture provider".into(),
            license_revision: format!(
                "fixture-license-{}",
                p.revision.trim_start_matches("fixture-")
            ),
        };
        Ok((
            Normalized {
                result_id: format!("fixture-content-{flight_id:03}"),
                source,
                values: Values {
                    temperature_c: self.temperature_c,
                    relative_humidity_pct: self.relative_humidity_pct,
                },
            },
            expiry,
        ))
    }
}
