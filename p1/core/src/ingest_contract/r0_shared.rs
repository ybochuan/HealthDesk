// Shared pure R0 v1 reader; no IO, authorization, state or persistence.
use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, Utc};
use serde::de::{MapAccess, Visitor};
use serde::Deserializer;
use serde_json::{json, value::RawValue, Map, Value};
use std::{collections::HashSet, fmt};
use tz::TimeZone;

type Result<T> = std::result::Result<T, &'static str>;
pub(super) const MAX_WIRE_BYTES: usize = 2 * 1024 * 1024;
pub(super) const TOO_LARGE: &str = "TOO_LARGE";
const MAX_EXACT: i64 = 9_007_199_254_740_991;
const SCHEMA: &str = "SCHEMA";
const TZDB: &str = "2026f";

pub(crate) fn decode(bytes: &[u8]) -> Result<(Value, Vec<Value>)> {
    let batch = read_batch(bytes)?;
    let views = project_batch(&batch)?.into_iter().map(|p| p.view).collect();
    Ok((batch, views))
}

// Parse the unchanged wire contract before consulting a scoped historical receipt.
pub(crate) fn read_batch(bytes: &[u8]) -> Result<Value> {
    read_with_policy(bytes, false)
}

pub(crate) const MANUAL_WEIGHT: &str = "android.manual.weight";

// Only native R3 ingress and device history replay may select this policy.
pub(super) fn read_with_policy(bytes: &[u8], device: bool) -> Result<Value> {
    require(bytes.len() <= MAX_WIRE_BYTES, TOO_LARGE)?;
    let raw: &RawValue = serde_json::from_slice(bytes).map_err(|_| "JSON")?;
    let batch = parse_value(raw, 0)?;
    object(
        &batch,
        &["schema_version", "batch_id", "source", "events"],
        &[],
    )?;
    require(batch["schema_version"] == 1, SCHEMA)?;
    token(&batch["batch_id"])?;
    let source = &batch["source"];
    object(source, &["namespace", "instance", "channel"], &[])?;
    token(&source["namespace"])?;
    token(&source["instance"])?;
    one_of(&source["channel"], &["fixture", "file", "device_bridge"])?;
    let events = array(&batch["events"], 100)?;
    for event in events {
        event_shape(event)?;
    }
    if device && source["namespace"] == MANUAL_WEIGHT {
        require(source["channel"] == "device_bridge", "SOURCE")?;
        for event in events {
            let payload = &event["payload"];
            require(
                event["identity"]["external_id"].is_string()
                    && event["revision"].is_i64()
                    && payload["kind"] == "weight"
                    && payload["at"]["zone"].is_string()
                    && payload["at"]["offset_min"].is_i64(),
                "SOURCE",
            )?;
        }
    } else {
        require(
            matches!(
                source["namespace"].as_str(),
                Some("fixture.scale" | "fixture.sleep" | "fixture.pedometer")
            ),
            "SOURCE",
        )?;
    }
    let mut ids = HashSet::new();
    for event in events {
        require(ids.insert(&event["identity"]), "DUPLICATE_ID")?;
        if let Some(modified) = event.get("source_modified_utc") {
            utc(modified)?;
        }
    }
    Ok(batch)
}

pub(crate) fn project_batch(batch: &Value) -> Result<Vec<Projection>> {
    batch["events"]
        .as_array()
        .ok_or(SCHEMA)?
        .iter()
        .map(|e| project(&e["payload"]))
        .collect()
}

pub(crate) struct Projection {
    pub(crate) view: Value,
    elapsed_ms: Option<i64>,
    staged_ms: Option<i64>,
}

impl Projection {
    pub(crate) fn stored(&self) -> Value {
        json!({
            "projection_version":1,
            "iana_tzdb":TZDB,
            "elapsed_ms":self.elapsed_ms,
            "staged_ms":self.staged_ms,
            "view":self.view
        })
    }
}

fn require(condition: bool, code: &'static str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(code)
    }
}

// Read numbers from their original JSON token; f64 must not round a fractional
// count/version into a valid integer. All numeric fields in R0 are safe integers.
fn exact_int(s: &str) -> Result<i64> {
    if let Ok(number) = s.parse::<i64>() {
        require((-MAX_EXACT..=MAX_EXACT).contains(&number), SCHEMA)?;
        return Ok(number);
    }
    let unsigned = s.strip_prefix('-').unwrap_or(s);
    let (coefficient, exponent) = unsigned.split_once(['e', 'E']).unwrap_or((unsigned, "0"));
    let (whole, fraction) = coefficient.split_once('.').unwrap_or((coefficient, ""));
    let digits = [whole, fraction].concat();
    let digits = digits.trim_start_matches('0');
    if digits.is_empty() {
        return Ok(0);
    }
    let significant = digits.trim_end_matches('0');
    let exponent: i64 = exponent.parse().map_err(|_| SCHEMA)?;
    let power = exponent
        .checked_sub(fraction.len() as i64)
        .and_then(|n| n.checked_add((digits.len() - significant.len()) as i64))
        .ok_or(SCHEMA)?;
    require(
        (0..=15).contains(&power) && significant.len() + power as usize <= 16,
        SCHEMA,
    )?;
    let number = significant.parse::<i64>().map_err(|_| SCHEMA)? * 10_i64.pow(power as u32);
    require(number <= MAX_EXACT, SCHEMA)?;
    Ok(if s.starts_with('-') { -number } else { number })
}

struct ObjectMembers;
impl<'de> Visitor<'de> for ObjectMembers {
    type Value = Vec<(String, &'de RawValue)>;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON object")
    }
    fn visit_map<M: MapAccess<'de>>(
        self,
        mut map: M,
    ) -> std::result::Result<Self::Value, M::Error> {
        let mut pairs = Vec::new();
        while let Some(pair) = map.next_entry()? {
            pairs.push(pair);
        }
        Ok(pairs)
    }
}

fn parse_value(raw: &RawValue, depth: usize) -> Result<Value> {
    require(depth <= 12, SCHEMA)?;
    let s = raw.get();
    match s.as_bytes().first() {
        Some(b'{') => {
            let pairs = serde_json::Deserializer::from_str(s)
                .deserialize_map(ObjectMembers)
                .map_err(|_| "JSON")?;
            let mut out = Map::new();
            for (k, v) in pairs {
                require(!out.contains_key(&k), "DUPLICATE_KEY")?;
                out.insert(k, parse_value(v, depth + 1)?);
            }
            Ok(Value::Object(out))
        }
        Some(b'[') => {
            let members: Vec<&RawValue> = serde_json::from_str(s).map_err(|_| "JSON")?;
            Ok(Value::Array(
                members
                    .into_iter()
                    .map(|v| parse_value(v, depth + 1))
                    .collect::<Result<_>>()?,
            ))
        }
        Some(b'-' | b'0'..=b'9') => Ok(json!(exact_int(s)?)),
        _ => serde_json::from_str(s).map_err(|_| "JSON"),
    }
}

fn object(v: &Value, required: &[&str], optional: &[&str]) -> Result<()> {
    let m = v.as_object().ok_or(SCHEMA)?;
    require(
        required.iter().all(|k| m.contains_key(*k))
            && m.keys()
                .all(|k| required.contains(&k.as_str()) || optional.contains(&k.as_str())),
        SCHEMA,
    )
}

fn array(v: &Value, max: usize) -> Result<&[Value]> {
    let a = v.as_array().ok_or(SCHEMA)?;
    require((1..=max).contains(&a.len()), SCHEMA)?;
    Ok(a)
}

fn nullable(v: &Value, check: impl FnOnce(&Value) -> Result<()>) -> Result<()> {
    if v.is_null() {
        Ok(())
    } else {
        check(v)
    }
}

fn one_of(v: &Value, choices: &[&str]) -> Result<()> {
    require(v.as_str().is_some_and(|s| choices.contains(&s)), SCHEMA)
}

fn token(v: &Value) -> Result<()> {
    let s = v.as_str().ok_or(SCHEMA)?;
    require(
        s.len() <= 96
            && s.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
            && s.bytes()
                .all(|c| c.is_ascii_alphanumeric() || b":._-".contains(&c)),
        SCHEMA,
    )
}

fn bounded_text(v: &Value, max: usize) -> Result<()> {
    require(
        v.as_str()
            .is_some_and(|s| (1..=max).contains(&s.chars().count())),
        SCHEMA,
    )
}

fn number(v: &Value, min: i64, max: i64) -> Result<()> {
    require(v.as_i64().is_some_and(|x| (min..=max).contains(&x)), SCHEMA)
}

fn shape(v: &Value, pattern: &[u8]) -> Result<()> {
    let s = v.as_str().ok_or(SCHEMA)?;
    require(
        s.len() == pattern.len()
            && s.bytes().zip(pattern).all(|(c, x)| {
                if *x == b'd' {
                    c.is_ascii_digit()
                } else {
                    c == *x
                }
            }),
        SCHEMA,
    )
}

fn instant_shape(v: &Value) -> Result<()> {
    shape(v, b"dddd-dd-ddTdd:dd:dd.dddZ")
}

fn time_shape(v: &Value) -> Result<()> {
    object(v, &["utc", "offset_min", "zone"], &[])?;
    instant_shape(&v["utc"])?;
    nullable(&v["offset_min"], |x| number(x, -840, 840))?;
    nullable(&v["zone"], |x| bounded_text(x, 100))
}

fn decimal_shape(v: &Value) -> Result<()> {
    let s = v.as_str().ok_or(SCHEMA)?;
    let (whole, fraction) = s.split_once('.').map_or((s, None), |(a, b)| (a, Some(b)));
    fn digits(s: &str) -> bool {
        (1..=9).contains(&s.len()) && s.bytes().all(|c| c.is_ascii_digit())
    }
    require(
        digits(whole)
            && (whole.len() == 1 || !whole.starts_with('0'))
            && fraction.is_none_or(digits),
        SCHEMA,
    )
}

fn event_shape(e: &Value) -> Result<()> {
    object(
        e,
        &["op", "identity", "revision", "origin", "payload"],
        &["source_modified_utc"],
    )?;
    one_of(&e["op"], &["upsert"])?;
    let identity = &e["identity"];
    if identity.get("external_id").is_some() {
        object(identity, &["external_id"], &[])?;
        token(&identity["external_id"])?;
    } else {
        object(identity, &["file_sha256", "locator"], &[])?;
        let hash = identity["file_sha256"].as_str().ok_or(SCHEMA)?;
        require(
            hash.len() == 64
                && hash
                    .bytes()
                    .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c)),
            SCHEMA,
        )?;
        token(&identity["locator"])?;
    }
    nullable(&e["revision"], |x| number(x, 1, MAX_EXACT))?;
    let origin = &e["origin"];
    object(origin, &["app", "device"], &[])?;
    nullable(&origin["app"], token)?;
    nullable(&origin["device"], |x| bounded_text(x, 96))?;
    if let Some(modified) = e.get("source_modified_utc") {
        instant_shape(modified)?;
    }
    let p = &e["payload"];
    match p["kind"].as_str() {
        Some("weight") => {
            object(p, &["kind", "at", "value", "unit"], &[])?;
            time_shape(&p["at"])?;
            nullable(&p["value"], decimal_shape)?;
            one_of(&p["unit"], &["g", "kg"])
        }
        Some("sleep_session") => {
            object(p, &["kind", "start", "end", "stages"], &[])?;
            time_shape(&p["start"])?;
            time_shape(&p["end"])?;
            nullable(&p["stages"], |x| {
                for stage in array(x, 256)? {
                    object(stage, &["kind", "start", "end"], &[])?;
                    one_of(
                        &stage["kind"],
                        &["awake", "light", "deep", "rem", "unknown"],
                    )?;
                    instant_shape(&stage["start"])?;
                    instant_shape(&stage["end"])?;
                }
                Ok(())
            })
        }
        Some("daily_steps") => {
            object(p, &["kind", "date", "start", "end", "value", "unit"], &[])?;
            time_shape(&p["start"])?;
            time_shape(&p["end"])?;
            shape(&p["date"], b"dddd-dd-dd")?;
            nullable(&p["value"], |x| number(x, 0, MAX_EXACT))?;
            one_of(&p["unit"], &["count"])
        }
        _ => Err(SCHEMA),
    }
}

fn utc(s: &Value) -> Result<DateTime<Utc>> {
    let s = s.as_str().ok_or(SCHEMA)?;
    let t = NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%.3fZ").map_err(|_| "TIME")?;
    // The R0 oracle uses Gregorian years 1..=9999 and excludes leap seconds.
    require(t.year() >= 1 && &s[17..19] != "60", "TIME")?;
    Ok(t.and_utc())
}

struct Stamp {
    utc: DateTime<Utc>,
    local: Option<NaiveDateTime>,
}

fn iana(name: &str) -> Result<TimeZone> {
    require(jiff_tzdb::VERSION == TZDB, "TZDB")?;
    require(
        name != "localtime" && !name.starts_with("posix/") && !name.starts_with("right/"),
        "TIME",
    )?;
    let (original, tzif) = jiff_tzdb::get(name).ok_or("TIME")?;
    // The bundled lookup itself is case-insensitive; the wire contract is not.
    require(original == name, "TIME")?;
    TimeZone::from_tz_data(tzif).map_err(|_| "TIME")
}

fn stamp(s: &Value) -> Result<Stamp> {
    let utc = utc(&s["utc"])?;
    let seconds = s["offset_min"].as_i64().map(|m| m as i32 * 60);
    if let Some(zone) = s["zone"].as_str() {
        let expected = iana(zone)?
            .find_local_time_type(utc.timestamp())
            .map_err(|_| "TIME")?
            .ut_offset();
        require(Some(expected) == seconds, "TIME")?;
    }
    let local = seconds
        .map(|offset| {
            let t = utc.naive_utc() + chrono::TimeDelta::seconds(i64::from(offset));
            require((1..=9999).contains(&t.year()), "TIME")?;
            Ok::<NaiveDateTime, &'static str>(t)
        })
        .transpose()?;
    Ok(Stamp { utc, local })
}

fn kilograms(raw: &str, from_grams: bool) -> String {
    let (whole, fraction) = raw.split_once('.').unwrap_or((raw, ""));
    let digits = format!("{whole}{fraction}");
    let scale = fraction.len() + if from_grams { 3 } else { 0 };
    let n = digits.parse::<u64>().expect("validated 18 decimal digits");
    let divisor = 10_u64.pow(scale as u32);
    let rem = n % divisor;
    if rem == 0 {
        return (n / divisor).to_string();
    }
    let frac = format!("{rem:0scale$}");
    format!("{}.{}", n / divisor, frac.trim_end_matches('0'))
}

fn minutes(ms: i64) -> Value {
    if ms % 60_000 == 0 {
        json!(ms / 60_000)
    } else {
        json!(ms as f64 / 60_000.)
    }
}

fn project(p: &Value) -> Result<Projection> {
    if p["kind"] == "weight" {
        let at = stamp(&p["at"])?;
        return Ok(Projection {
            elapsed_ms: None,
            staged_ms: None,
            view: json!({
                "date": at.local.map(|t| t.date().to_string()),
                "kilograms": p["value"].as_str().map(|s| kilograms(s, p["unit"] == "g"))
            }),
        });
    }
    let a = stamp(&p["start"])?;
    let b = stamp(&p["end"])?;
    require(a.utc < b.utc, "INTERVAL")?;
    let elapsed = (b.utc - a.utc).num_milliseconds();
    if p["kind"] == "daily_steps" {
        let zone = p["start"]["zone"].as_str().ok_or("DAY")?;
        require(p["end"]["zone"] == zone, "DAY")?;
        let zone = iana(zone).map_err(|_| "DAY")?;
        let day = NaiveDate::parse_from_str(p["date"].as_str().ok_or(SCHEMA)?, "%Y-%m-%d")
            .map_err(|_| "DAY")?;
        require(day.year() >= 1, "DAY")?;
        let next = day.succ_opt().ok_or("DAY")?;
        for (stamp, date) in [(&a, day), (&b, next)] {
            // Check that the submitted endpoint maps to a real local midnight.
            // This rejects gaps before selecting the earliest of repeating midnights.
            require(stamp.local == date.and_hms_opt(0, 0, 0), "DAY")?;
            let first = tz::DateTime::find(
                date.year(),
                date.month() as u8,
                date.day() as u8,
                0,
                0,
                0,
                0,
                zone.as_ref(),
            )
            .map_err(|_| "DAY")?
            .earliest()
            .ok_or("DAY")?;
            require(
                stamp.utc.timestamp_millis() == first.unix_time() * 1000,
                "DAY",
            )?;
        }
        return Ok(Projection {
            elapsed_ms: Some(elapsed),
            staged_ms: None,
            view: json!({"date":p["date"], "elapsed_minutes":minutes(elapsed), "count":p["value"]}),
        });
    }
    let staged = if let Some(stages) = p["stages"].as_array() {
        let mut previous_end = a.utc;
        let mut ms = 0;
        for stage in stages {
            let from = utc(&stage["start"])?;
            let to = utc(&stage["end"])?;
            require(previous_end <= from && from < to && to <= b.utc, "STAGES")?;
            ms += (to - from).num_milliseconds();
            previous_end = to;
        }
        Some(ms)
    } else {
        None
    };
    Ok(Projection {
        elapsed_ms: Some(elapsed),
        staged_ms: staged,
        view: json!({ "date": b.local.map(|t| t.date().to_string()),
            "elapsed_minutes": minutes(elapsed), "staged_minutes": staged.map(minutes) }),
    })
}
