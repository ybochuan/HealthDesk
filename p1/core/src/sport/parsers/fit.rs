//! Closed synthetic FIT subset. Only reached from the SD01 contract test.
//! Serial bytes are discarded. Positions, compressed timestamps and developer fields are rejected.
#[derive(Debug, PartialEq)]
pub struct Sample {
    pub at_ms: u64,
    pub metric: Metric,
    pub value: Option<u16>,
}
#[derive(Debug, PartialEq)]
pub enum Metric {
    HeartRate,
    Cadence,
    Power,
}
#[derive(Debug)]
pub struct Span {
    pub start_ms: u64,
    pub end_ms: u64,
    pub timer_ms: u64,
}
#[derive(Debug)]
pub struct Session {
    pub span: Span,
    pub distance_cm: Option<u32>,
    pub laps: Vec<Span>,
    pub samples: Vec<Sample>,
}

fn crc(bytes: &[u8]) -> u16 {
    bytes.iter().fold(0u16, |acc, byte| {
        let mut v = acc ^ u16::from(*byte);
        for _ in 0..8 {
            v = (v >> 1) ^ if v & 1 == 1 { 0xa001 } else { 0 };
        }
        v
    })
}

struct Reader<'a>(&'a [u8]);
impl Reader<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        let (head, tail) = self.0.split_at_checked(n)?;
        self.0 = tail;
        Some(head)
    }
    fn byte(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }
    fn read(&mut self, n: usize, big: bool) -> Option<u32> {
        let bytes = self.take(n)?;
        let mut out = [0; 4];
        out.get_mut(..n)?.copy_from_slice(bytes);
        if big {
            out[..n].reverse();
        }
        Some(u32::from_le_bytes(out))
    }
}
struct Definition {
    id: u32,
    big: bool,
    fields: Vec<(u8, usize)>,
}
fn definition(reader: &mut Reader) -> Option<Definition> {
    if reader.byte()? != 0 {
        return None;
    }
    let big = match reader.byte()? {
        0 => false,
        1 => true,
        _ => return None,
    };
    let id = reader.read(2, big)?;
    let fields = reader.byte()?;
    if !(1..=7).contains(&fields) {
        return None;
    }
    let mut layout = Vec::new();
    for _ in 0..fields {
        let field = reader.byte()?;
        let size = usize::from(reader.byte()?);
        let kind = reader.byte()?;
        let expected = match (id, field) {
            (0, 0) | (18, 5) => (1, 0),
            (49, 1) | (20, 3 | 4) => (1, 2),
            (0, 1 | 2) | (49, 0) | (20, 7) | (18, 26) | (34, 1) => (2, 132),
            (0, 3) => (4, 140), // discard serial
            (0, 4) | (20, 253) | (18 | 19, 2 | 7 | 8 | 253) | (18, 9) | (34, 0 | 253) => (4, 134),
            _ => return None,
        };
        if expected != (size, kind) || layout.iter().any(|&(f, _)| f == field) {
            return None;
        }
        layout.push((field, size));
    }
    Some(Definition {
        id,
        big,
        fields: layout,
    })
}

fn instant(t: u32) -> Option<u64> {
    (t >= 0x10000000).then_some((631065600 + u64::from(t)) * 1000)
}
fn interval(v: &[Option<u32>; 256]) -> Option<Span> {
    let start_ms = instant(v[2]?)?;
    let end_ms = instant(v[253]?)?;
    let elapsed = end_ms.checked_sub(start_ms)?;
    let timer_ms = u64::from(v[8]?);
    (elapsed > 0 && elapsed <= 604800000 && elapsed == u64::from(v[7]?) && timer_ms <= elapsed)
        .then_some(Span {
            start_ms,
            end_ms,
            timer_ms,
        })
}

pub fn parse(bytes: &[u8]) -> Option<Session> {
    if !(15..=4194304).contains(&bytes.len()) {
        return None;
    }
    let (body, trailer) = bytes.split_at(bytes.len() - 2);
    let mut r = Reader(body);
    let h = usize::from(r.byte()?);
    if !matches!(h, 12 | 14)
        || !matches!(r.byte()?, 16 | 32)
        || !matches!(r.read(2, false)?, 2100 | 2160)
        || r.read(4, false)? as usize != body.len().checked_sub(h)?
        || r.take(4)? != b".FIT"
    {
        return None;
    }
    if h == 14 {
        let check = r.read(2, false)? as u16;
        if check != 0 && check != crc(&body[..12]) {
            return None;
        }
    }
    if crc(body).to_le_bytes() != trailer {
        return None;
    }
    let mut definitions: [Option<Definition>; 16] = std::array::from_fn(|_| None);
    let mut identified = false;
    let mut samples = Vec::new();
    let mut laps: Vec<Span> = Vec::new();
    let mut session: Option<(Span, Option<u32>)> = None;
    let mut last = None;
    for _ in 0..10000 {
        let tag = r.byte()?;
        if tag & 0xb0 != 0 {
            return None;
        }
        let slot = usize::from(tag & 15);
        if tag & 64 != 0 {
            definitions[slot] = Some(definition(&mut r)?);
            continue;
        }
        let d = definitions[slot].as_ref()?;
        if (d.id == 0) == identified || (d.id == 34) != session.is_some() {
            return None;
        }
        let mut v = [None; 256];
        let mut present = [false; 256];
        for &(field, size) in &d.fields {
            if d.id == 0 && field == 3 {
                r.take(size)?;
                continue;
            }
            let raw = r.read(size, d.big)?;
            let i = usize::from(field);
            present[i] = true;
            if raw != u32::MAX >> (32 - size * 8) {
                v[i] = Some(raw)
            }
        }
        match d.id {
            0 => {
                if v[0]? != 4 {
                    return None;
                }
                instant(v[4]?)?;
                identified = true;
            }
            49 => (),
            20 => {
                let at_ms = instant(v[253]?)?;
                if last.is_some_and(|t| t >= at_ms)
                    || laps.last().is_some_and(|lap| lap.end_ms > at_ms)
                {
                    return None;
                }
                last = Some(at_ms);
                let before = samples.len();
                for (index, metric, max) in [
                    (3, Metric::HeartRate, 300),
                    (4, Metric::Cadence, 500),
                    (7, Metric::Power, 10000),
                ] {
                    if present[index] {
                        if samples.len() >= 4096 || v[index].is_some_and(|n| n > max) {
                            return None;
                        }
                        samples.push(Sample {
                            at_ms,
                            metric,
                            value: v[index].map(|n| n as u16),
                        });
                    }
                }
                if before == samples.len() {
                    return None;
                }
            }
            19 => {
                let lap = interval(&v)?;
                if laps.len() >= 256
                    || laps.last().is_some_and(|l| l.end_ms != lap.start_ms)
                    || last.is_some_and(|t| t > lap.end_ms)
                {
                    return None;
                }
                laps.push(lap);
            }
            18 => {
                let span = interval(&v)?;
                if v[5]? != 2
                    || v[26]? as usize != laps.len()
                    || laps.first()?.start_ms != span.start_ms
                    || laps.last()?.end_ms != span.end_ms
                    || samples.first()?.at_ms < span.start_ms
                    || last? > span.end_ms
                    || laps.iter().map(|l| l.timer_ms).sum::<u64>() != span.timer_ms
                    || v[9].is_some_and(|n| n > 1000000000)
                {
                    return None;
                }
                session = Some((span, v[9]));
            }
            34 => {
                let (span, distance_cm) = session?;
                if !r.0.is_empty()
                    || instant(v[253]?)? != span.end_ms
                    || v[1]? != 1
                    || u64::from(v[0]?) != span.timer_ms
                {
                    return None;
                }
                return Some(Session {
                    span,
                    distance_cm,
                    laps,
                    samples,
                });
            }
            _ => return None,
        }
    }
    None
}

use std::fmt::Write;
pub fn canonical(s: &Session) -> String {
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
        let (metric, unit) = match &p.metric {
            Metric::HeartRate => ("HEART_RATE", "bpm"),
            Metric::Power => ("POWER", "W"),
            Metric::Cadence => ("CADENCE", "rpm"),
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

