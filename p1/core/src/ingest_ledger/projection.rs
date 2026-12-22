// Revalidate a frozen projection against the stored instants/offsets and original
// decimal. Do not reinterpret historical local dates under today's IANA release.
fn utc_millis(v: &Value) -> Result<i64> {
    let s = v.as_str().ok_or(BAD)?;
    Ok(chrono::DateTime::parse_from_rfc3339(s)
        .map_err(|_| BAD)?
        .timestamp_millis())
}
fn frozen_date(v: &Value) -> Result<Value> {
    let time = utc_millis(&v["utc"])?;
    if v["offset_min"].is_null() {
        return Ok(Value::Null);
    }
    let ms = v["offset_min"]
        .as_i64()
        .and_then(|n| n.checked_mul(60_000))
        .and_then(|n| time.checked_add(n))
        .ok_or(BAD)?;
    Ok(json!(chrono::DateTime::from_timestamp_millis(ms)
        .ok_or(BAD)?
        .date_naive()
        .to_string()))
}
fn frozen_midnight(v: &Value, date: chrono::NaiveDate) -> Result<bool> {
    let t = utc_millis(&v["utc"])?;
    let offset = v["offset_min"]
        .as_i64()
        .and_then(|n| n.checked_mul(60_000))
        .ok_or(BAD)?;
    Ok(t.checked_add(offset)
        == Some(
            date.and_hms_opt(0, 0, 0)
                .ok_or(BAD)?
                .and_utc()
                .timestamp_millis(),
        ))
}
fn kg(v: &Value, from_g: bool) -> Result<Value> {
    if v.is_null() {
        return Ok(Value::Null);
    }
    let s = v.as_str().ok_or(BAD)?;
    let (w, f) = s.split_once('.').unwrap_or((s, ""));
    let n = format!("{w}{f}").parse::<u128>().map_err(|_| BAD)?;
    let scale = f.len() + if from_g { 3 } else { 0 };
    let d = 10u128.checked_pow(scale as u32).ok_or(BAD)?;
    let rem = n % d;
    let whole = n / d;
    Ok(json!(if rem == 0 {
        whole.to_string()
    } else {
        let dec = format!("{rem:0scale$}");
        format!("{whole}.{}", dec.trim_end_matches('0'))
    }))
}
fn min_matches(ms: i64, v: &Value) -> bool {
    if ms % 60_000 == 0 {
        return v.as_i64() == Some(ms / 60_000);
    }
    let expected = ms as f64 / 60_000.;
    v.as_f64()
        .is_some_and(|n| (n - expected).abs() <= expected.abs().max(1.) * f64::EPSILON * 2.)
}
fn check_projection(event: &Value, v: &Value) -> Result<()> {
    let p = &event["payload"];
    let form = v.as_object().ok_or(BAD)?;
    if form.len() != 5
        || !form.contains_key("elapsed_ms")
        || !form.contains_key("staged_ms")
        || v["projection_version"] != 1
    {
        return Err(BAD);
    }
    let tz = v["iana_tzdb"].as_str().ok_or(BAD)?;
    if !(5..=8).contains(&tz.len())
        || !tz.bytes().take(4).all(|x| x.is_ascii_digit())
        || !tz.bytes().skip(4).all(|x| x.is_ascii_lowercase())
    {
        return Err(BAD);
    }
    let view = v["view"].as_object().ok_or(BAD)?;
    let ok = match p["kind"].as_str() {
        Some("weight") => {
            view.len() == 2
                && view.get("kilograms") == Some(&kg(&p["value"], p["unit"] == "g")?)
                && view.get("date") == Some(&frozen_date(&p["at"])?)
                && v["elapsed_ms"].is_null()
                && v["staged_ms"].is_null()
        }
        Some(kind @ ("sleep_session" | "daily_steps")) => {
            let start = utc_millis(&p["start"]["utc"])?;
            let end = utc_millis(&p["end"]["utc"])?;
            let elapsed = end - start;
            if elapsed <= 0
                || v["elapsed_ms"].as_i64() != Some(elapsed)
                || !min_matches(elapsed, &v["view"]["elapsed_minutes"])
                || view.len() != 3
            {
                return Err(BAD);
            }
            if kind == "daily_steps" {
                let date =
                    chrono::NaiveDate::parse_from_str(p["date"].as_str().ok_or(BAD)?, "%Y-%m-%d")
                        .map_err(|_| BAD)?;
                let zone = p["start"]["zone"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .ok_or(BAD)?;
                if p["end"]["zone"].as_str() != Some(zone)
                    || !frozen_midnight(&p["start"], date)?
                    || !frozen_midnight(&p["end"], date.succ_opt().ok_or(BAD)?)?
                {
                    return Err(BAD);
                }

                view.get("count") == Some(&p["value"])
                    && view.get("date") == Some(&p["date"])
                    && v["staged_ms"].is_null()
            } else {
                if view.get("date") != Some(&frozen_date(&p["end"])?)
                    || !view.contains_key("staged_minutes")
                {
                    return Err(BAD);
                }
                if p["stages"].is_null() {
                    v["staged_ms"].is_null() && v["view"]["staged_minutes"].is_null()
                } else {
                    let mut last = start;
                    let mut total = 0;
                    for stage in p["stages"].as_array().ok_or(BAD)? {
                        let from = utc_millis(&stage["start"])?;
                        let to = utc_millis(&stage["end"])?;
                        if from < last || from >= to || to > end {
                            return Err(BAD);
                        }
                        total += to - from;
                        last = to;
                    }
                    v["staged_ms"].as_i64() == Some(total)
                        && min_matches(total, &v["view"]["staged_minutes"])
                }
            }
        }
        _ => false,
    };
    if !ok {
        return Err(BAD);
    }
    Ok(())
}
