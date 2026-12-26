//! Internal one-request HTTP/1.1 codec for an already-authorized, guarded stream.
//! It never resolves an address, reads credentials, follows a redirect, or retries.
mod auth;
use super::endpoint::FrozenRequest;
pub(crate) use auth::HeaderAuth;
use std::io::{self, BufRead, BufReader, Read, Write};
use zeroize::Zeroizing;

const MAX_BODY: usize = 1024 * 1024;
const MAX_REQUEST: usize = 256 * 1024;
const MAX_HEAD: usize = 16 * 1024;
const MAX_HEADERS: usize = 64;
const MAX_CHUNK_METADATA: usize = 64 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum WireError {
    Incompatible,
    Redirect,
    Io(io::ErrorKind),
}
impl From<io::Error> for WireError {
    fn from(e: io::Error) -> Self {
        Self::Io(e.kind())
    }
}
// Intentionally not Debug/Display/Serialize. Returned bytes are internal, not IPC.
pub(crate) struct BoundedResponse {
    pub(crate) status: u16,
    pub(crate) body: Zeroizing<Vec<u8>>,
    pub(crate) gzip: bool,
}

// std::io::Write::write_all, Read::read_exact and read_to_end retry Interrupted.
// Here an Interrupted error can be an authoritative cancellation: never retry it.
fn write_part<W: Write>(w: &mut W, mut bytes: &[u8]) -> Result<(), WireError> {
    while !bytes.is_empty() {
        let n = w.write(bytes)?;
        if n == 0 {
            return Err(WireError::Io(io::ErrorKind::WriteZero));
        }
        bytes = &bytes[n..];
    }
    Ok(())
}
fn write_frame<W: Write>(
    w: &mut W,
    method: &str,
    target: &str,
    host: &str,
    body: &[u8],
    auth: Option<&HeaderAuth>,
) -> Result<(), WireError> {
    write_frame_mode(w, method, target, host, body, auth, false)
}
fn write_frame_mode<W: Write>(
    w: &mut W,
    method: &str,
    target: &str,
    host: &str,
    body: &[u8],
    auth: Option<&HeaderAuth>,
    qweather: bool,
) -> Result<(), WireError> {
    // Semantic origin, canonical authority and path/query are fixed by the endpoint
    // capability. Repeat the serialization constraints before emitting even one byte.
    if !matches!(method, "GET" | "POST")
        || (method == "GET" && !body.is_empty())
        || body.len() > MAX_REQUEST
        || target.len() > 8192
        || !target.starts_with('/')
        || target.starts_with("//")
        || target
            .bytes()
            .any(|b| !b.is_ascii_graphic() || matches!(b, b'#' | b'\\'))
        || host.is_empty()
        || host.len() > 512
        || !host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b':' | b'[' | b']'))
    {
        return Err(WireError::Incompatible);
    }
    let encoding = if qweather { "gzip" } else { "identity" };
    let mut head=Zeroizing::new(format!("{method} {target} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\nAccept-Encoding: {encoding}\r\n"));
    if method == "POST" {
        if !body.is_empty() {
            head.push_str("Content-Type: application/json\r\n");
        }
        head.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    write_part(w, head.as_bytes())?;
    if let Some(auth) = auth {
        auth.write(w)?;
    }
    write_part(w, b"\r\n")?;
    write_part(w, body)?;
    w.flush()?;
    Ok(())
}
pub(crate) fn write_request<W: Write>(w: &mut W, req: &FrozenRequest) -> Result<(), WireError> {
    if !req.purpose().legacy_weather_allowed() { return Err(WireError::Incompatible); }
    if req.requires_authorized_writer() {
        return Err(WireError::Incompatible);
    }
    write_frame(
        w,
        req.method(),
        req.request_target(),
        req.host_header(),
        req.body(),
        None,
    )
}
pub(crate) fn write_authorized_request<W: Write>(
    w: &mut W,
    req: &FrozenRequest,
    auth: &HeaderAuth,
) -> Result<(), WireError> {
    if !req.purpose().legacy_weather_allowed() { return Err(WireError::Incompatible); }
    if req.weatherapi_instance().is_some() {
        return Err(WireError::Incompatible);
    }
    auth.take(req)?;
    write_frame_mode(
        w,
        req.method(),
        req.request_target(),
        req.host_header(),
        req.body(),
        Some(auth),
        req.qweather_instance().is_some(),
    )
}

// Appends one bounded CRLF line. The cap includes CRLF; neither incomplete
// EOF nor bare CR/LF is ever interpreted as a complete line.
fn line<B: BufRead>(r: &mut B, dst: &mut Vec<u8>, total_cap: usize) -> Result<(), WireError> {
    let start = dst.len();
    loop {
        let bytes = r.fill_buf()?;
        if bytes.is_empty() {
            return Err(WireError::Incompatible);
        }
        let found = bytes.iter().position(|&ch| ch == b'\n');
        let n = found.map_or(bytes.len(), |i| i + 1);
        if n > total_cap.saturating_sub(dst.len()) {
            return Err(WireError::Incompatible);
        }
        dst.extend_from_slice(&bytes[..n]);
        r.consume(n);
        if found.is_some() {
            let content = dst[start..]
                .strip_suffix(b"\r\n")
                .ok_or(WireError::Incompatible)?;
            if content.contains(&b'\r') {
                return Err(WireError::Incompatible);
            }
            return Ok(());
        }
    }
}
fn exact<R: Read>(r: &mut R, mut dst: &mut [u8]) -> Result<(), WireError> {
    while !dst.is_empty() {
        let n = r.read(dst)?;
        if n == 0 {
            return Err(WireError::Incompatible);
        }
        dst = &mut dst[n..];
    }
    Ok(())
}
fn append_exact<R: Read>(
    r: &mut R,
    body: &mut Vec<u8>,
    len: usize,
    cap: usize,
) -> Result<(), WireError> {
    let start = body.len();
    let end = start
        .checked_add(len)
        .filter(|&end| end <= cap)
        .ok_or(WireError::Incompatible)?;
    body.resize(end, 0);
    exact(r, &mut body[start..])
}
fn decimal_len(raw: &[u8]) -> Result<usize, WireError> {
    if raw.is_empty() || !raw.iter().all(u8::is_ascii_digit) {
        return Err(WireError::Incompatible);
    }
    let mut n = 0usize;
    for &b in raw {
        n = n
            .checked_mul(10)
            .and_then(|n| n.checked_add((b - b'0') as usize))
            .filter(|&n| n <= MAX_BODY)
            .ok_or(WireError::Incompatible)?;
    }
    Ok(n)
}
fn chunks<B: BufRead>(r: &mut B, body: &mut Vec<u8>, cap: usize) -> Result<(), WireError> {
    let mut meta = 0;
    let mut size_line = Vec::with_capacity(18);
    loop {
        size_line.clear();
        line(r, &mut size_line, 18)?;
        meta += size_line.len() + 2; // Also accounts for data CRLF (or final empty trailer section).
        if meta > MAX_CHUNK_METADATA {
            return Err(WireError::Incompatible);
        }
        let raw = &size_line[..size_line.len() - 2];
        if raw.is_empty() || !raw.iter().all(u8::is_ascii_hexdigit) {
            return Err(WireError::Incompatible);
        }
        // E1c supports simple chunks only: no extensions or trailer fields.
        let hex = std::str::from_utf8(raw).map_err(|_| WireError::Incompatible)?;
        let n = usize::from_str_radix(hex, 16).map_err(|_| WireError::Incompatible)?;
        append_exact(r, body, n, cap)?;
        let mut end = [0; 2];
        exact(r, &mut end)?;
        if end != *b"\r\n" {
            return Err(WireError::Incompatible);
        }
        if n == 0 {
            return Ok(());
        }
    }
}
pub(crate) fn read_response<R: Read>(r: &mut R) -> Result<BoundedResponse, WireError> {
    read_response_mode(r, false, MAX_BODY, |_| Ok(()))
}
pub(super) fn read_response_for_request<R: Read>(
    r: &mut R,
    req: &FrozenRequest,
) -> Result<BoundedResponse, WireError> {
    if req.qweather_instance().is_some() || req.weatherapi_instance().is_some() {
        return Err(WireError::Incompatible);
    }
    read_response_mode(r, false, MAX_BODY, |_| Ok(()))
}
#[cfg(any(
    test,
    all(
        windows,
        debug_assertions,
        feature = "p4-weather-commercial-live-candidate"
    )
))]
pub(super) fn read_qweather_response<R: Read>(
    r: &mut R,
    req: &FrozenRequest,
    auth: &HeaderAuth,
) -> Result<BoundedResponse, WireError> {
    if req.qweather_instance().is_none() {
        return Err(WireError::Incompatible);
    }
    read_response_mode(r, true, MAX_BODY, |head| {
        auth.reject_qweather_header_echo(head)
    })
}
#[cfg(any(
    all(test, feature = "p4-weatherapi-live-candidate"),
    all(windows, debug_assertions, feature = "p4-weatherapi-live-candidate")
))]
pub(super) fn read_weatherapi_response<R: Read>(
    r: &mut R,
    req: &FrozenRequest,
    guard: &mut super::endpoint::weatherapi::ResponseGuard,
) -> Result<BoundedResponse, WireError> {
    if !guard.matches_request(req) {
        return Err(WireError::Incompatible);
    }
    read_response_mode(
        r,
        false,
        crate::p4_weather::alternative_forecasts::MAX_BODY,
        |head| {
            guard
                .reject_header_echo(head)
                .map_err(|_| WireError::Incompatible)
        },
    )
}
fn read_response_mode<R: Read>(
    r: &mut R,
    qweather: bool,
    identity_cap: usize,
    header_check: impl FnOnce(&[u8]) -> Result<(), WireError>,
) -> Result<BoundedResponse, WireError> {
    let mut r = BufReader::with_capacity(8192, r);
    let mut head = Zeroizing::new(Vec::new());
    loop {
        let before = head.len();
        line(&mut r, &mut head, MAX_HEAD)?;
        if head.len() - before == 2 {
            break;
        }
    }
    // Scan the entire bounded zeroizing header before httparse interprets
    // (and possibly ignores) any provider-echoed credential bytes.
    header_check(&head)?;
    let mut hdrs = [httparse::EMPTY_HEADER; MAX_HEADERS];
    let mut parsed = httparse::Response::new(&mut hdrs);
    match parsed
        .parse(head.as_slice())
        .map_err(|_| WireError::Incompatible)?
    {
        httparse::Status::Complete(n) if n == head.len() => {}
        _ => return Err(WireError::Incompatible),
    }
    // httparse permits leading empty lines, HTTP/1.0 and other status ranges;
    // this client only accepts a single final HTTP/1.1 response at offset 0.
    if !head.starts_with(b"HTTP/1.1 ") || head.get(12) != Some(&b' ') || parsed.version != Some(1) {
        return Err(WireError::Incompatible);
    }
    let status = parsed
        .code
        .filter(|s| (200..=599).contains(s))
        .ok_or(WireError::Incompatible)?;
    if (300..=399).contains(&status) {
        return Err(WireError::Redirect);
    }
    let mut length = None;
    let mut chunked = false;
    let mut encoding = None;
    let mut close = None;
    for h in parsed.headers.iter() {
        let v = h.value;
        if h.name.eq_ignore_ascii_case("content-length") {
            if length.is_some() {
                return Err(WireError::Incompatible);
            }
            length = Some(decimal_len(v)?);
        } else if h.name.eq_ignore_ascii_case("transfer-encoding") {
            if chunked || !v.eq_ignore_ascii_case(b"chunked") {
                return Err(WireError::Incompatible);
            }
            chunked = true;
        } else if h.name.eq_ignore_ascii_case("content-encoding") {
            if encoding.is_some() {
                return Err(WireError::Incompatible);
            }
            encoding = Some(if v.eq_ignore_ascii_case(b"identity") {
                false
            } else if qweather && v.eq_ignore_ascii_case(b"gzip") {
                true
            } else {
                return Err(WireError::Incompatible);
            });
        } else if h.name.eq_ignore_ascii_case("connection") {
            if close.is_some()
                || !(v.eq_ignore_ascii_case(b"close") || v.eq_ignore_ascii_case(b"keep-alive"))
            {
                return Err(WireError::Incompatible);
            }
            close = Some(v.eq_ignore_ascii_case(b"close"));
        } else if h.name.eq_ignore_ascii_case("trailer") || h.name.eq_ignore_ascii_case("upgrade") {
            return Err(WireError::Incompatible);
        }
    }
    if chunked && length.is_some() {
        return Err(WireError::Incompatible);
    }
    let gzip = encoding.unwrap_or(false);
    let cap = if qweather {
        if gzip {
            crate::p4_weather::qweather_wire::MAX_GZIP_BYTES
        } else {
            crate::p4_weather::qweather_wire::MAX_JSON_BYTES
        }
    } else {
        identity_cap
    };
    if length.is_some_and(|n| n > cap) {
        return Err(WireError::Incompatible);
    }
    let mut body = Zeroizing::new(Vec::new());
    match status {
        204 if chunked || length.is_some() => return Err(WireError::Incompatible),
        205 if chunked || length.unwrap_or_default() != 0 => return Err(WireError::Incompatible),
        204 | 205 => {}
        _ if chunked => chunks(&mut r, &mut body, cap)?,
        _ if length.is_some() => append_exact(&mut r, &mut body, length.unwrap_or_default(), cap)?,
        _ if close == Some(true) => {
            let mut scratch = Zeroizing::new([0; 8192]);
            loop {
                let n = r.read(scratch.as_mut_slice())?;
                if n == 0 {
                    break;
                }
                if n > cap - body.len() {
                    return Err(WireError::Incompatible);
                }
                body.extend_from_slice(&scratch[..n]);
            }
        }
        // Reject an undeclared close-delimited body; never wait on keep-alive.
        _ => return Err(WireError::Incompatible),
    }
    // One response per fresh stream. Reject a surplus already observed in a read.
    // Do not wait for delayed bytes after a framed response; the caller drops the
    // stream and must never pool it or parse a second message from it.
    if !r.buffer().is_empty() {
        return Err(WireError::Incompatible);
    }
    Ok(BoundedResponse { status, body, gzip })
}
// Only called by the dedicated credentialed-weather path, never a general decompressor.
// Scan both raw body and decoded JSON strings (including escaped keys/values); never
// construct or log a serde_json::Value containing the provider's potentially echoed Key.
#[cfg(any(
    test,
    all(
        windows,
        debug_assertions,
        feature = "p4-weather-commercial-live-candidate"
    )
))]
pub(super) fn reject_weather_echo(r: &mut BoundedResponse, key: &[u8]) -> Result<(), WireError> {
    use serde::de::{DeserializeSeed, Error, MapAccess, SeqAccess, Visitor};
    use std::cell::Cell;
    if key.is_empty() {
        return Err(WireError::Incompatible);
    }
    if r.gzip {
        r.body = Zeroizing::new(
            crate::p4_weather::qweather_wire::decompress_gzip(&r.body)
                .map_err(|_| WireError::Incompatible)?,
        );
        r.gzip = false;
    }
    if r.body.windows(key.len()).any(|v| v == key) {
        return Err(WireError::Incompatible);
    }
    #[derive(Clone, Copy)]
    struct Scan<'a> {
        key: &'a [u8],
        found: &'a Cell<bool>,
    }
    impl<'de> DeserializeSeed<'de> for Scan<'_> {
        type Value = ();
        fn deserialize<D: serde::Deserializer<'de>>(
            self,
            d: D,
        ) -> std::result::Result<(), D::Error> {
            d.deserialize_any(self)
        }
    }
    impl<'de> Visitor<'de> for Scan<'_> {
        type Value = ();
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("weather JSON")
        }
        fn visit_str<E: Error>(self, s: &str) -> std::result::Result<(), E> {
            if s.as_bytes().windows(self.key.len()).any(|v| v == self.key) {
                self.found.set(true);
                return Err(E::custom("incompatible weather response"));
            }
            Ok(())
        }
        fn visit_bool<E: Error>(self, _: bool) -> std::result::Result<(), E> {
            Ok(())
        }
        fn visit_i64<E: Error>(self, _: i64) -> std::result::Result<(), E> {
            Ok(())
        }
        fn visit_u64<E: Error>(self, _: u64) -> std::result::Result<(), E> {
            Ok(())
        }
        fn visit_f64<E: Error>(self, _: f64) -> std::result::Result<(), E> {
            Ok(())
        }
        fn visit_unit<E: Error>(self) -> std::result::Result<(), E> {
            Ok(())
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> std::result::Result<(), A::Error> {
            while a.next_element_seed(self)?.is_some() {}
            Ok(())
        }
        fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> std::result::Result<(), A::Error> {
            while a.next_key_seed(self)?.is_some() {
                a.next_value_seed(self)?;
            }
            Ok(())
        }
    }
    let found = Cell::new(false);
    let scan = Scan { key, found: &found };
    let mut de = serde_json::Deserializer::from_slice(&r.body);
    let parsed = scan.deserialize(&mut de).and_then(|_| de.end());
    if found.get() || (r.status == 200 && parsed.is_err()) {
        return Err(WireError::Incompatible);
    }
    // Provider error text/status payload is never returned to the adapter or UI.
    if r.status != 200 {
        r.body = Zeroizing::new(Vec::new());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    struct Fragments<'a> {
        bytes: &'a [u8],
        step: usize,
    }
    impl Read for Fragments<'_> {
        fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
            let n = out.len().min(self.step).min(self.bytes.len());
            out[..n].copy_from_slice(&self.bytes[..n]);
            self.bytes = &self.bytes[n..];
            Ok(n)
        }
    }
    fn accept(src: &[u8], code: u16, body: &[u8]) {
        for step in [1, 2, 7, 8192] {
            let rsp = read_response(&mut Fragments { bytes: src, step }).unwrap();
            assert_eq!(rsp.status, code);
            assert_eq!(rsp.body.as_slice(), body);
        }
    }
    fn rejected(src: &[u8]) {
        assert_eq!(
            read_response(&mut Cursor::new(src)).err(),
            Some(WireError::Incompatible)
        );
    }
    #[test]
    fn writes_only_fixed_request_headers_and_frozen_bytes() {
        let mut b = Vec::new();
        write_frame(&mut b, "POST", "/v1/probe", "localhost:8080", b"{}", None).unwrap();
        assert_eq!(b,b"POST /v1/probe HTTP/1.1\r\nHost: localhost:8080\r\nConnection: close\r\nAccept-Encoding: identity\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{}");
        b.clear();
        write_frame(&mut b, "GET", "/w?city=12", "[::1]:3210", b"", None).unwrap();
        assert_eq!(b,b"GET /w?city=12 HTTP/1.1\r\nHost: [::1]:3210\r\nConnection: close\r\nAccept-Encoding: identity\r\n\r\n");
    }
    #[test]
    fn invalid_identity_or_method_fails_before_first_write() {
        for (m, t, h, b) in [
            ("CONNECT", "/", "localhost", &b""[..]),
            ("GET", "https://other/", "localhost", b""),
            ("GET", "//other", "localhost", b""),
            ("GET", "/x\r\n", "localhost", b""),
            ("GET", "/", "localhost\n", b""),
            ("GET", "/", "x@localhost", b""),
            ("GET", "/", "localhost", b"abc"),
            ("GET", "/x#fragment", "x", b""),
            ("POST", "/", "x", &vec![0; 256 * 1024 + 1][..]),
        ] {
            let mut sink = Vec::new();
            assert_eq!(
                write_frame(&mut sink, m, t, h, b, None).err(),
                Some(WireError::Incompatible)
            );
            assert!(sink.is_empty());
        }
    }
    #[test]
    fn fragmented_fixed_chunked_and_eof_bodies() {
        accept(b"HTTP/1.1 200 OK\r\ncontent-length: 4\r\nContent-Encoding: identity\r\nX-skip: secret\r\n\r\nab\x00d",200,b"ab\x00d");
        accept(b"HTTP/1.1 429 Slow\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nab\r\n1\r\nc\r\n0\r\n\r\n",429,b"abc");
        accept(
            b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\nraw",
            200,
            b"raw",
        );
        accept(b"HTTP/1.1 204 No Content\r\n\r\n", 204, b"");
        accept(
            b"HTTP/1.1 205 Reset Content\r\nContent-Length: 0\r\n\r\n",
            205,
            b"",
        );
    }
    #[test]
    fn refuses_ambiguous_or_truncated_framing() {
        for hdr in [
            "Content-Length: 1\r\nContent-Length: 1",
            "Content-Length: 1\r\nContent-Length: 2",
            "Content-Length: 1\r\nTransfer-Encoding: chunked",
            "Content-Length: 2, 2",
            "Content-Length: +2",
            "Transfer-Encoding: gzip, chunked",
            "Transfer-Encoding: chunked\r\nTransfer-Encoding: chunked",
            "Content-Encoding: gzip",
            "Content-Encoding: identity\r\nContent-Encoding: identity",
            "Trailer: Extra",
            "Connection: keep-alive",
        ] {
            rejected(format!("HTTP/1.1 200 OK\r\n{hdr}\r\n\r\na").as_bytes());
        }
        for msg in [
            b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nab".as_slice(),
            b"HTTP/1.1 100 Continue\r\n\r\n",
            b"HTTP/1.1 999 Nope\r\n\r\n",
            b"HTTP/1.0 200 OK\r\n\r\n",
            b"HTTP/1.1 200 OK\nContent-Length: 0\n\n",
            b"HTTP/1.1 200 OK\r\nX: a\r\n b\r\n\r\n",
            b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n",
            b"HTTP/1.1 204 No Content\r\nContent-Length: 2\r\n\r\nab",
        ] {
            rejected(msg);
        }
    }
    #[test]
    fn rejects_chunk_extensions_trailers_and_truncation() {
        for code in [
            "1;x=y\r\nx\r\n0\r\n\r\n",
            "0\r\nExtra: hi\r\n\r\n",
            "-1\r\n",
            "z\r\n",
            "1 \r\n",
            "2\r\nx",
            "1\r\nx\n0\r\n\r\n",
            "1\r\nx\r\n",
            "0\r\n",
            "0\n\n",
            "100001\r\n",
            "fffffffffffffffff\r\n",
        ] {
            rejected(
                format!("HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n{code}").as_bytes(),
            );
        }
    }
    #[test]
    fn rejects_redirect_without_reading_location_body() {
        for s in [300, 301, 302, 304, 307, 308, 399] {
            let src = format!(
                "HTTP/1.1 {s} Redirect\r\nLocation: https://example.invalid/private\r\n\r\n"
            );
            assert_eq!(
                read_response(&mut src.as_bytes()).err(),
                Some(WireError::Redirect)
            );
        }
    }
    #[test]
    fn bounds_head_count_and_all_body_modes() {
        rejected(format!("HTTP/1.1 200 OK\r\nX: {}\r\n\r\n", "x".repeat(MAX_HEAD)).as_bytes());
        rejected(format!("HTTP/1.1 200 OK\r\n{}\r\n", "X: Y\r\n".repeat(65)).as_bytes());
        rejected(
            format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n",
                MAX_BODY + 1
            )
            .as_bytes(),
        );
        let mut src = b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n".to_vec();
        src.resize(src.len() + MAX_BODY + 1, 42);
        rejected(&src);
        let mut src = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n100000\r\n".to_vec();
        src.resize(src.len() + MAX_BODY, 42);
        src.extend_from_slice(b"\r\n1\r\n");
        rejected(&src);
        let mut src = b"HTTP/1.1 200 OK\r\nContent-Length: 1048576\r\n\r\n".to_vec();
        src.resize(src.len() + MAX_BODY, 42);
        assert_eq!(
            read_response(&mut src.as_slice()).unwrap().body.len(),
            MAX_BODY
        );
    }
    #[test]
    fn trailing_octets_after_an_explicit_frame_are_never_another_message() {
        let tail = b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\nsecret";
        for wire in [
            b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok".as_slice(),
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nok\r\n0\r\n\r\n",
        ] {
            let mut src = wire.to_vec();
            src.extend_from_slice(tail);
            rejected(&src); // The buffered reader already holds the unexpected tail.
            let rsp = read_response(&mut Fragments {
                bytes: &src,
                step: 1,
            })
            .unwrap();
            assert_eq!(rsp.body.as_slice(), b"ok"); // A not-yet-arrived tail never delays a complete frame.
        }
    }
    #[test]
    fn tiny_chunks_have_an_independent_aggregate_metadata_limit() {
        let mut src = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n".to_vec();
        for _ in 0..14000 {
            src.extend_from_slice(b"1\r\nx\r\n");
        }
        src.extend_from_slice(b"0\r\n\r\n");
        rejected(&src);
    }
    #[test]
    fn malformed_status_line_is_not_accepted_even_if_httparse_can_parse_it() {
        rejected(b"HTTP/1.1 200\r\nContent-Length: 0\r\n\r\n");
        rejected(b"HTTP/1.1 2000 Nope\r\nContent-Length: 0\r\n\r\n");
    }
    struct Interrupted;
    impl Read for Interrupted {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "sensitive upstream detail",
            ))
        }
    }
    impl Write for Interrupted {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "sensitive upstream detail",
            ))
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    #[test]
    fn never_retries_interrupted_or_returns_arbitrary_error_text() {
        let key = WireError::Io(io::ErrorKind::Interrupted);
        assert_eq!(
            write_frame(&mut Interrupted, "GET", "/", "localhost", b"", None).err(),
            Some(key)
        );
        let mut r =
            Cursor::new(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nab").chain(Interrupted);
        assert_eq!(
            read_response(&mut r).err(),
            Some(WireError::Io(io::ErrorKind::Interrupted))
        );
    }
}

#[cfg(test)]
mod probes_tests;
