//! The header and distance are part of the native canonical stream. Read them
//! identically for preview, re-parsing at commit, and SQLCipher reconstruction.
use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(super) enum Format {
    #[default]
    Fit,
    Tcx,
    Gpx,
}
impl Format {
    pub(super) fn is_fit(&self) -> bool {
        *self == Self::Fit
    }
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Fit => "FIT",
            Self::Tcx => "TCX",
            Self::Gpx => "GPX",
        }
    }
    pub(super) fn locator(self) -> &'static str {
        match self {
            Self::Fit => "session/0",
            Self::Tcx => "activity/0",
            Self::Gpx => "track/0",
        }
    }
}

pub(super) struct Session {
    pub format: Format,
    pub sport: &'static str,
    pub original: &'static str,
    pub kind: &'static str,
    pub start: u64,
    pub end: u64,
    pub timer: Option<u64>,
    pub distance_cm: Option<u32>,
}
impl Session {
    pub(super) fn decode(raw: &[u8], offset: i32) -> Result<(Self, String, usize)> {
        let (format, facts, count) = if raw.first() == Some(&b'<') {
            let (text, n) = xml::decode(raw)?;
            (
                if raw.starts_with(b"<gpx ") {
                    Format::Gpx
                } else {
                    Format::Tcx
                },
                text,
                n,
            )
        } else {
            let fit = fit::parse(raw).ok_or(BAD)?;
            (Format::Fit, canonical_fit(&fit), fit.samples.len())
        };
        Ok((Self::header(&facts, format, offset)?, facts, count))
    }
    pub(super) fn header(facts: &str, format: Format, offset: i32) -> Result<Self> {
        let mut lines = facts.lines();
        let fields = lines.next().ok_or(BAD)?.split(' ').collect::<Vec<_>>();
        let ["v1", sport, start, end, z1, z2, timer] = fields.as_slice() else {
            return Err(BAD);
        };
        let (sport, original, kind) = match (format, *sport) {
            (Format::Fit, "CYCLING") => ("CYCLING", "2", "cycle"),
            (Format::Tcx, "CYCLING") => ("CYCLING", "Biking", "cycle"),
            (Format::Tcx, "RUN") => ("RUN", "Running", "run"),
            (Format::Gpx, "WALK") => ("WALK", "walking", "walk"),
            _ => return Err(BAD),
        };
        let zone = if format.is_fit() {
            "Z".to_owned()
        } else {
            chrono::FixedOffset::east_opt(offset.checked_mul(60).ok_or(BAD)?)
                .ok_or(BAD)?
                .to_string()
        };
        if z1 != z2 || *z1 != zone {
            return Err(BAD);
        }
        let start = start.parse::<u64>().map_err(|_| BAD)?;
        let end = end.parse::<u64>().map_err(|_| BAD)?;
        let elapsed = end.checked_sub(start).ok_or(BAD)?;
        if !(1..=604800000).contains(&elapsed) || end > 253402300799999 {
            return Err(BAD);
        }
        let timer = match (format, *timer) {
            (Format::Gpx, "-") => None,
            (Format::Gpx, _) => return Err(BAD),
            (_, s) => Some(s.parse::<u64>().ok().filter(|v| *v <= elapsed).ok_or(BAD)?),
        };
        let distance = lines.next().ok_or(BAD)?.split(' ').collect::<Vec<_>>();
        let distance_cm = match (format, distance.as_slice()) {
            (Format::Gpx | Format::Fit, ["-"]) => None,
            (Format::Fit, ["DISTANCE", cm, "cm", _, "m", "CUMULATIVE", "SOURCE"]) => {
                Some(cm.parse().map_err(|_| BAD)?)
            }
            (Format::Tcx, ["DISTANCE", m, "m", same, "m", "CUMULATIVE", "LOCAL"]) if m == same => {
                let (whole, frac) = m.split_once('.').ok_or(BAD)?;
                if frac.len() != 2 {
                    return Err(BAD);
                }
                Some(format!("{whole}{frac}").parse().map_err(|_| BAD)?)
            }
            _ => return Err(BAD),
        };
        Ok(Self {
            format,
            sport,
            original,
            kind,
            start,
            end,
            timer,
            distance_cm,
        })
    }
}
