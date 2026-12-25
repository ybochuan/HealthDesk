use super::*;
use flate2::{write::GzEncoder, Compression, GzBuilder};
use std::io::Write;

fn gzip(bytes: &[u8], compression: Compression) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), compression);
    encoder.write_all(bytes).unwrap();
    encoder.finish().unwrap()
}
const HOST: &str = "h2a9cf3mhs.xy.qweatherapi.com";

#[test]
fn dedicated_host_accepts_documented_canonical_shapes() {
    for host in [HOST, "abcxyz.qweatherapi.com", "abc123.xyz.qweatherapi.com"] {
        assert_eq!(DedicatedHost::parse(host).unwrap().as_str(), host);
    }
}
#[test]
fn rejects_urls_suffix_lookalikes_and_ambiguous_hosts() {
    for host in [
        "",
        "qweatherapi.com",
        "api.qweather.com",
        "devapi.qweather.com",
        "geoapi.qweather.com",
        "example.com",
        "127.0.0.1",
        "::1",
        "h2a9cf3mhs.xy.qweatherapi.com.",
        "H2A9CF3MHS.xy.qweatherapi.com",
        "h2a9cf3mhs.XY.qweatherapi.com",
        "h2a9cf3mhs.xy.qweatherapi.COM",
        "h2a9cf3mhs.xy.qweatherapi.com:443",
        "https://h2a9cf3mhs.xy.qweatherapi.com",
        "//h2a9cf3mhs.xy.qweatherapi.com",
        "h2a9cf3mhs.xy.qweatherapi.com/path",
        "h2a9cf3mhs.xy.qweatherapi.com?key=x",
        "h2a9cf3mhs.xy.qweatherapi.com#fragment",
        "user@h2a9cf3mhs.xy.qweatherapi.com",
        "h2a9cf3mhs.xy.qweatherapi.com@attacker.invalid",
        "h2a9cf3mhs.xy.qweatherapi.com.evil.invalid",
        "xyqweatherapi.com",
        "a.b.c.qweatherapi.com",
        "a..qweatherapi.com",
        ".qweatherapi.com",
        "a%.qweatherapi.com",
        "a%2e.qweatherapi.com",
        "a%00.qweatherapi.com",
        "xn--abc.qweatherapi.com",
        "ａ.qweatherapi.com",
        "a。qweatherapi.com",
        "a-qweatherapi.com",
        "-abc.qweatherapi.com",
        "abc-.qweatherapi.com",
        "a_b.qweatherapi.com",
        " abc.qweatherapi.com",
        "abc.qweatherapi.com\n",
        "a.qweatherapi.com\0",
        "a\\.qweatherapi.com",
        "www.qweather.com",
    ] {
        assert!(DedicatedHost::parse(host).is_err(), "{host:?}");
    }
    assert!(DedicatedHost::parse(&format!("{}.qweatherapi.com", "a".repeat(64))).is_err());
}
#[test]
fn request_target_has_only_fixed_public_city_path_and_https_origin() {
    let host = DedicatedHost::parse(HOST).unwrap();
    for (city, path) in [
        (
            PublicCity::Shenzhen,
            "/weatheralert/v1/current/22.55/114.07",
        ),
        (PublicCity::Beijing, "/weatheralert/v1/current/39.91/116.40"),
    ] {
        let request = host.alert_at(city);
        assert_eq!(request.host(), HOST);
        assert_eq!(request.method(), "GET");
        assert_eq!(request.origin(), format!("https://{HOST}"));
        assert_eq!(request.path(), path);
        assert_eq!(request.url(), format!("https://{HOST}{path}"));
        assert!(!request.url().contains(['?', '#', '@']));
    }
}
#[test]
fn single_member_expands_exact_bytes_without_recursive_decode() {
    let payload=br#"{"metadata":{"tag":"synthetic","zeroResult":true,"attributions":["test"]},"alerts":[]}"#;
    let compressed = gzip(payload, Compression::fast());
    assert_eq!(decompress_gzip(&compressed).unwrap(), payload);
    assert_eq!(
        decompress_gzip(&gzip(&compressed, Compression::fast())).unwrap(),
        compressed
    );
    assert!(decompress_gzip(payload).is_err());
    assert!(decompress_gzip(&gzip(b"", Compression::fast())).is_err());
}
#[test]
fn decompressed_cap_is_independent_of_compressed_size() {
    let at_limit = vec![b'x'; MAX_JSON_BYTES];
    let compressed = gzip(&at_limit, Compression::fast());
    assert!(compressed.len() < MAX_GZIP_BYTES);
    assert_eq!(decompress_gzip(&compressed).unwrap(), at_limit);
    let too_large = gzip(&vec![b'x'; MAX_JSON_BYTES + 1], Compression::fast());
    assert!(too_large.len() < MAX_GZIP_BYTES);
    assert!(decompress_gzip(&too_large).is_err());
    let bomb = gzip(&vec![b'x'; MAX_JSON_BYTES * 8], Compression::best());
    assert!(decompress_gzip(&bomb).is_err());
}
#[test]
fn transmitted_cap_is_independent_and_checked_before_decode() {
    let payload = b"x";
    let base = gzip(payload, Compression::fast());
    // A legal comment grows the header without growing the expanded body.
    let mut enc = GzBuilder::new()
        .comment(vec![b'a'; MAX_GZIP_BYTES - base.len() - 1])
        .write(Vec::new(), Compression::fast());
    enc.write_all(payload).unwrap();
    let exactly = enc.finish().unwrap();
    assert_eq!(exactly.len(), MAX_GZIP_BYTES);
    assert_eq!(decompress_gzip(&exactly).unwrap(), payload);
    let mut enc = GzBuilder::new()
        .comment(vec![b'a'; MAX_GZIP_BYTES - base.len()])
        .write(Vec::new(), Compression::fast());
    enc.write_all(payload).unwrap();
    let too_large = enc.finish().unwrap();
    assert_eq!(too_large.len(), MAX_GZIP_BYTES + 1);
    assert!(decompress_gzip(&too_large).is_err());
}
#[test]
fn refuses_all_truncations_bad_deflate_checksum_size_and_reserved_flags() {
    let good = gzip(b"synthetic weather-only payload", Compression::fast());
    for prefix in 0..good.len() {
        assert!(decompress_gzip(&good[..prefix]).is_err(), "prefix {prefix}");
    }
    for pos in [0usize, 1, 2, 10, good.len() - 8, good.len() - 4] {
        let mut damaged = good.clone();
        damaged[pos] ^= 0x80;
        assert!(decompress_gzip(&damaged).is_err(), "damage {pos}");
    }
    let mut reserved = good.clone();
    reserved[3] |= 0x20;
    assert!(decompress_gzip(&reserved).is_err());
    // In particular, an exactly-full output must still read/check the trailer.
    let mut full = gzip(&vec![b'x'; MAX_JSON_BYTES], Compression::fast());
    let crc = full.len() - 8;
    full[crc] ^= 1;
    assert!(decompress_gzip(&full).is_err());
}
#[test]
fn refuses_multistream_and_every_trailing_byte() {
    let good = gzip(b"synthetic", Compression::fast());
    for trailing in [
        vec![0],
        vec![b' '],
        vec![0, 0],
        b"anything".to_vec(),
        gzip(b"other member", Compression::fast()),
        gzip(b"", Compression::fast()),
    ] {
        let mut joined = good.clone();
        joined.extend_from_slice(&trailing);
        assert!(decompress_gzip(&joined).is_err());
    }
}
