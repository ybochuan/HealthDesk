use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
fn golden() -> Vec<Value> {
    serde_json::from_str(include_str!(
        "../../../../p0/fixtures/mobile-ingest-r0/golden.json"
    ))
    .unwrap()
}
fn encoded(bytes: &[u8]) -> Value {
    json!({"sha256":Sha256::digest(bytes).iter().map(|b|format!("{b:02x}")).collect::<String>(),"r0_base64":STANDARD.encode(bytes)})
}
fn group(i: u32, packets: Vec<Value>) -> Value {
    json!({"local_slot_id":format!("{i:032x}"),"alias_hint":"合成人物","claimed_mode":"delegate","batches":packets})
}
fn package(groups: Vec<Value>) -> Value {
    json!({"envelope_version":1,"package_id":"0000000000000000000000000000aabc","groups":groups})
}
#[test]
fn accepts_exact_base64_hdi_envelope() {
    let raw = serde_json::to_vec(&golden()[0]["batch"]).unwrap();
    let p = package(vec![group(1, vec![encoded(&raw)])]);
    assert_eq!(
        parse_manifest(&serde_json::to_vec(&p).unwrap())
            .unwrap()
            .len(),
        1
    );
}

fn parse(p: Value) -> crate::Result<Vec<Group>> {
    parse_manifest(&serde_json::to_vec(&p).unwrap())
}
fn wrap(raw: &[u8]) -> Value {
    package(vec![group(1, vec![encoded(raw)])])
}
#[test]
fn every_original_r0_projection_survives_wire_and_pins_timezone_data() {
    for v in golden() {
        let raw = serde_json::to_vec(&v["batch"]).unwrap();
        let items = parse(wrap(&raw)).unwrap();
        let g = &items[0];
        assert_eq!(g.batch, v["batch"]);
        assert_eq!(g.projections[0]["view"], v["projection"]);
        assert_eq!(g.projections[0]["iana_tzdb"], "2026f");
        assert_eq!(g.projections[0]["projection_version"], 1);
        assert_eq!(g.wire_digest, hash(&raw));
        assert_eq!(g.digest, hash(&canonical_bytes(&g.batch)));
        assert_eq!(g.claimed_mode, "delegate");
        assert_eq!(g.slot_label, "合成人物");
        let pretty = serde_json::to_vec_pretty(&v["batch"]).unwrap();
        let comparable = parse(wrap(&pretty)).unwrap();
        assert_ne!(g.wire_digest, comparable[0].wire_digest);
        assert_eq!(g.digest, comparable[0].digest);
    }
}
#[test]
fn duplicate_and_unknown_fields_never_repaired_even_if_escaped() {
    let raw = serde_json::to_string(&golden()[0]["batch"]).unwrap();
    let s = serde_json::to_string(&wrap(raw.as_bytes())).unwrap();
    for (k, v) in [
        ("envelope_version", "1"),
        ("package_id", "null"),
        ("groups", "[]"),
        ("local_slot_id", "null"),
        ("claimed_mode", "null"),
        ("batches", "[]"),
        ("r0_base64", "null"),
        ("sha256", "null"),
    ] {
        let p = s.replacen(&format!("\"{k}\":"), &format!("\"{k}\":{v},\"{k}\":"), 1);
        assert!(parse_manifest(p.as_bytes()).is_err(), "{k}");
    }
    let alt = s.replacen(
        "\"envelope_version\":",
        r#""envelope_versio\u006e":1,"envelope_version":"#,
        1,
    );
    assert!(parse_manifest(alt.as_bytes()).is_err());
    for k in ["member_id", "target", "grant_id", "path", "auth"] {
        let mut p = wrap(raw.as_bytes());
        p["groups"][0][k] = json!("surprise");
        assert!(parse(p).is_err());
    }
    for f in ["events", "revision", "value", "source", "origin"] {
        let broken = raw.replacen(&format!("\"{f}\":"), &format!("\"{f}\":null,\"{f}\":"), 1);
        assert!(parse(wrap(broken.as_bytes())).is_err(), "{f}");
    }
    let bad_type = raw.replace("\"revision\":1", "\"revision\":1.0000000000000000000001");
    assert_ne!(bad_type, raw);
    assert!(parse(wrap(bad_type.as_bytes())).is_err());
    let mut bad = golden()[0]["batch"].clone();
    bad["source"]["namespace"] = json!("real.vendor");
    assert!(parse(wrap(&serde_json::to_vec(&bad).unwrap())).is_err());
    bad = golden()[0]["batch"].clone();
    bad["events"][0]["payload"]["at"]["offset_min"] = json!(60);
    assert!(parse(wrap(&serde_json::to_vec(&bad).unwrap())).is_err());
}
#[test]
fn enforces_integrity_alias_version_group_batch_and_source_slot_boundaries() {
    let b = golden()[0]["batch"].clone();
    let wrapb = |v: &Value| encoded(&serde_json::to_vec(v).unwrap());
    let p = package(vec![group(1, vec![wrapb(&b)])]);
    for s in ["abc", "A234567890abcdef1234567890abcdef"] {
        let mut x = p.clone();
        x["package_id"] = json!(s);
        assert!(parse(x).is_err())
    }
    for alias in ["x".repeat(33), "x\u{2066}y".to_string(), "a\nb".to_string()] {
        let mut x = p.clone();
        x["groups"][0]["alias_hint"] = json!(alias);
        assert!(parse(x).is_err())
    }
    let mut x = p.clone();
    x["groups"][0]["claimed_mode"] = json!("guardian");
    assert!(parse(x).is_err());
    let mut x = p.clone();
    x["envelope_version"] = json!(2);
    assert!(parse(x).is_err());
    let mut x = p.clone();
    x["groups"][0]["batches"][0]["sha256"] = json!("0".repeat(64));
    assert!(parse(x).is_err());
    for base in ["e30", "e31=", "e3 0=", "_w=="] {
        let mut x = p.clone();
        x["groups"][0]["batches"][0] = encoded(b"{}");
        x["groups"][0]["batches"][0]["r0_base64"] = json!(base);
        assert!(parse(x).is_err())
    }
    assert!(parse(package(vec![])).is_err());
    assert!(parse(package(vec![group(1, vec![])])).is_err());
    assert!(parse(package(vec![group(1, vec![wrapb(&b), wrapb(&b)])])).is_err());
    let mut b2 = b.clone();
    b2["batch_id"] = json!("b2");
    assert!(parse(package(vec![
        group(1, vec![wrapb(&b)]),
        group(1, vec![wrapb(&b2)])
    ]))
    .is_err());
    assert!(parse(package(vec![
        group(1, vec![wrapb(&b)]),
        group(2, vec![wrapb(&b2)])
    ]))
    .is_err());
    let mut b3 = b.clone();
    b3["source"]["instance"] = json!("other");
    let p = package(vec![
        group(1, vec![wrapb(&b), wrapb(&b2)]),
        group(2, vec![wrapb(&b3)]),
    ]);
    let g = parse(p).unwrap();
    assert_eq!(g.len(), 3);
    assert_eq!(g[0].slot_id, g[1].slot_id);
    assert_ne!(g[1].slot_id, g[2].slot_id);
    assert_eq!(g[2].package_id, "0000000000000000000000000000aabc");
    // Every other dimension is valid; failures must come from count alone.
    let groups = |n: u32| {
        (0..n)
            .map(|i| {
                let mut distinct = b.clone();
                distinct["source"]["instance"] = json!(format!("source-{i}"));
                group(i, vec![wrapb(&distinct)])
            })
            .collect()
    };
    assert_eq!(parse(package(groups(8))).unwrap().len(), 8);
    assert!(parse(package(groups(9))).is_err());
    let packet = |n| {
        package(vec![
            group(1, padded_batches(8, &b)),
            group(2, padded_batches(n, &b3)),
        ])
    };
    assert_eq!(parse(packet(8)).unwrap().len(), 16);
    assert!(parse(packet(9)).is_err());
    // Valid complete R0+SHA; noncanonical encoding changes only an unused pad bit.
    let mut raw = serde_json::to_vec(&b).unwrap();
    while raw.len() % 3 != 1 {
        raw.push(b' ');
    }
    let mut p = wrap(&raw);
    assert!(parse(p.clone()).is_ok());
    let mut text = p["groups"][0]["batches"][0]["r0_base64"]
        .as_str()
        .unwrap()
        .as_bytes()
        .to_vec();
    const ALPH: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let i = text.len() - 3;
    let pos = ALPH.iter().position(|v| *v == text[i]).unwrap();
    assert_eq!(pos & 15, 0);
    text[i] = ALPH[pos + 1];
    p["groups"][0]["batches"][0]["r0_base64"] = json!(String::from_utf8(text).unwrap());
    assert!(parse(p).is_err());
}
fn padded_batches(n: usize, b: &Value) -> Vec<Value> {
    (0..n)
        .map(|i| {
            let mut v = b.clone();
            v["batch_id"] = json!(format!("b-{i}"));
            encoded(&serde_json::to_vec(&v).unwrap())
        })
        .collect()
}
#[test]
fn invalid_utf8_trailing_content_noncanonical_wire_and_size_limit() {
    assert!(parse_manifest(&[0xef, 0xbb, 0xbf, b'{', b'}']).is_err());
    assert!(parse_manifest(&[0xf0, 0x80]).is_err());
    let b = golden()[0]["batch"].clone();
    let raw = serde_json::to_vec(&b).unwrap();
    let s = serde_json::to_vec(&wrap(&raw)).unwrap();
    let mut trailing = s.clone();
    trailing.extend_from_slice(b" {}");
    assert!(parse_manifest(&trailing).is_err());
    let mut full = s;
    full.resize(MAX_PACKAGE_BYTES, b' ');
    assert_eq!(parse_manifest(&full).unwrap().len(), 1);
    full.push(b' ');
    assert!(parse_manifest(&full).is_err());
    let mut r = raw;
    r.resize(r0::MAX_WIRE_BYTES, b' ');
    assert_eq!(parse(wrap(&r)).unwrap().len(), 1);
    // Same legal R0 bytes in different transport textual forms must not bypass Base64 checking.
    let mut p = wrap(&r);
    let v = p["groups"][0]["batches"][0]["r0_base64"]
        .as_str()
        .unwrap()
        .trim_end_matches('=')
        .to_owned();
    p["groups"][0]["batches"][0]["r0_base64"] = json!(v);
    assert!(parse(p).is_err());
    r.push(b' ');
    assert!(parse(wrap(&r)).is_err());
}
