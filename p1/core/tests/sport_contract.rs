//! SD01 independent typed expectations. No file, profile or IPC entry in the application.
#![cfg(feature = "sport-workbench-candidate")]
use std::fmt::Write;
const BASE: i64 = 1796083200000;
const VECTORS: &str = include_str!("../../../fixtures/sport-contract/v1/vectors.tsv");

fn facts(name: &str) -> &'static str {
    macro_rules! fixture {
        ($file:literal) => {
            include_str!(concat!("../../../fixtures/sport-contract/v1/", $file))
        };
    }
    match name {
        "base.facts" => fixture!("base.facts"),
        "terminal.facts" => fixture!("terminal.facts"),
        "limit.facts" => fixture!("limit.facts"),
        "run.facts" => fixture!("run.facts"),
        "walk.facts" => fixture!("walk.facts"),
        _ => panic!("unknown fact set"),
    }
}

fn fit_expected(count: i64, terminal: bool) -> String {
    let extra = (count - 3) * 1000;
    let mut s = format!(
        "v1 CYCLING {} {} Z Z {}\n",
        BASE - extra,
        BASE + 59000,
        56500 + extra
    );
    s.push_str("DISTANCE 123456 cm 1234.56 m CUMULATIVE SOURCE\n");
    writeln!(s, "lap 0 {} {} -", extra + 30000, extra + 27500).unwrap();
    writeln!(s, "lap {} {} 29000 -", extra + 30000, extra + 59000).unwrap();
    s.push_str("point 0 HEART_RATE - bpm - bpm INSTANT SOURCE\n");
    for n in 1..count - 1 {
        writeln!(
            s,
            "point {} HEART_RATE 120 bpm 120 bpm INSTANT SOURCE",
            n * 1000
        )
        .unwrap();
    }
    writeln!(
        s,
        "point {} POWER 0 W 0 W INSTANT SOURCE",
        extra + if terminal { 59000 } else { 51000 }
    )
    .unwrap();
    s
}

#[test]
fn exact_facts() {
    let mut rejected = 0;
    assert_eq!(VECTORS.lines().count(), 18);
    for line in VECTORS.lines() {
        let (input, expected) = line.split_once('\t').unwrap();
        let mut s = String::new();
        match input {
            "run.tcx" => {
                writeln!(s, "v1 RUN {BASE} {} +08:00 +08:00 52000", BASE + 59000).unwrap();
                let cm = 5005 + 10010;
                writeln!(
                    s,
                    "DISTANCE {}.{:02} m {}.{:02} m CUMULATIVE LOCAL",
                    cm / 100,
                    cm % 100,
                    cm / 100,
                    cm % 100
                )
                .unwrap();
                s.push_str("lap 0 20000 16000 50.05\nlap 23000 59000 36000 100.10\n");
                let segments = [(0, 8000), (12000, 20000), (23000, 59000)];
                for (a, b) in segments {
                    writeln!(s, "segment {a} {b}").unwrap();
                }
                for (a, b) in segments {
                    for t in [a, b] {
                        writeln!(s, "point {t} HEART_RATE 110 bpm 110 bpm INSTANT SOURCE").unwrap();
                    }
                }
            }
            "walk.gpx" => {
                writeln!(s, "v1 WALK {BASE} {} +08:00 +08:00 -", BASE + 59000).unwrap();
                s.push_str("-\nsegment 0 11000\nsegment 23000 59000\n");
                for t in [0, 23000, 59000] {
                    writeln!(s, "point {t} ALTITUDE 2.5 m 2.5 m INSTANT SOURCE").unwrap();
                }
            }
            "base.fit" | "modern.fit" | "legacy.fit" | "optional.fit" => s = fit_expected(3, false),
            "terminal.fit" => s = fit_expected(3, true),
            "limit.fit" => s = fit_expected(4096, false),
            _ => {
                assert_eq!(expected, "reject");
                rejected += 1;
                continue;
            }
        }
        assert_eq!(s.as_bytes(), facts(expected).as_bytes(), "{input}");
    }
    assert_eq!(rejected, 10);
}
