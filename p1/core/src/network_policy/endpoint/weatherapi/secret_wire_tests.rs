use super::*;
const TEST_KEY: &[u8] = b"DemoKey9876543";
fn key(raw: &[u8]) -> Result<SecretBytes> {
    SecretBytes::new(Zeroizing::new(raw.to_vec()))
}
fn echo_key(raw: &[u8]) -> EchoBytes {
    let mut sink = Sink {
        chunk: 4096,
        ..Default::default()
    };
    key(raw)
        .unwrap()
        .emit(PublicCity::Shenzhen, &mut sink)
        .unwrap()
}
#[derive(Default)]
struct Sink {
    raw: Zeroizing<Vec<u8>>,
    chunk: usize,
    fail_at: Option<usize>,
    interrupt_at: Option<usize>,
    write_calls: usize,
    flushes: usize,
    fail_flush: bool,
}
impl CheckedSink for Sink {
    fn check(&mut self) -> Result<()> {
        if self.fail_at.is_some_and(|at| self.write_calls >= at) {
            Err(ec::AI_CANCELLED)
        } else {
            Ok(())
        }
    }
    fn write(&mut self, part: &[u8]) -> Result<usize> {
        self.write_calls += 1;
        if self.interrupt_at == Some(self.write_calls) {
            return Err(ec::AI_CANCELLED);
        }
        let n = part.len().min(self.chunk.max(1));
        self.raw.extend_from_slice(&part[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> Result<()> {
        self.flushes += 1;
        if self.fail_flush {
            Err(ec::AI_CANCELLED)
        } else {
            Ok(())
        }
    }
}

#[test]
fn fixed_city_request_is_exact_on_fragmented_sink() {
    for (city, q) in [
        (PublicCity::Shenzhen, "22.55,114.07"),
        (PublicCity::Beijing, "39.91,116.40"),
    ] {
        for chunk in [1, 7, 4096] {
            let mut sink = Sink {
                chunk,
                ..Default::default()
            };
            key(TEST_KEY).unwrap().emit(city, &mut sink).unwrap();
            let mut expected = Zeroizing::new(Vec::new());
            expected.extend_from_slice(
                format!("GET /v1/forecast.json?q={q}&days=3&aqi=no&alerts=no&key=").as_bytes(),
            );
            expected.extend_from_slice(TEST_KEY);
            expected.extend_from_slice(b" HTTP/1.1\r\nHost: api.weatherapi.com\r\nConnection: close\r\nAccept-Encoding: identity\r\n\r\n");
            assert!(sink.raw.as_slice() == expected.as_slice());
            assert_eq!(sink.flushes, 1);
        }
    }
}
#[test]
fn validates_secret_before_any_write_without_repair_or_truncation() {
    for invalid in [
        &b""[..],
        &b"abc&days=14"[..],
        &b"abc?x"[..],
        &b"abc#fragment"[..],
        &b"abc=def"[..],
        &b"abc%0d%0a"[..],
        &b"abc\r\nHost: bad"[..],
        &b"abc def"[..],
        &b"abc\t"[..],
        &b"abc\0"[..],
        &b"abc-"[..],
        &b"abc_"[..],
        &b"abc."[..],
        &b"abc\xff"[..],
        &b"abc/"[..],
        &b"abc+"[..],
        &b"abc@"[..],
        &b"abc\\x"[..],
    ] {
        assert!(matches!(key(invalid), Err(ec::AI_INVALID_PARAMETERS)));
    }
    assert!(key(&vec![b'a'; 129]).is_err());
    assert!(key(b"a").is_ok());
    assert!(key(&vec![b'9'; 128]).is_ok());
}
#[test]
fn cancellation_before_write_or_during_any_fragment_stops_and_never_retries() {
    let mut clean = Sink {
        chunk: 2,
        ..Default::default()
    };
    key(TEST_KEY)
        .unwrap()
        .emit(PublicCity::Shenzhen, &mut clean)
        .unwrap();
    for fail_at in 0..=clean.write_calls {
        let mut sink = Sink {
            chunk: 2,
            fail_at: Some(fail_at),
            ..Default::default()
        };
        assert!(matches!(
            key(TEST_KEY).unwrap().emit(PublicCity::Shenzhen, &mut sink),
            Err(ec::AI_CANCELLED)
        ));
        assert_eq!(sink.write_calls, fail_at);
        assert_eq!(sink.flushes, 0);
        assert!(clean.raw.starts_with(sink.raw.as_slice()));
    }
    let mut sink = Sink {
        chunk: 3,
        interrupt_at: Some(2),
        ..Default::default()
    };
    assert!(matches!(
        key(TEST_KEY).unwrap().emit(PublicCity::Shenzhen, &mut sink),
        Err(ec::AI_CANCELLED)
    ));
    assert_eq!(sink.write_calls, 2);
    assert_eq!(sink.flushes, 0);
    let mut sink = Sink {
        chunk: 4096,
        fail_flush: true,
        ..Default::default()
    };
    assert!(matches!(
        key(TEST_KEY).unwrap().emit(PublicCity::Shenzhen, &mut sink),
        Err(ec::AI_CANCELLED)
    ));
    assert_eq!(sink.flushes, 1);
}
#[test]
fn echo_guard_checks_raw_headers_and_percent_query_echo() {
    let k = echo_key(TEST_KEY);
    assert!(k
        .reject_header_echo(b"HTTP/1.1 200 OK\r\nContent-Length: 20\r\n\r\n")
        .is_ok());
    let mut echo = Zeroizing::new(b"X-Synthetic: ".to_vec());
    echo.extend_from_slice(TEST_KEY);
    assert!(k.reject_header_echo(&echo).is_err());
    assert!(k
        .reject_header_echo(b"Location: /?key=%44%65%6doKey9876543")
        .is_err());
    assert!(k.reject_header_echo(&vec![b'x'; 16 * 1024 + 1]).is_err());
}
#[test]
fn echo_guard_rejects_raw_json_strings_keys_unicode_and_percent_escapes() {
    let k = echo_key(TEST_KEY);
    for body in [
        &br#"{"value":"DemoKey9876543"}"#[..],
        &br#"{"DemoKey9876543":0}"#[..],
        &br#"{"value":"De\u006doK\u0065y9876543"}"#[..],
        &br#"{"value":"DemoKey987654\u0033"}"#[..],
        &br#"{"value":"%44%65moKey9876543"}"#[..],
        &br#"{"value":"\u002544emoKey9876543"}"#[..],
    ] {
        assert!(k.reject_body_echo(body).is_err());
    }
    for body in [
        &br#"{"value":"DemoKey9876544"}"#[..],
        &br#"{"value":"DemoKey987654\u0034"}"#[..],
        &br#"{"DemoKey987":"6543"}"#[..],
        &br#"{"value":"\\"}"#[..],
        &br#"{"value":"a quote: \" and unicode \u4e2d"}"#[..],
    ] {
        assert!(k.reject_body_echo(body).is_ok());
    }
}
#[test]
fn bounded_echo_rejects_malformed_string_escape_and_oversize() {
    let k = echo_key(TEST_KEY);
    for body in [
        &b""[..],
        &br#"{"s":"unfinished"#[..],
        &br#"{"s":"\u00q1"}"#[..],
        &br#"{"s":"\x41"}"#[..],
    ] {
        assert!(k.reject_body_echo(body).is_err());
    }
    assert!(k.reject_body_echo(&vec![b' '; 256 * 1024 + 1]).is_err());
}
#[test]
fn short_key_fails_conservatively_on_any_echo_without_panic() {
    assert!(echo_key(b"A")
        .reject_body_echo(br#"{"v":"\u0041"}"#)
        .is_err());
    assert!(echo_key(b"A")
        .reject_body_echo(br#"{"v":"\u0061"}"#)
        .is_ok());
}
