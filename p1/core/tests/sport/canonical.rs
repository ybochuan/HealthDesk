use super::fit;
use std::fmt::Write;

pub(super) fn canonical_fit(s: &fit::Session) -> String {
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
    for lap in &s.laps {
        writeln!(
            out,
            "lap {} {} {} -",
            lap.start_ms - t,
            lap.end_ms - t,
            lap.timer_ms
        )
        .unwrap();
    }
    for p in &s.samples {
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
