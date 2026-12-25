//! In-memory projection for isolated synthetic responses. No command, transport or cache.
use super::open_meteo::{decode, ForecastData, ForecastProduct, PublicCity};
use crate::{error_codes as ec, p4_device_settings::City, Accounts, Result};
use serde_json::{json, Value};

pub(crate) struct PreviewRequest<'a> {
    token: &'a str,
    city: City,
    revision: u64,
}

pub(crate) struct Response<'a> {
    pub body: &'a [u8],
    pub received_at: i64,
}

impl<'a> PreviewRequest<'a> {
    // Bind the original native ticket and device revision before collecting any responses.
    pub fn capture(accounts: &mut Accounts, token: &'a str) -> Result<Self> {
        let view = accounts.p4_device_settings(token, None)?;
        let (city, revision) = view.preview_scope().ok_or(ec::RECORD_REVISION_CONFLICT)?;
        Ok(Self {
            token,
            city,
            revision,
        })
    }

    pub fn finish(
        self,
        accounts: &mut Accounts,
        current: Option<Response>,
        hourly: Option<Response>,
        daily: Option<Response>,
    ) -> Result<Value> {
        let packet = json!({
            "source":"synthetic", "issuedAt":null,
            "city":self.city, "revision":self.revision,
            "current":self.product(ForecastProduct::Current, current),
            "hourly":self.product(ForecastProduct::Hourly24, hourly),
            "daily":self.product(ForecastProduct::Daily7, daily),
        });
        // A lock, retired ticket, pause or even a change back to the original city
        // invalidates the entire packet, independently of per-product decode failures.
        if accounts
            .p4_device_settings(self.token, None)?
            .preview_scope()
            != Some((self.city, self.revision))
        {
            return Err(ec::RECORD_REVISION_CONFLICT);
        }
        Ok(packet)
    }

    fn product(&self, kind: ForecastProduct, response: Option<Response>) -> Option<Value> {
        let city = match self.city {
            City::Shenzhen => PublicCity::Shenzhen,
            City::Beijing => PublicCity::Beijing,
        };
        let response = response?;
        let result = decode(city, kind, response.body, response.received_at).ok()?;
        project(result)
    }
}

pub(crate) fn project(result: super::open_meteo::TransientForecast) -> Option<Value> {
    let received = result.received_at;
    let (data, ttl) =
        match result.data {
            ForecastData::Current { valid_at, estimate } => {
                let v = estimate.values;
                (
                    json!({"at":valid_at*1000, "temperatureC":v.temperature_c,
                    "condition":v.condition, "humidityPct":v.humidity_pct, "windMS":v.wind_m_s}),
                    1800,
                )
            }
            ForecastData::Hourly(rows) => {
                let hours: Vec<_> = rows.into_iter().map(|h| json!({
                    "at":h.at*1000,"temperatureC":h.values.temperature_c,
                    "condition":h.values.condition,"precipitationMm":h.values.precipitation_mm
                })).collect();
                (Value::Array(hours), 3600)
            }
            ForecastData::Daily(rows) => {
                let mut days = Vec::with_capacity(7);
                for row in rows {
                    // decode has verified UTC+8 for every local day in the horizon.
                    let midnight = chrono::NaiveDate::parse_from_str(&row.local_day, "%Y-%m-%d")
                        .ok()?
                        .and_hms_opt(0, 0, 0)?
                        .and_utc()
                        .timestamp()
                        - 8 * 3600;
                    days.push(json!({"at":midnight*1000,"minC":row.min_c,
                        "maxC":row.max_c,"precipitationMm":row.precipitation_mm}));
                }
                (Value::Array(days), 21600)
            }
        };
    Some(json!({"receivedAt":received*1000,"expiresAt":(received+ttl)*1000,"data":data}))
}

// This method is absent in regular builds. Source, clock and scenario are
// native-only. Beijing deliberately lacks hourly coverage in this scenario.
#[cfg(all(debug_assertions, feature = "p4-forecast-smoke"))]
impl Accounts {
    pub fn p4_forecast_smoke(&mut self, token: &str) -> Result<Value> {
        use super::open_meteo::fixtures::synthetic_document;
        let request = PreviewRequest::capture(self, token)?;
        let now = chrono::Utc::now().timestamp();
        let beijing = request.city == City::Beijing;
        let mut current = synthetic_document(ForecastProduct::Current, now);
        let mut hourly = synthetic_document(ForecastProduct::Hourly24, now);
        let mut daily = synthetic_document(ForecastProduct::Daily7, now);
        current["current"]["temperature_2m"] = json!(if beijing { -4 } else { 23 });
        hourly["hourly"]["precipitation"][0] = json!(0.125);
        hourly["hourly"]["temperature_2m"][1] = Value::Null;
        if beijing {
            for doc in [&mut current, &mut daily] {
                doc["latitude"] = json!(39.91);
                doc["longitude"] = json!(116.40);
            }
        }
        let bodies = [current, hourly, daily].map(|doc| doc.to_string());
        let response = |index: usize| Response {
            body: bodies[index].as_bytes(),
            received_at: now,
        };
        use super::model::{AlertCoverage, Alerts, OfficialAlert};
        let bulletin = |id: &str, withdrawn: bool, end: i64| OfficialAlert {
            id: id.into(),
            issued_at: now - 300,
            starts_at: now - 120,
            ends_at: end,
            withdrawn,
            supersedes: None,
            issuer: "模拟气象台 / Demo weather office".into(),
            description: "大风演练 / Wind drill".into(),
        };
        let feed = Alerts {
            status: if beijing {
                AlertCoverage::Unavailable
            } else {
                AlertCoverage::Reported
            },
            items: if beijing {
                vec![]
            } else {
                vec![
                    bulletin("demo-1", false, now + 600),
                    bulletin("demo-2", true, now + 600),
                    bulletin("demo-3", false, now - 60),
                ]
            },
        };
        let mut packet = request.finish(
            self,
            Some(response(0)),
            (!beijing).then(|| response(1)),
            Some(response(2)),
        )?;
        packet["alerts"] = json!({"source":"synthetic", "scope":"city-point",
            "receivedAt":now*1000, "feed":feed});
        Ok(packet)
    }
}
