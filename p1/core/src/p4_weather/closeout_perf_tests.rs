// Opt in with cargo test --lib pre_p5_perf_ -- --ignored --test-threads=1 --nocapture
#[test]
#[ignore = "explicit performance probe; synthetic cache only"]
fn pre_p5_perf_weather_file_cache() {
    use crate::pre_p5_perf::{report, N};
    use std::time::{Duration, Instant};
    struct Temp(std::path::PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let dir = Temp(std::env::temp_dir().join(format!("hd-p4-cache-perf-{}", crate::id().unwrap())));
    std::fs::create_dir(&dir.0).unwrap();
    let path = dir.0.join("weather.sqlite");
    let open = || WeatherCache::attach(rusqlite::Connection::open(&path).unwrap()).unwrap();
    let p = Product::Current;
    let mut c = open();
    for i in 1000..1256 {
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
    let k = CacheKey::new("fixture", "1255", p, "2026-12-24").unwrap();
    let read = |c: &mut WeatherCache| {
        let hit = c.read(&k, T + 1).unwrap().unwrap();
        assert_eq!(hit.freshness, Freshness::Fresh);
        let Data::Current(v) = hit.snapshot.data() else {
            panic!("wrong product");
        };
        assert_eq!(v.values.temperature_c, Some(0.0));
    };
    read(&mut c);
    let mut warm = Vec::with_capacity(N);
    for _ in 0..N {
        let t = Instant::now();
        read(&mut c);
        warm.push(t.elapsed());
    }
    drop(c);
    let mut reopen = Vec::with_capacity(N);
    for _ in 0..N {
        let t = Instant::now();
        let mut c = open();
        c.select("fixture", "1255", "Asia/Shanghai", policy(3600), T + 1)
            .unwrap();
        read(&mut c);
        reopen.push(t.elapsed());
        // Connection drop is outside the open/read timing; OS pages may be warm.
    }
    let a = report("weather_warm_256", &warm);
    let b = report("weather_reopen_256", &reopen);
    assert!(a <= Duration::from_millis(300) && b <= Duration::from_millis(300));
}
