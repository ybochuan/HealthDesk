//! Closed grammar for the two compact XML profiles. No general-purpose XML,
//! expansion, I/O, optional extensions or unbounded recursion.
use super::{Result, BAD};
struct Input<'a>(&'a str);
impl<'a> Input<'a> {
    fn eat(&mut self, prefix: &str) -> bool {
        if let Some(tail) = self.0.strip_prefix(prefix) {
            self.0 = tail;
            true
        } else {
            false
        }
    }
    fn need(&mut self, prefix: &str) -> Result<()> {
        self.eat(prefix).then_some(()).ok_or(BAD)
    }
    fn field(&mut self, end: &str) -> Result<&'a str> {
        let (value, rest) = self.0.split_once(end).ok_or(BAD)?;
        if value.is_empty() || value.len() > 25 {
            return Err(BAD);
        }
        self.0 = rest;
        Ok(value)
    }
}

fn integer(s: &str, max: i64) -> Result<i64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) || (s.len() > 1 && s.starts_with('0'))
    {
        return Err(BAD);
    }
    s.parse::<i64>().ok().filter(|v| *v <= max).ok_or(BAD)
}
fn stamp(s: &str) -> Result<(i64, &str)> {
    if s.len() != 25 || &s[19..] == "-00:00" {
        return Err(BAD);
    }
    let t = chrono::DateTime::parse_from_rfc3339(s).map_err(|_| BAD)?;
    if t.offset().local_minus_utc().abs() > 50400
        || t.timestamp_subsec_nanos() != 0
        || t.format("%Y-%m-%dT%H:%M:%S%:z").to_string() != s
    {
        return Err(BAD);
    }
    Ok((t.timestamp_millis(), &s[19..]))
}

#[derive(Default)]
struct Track<'a> {
    start: Option<(i64, &'a str)>,
    last: Option<i64>,
    segments: Vec<String>,
    points: String,
    count: usize,
}
impl<'a> Track<'a> {
    fn elapsed(&mut self, s: &'a str) -> Result<i64> {
        let t = stamp(s)?;
        let (base, offset) = *self.start.get_or_insert(t);
        if t.1 != offset || !(0..=604800000).contains(&(t.0 - base)) {
            return Err(BAD);
        }
        Ok(t.0 - base)
    }
    fn segment(&mut self, x: &mut Input<'a>, tcx: bool) -> Result<i64> {
        if self.segments.len() >= 256 {
            return Err(BAD);
        }
        let mut first = None;
        while x.eat(if tcx {
            "<Trackpoint><Time>"
        } else {
            "<trkpt lat=\"0\" lon=\"0\">"
        }) {
            self.count += 1;
            if self.count > 4096 {
                return Err(BAD);
            }
            let (time, metric, unit, value) = if tcx {
                let time = x.field("</Time><HeartRateBpm><Value>")?;
                let value = x.field("</Value></HeartRateBpm></Trackpoint>")?;
                if integer(value, 250)? == 0 {
                    return Err(BAD);
                }
                (time, "HEART_RATE", "bpm", Some(value))
            } else {
                // Only the synthetic zero coordinate placeholder is accepted.
                let ele = if x.eat("<ele>") {
                    let raw = x.field("</ele>")?;
                    let (whole, fraction) = raw.split_once('.').ok_or(BAD)?;
                    integer(whole, 9999)?;
                    if fraction.len() != 1 {
                        return Err(BAD);
                    }
                    integer(fraction, 9)?;
                    Some(raw)
                } else {
                    None
                };
                x.need("<time>")?;
                (x.field("</time></trkpt>")?, "ALTITUDE", "m", ele)
            };
            let ms = self.elapsed(time)?;
            if self.last.is_some_and(|t| ms <= t) {
                return Err(BAD);
            }
            first.get_or_insert(ms);
            self.last = Some(ms);
            if let Some(v) = value {
                self.points.push_str(&format!(
                    "point {ms} {metric} {v} {unit} {v} {unit} INSTANT SOURCE\n"
                ))
            }
        }
        x.need(if tcx { "</Track>" } else { "</trkseg>" })?;
        let start = first.ok_or(BAD)?;
        let end = self.last.ok_or(BAD)?;
        if end <= start {
            return Err(BAD);
        }
        self.segments.push(format!("segment {start} {end}\n"));
        Ok(start)
    }
}

const TCX: &str = r#"<TrainingCenterDatabase xmlns="http://www.garmin.com/xmlschemas/TrainingCenterDatabase/v2"><Activities><Activity Sport=""#;

pub(super) fn preview(raw: &[u8]) -> Result<String> {
    Ok(decode(raw)?.0)
}

pub(super) fn decode(raw: &[u8]) -> Result<(String, usize)> {
    if raw.len() > 4194304 || !raw.is_ascii() {
        return Err(BAD);
    }
    let mut x = Input(std::str::from_utf8(raw).map_err(|_| BAD)?);
    let mut track = Track::default();
    let mut laps = String::new();
    let (sport, timer, distance) = if x.eat(TCX) {
        let kind = match x.field("\"><Id>")? {
            "Running" => "RUN",
            "Biking" => "CYCLING",
            _ => return Err(BAD),
        };
        track.elapsed(x.field("</Id>")?)?;
        let (mut total, mut cm) = (0, 0);
        while x.eat("<Lap StartTime=\"") {
            let a = track.elapsed(x.field("\"><TotalTimeSeconds>")?)?;
            if track.last.is_none() && a != 0 {
                return Err(BAD);
            }
            let timer = integer(x.field("</TotalTimeSeconds><DistanceMeters>")?, 604800)? * 1000;
            let d = x.field("</DistanceMeters>")?;
            let (m, frac) = d.split_once('.').ok_or(BAD)?;
            if frac.len() != 2 || !frac.bytes().all(|b| b.is_ascii_digit()) {
                return Err(BAD);
            }
            cm += integer(m, 999999)? * 100 + frac.parse::<i64>().map_err(|_| BAD)?;
            x.need("<Calories>0</Calories><Intensity>Active</Intensity><TriggerMethod>Manual</TriggerMethod><Track>")?;
            if track.segment(&mut x, true)? != a {
                return Err(BAD);
            }
            while x.eat("<Track>") {
                track.segment(&mut x, true)?;
            }
            x.need("</Lap>")?;
            let b = track.last.ok_or(BAD)?;
            if timer > b - a {
                return Err(BAD);
            }
            total += timer;
            laps.push_str(&format!("lap {a} {b} {timer} {d}\n"));
        }
        x.need("</Activity></Activities></TrainingCenterDatabase>")?;
        let meters = format!("{}.{:02}", cm / 100, cm % 100);
        (
            kind,
            total.to_string(),
            format!("DISTANCE {meters} m {meters} m CUMULATIVE LOCAL"),
        )
    } else {
        x.need(r#"<gpx xmlns="http://www.topografix.com/GPX/1/1" creator="test" version="1.1"><trk><type>walking</type>"#)?;
        while x.eat("<trkseg>") {
            track.segment(&mut x, false)?;
        }
        x.need("</trk></gpx>")?;
        ("WALK", "-".to_owned(), "-".to_owned())
    };
    if !x.0.is_empty() || track.points.is_empty() {
        return Err(BAD);
    }
    let (start, zone) = track.start.ok_or(BAD)?;
    let end = start + track.last.ok_or(BAD)?;
    Ok((
        format!(
            "v1 {sport} {start} {end} {zone} {zone} {timer}\n{distance}\n{laps}{}{}",
            track.segments.concat(),
            track.points
        ),
        track.count,
    ))
}
