//! Private byte-level WeatherAPI writer. No URL/URI containing Key is ever
//! constructed. A raw SecretBytes can only be created by its parent module;
//! production requires a verified native credential-and-quota permit there.
//! This module is not a protocol, generic HTTP interface or logging surface.
use crate::p4_weather::{
    alternative_forecasts::{weatherapi_public_descriptor, MAX_BODY},
    open_meteo::PublicCity,
};
use crate::{error_codes as ec, Result};
use zeroize::Zeroizing;

const MAX_SECRET: usize = 128;
const MAX_HEAD: usize = 16 * 1024;
const ORIGIN: &str = "https://api.weatherapi.com";
const PATH: &str = "/v1/forecast.json";

/// Intentionally neither Debug, Clone, Display nor Serialize.
pub(super) struct SecretBytes(Zeroizing<Vec<u8>>);
/// Write capability disappears with SecretBytes; this type can only reject an
/// echoed response. It retains the original zeroizing buffer, never another copy.
pub(super) struct EchoBytes(Zeroizing<Vec<u8>>);

/// Private seam for exact synthetic partial-write/cancellation tests. The only
/// non-test sink implementation must be the verified guarded native TLS stream.
pub(super) trait CheckedSink {
    fn check(&mut self) -> Result<()>;
    fn write(&mut self, part: &[u8]) -> Result<usize>;
    fn flush(&mut self) -> Result<()>;
}
fn one_part(sink: &mut impl CheckedSink, mut part: &[u8]) -> Result<()> {
    while !part.is_empty() {
        sink.check()?;
        // No std::io::write_all: Interrupted may be an authoritative cancel.
        let n = sink.write(part)?;
        if n == 0 || n > part.len() {
            return Err(ec::AI_NETWORK_UNAVAILABLE);
        }
        sink.check()?;
        part = &part[n..];
    }
    Ok(())
}
impl SecretBytes {
    pub(super) fn new(raw: Zeroizing<Vec<u8>>) -> Result<Self> {
        if !(1..=MAX_SECRET).contains(&raw.len()) || !raw.iter().all(u8::is_ascii_alphanumeric) {
            return Err(ec::AI_INVALID_PARAMETERS);
        }
        Ok(Self(raw))
    }
    /// Move-only. A failed/cancelled partial send destroys the writer; no
    /// recovered key, whole request line, or retry capability is returned.
    pub(super) fn emit(self, city: PublicCity, sink: &mut impl CheckedSink) -> Result<EchoBytes> {
        let (origin, path, query) = weatherapi_public_descriptor(city);
        if origin != ORIGIN || path != PATH {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        one_part(sink, b"GET /v1/forecast.json?")?;
        one_part(sink, query.as_bytes())?;
        one_part(sink, b"&key=")?;
        // No formatting, escaping, concatenation, temporary String or URL.
        one_part(sink, self.0.as_slice())?;
        one_part(sink, b" HTTP/1.1\r\nHost: api.weatherapi.com\r\nConnection: close\r\nAccept-Encoding: identity\r\n\r\n")?;
        sink.check()?;
        sink.flush()?;
        sink.check()?;
        Ok(EchoBytes(self.0))
    }
}
impl EchoBytes {
    /// Only checked bounded header bytes; not returned to a caller or logged.
    pub(super) fn reject_header_echo(&self, head: &[u8]) -> Result<()> {
        if head.is_empty() || head.len() > MAX_HEAD || raw_echo(head, self.0.as_slice()) {
            return Err(ec::AI_INCOMPATIBLE_RESPONSE);
        }
        Ok(())
    }
    /// Detect raw literal, JSON Unicode escapes and ordinary percent-encoded
    /// echoes before parsing vendor data into ordinary strings. This is not a
    /// claim against arbitrary encoded/covert disclosures: typed projection
    /// must still forbid raw vendor text in UI/logs/persistence.
    pub(super) fn reject_body_echo(&self, body: &[u8]) -> Result<()> {
        if body.is_empty()
            || body.len() > MAX_BODY
            || raw_echo(body, self.0.as_slice())
            || json_string_echo(body, self.0.as_slice())?
        {
            return Err(ec::AI_INCOMPATIBLE_RESPONSE);
        }
        Ok(())
    }
}

// Streaming substring matcher; no heap allocation or copy of secret-bearing
// decoded data. Supports overlapping prefixes, including repeated characters.
struct Matcher<'a> {
    key: &'a [u8],
    fallback: [usize; MAX_SECRET],
    seen: usize,
}
impl<'a> Matcher<'a> {
    fn new(key: &'a [u8]) -> Self {
        debug_assert!((1..=MAX_SECRET).contains(&key.len()));
        let mut fallback = [0; MAX_SECRET];
        let mut prior = 0;
        for i in 1..key.len() {
            while prior > 0 && key[i] != key[prior] {
                prior = fallback[prior - 1];
            }
            if key[i] == key[prior] {
                prior += 1;
            }
            fallback[i] = prior;
        }
        Self {
            key,
            fallback,
            seen: 0,
        }
    }
    fn feed(&mut self, b: u8) -> bool {
        while self.seen > 0 && b != self.key[self.seen] {
            self.seen = self.fallback[self.seen - 1];
        }
        if b == self.key[self.seen] {
            self.seen += 1;
        }
        if self.seen == self.key.len() {
            self.seen = self.fallback[self.seen - 1];
            true
        } else {
            false
        }
    }
}
fn hex(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}
/// Direct and one-layer percent-decoded matchers. Escapes are only decoded
/// for this rejection decision; normalized bytes are never emitted or copied.
struct EchoScan<'a> {
    raw: Matcher<'a>,
    percent: Matcher<'a>,
    pending: u8,
    first: u8,
}
impl<'a> EchoScan<'a> {
    fn new(key: &'a [u8]) -> Self {
        Self {
            raw: Matcher::new(key),
            percent: Matcher::new(key),
            pending: 0,
            first: 0,
        }
    }
    fn reset(&mut self) {
        self.raw.seen = 0;
        self.percent.seen = 0;
        self.pending = 0;
        self.first = 0;
    }
    fn feed(&mut self, b: u8) -> bool {
        if self.raw.feed(b) {
            return true;
        }
        match self.pending {
            1 if hex(b).is_some() => {
                self.first = b;
                self.pending = 2;
                return false;
            }
            2 if hex(b).is_some() => {
                self.pending = 0;
                return self
                    .percent
                    .feed(hex(self.first).unwrap() * 16 + hex(b).unwrap());
            }
            1 => {
                if self.percent.feed(b'%') {
                    return true;
                }
            }
            2 => {
                if self.percent.feed(b'%') || self.percent.feed(self.first) {
                    return true;
                }
            }
            _ => {}
        }
        self.pending = 0;
        if b == b'%' {
            self.pending = 1;
            false
        } else {
            self.percent.feed(b)
        }
    }
}
fn raw_echo(bytes: &[u8], key: &[u8]) -> bool {
    let mut scan = EchoScan::new(key);
    bytes.iter().any(|&b| scan.feed(b))
}
/// Scan every JSON string (including object keys) without allocating a
/// decoded string. Full JSON structural/type validation remains with the
/// existing provider decoder. Unsupported/malformed escapes are rejected.
fn json_string_echo(bytes: &[u8], key: &[u8]) -> Result<bool> {
    let mut scan = EchoScan::new(key);
    let mut string = false;
    let mut pos = 0;
    while pos < bytes.len() {
        let b = bytes[pos];
        pos += 1;
        if !string {
            if b == b'"' {
                string = true;
                scan.reset();
            }
            continue;
        }
        if b == b'"' {
            string = false;
            scan.reset();
            continue;
        }
        let decoded = if b == b'\\' {
            let e = *bytes.get(pos).ok_or(ec::AI_INCOMPATIBLE_RESPONSE)?;
            pos += 1;
            match e {
                b'"' | b'\\' | b'/' => e,
                b'b' => 8,
                b'f' => 12,
                b'n' => 10,
                b'r' => 13,
                b't' => 9,
                b'u' => {
                    let digits = bytes
                        .get(pos..pos + 4)
                        .ok_or(ec::AI_INCOMPATIBLE_RESPONSE)?;
                    pos += 4;
                    let mut n = 0u16;
                    for &d in digits {
                        n = n * 16 + u16::from(hex(d).ok_or(ec::AI_INCOMPATIBLE_RESPONSE)?);
                    }
                    // A non-ASCII code point cannot be an alphanumeric key byte.
                    if n <= 0x7f {
                        n as u8
                    } else {
                        0xff
                    }
                }
                _ => return Err(ec::AI_INCOMPATIBLE_RESPONSE),
            }
        } else {
            if b < 0x20 {
                return Err(ec::AI_INCOMPATIBLE_RESPONSE);
            }
            b
        };
        if scan.feed(decoded) {
            return Ok(true);
        }
    }
    if string {
        Err(ec::AI_INCOMPATIBLE_RESPONSE)
    } else {
        Ok(false)
    }
}
#[cfg(test)]
#[path = "secret_wire_tests.rs"]
mod tests;
