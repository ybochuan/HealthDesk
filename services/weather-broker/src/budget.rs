//! One transactional accounting ledger. UTC synthetic provider windows only.
use crate::{ErrorCode, FixturePolicy, Product, Provider, Result};
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use rusqlite::{params, Connection, OptionalExtension};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Usage {
    pub daily_reserved: i64,
    pub daily_consumed: i64,
    pub monthly_reserved: i64,
    pub monthly_consumed: i64,
}
#[derive(Clone, Copy)]
pub(crate) struct Windows {
    pub day: i64,
    pub month: i64,
    pub day_end: i64,
    pub month_end: i64,
}
impl Windows {
    pub(crate) fn at(now: i64) -> Result<Self> {
        let datetime = DateTime::<Utc>::from_timestamp(now, 0).ok_or(ErrorCode::Expired)?;
        let date = datetime.date_naive();
        let start = |d: NaiveDate| {
            d.and_hms_opt(0, 0, 0)
                .map(|t| t.and_utc().timestamp())
                .ok_or(ErrorCode::Expired)
        };
        let month =
            NaiveDate::from_ymd_opt(date.year(), date.month(), 1).ok_or(ErrorCode::Expired)?;
        let (year, m) = if date.month() == 12 {
            (date.year() + 1, 1)
        } else {
            (date.year(), date.month() + 1)
        };
        Ok(Self {
            day: start(date)?,
            month: start(month)?,
            day_end: start(date.succ_opt().ok_or(ErrorCode::Expired)?)?,
            month_end: start(NaiveDate::from_ymd_opt(year, m, 1).ok_or(ErrorCode::Expired)?)?,
        })
    }
}
fn scopes(product: Product) -> [&'static str; 2] {
    ["account", product.id()]
}
/// All caller operations hold BEGIN IMMEDIATE; no partial reserve survives errors.
pub(crate) fn reserve(
    db: &Connection,
    p: &FixturePolicy,
    product: Product,
    w: Windows,
) -> Result<()> {
    let checks = [
        ("account", "daily", w.day, w.day_end, p.daily_cap),
        ("account", "monthly", w.month, w.month_end, p.monthly_cap),
        (product.id(), "daily", w.day, w.day_end, p.product_daily_cap),
        (
            product.id(),
            "monthly",
            w.month,
            w.month_end,
            p.product_monthly_cap,
        ),
    ];
    for (scope, kind, start, end, cap) in checks {
        let prior=db.query_row(
            "SELECT reserved, consumed, unit, end_at FROM provider_budget_window WHERE provider=?1 AND scope=?2 AND kind=?3 AND start_at=?4",
            params![p.provider.id(),scope,kind,start],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,i64>(1)?,r.get::<_,String>(2)?,r.get::<_,i64>(3)?))).optional()?;
        let (reserved, consumed) = match prior {
            Some((r, c, u, e)) => {
                if u != p.cost_unit.id() || e != end {
                    return Err(ErrorCode::LicensePending);
                }
                (r, c)
            }
            None => (0, 0),
        };
        if reserved
            .checked_add(consumed)
            .and_then(|x| x.checked_add(p.worst_cost))
            .is_none_or(|n| n > cap)
        {
            return Err(ErrorCode::QuotaExhausted);
        }
    }
    for (scope, kind, start, end, _) in checks {
        db.execute("INSERT INTO provider_budget_window(provider,scope,kind,start_at,end_at,unit,reserved,consumed) VALUES(?1,?2,?3,?4,?5,?6,?7,0)
            ON CONFLICT(provider,scope,kind,start_at) DO UPDATE SET reserved=reserved+excluded.reserved",
            params![p.provider.id(),scope,kind,start,end,p.cost_unit.id(),p.worst_cost])?;
    }
    Ok(())
}
pub(crate) fn consume(
    db: &Connection,
    p: Provider,
    product: Product,
    w: Windows,
    cost: i64,
) -> Result<()> {
    for scope in scopes(product) {
        for (kind, start) in [("daily", w.day), ("monthly", w.month)] {
            if db.execute(
                "UPDATE provider_budget_window SET reserved=reserved-?5, consumed=consumed+?5
                WHERE provider=?1 AND scope=?2 AND kind=?3 AND start_at=?4 AND reserved>=?5",
                params![p.id(), scope, kind, start, cost],
            )? != 1
            {
                return Err(ErrorCode::SourceUnavailable);
            }
        }
    }
    Ok(())
}
pub(crate) fn usage(db: &Connection, provider: Provider, w: Windows) -> Result<Usage> {
    let get = |kind: &str, start: i64| -> Result<(i64, i64)> {
        Ok(db.query_row("SELECT reserved,consumed FROM provider_budget_window WHERE provider=?1 AND scope='account' AND kind=?2 AND start_at=?3",
            params![provider.id(),kind,start],|r|Ok((r.get(0)?,r.get(1)?))).optional()?.unwrap_or((0,0)))
    };
    let (daily_reserved, daily_consumed) = get("daily", w.day)?;
    let (monthly_reserved, monthly_consumed) = get("monthly", w.month)?;
    Ok(Usage {
        daily_reserved,
        daily_consumed,
        monthly_reserved,
        monthly_consumed,
    })
}
