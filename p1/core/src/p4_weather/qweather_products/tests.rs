use super::*;
use crate::p4_weather::{
    model::{Basis, Current},
    qweather_v1::Plan,
    qweather_wire::DedicatedHost,
};
use chrono::DateTime;
use serde_json::{json, Value};
const T: i64 = 1798167600;
fn at(t: i64) -> String {
    DateTime::from_timestamp(t, 0)
        .unwrap()
        .format("%Y-%m-%dT%H:%MZ")
        .to_string()
}
fn meta() -> Value {
    json!({"tag":"NOT-A-TIME","attributions":[ATTRIBUTION_URL]})
}
fn hourly(t: i64, n: usize) -> Value {
    let start = t - t.rem_euclid(HOUR);
    let rows = (0..n)
        .map(|i| {
            json!({"forecastTime":at(start+i as i64*HOUR),
        "temperature":if i==0 {Value::Null}else{json!({"value":12.,"unit":"°C"})},
        "precipitation":{"amount":{"value":0,"unit":"mm"}},"humidity":0.5})
        })
        .collect::<Vec<_>>();
    json!({"metadata":meta(),"hours":rows})
}
fn daily(t: i64, n: usize) -> Value {
    let start = local_midnight(t);
    let rows = (0..n)
        .map(|i| {
            json!({"forecastStartTime":at(start+i as i64*DAY),
        "forecastEndTime":at(start+(i as i64+1)*DAY),"temperatureMin":{"value":0,"unit":"°C"},
        "temperatureMax":null,"nighttime":{"precipitation":{"amount":{"value":17,"unit":"mm"}}}})
        })
        .collect::<Vec<_>>();
    json!({"metadata":meta(),"days":rows})
}
fn air() -> Value {
    json!({"metadata":meta(),"indexes":[{"code":"cn-mee","aqi":0},{"code":"cn-mee-1h","aqi":140}],
    "pollutants":[{"code":"pm2p5","concentration":{"value":10.2,"unit":"μg/m3"}},{"code":"pm10","concentration":null}]})
}
fn read(city: PublicCity, p: Product, received: i64, body: &Value) -> W<Transient> {
    Plan::candidate(
        &DedicatedHost::parse("synthetic.qweatherapi.com").unwrap(),
        city,
        p,
    )
    .decode(body.to_string().as_bytes(), false, received)
}
fn project_fixture(
    city: PublicCity,
    p: Product,
    received: i64,
    now: i64,
    body: &Value,
) -> W<Projection> {
    project(city, p, read(city, p, received, body)?, now)
}
#[test]
fn actual_24_hour_coverage_and_partial_no_padding_for_both_fixed_cities() {
    for city in [PublicCity::Shenzhen, PublicCity::Beijing] {
        for n in [1, 6, 24] {
            let x = project_fixture(city, Product::Hourly24, T, T + 60, &hourly(T, n)).unwrap();
            assert_eq!(x.product(), Product::Hourly24);
            assert_eq!(x.city(), city);
            assert_eq!(x.issued_at(), None);
            assert_eq!(x.received_at(), T);
            let p = x.display_at(T + 60).unwrap();
            assert_eq!(
                p.forecast_coverage(),
                Some(Coverage {
                    requested: 24,
                    returned: n
                })
            );
            assert_eq!(p.forecast_coverage().unwrap().partial(), n < 24);
            let Payload::Hourly24 { rows } = p else {
                panic!()
            };
            assert_eq!(rows.len(), n);
            assert_eq!(rows[0].at, T);
            assert_eq!(rows[0].values.temperature_c, None);
            assert_eq!(rows[0].values.precipitation_mm, Some(0.));
            assert_eq!(rows[0].values.humidity_pct, Some(50.));
            assert_eq!(rows[n - 1].at, T + (n as i64 - 1) * HOUR);
        }
    }
}
#[test]
fn local_day_intervals_and_precipitation_scope_not_fabricated() {
    let received = local_midnight(T) + DAY - 30;
    for n in [1, 7] {
        let x = project_fixture(
            PublicCity::Beijing,
            Product::Daily7,
            received,
            received,
            &daily(received, n),
        )
        .unwrap();
        let p = x.display_at(received).unwrap();
        assert_eq!(
            p.forecast_coverage(),
            Some(Coverage {
                requested: 7,
                returned: n
            })
        );
        let Payload::Daily7 { rows } = p else {
            panic!()
        };
        for (i, d) in rows.iter().enumerate() {
            assert_eq!(d.start_at, local_midnight(received) + i as i64 * DAY);
            assert_eq!(d.end_exclusive, d.start_at + DAY);
            assert_eq!(
                d.local_day,
                DateTime::from_timestamp(d.start_at + CHINA_OFFSET, 0)
                    .unwrap()
                    .date_naive()
            );
            assert_eq!(d.min_c, Some(0.));
            assert_eq!(d.max_c, None);
            assert_eq!(d.precipitation_mm, None);
        }
        assert_eq!(x.expires_at(), local_midnight(received) + DAY);
        assert!(x.display_at(received + 29).is_some());
        assert!(x.display_at(received + 30).is_none());
    }
}
#[test]
fn undated_cn_air_keeps_scales_and_missing_other_data_distinct() {
    let x = project_fixture(PublicCity::Shenzhen, Product::AirCurrent, T, T, &air()).unwrap();
    assert_eq!(x.issued_at(), None);
    assert_eq!(x.received_at(), T);
    let p = x.display_at(T).unwrap();
    assert_eq!(p.forecast_coverage(), None);
    let Payload::AirUndated(a) = p else { panic!() };
    assert_eq!(a.cn_mee_aqi, Some(0.));
    assert_eq!(a.cn_mee_1h_aqi, Some(140.));
    assert_eq!(a.pm25_ug_m3, Some(10.2));
    assert_eq!(a.pm10_ug_m3, None);
    assert_eq!(AirScalars::CN_AQI_SCALE, "cn-mee");
    assert_eq!(AirScalars::CN_AQI_1H_SCALE, "cn-mee-1h");
    assert!(a.is_undated());
    assert_eq!(a.source_valid_at(), None);
    assert_eq!(a.qaqi(), None);
    assert_eq!(a.pollen_grains_m3(), None);
    assert!(x.display_at(T + UNDATED_AIR_DISPLAY).is_none());
    // A foreign or generic AQI cannot sneak into fixed Chinese-city display.
    let mut v = air();
    v["indexes"][0]["code"] = json!("qaqi");
    assert!(read(PublicCity::Shenzhen, Product::AirCurrent, T, &v).is_err());
    let mut v = air();
    v["indexes"][0]["code"] = json!("us-epa");
    assert!(read(PublicCity::Shenzhen, Product::AirCurrent, T, &v).is_err());
}
#[test]
fn unknown_mandatory_attribution_and_wrong_city_or_product_never_project() {
    for list in [
        json!([]),
        json!(["https://attacker.invalid/"]),
        json!([ATTRIBUTION_URL, "Extra mandatory source"]),
    ] {
        let mut a = air();
        a["metadata"]["attributions"] = list;
        assert!(project_fixture(PublicCity::Shenzhen, Product::AirCurrent, T, T, &a).is_err());
    }
    let input = read(PublicCity::Beijing, Product::Hourly24, T, &hourly(T, 2)).unwrap();
    assert!(project(PublicCity::Shenzhen, Product::Hourly24, input, T).is_err());
    let input = read(PublicCity::Beijing, Product::Hourly24, T, &hourly(T, 2)).unwrap();
    assert!(project(PublicCity::Beijing, Product::Daily7, input, T).is_err());
    let input = Transient {
        city: PublicCity::Shenzhen,
        received_at: T,
        source_tag: "raw".into(),
        attributions: vec![ATTRIBUTION_URL.into()],
        data: Data::Current {
            valid_at: T,
            estimate: Current {
                basis: Basis::ModelEstimate,
                values: Values {
                    condition: None,
                    temperature_c: None,
                    feels_like_c: None,
                    humidity_pct: None,
                    wind_m_s: None,
                    precipitation_mm: None,
                    uv_index: None,
                },
            },
        },
    };
    assert!(project(PublicCity::Shenzhen, Product::Current, input, T).is_err());
}
#[test]
fn stale_or_future_wall_clock_denies_display_at_delivery_and_later() {
    let received = T + 1800;
    let body = hourly(received, 24);
    let x = project_fixture(
        PublicCity::Shenzhen,
        Product::Hourly24,
        received,
        received,
        &body,
    )
    .unwrap();
    assert_eq!(x.expires_at(), T + HOUR);
    assert!(x.display_at(received - 1).is_none());
    assert!(x.display_at(T + HOUR - 1).is_some());
    assert!(x.display_at(T + HOUR).is_none());
    assert!(project_fixture(
        PublicCity::Shenzhen,
        Product::Hourly24,
        received,
        T + HOUR,
        &body
    )
    .is_err());
    assert!(project_fixture(
        PublicCity::Shenzhen,
        Product::Hourly24,
        received,
        received - 1,
        &body
    )
    .is_err());
    assert!(project_fixture(
        PublicCity::Shenzhen,
        Product::AirCurrent,
        T,
        T + UNDATED_AIR_DISPLAY,
        &air()
    )
    .is_err());
}
#[test]
fn projection_rechecks_transient_values_ranges_and_never_invents_records() {
    let mut x = read(PublicCity::Beijing, Product::Hourly24, T, &hourly(T, 2)).unwrap();
    if let Data::Hourly(r) = &mut x.data {
        r[1].at = T + 2 * HOUR;
    }
    assert!(project(PublicCity::Beijing, Product::Hourly24, x, T).is_err());
    let mut x = read(PublicCity::Beijing, Product::Hourly24, T, &hourly(T, 2)).unwrap();
    if let Data::Hourly(r) = &mut x.data {
        r[1].values.temperature_c = Some(f64::NAN);
    }
    assert!(project(PublicCity::Beijing, Product::Hourly24, x, T).is_err());
    let mut x = read(PublicCity::Beijing, Product::Daily7, T, &daily(T, 1)).unwrap();
    if let Data::Daily(r) = &mut x.data {
        r[0].precipitation_mm = Some(0.);
    }
    assert!(project(PublicCity::Beijing, Product::Daily7, x, T).is_err());
    let mut x = read(PublicCity::Beijing, Product::AirCurrent, T, &air()).unwrap();
    if let Data::Air { cn_index, .. } = &mut x.data {
        *cn_index = Some(501.);
    }
    assert!(project(PublicCity::Beijing, Product::AirCurrent, x, T).is_err());
}
