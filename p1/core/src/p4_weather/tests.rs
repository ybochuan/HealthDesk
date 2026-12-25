use super::{cache::*, model::*};
use serde_json::{json, Value};
// 2026-12-23T16:00:00Z = December 24 at midnight in Shanghai.
const T: i64 = 1798041600;
fn data(product: Product, at: i64) -> Value {
    match product {
        Product::Current => {
            json!({"current":{"basis":"observation","values":{"temperature_c":0.0}}})
        }
        Product::Hourly => json!({"hourly":[{"at":at,"values":{"precipitation_mm":0.0}}]}),
        Product::Daily => json!({"daily":[{"local_day":"2026-12-24","min_c":0.0,"max_c":1.0}]}),
        Product::AirQuality => json!({"air_quality":{"basis":"observation","pm25_ug_m3":0.0}}),
        Product::Alerts => json!({"alerts":{"status":"unavailable","items":[]}}),
    }
}
fn payload(p: Product) -> Value {
    json!({"provider":"fixture","city":"101","source_revision":"r1","zone":"Asia/Shanghai",
        "source_at":T,"valid_from":T,"valid_until":T+86400,"data":data(p,T)})
}
fn key(p: Product) -> CacheKey {
    CacheKey::new("fixture", "101", p, "2026-12-24").unwrap()
}
fn parsed(p: Product, v: &Value) -> Result<Snapshot, WeatherError> {
    Snapshot::decode(&key(p), &serde_json::to_vec(v).unwrap(), T)
}
fn policy(seconds: i64) -> SourcePolicy {
    SourcePolicy::new("fictional-terms-v1", "Synthetic weather feed", seconds).unwrap()
}
fn cache() -> WeatherCache {
    let mut c = WeatherCache::attach(rusqlite::Connection::open_in_memory().unwrap()).unwrap();
    c.select("fixture", "101", "Asia/Shanghai", policy(86400), T)
        .unwrap();
    c
}
fn put(c: &mut WeatherCache, p: Product, v: &Value) -> Result<(), WeatherError> {
    let ticket = c.begin(&key(p))?;
    c.publish(ticket, parsed(p, v)?, || true)
}
#[test]
fn independent_ttls_and_offline_expiry() {
    let mut c = cache();
    for (p, ttl) in [
        (Product::Current, 1800),
        (Product::Hourly, 3600),
        (Product::Daily, 21600),
        (Product::AirQuality, 3600),
        (Product::Alerts, 900),
    ] {
        put(&mut c, p, &payload(p)).unwrap();
        assert_eq!(
            c.read(&key(p), T + ttl - 1).unwrap().unwrap().freshness,
            Freshness::Fresh
        );
        assert_eq!(
            c.read(&key(p), T + ttl).unwrap().unwrap().freshness,
            Freshness::Stale
        );
        assert_eq!(
            c.read(&key(p), T - 1).unwrap().unwrap().freshness,
            Freshness::Stale
        );
    }
}
#[test]
fn short_validity_and_unknown_not_zero() {
    let mut c = cache();
    let mut v = payload(Product::Current);
    v["valid_until"] = json!(T + 33);
    put(&mut c, Product::Current, &v).unwrap();
    let read = c.read(&key(Product::Current), T + 33).unwrap().unwrap();
    assert_eq!(read.freshness, Freshness::Stale);
    let Data::Current(cur) = read.snapshot.data() else {
        panic!()
    };
    assert_eq!(cur.values.temperature_c, Some(0.));
    assert_eq!(cur.values.humidity_pct, None);
    assert!(c.read(&key(Product::Daily), T).unwrap().is_none());
}
#[test]
fn air_and_pollen_missing_null_and_measured_zero_survive_cache_roundtrip() {
    let p = Product::AirQuality;
    for (air, pm25, pm10, pollen, index) in [
        (json!({"basis":"observation","pm25_ug_m3":0.0}), Some(0.), None, None, None),
        (json!({"basis":"observation","pm25_ug_m3":null,"pm10_ug_m3":0.0,
                "grass_pollen_grains_m3":null}), None, Some(0.), None, None),
        (json!({"basis":"observation","grass_pollen_grains_m3":0.0,
                "index":0.0,"scale":"fixture-scale"}), None, None, Some(0.), Some(0.)),
    ] {
        let mut c = cache();
        let mut v = payload(p);
        v["data"]["air_quality"] = air;
        put(&mut c, p, &v).unwrap();
        let hit = c.read(&key(p), T).unwrap().unwrap();
        let Data::AirQuality(a) = hit.snapshot.data() else { panic!("wrong product"); };
        assert_eq!((a.pm25_ug_m3, a.pm10_ug_m3, a.grass_pollen_grains_m3, a.index),
                   (pm25, pm10, pollen, index));
    }
}
#[test]
fn city_zone_uses_provider_instant_not_utc_day_or_host_day() {
    let mut v = payload(Product::Hourly);
    v["zone"] = json!("America/New_York");
    assert!(parsed(Product::Hourly, &v).is_err());
    let ny = CacheKey::new("fixture", "101", Product::Hourly, "2026-12-23").unwrap();
    assert!(Snapshot::decode(&ny, &serde_json::to_vec(&v).unwrap(), T).is_ok());
    v["zone"] = json!("Fake/Not_A_Zone");
    assert!(Snapshot::decode(&ny, &serde_json::to_vec(&v).unwrap(), T).is_err());
}
#[test]
fn reject_unexpected_fields_mismatched_identity_and_unbounded_data() {
    let p = Product::Current;
    for (name, val) in [
        ("city", json!("999")),
        ("latitude", json!(10)),
        ("source_at", json!(T + 1)),
        ("extra", json!("no")),
    ] {
        let mut v = payload(p);
        v[name] = val;
        assert!(parsed(p, &v).is_err(), "{name}");
    }
    let mut v = payload(p);
    v["data"]["current"]["values"]["humidity_pct"] = json!(101);
    assert!(parsed(p, &v).is_err());
    assert!(CacheKey::new("fixture", "101,20", p, "2026-12-24").is_err());
    assert!(CacheKey::new("fixture", "101", p, "2026-02-30").is_err());
    assert!(Snapshot::decode(&key(p), &vec![b' '; 131073], T).is_err());
    assert!(parsed(Product::Current, &payload(Product::Hourly)).is_err());
}
#[test]
fn bounded_forecast_semantics_and_air_quality_scale() {
    let p = Product::Hourly;
    let mut v = payload(p);
    v["data"]["hourly"] = json!([{"at":T,"values":{}},{"at":T,"values":{}}]);
    assert!(parsed(p, &v).is_err());
    v["data"]["hourly"] = json!(vec![json!({"at":T,"values":{}}); 25]);
    assert!(parsed(p, &v).is_err());
    let p = Product::Daily;
    let mut v = payload(p);
    v["data"]["daily"][0]["min_c"] = json!(5);
    assert!(parsed(p, &v).is_err());
    let p = Product::AirQuality;
    let mut v = payload(p);
    v["data"]["air_quality"]["index"] = json!(42);
    assert!(parsed(p, &v).is_err());
    v["data"]["air_quality"]["scale"] = json!("fixture-scale");
    assert!(parsed(p, &v).is_ok());
}
fn alert(id: &str, issued: i64) -> Value {
    json!({"id":id,"issued_at":issued,"starts_at":T,"ends_at":T+600,
    "withdrawn":false,"issuer":"合成台","description":"合成预警示例"})
}
#[test]
fn alerts_dedup_withdrawal_and_unknown_are_explicit() {
    let p = Product::Alerts;
    let mut v = payload(p);
    let a = alert("a", T);
    let b = alert("b", T - 1);
    let s = parsed(p, &v).unwrap();
    assert_eq!(s.alert_state(T), AlertState::Unknown);
    v["data"]["alerts"] = json!({"status":"reported","items":[a.clone(),a.clone(),b.clone()]});
    let s = parsed(p, &v).unwrap();
    assert_eq!(s.alert_state(T), AlertState::Active(2));
    assert_eq!(s.alert_state(T + 600), AlertState::Unknown);
    v["data"]["alerts"]["items"][0]["description"] = json!("conflicting");
    assert!(parsed(p, &v).is_err());
    let mut w = a.clone();
    w["withdrawn"] = json!(true);
    v["data"]["alerts"] = json!({"status":"reported","items":[w]});
    assert_eq!(parsed(p, &v).unwrap().alert_state(T), AlertState::Unknown);
    v["data"]["alerts"] = json!({"status":"explicit_none","items":[]});
    let s = parsed(p, &v).unwrap();
    assert_eq!(s.alert_state(T), AlertState::NoneReported);
    assert_eq!(s.alert_state(T + 900), AlertState::Unknown);
}
#[test]
fn revoked_guard_or_previous_selection_cannot_publish_and_active_job_survives() {
    let mut c = cache();
    let p = Product::Current;
    let k = key(p);
    let v = payload(p);
    let t = c.begin(&k).unwrap();
    assert!(c.begin(&k).is_err());
    c.invalidate();
    let t2 = c.begin(&k).unwrap();
    assert!(c.publish(t, parsed(p, &v).unwrap(), || true).is_err());
    assert!(c.begin(&k).is_err());
    let mut checks = 0;
    assert!(c
        .publish(t2, parsed(p, &v).unwrap(), || {
            checks += 1;
            checks == 1
        })
        .is_err());
    assert!(c.read(&k, T).unwrap().is_none());
    let t = c.begin(&k).unwrap();
    c.select("fixture", "102", "Asia/Shanghai", policy(86400), T)
        .unwrap();
    assert!(c.publish(t, parsed(p, &v).unwrap(), || true).is_err());
    assert!(c.begin(&k).is_err());
}
#[test]
fn stale_source_cannot_overwrite_or_cross_keys() {
    let mut c = cache();
    let p = Product::Current;
    let k = key(p);
    let v = payload(p);
    put(&mut c, p, &v).unwrap();
    // Same local day but older observation; the payload arrives later.
    let at = T + 120;
    let mut v = v;
    v["valid_from"] = json!(T + 60);
    v["source_at"] = json!(T + 60);
    let t = c.begin(&k).unwrap();
    c.publish(
        t,
        Snapshot::decode(&k, &serde_json::to_vec(&v).unwrap(), at).unwrap(),
        || true,
    )
    .unwrap();
    let t = c.begin(&k).unwrap();
    assert!(c
        .publish(
            t,
            Snapshot::decode(&k, &serde_json::to_vec(&payload(p)).unwrap(), at + 1).unwrap(),
            || true
        )
        .is_err());
    assert_eq!(
        c.read(&k, at + 1).unwrap().unwrap().snapshot.source_at(),
        T + 60
    );
    let d = key(Product::Daily);
    let t = c.begin(&d).unwrap();
    assert!(c
        .publish(t, parsed(p, &payload(p)).unwrap(), || true)
        .is_err());
}
#[test]
fn foreign_store_refused_and_dedicated_cache_reopens() {
    let foreign = rusqlite::Connection::open_in_memory().unwrap();
    foreign
        .execute_batch("CREATE TABLE protected_data(x)")
        .unwrap();
    assert!(WeatherCache::attach(foreign).is_err());
    let dir = std::env::temp_dir().join(format!(
        "healthdesk-weather-fixture-{}-{}",
        std::process::id(),
        T
    ));
    let file = dir.join("weather.sqlite");
    std::fs::create_dir(&dir).unwrap();
    let mut c = WeatherCache::attach(rusqlite::Connection::open(&file).unwrap()).unwrap();
    c.select("fixture", "101", "Asia/Shanghai", policy(86400), T)
        .unwrap();
    put(&mut c, Product::Daily, &payload(Product::Daily)).unwrap();
    drop(c);
    let mut c = WeatherCache::attach(rusqlite::Connection::open(&file).unwrap()).unwrap();
    c.select("fixture", "101", "Asia/Shanghai", policy(86400), T)
        .unwrap();
    assert!(c.read(&key(Product::Daily), T).unwrap().is_some());
    drop(c);
    std::fs::remove_file(file).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn observations_models_and_forecasts_never_overwrite_each_other() {
    let p = Product::Current;
    let mut c = cache();
    put(&mut c, p, &payload(p)).unwrap();
    for (basis, name) in [
        (Basis::ModelEstimate, "model_estimate"),
        (Basis::Forecast, "forecast"),
    ] {
        let k = CacheKey::for_basis("fixture", "101", p, "2026-12-24", Some(basis)).unwrap();
        let mut v = payload(p);
        v["data"]["current"]["basis"] = json!(name);
        assert!(parsed(p, &v).is_err());
        let t = c.begin(&k).unwrap();
        c.publish(
            t,
            Snapshot::decode(&k, &serde_json::to_vec(&v).unwrap(), T).unwrap(),
            || true,
        )
        .unwrap();
        assert!(c.read(&k, T).unwrap().is_some());
    }
    let s = c.read(&key(p), T).unwrap().unwrap();
    let Data::Current(cur) = s.snapshot.data() else {
        panic!()
    };
    assert_eq!(cur.basis, Basis::Observation);
}
#[test]
fn stricter_retention_or_clearing_never_surfaces_old_public_data() {
    let mut c = cache();
    put(&mut c, Product::Current, &payload(Product::Current)).unwrap();
    c.select("fixture", "101", "Asia/Shanghai", policy(15), T)
        .unwrap();
    assert!(c.read(&key(Product::Current), T + 15).unwrap().is_none());
    c.select("fixture", "101", "Asia/Shanghai", policy(86400), T)
        .unwrap();
    assert!(c.read(&key(Product::Current), T + 15).unwrap().is_none());
    let t = c.begin(&key(Product::Daily)).unwrap();
    c.clear().unwrap();
    assert!(c
        .publish(
            t,
            parsed(Product::Daily, &payload(Product::Daily)).unwrap(),
            || true
        )
        .is_err());
}
#[test]
fn abandoned_refresh_releases_slot_and_foreign_cache_cannot_consume_ticket() {
    let k = key(Product::Current);
    let mut a = cache();
    let mut b = cache();
    let t = a.begin(&k).unwrap();
    drop(t);
    let t = a.begin(&k).unwrap();
    let other = b.begin(&k).unwrap();
    assert!(b
        .publish(
            t,
            parsed(Product::Current, &payload(Product::Current)).unwrap(),
            || true
        )
        .is_err());
    assert!(b.begin(&k).is_err());
    b.publish(
        other,
        parsed(Product::Current, &payload(Product::Current)).unwrap(),
        || true,
    )
    .unwrap();
}

#[test]
fn source_credit_terms_and_no_cache_policy_cannot_be_bypassed_by_reselecting() {
    let p = Product::Daily;
    let mut c = cache();
    put(&mut c, p, &payload(p)).unwrap();
    assert_eq!(
        c.read(&key(p), T).unwrap().unwrap().attribution,
        "Synthetic weather feed"
    );
    c.select("fixture", "101", "Asia/Shanghai", policy(10), T)
        .unwrap();
    c.select("fixture", "101", "Asia/Shanghai", policy(86400), T)
        .unwrap();
    assert!(c.read(&key(p), T + 10).unwrap().is_none());
    put(&mut c, p, &payload(p)).unwrap();
    c.select(
        "fixture",
        "101",
        "Asia/Shanghai",
        SourcePolicy::new("different-terms", "Different source notice", 86400).unwrap(),
        T,
    )
    .unwrap();
    assert!(c.read(&key(p), T).unwrap().is_none());
    put(&mut c, p, &payload(p)).unwrap();
    c.select("fixture", "101", "Asia/Shanghai", policy(0), T)
        .unwrap();
    assert!(c.begin(&key(p)).is_err());
    c.select("fixture", "101", "Asia/Shanghai", policy(86400), T)
        .unwrap();
    assert!(c.read(&key(p), T).unwrap().is_none());
}
#[test]
fn repeated_dst_hour_stays_two_distinct_forecast_instants() {
    let a = 1793511000; // Nov 1 05:30Z and 06:30Z are both 01:30 in New York (EDT/EST).
    let p = Product::Hourly;
    let mut v = payload(p);
    v["source_at"] = json!(a);
    v["valid_from"] = json!(a);
    v["valid_until"] = json!(a + 86400);
    v["zone"] = json!("America/New_York");
    v["data"] = json!({"hourly":[{"at":a,"values":{}},{"at":a+3600,"values":{}}]});
    let k = CacheKey::new("fixture", "101", p, "2026-11-01").unwrap();
    let s = Snapshot::decode(&k, &serde_json::to_vec(&v).unwrap(), a).unwrap();
    let Data::Hourly(h) = s.data() else { panic!() };
    assert_eq!(h.len(), 2);
    assert_eq!(h[1].at - h[0].at, 3600);
}
#[test]
fn explicit_superseded_alert_does_not_remain_active() {
    let p = Product::Alerts;
    let mut v = payload(p);
    let a = alert("a", T - 10);
    let mut b = alert("b", T);
    b["supersedes"] = json!({"id":"a","issued_at":T-10});
    b["withdrawn"] = json!(true);
    v["data"]["alerts"] = json!({"status":"reported","items":[b,a]});
    assert_eq!(parsed(p, &v).unwrap().alert_state(T), AlertState::Unknown);
}
#[test]
fn absent_conditions_and_calm_wind_do_not_invent_sunshine_or_clouds() {
    let p = Product::Current;
    let mut v = payload(p);
    v["data"]["current"]["values"]["wind_m_s"] = json!(0);
    let s = parsed(p, &v).unwrap();
    let Data::Current(c) = s.data() else { panic!() };
    assert!(c.values.condition.is_none());
    assert_eq!(c.values.wind_m_s, Some(0.));
    v["data"]["current"]["values"]["condition"] = json!("partly_cloudy");
    assert!(parsed(p, &v).is_ok());
}
#[test]
fn absent_source_time_positional_arrays_and_equal_issue_conflict_fail_closed() {
    let p = Product::Current;
    let mut v = payload(p);
    v.as_object_mut().unwrap().remove("source_at");
    assert!(parsed(p, &v).is_err());
    let mut v = payload(p);
    v["data"]["current"]["values"] = json!([null, 0, null, null, null, null, null]);
    assert!(parsed(p, &v).is_err());
    let mut c = cache();
    put(&mut c, p, &payload(p)).unwrap();
    let mut v = payload(p);
    v["data"]["current"]["values"]["temperature_c"] = json!(10);
    let t = c.begin(&key(p)).unwrap();
    assert_eq!(
        c.publish(
            t,
            Snapshot::decode(&key(p), &serde_json::to_vec(&v).unwrap(), T + 30).unwrap(),
            || true
        ),
        Err(WeatherError::Conflict)
    );
}

#[test]
fn early_purge_on_shrunk_license_even_without_future_reads_and_cache_capacity() {
    let p = Product::Current;
    let mut c = cache();
    let file = rusqlite::Connection::open_in_memory().unwrap();
    file.execute_batch("CREATE TEMP TABLE weather_v1(trap)")
        .unwrap();
    assert!(WeatherCache::attach(file).is_err());
    put(&mut c, p, &payload(p)).unwrap();
    c.select("fixture", "101", "Asia/Shanghai", policy(5), T + 10)
        .unwrap();
    assert_eq!(c.row_count_for_test(), 0);
    c.select("fixture", "101", "Asia/Shanghai", policy(3600), T + 10)
        .unwrap();
    for i in 1000..1257 {
        let city = i.to_string();
        c.select("fixture", &city, "Asia/Shanghai", policy(3600), T)
            .unwrap();
        let k = CacheKey::new("fixture", &city, p, "2026-12-24").unwrap();
        let mut v = payload(p);
        v["city"] = json!(city);
        let t = c.begin(&k).unwrap();
        c.publish(
            t,
            Snapshot::decode(&k, &serde_json::to_vec(&v).unwrap(), T).unwrap(),
            || true,
        )
        .unwrap();
    }
    assert_eq!(c.row_count_for_test(), 256);
    c.select("fixture", "1000", "Asia/Shanghai", policy(3600), T)
        .unwrap();
    assert!(c
        .read(
            &CacheKey::new("fixture", "1000", p, "2026-12-24").unwrap(),
            T
        )
        .unwrap()
        .is_none());
    c.purge_expired(T + 3600).unwrap();
    assert_eq!(c.row_count_for_test(), 0);
}
#[test]
fn refetch_cannot_move_observation_clock_and_estimate_not_effective_in_future() {
    let p = Product::Current;
    let k = key(p);
    let v = payload(p);
    let later = T + 24 * 60;
    let observation = Snapshot::decode(&k, &serde_json::to_vec(&v).unwrap(), later).unwrap();
    assert_eq!(observation.expires_at(), T + 30 * 60);
    assert_eq!(observation.freshness(T + 30 * 60), Freshness::Stale);
    let k = CacheKey::for_basis(
        "fixture",
        "101",
        p,
        "2026-12-24",
        Some(Basis::ModelEstimate),
    )
    .unwrap();
    let mut v = v;
    v["valid_from"] = json!(T + 900);
    v["data"]["current"]["basis"] = json!("model_estimate");
    let model = Snapshot::decode(&k, &serde_json::to_vec(&v).unwrap(), T).unwrap();
    assert_eq!(model.freshness(T), Freshness::NotYetValid);
    assert_eq!(model.freshness(T + 900), Freshness::Fresh);
}

#[test]
fn selected_native_city_zone_and_attribution_bound_even_when_date_and_notice_match() {
    let p = Product::Current;
    let mut c = cache();
    let k = key(p);
    let mut v = payload(p);
    v["zone"] = json!("Asia/Tokyo");
    let m = Snapshot::decode(&k, &serde_json::to_vec(&v).unwrap(), T).unwrap();
    let t = c.begin(&k).unwrap();
    assert!(c.publish(t, m, || true).is_err());
    assert!(c.read(&k, T).unwrap().is_none());
    put(&mut c, p, &payload(p)).unwrap();
    c.select(
        "fixture",
        "101",
        "Asia/Shanghai",
        SourcePolicy::new("fictional-terms-v1", "Changed credit", 86400).unwrap(),
        T,
    )
    .unwrap();
    assert!(c.read(&k, T).unwrap().is_none());
    put(&mut c, p, &payload(p)).unwrap();
    c.select("fixture", "101", "Asia/Tokyo", policy(86400), T)
        .unwrap();
    assert!(c.read(&k, T).unwrap().is_none());
}

#[test]
fn forecast_day_uses_local_midnight_and_keeps_products_and_gaps_separate() {
    let mut c = cache();
    let mut hourly = payload(Product::Hourly);
    hourly["valid_from"] = json!(T + 23 * 3600);
    hourly["valid_until"] = json!(T + 30 * 3600);
    hourly["data"] = json!({"hourly":[
        {"at":T+23*3600,"values":{"temperature_c":0.0}},
        {"at":T+24*3600,"values":{"temperature_c":null}},
        {"at":T+26*3600,"values":{"temperature_c":1.0}}
    ]});
    put(&mut c, Product::Hourly, &hourly).unwrap();
    let mut daily = payload(Product::Daily);
    daily["valid_until"] = json!(T + 3 * 86400);
    daily["data"] = json!({"daily":[{"local_day":"2026-12-24","min_c":0.0},{"local_day":"2026-12-25","max_c":2.0}]});
    put(&mut c, Product::Daily, &daily).unwrap();
    let first = c.forecast_day("2026-12-24", T).unwrap().hourly.unwrap();
    assert_eq!(first.indices, vec![0]);
    let day = c.forecast_day("2026-12-25", T + 3600).unwrap();
    let hourly = day.hourly.unwrap();
    assert_eq!(hourly.indices, vec![1, 2]);
    assert_eq!(hourly.view.freshness, Freshness::Stale);
    assert_eq!(hourly.view.attribution, "Synthetic weather feed");
    let Data::Hourly(rows) = hourly.view.snapshot.data() else {
        panic!()
    };
    assert_eq!(rows[1].values.temperature_c, None);
    let daily = day.daily.unwrap();
    assert_eq!(daily.indices, vec![1]);
    assert_eq!(daily.view.freshness, Freshness::Fresh);
    assert!(c.forecast_day("2026-12-26", T).unwrap().daily.is_none());
    assert!(c.forecast_day("2026-02-29", T).is_err());
    c.select("fixture", "102", "Asia/Shanghai", policy(86400), T)
        .unwrap();
    let other = c.forecast_day("2026-12-25", T).unwrap();
    assert!(other.daily.is_none() && other.hourly.is_none());
    c.select("fixture", "101", "Asia/Shanghai", policy(86400), T)
        .unwrap();
    let gone = c.forecast_day("2026-12-25", T + 86400).unwrap();
    assert!(gone.daily.is_none() && gone.hourly.is_none());
    c.select("fixture", "101", "Asia/Shanghai", policy(0), T + 86400)
        .unwrap();
    assert!(matches!(
        c.forecast_day("2026-12-25", T + 86400),
        Err(WeatherError::Revoked)
    ));
}

#[test]
fn forecast_day_never_merges_incompatible_editions() {
    let mut c = cache();
    let mut early = payload(Product::Daily);
    early["valid_until"] = json!(T + 2 * 86400);
    early["data"] = json!({"daily":[{"local_day":"2026-12-25","min_c":1.0}]});
    put(&mut c, Product::Daily, &early).unwrap();
    let k = CacheKey::new("fixture", "101", Product::Daily, "2026-12-25").unwrap();
    let mut late = early;
    late["valid_from"] = json!(T + 86400);
    late["source_at"] = json!(T + 30);
    late["source_revision"] = json!("r2");
    late["data"] = json!({"daily":[{"local_day":"2026-12-25","max_c":8.0}]});
    let ticket = c.begin(&k).unwrap();
    c.publish(
        ticket,
        Snapshot::decode(&k, &serde_json::to_vec(&late).unwrap(), T + 30).unwrap(),
        || true,
    )
    .unwrap();
    let edition = c.forecast_day("2026-12-25", T + 60).unwrap().daily.unwrap();
    assert_eq!(edition.view.snapshot.source_revision(), "r2");
    let Data::Daily(rows) = edition.view.snapshot.data() else {
        panic!()
    };
    assert_eq!(rows[0].min_c, None);
    c.clear().unwrap();
    assert!(c
        .forecast_day("2026-12-25", T + 61)
        .unwrap()
        .daily
        .is_none());
}

include!("closeout_perf_tests.rs");
