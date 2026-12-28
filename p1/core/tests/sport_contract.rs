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

#[path = "../src/sport/parsers/fit.rs"]
mod fit;

fn canonical_fit(s: fit::Session) -> String {
    let t = s.span.start_ms;
    let mut out = format!("v1 CYCLING {t} {} Z Z {}\n", s.span.end_ms, s.span.timer_ms);
    if let Some(cm) = s.distance_cm {
        let metres = format!("{}.{:02}", cm / 100, cm % 100);
        writeln!(
            out,
            "DISTANCE {cm} cm {} m CUMULATIVE SOURCE",
            metres.trim_end_matches('0').trim_end_matches('.')
        )
        .unwrap();
    } else {
        out.push_str("-\n")
    }
    for lap in s.laps {
        writeln!(
            out,
            "lap {} {} {} -",
            lap.start_ms - t,
            lap.end_ms - t,
            lap.timer_ms
        )
        .unwrap();
    }
    for p in s.samples {
        let (metric, unit) = match p.metric {
            fit::Metric::HeartRate => ("HEART_RATE", "bpm"),
            fit::Metric::Power => ("POWER", "W"),
            fit::Metric::Cadence => ("CADENCE", "rpm"),
        };
        let raw = p.value.map_or_else(|| "-".into(), |n| n.to_string());
        writeln!(
            out,
            "point {} {metric} {raw} {unit} {raw} {unit} INSTANT SOURCE",
            p.at_ms - t
        )
        .unwrap();
    }
    out
}

#[test]
fn synthetic_files() {
    // Candidate cargo test must work without a pre-populated file directory.
    if let Some(path) = std::env::var_os("SPORT_FIXTURES") {
        check_files(std::path::Path::new(&path));
        return;
    }
    let folder = std::env::temp_dir().join(format!(
        "healthdesk-sport-v1-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&folder).unwrap();
    let result = std::process::Command::new(if cfg!(windows) { "python" } else { "python3" })
        .args([
            "-I",
            "-B",
            "-c",
            include_str!("../../../fixtures/sport-contract/v1/encode.py"),
        ])
        .arg(&folder)
        .output()
        .expect("Python 3 synthetic fixture encoder");
    assert!(result.status.success());
    check_files(&folder);
    for line in VECTORS.lines() {
        std::fs::remove_file(folder.join(line.split_once('\t').unwrap().0)).unwrap();
    }
    std::fs::remove_dir(folder).unwrap();
}

fn check_files(folder: &std::path::Path) {
    use sha2::{Digest, Sha256};
    let hashes = include_str!("../../../fixtures/sport-contract/v1/fixtures.sha256");
    let mut counts = (0, 0, 0);
    for line in VECTORS.lines() {
        let (file, expected) = line.split_once('\t').unwrap();
        let bytes = std::fs::read(folder.join(file)).unwrap();
        let hex: String = Sha256::digest(&bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let actual = format!("{hex}  {file}");
        assert!(hashes.lines().any(|h| h == actual), "{file}");
        if !file.ends_with(".fit") {
            counts.2 += 1;
            continue;
        }
        let result = fit::parse(&bytes);
        if expected == "reject" {
            assert!(result.is_none(), "{file}");
            counts.1 += 1;
        } else {
            assert_eq!(
                canonical_fit(result.expect(file)),
                facts(expected),
                "{file}"
            );
            counts.0 += 1;
            if file == "base.fit" {
                for n in 0..bytes.len() {
                    assert!(fit::parse(&bytes[..n]).is_none());
                }
                for i in 0..bytes.len() {
                    let mut corrupt = bytes.clone();
                    corrupt[i] ^= 1;
                    assert!(fit::parse(&corrupt).is_none());
                }
            }
        }
    }
    assert_eq!(counts, (6, 10, 2));
}

#[test]
fn exact_speed() {
    use sha2::{Digest, Sha256};
    for line in include_str!("../../../fixtures/sport-contract/v1/speed.tsv").lines() {
        let cols: Vec<_> = line.split('\t').collect();
        let speed = Speed::ftms((cols[0] != "-").then_some(cols[0]));
        assert_eq!(speed.is_some(), cols[1] != "reject", "{}", cols[0]);
        if let Some(s) = speed {
            assert_eq!(s.ratio(), cols[1]);
            let (display, rounded) = s.display();
            assert_eq!(display, cols[2]);
            assert_eq!(rounded.to_string(), cols[3]);
            assert_eq!(Some(s), Speed::ftms(s.raw));
        }
    }
    assert_ne!(Speed::ftms(None), Speed::ftms(Some("0")));
    let ten = Speed::ftms(Some("3600")).unwrap();
    let native = Speed {
        raw: Some("10"),
        unit: "m/s",
        numerator: Some(10),
        divisor: 1,
    };
    assert_eq!(ten.display(), native.display());
    assert_ne!(ten, native);
    let mut digest = Sha256::new();
    for i in 0..=65536 {
        let raw = i.to_string();
        let speed = Speed::ftms((i != 65536).then_some(raw.as_str()));
        assert_eq!(speed.is_some(), i <= 54000 || i == 65536);
        if let Some(s) = speed {
            digest.update(format!(
                "v1 SPEED {} {} {} m/s INSTANT SOURCE\n",
                s.raw.unwrap_or("-"),
                s.unit,
                s.ratio()
            ));
        }
    }
    let hex: String = digest
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(
        hex,
        include_str!("../../../fixtures/sport-contract/v1/speed.sha256").trim()
    );
}

// Fixture contract only. A ratio is authoritative, decimal text is presentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Speed<'a> {
    raw: Option<&'a str>,
    unit: &'static str,
    numerator: Option<u64>,
    divisor: u64,
}
impl<'a> Speed<'a> {
    fn ftms(raw: Option<&'a str>) -> Option<Self> {
        let numerator = match raw {
            None => None,
            Some(s) => {
                let digits = s.strip_prefix('-').unwrap_or(s);
                if !(1..=8).contains(&digits.len())
                    || !digits.bytes().all(|b| b.is_ascii_digit())
                    || (digits.len() > 1 && digits.starts_with('0'))
                {
                    return None;
                }
                let n = s.parse::<i64>().ok()?;
                if !(0..=150 * 360).contains(&n) {
                    return None;
                }
                Some(n as u64)
            }
        };
        Some(Self {
            raw,
            unit: "0.01-km/h",
            numerator,
            divisor: 360,
        })
    }
    fn ratio(&self) -> String {
        self.numerator
            .map_or_else(|| "-".into(), |n| format!("{n}/{}", self.divisor))
    }
    fn display(&self) -> (String, bool) {
        let Some(n) = self.numerator else {
            return ("-".into(), false);
        };
        let scaled = n * 1_000_000_000;
        let (mut q, r) = (scaled / self.divisor, scaled % self.divisor);
        if 2 * r > self.divisor || (2 * r == self.divisor && q % 2 == 1) {
            q += 1
        }
        let text = format!("{}.{:09}", q / 1_000_000_000, q % 1_000_000_000);
        (
            text.trim_end_matches('0').trim_end_matches('.').into(),
            r != 0,
        )
    }
}
