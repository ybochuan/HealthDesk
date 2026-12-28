//! Exact contract for fixture-backed sport readings, matching U07 0a61386.
//! The nine-place HALF_EVEN value is an explicitly labelled display projection only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field { HeartRate, Speed, Cadence, Power, Altitude, Distance, StepRate, StrokeRate }

impl Field {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "HEART_RATE" => Self::HeartRate, "SPEED" => Self::Speed,
            "CADENCE" => Self::Cadence, "POWER" => Self::Power,
            "ALTITUDE" => Self::Altitude, "DISTANCE" => Self::Distance,
            "STEP_RATE" => Self::StepRate, "STROKE_RATE" => Self::StrokeRate,
            _ => return None,
        })
    }
    pub fn unit(self) -> &'static str {
        match self {
            Self::HeartRate => "bpm", Self::Speed => "m/s", Self::Cadence => "rpm",
            Self::Power => "W", Self::Altitude | Self::Distance => "m",
            Self::StepRate => "steps/min", Self::StrokeRate => "strokes/min",
        }
    }
    fn maximum(self) -> i128 {
        match self {
            Self::HeartRate => 300, Self::Speed => 150, Self::Cadence | Self::StepRate => 500,
            Self::Power => 10000, Self::Altitude => 12000, Self::Distance => 10000000,
            Self::StrokeRate => 300,
        }
    }
    fn divisor(self, unit: &str) -> Option<i128> {
        if unit == self.unit() { return Some(1); }
        match (self, unit) {
            (Self::Distance, "cm") => Some(100), (Self::Speed, "0.01-km/h") => Some(360),
            (Self::Cadence, "half-rpm") | (Self::StrokeRate, "half-strokes/min") => Some(2),
            (Self::Speed, "1/256-m/s") => Some(256),
            _ => None,
        }
    }
}

/// Source lexical value and source unit remain in the caller's immutable reading.
/// numerator is its exact decimal BigDecimal-equivalent spelling; divisor is
/// the unit conversion, not the display denominator.
#[derive(Debug, PartialEq, Eq)]
pub struct ExactAmount {
    pub numerator: String,
    pub divisor: i128,
    pub display: String,
    pub rounded: bool,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Validated { Missing, Exact(ExactAmount) }

fn parse_decimal(raw: &str) -> Option<(i128, u32)> {
    let (negative, text) = raw.strip_prefix('-').map_or((false, raw), |s| (true, s));
    let (whole, frac) = match text.split_once('.') {
        Some((whole, frac)) if (1..=9).contains(&frac.len()) => (whole, frac),
        Some(_) => return None,
        None => (text, ""),
    };
    if !(1..=8).contains(&whole.len()) ||
        (whole.len() > 1 && whole.starts_with('0')) ||
        !whole.bytes().all(|c| c.is_ascii_digit()) ||
        !frac.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let scale = frac.len() as u32;
    let numerator = whole.parse::<i128>().ok()? * 10i128.pow(scale)
        + if frac.is_empty() { 0 } else { frac.parse::<i128>().ok()? };
    Some((if negative { -numerator } else { numerator }, scale))
}

fn decimal(n: i128, scale: u32, strip: bool) -> String {
    let sign = if n < 0 { "-" } else { "" };
    let n = n.abs();
    if scale == 0 { return format!("{sign}{n}"); }
    let divisor = 10i128.pow(scale);
    let mut out = format!("{sign}{}.{:0width$}", n / divisor, n % divisor, width = scale as usize);
    if strip { out = out.trim_end_matches('0').trim_end_matches('.').to_owned(); }
    out
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 { let r = a % b; a = b; b = r; }
    a
}

/// Strict U07 structural ranges; never uses the rounded amount as evidence.
pub fn validate(field: Field, raw: Option<&str>, unit: &str, statistic: &str) -> Option<Validated> {
    if !matches!(statistic, "INSTANT" | "AVERAGE" | "CUMULATIVE") ||
        (field == Field::Distance) != (statistic == "CUMULATIVE") { return None; }
    let divisor = field.divisor(unit)?;
    let Some(raw) = raw else { return Some(Validated::Missing); };
    let (n, scale) = parse_decimal(raw)?;
    if (divisor != 1 && scale != 0) || (field == Field::HeartRate && statistic == "INSTANT" && scale != 0) {
        return None;
    }
    let denominator = 10i128.pow(scale) * divisor;
    let minimum = if field == Field::Altitude { -12000 } else { 0 };
    if n < minimum * denominator || n > field.maximum() * denominator { return None; }
    let reducer = gcd(n.abs(), denominator);
    let mut d = denominator / reducer;
    let (mut twos, mut fives) = (0, 0);
    while d % 2 == 0 { d /= 2; twos += 1; }
    while d % 5 == 0 { d /= 5; fives += 1; }
    let (display, rounded) = if d == 1 {
        let digits = twos.max(fives);
        (decimal(n * 10i128.pow(digits) / denominator, digits, true), false)
    } else {
        let scaled = n.abs() * 1_000_000_000;
        let (q, r) = (scaled / denominator, scaled % denominator);
        let q = q + i128::from(r * 2 > denominator || (r * 2 == denominator && q % 2 == 1));
        (decimal(if n < 0 { -q } else { q }, 9, true), true)
    };
    Some(Validated::Exact(ExactAmount { numerator: decimal(n, scale, false), divisor, display, rounded }))
}
