//! The offline R1 harness compiles the same pure R0 reader as the production R2 envelope.
include!("../../../p1/core/src/ingest_contract/r0_shared.rs");

#[cfg(test)]
mod tests {
    use super::*;

    fn json_value(text: &str) -> Value {
        serde_json::from_str(text).unwrap()
    }

    fn golden() -> Value {
        json_value(include_str!("../../fixtures/mobile-ingest-r0/golden.json"))
    }

    fn base(g: &Value, name: &Value) -> Value {
        g.as_array()
            .unwrap()
            .iter()
            .find(|sample| sample["id"] == *name)
            .unwrap()["batch"]
            .clone()
    }

    fn target<'a>(b: &'a mut Value, path: &str) -> (&'a mut Value, String) {
        let mut parts: Vec<_> = path.split('.').collect();
        let last = parts.pop().unwrap();
        let mut target = b;
        for p in parts {
            target = if target.is_array() {
                &mut target[p.parse::<usize>().unwrap()]
            } else {
                &mut target[p]
            };
        }
        (target, last.into())
    }

    #[test]
    fn all_r0_golden_projections_preserve_original_payloads() {
        for sample in golden().as_array().unwrap() {
            let input = serde_json::to_vec(&sample["batch"]).unwrap();
            let (raw, views) = decode(&input).unwrap_or_else(|e| panic!("{}: {e}", sample["id"]));
            assert_eq!(raw, sample["batch"]);
            assert_eq!(
                views,
                vec![sample["projection"].clone()],
                "{}",
                sample["id"]
            );
        }
    }

    #[test]
    fn all_r0_invalid_batches_fail_with_expected_category() {
        let g = golden();
        let vectors = json_value(include_str!(
            "../../fixtures/mobile-ingest-r0/scenarios.json"
        ));
        for case in vectors["invalid"].as_array().unwrap() {
            let mut b = base(&g, &case["base"]);
            for (path, value) in case["set"].as_object().unwrap() {
                let (owner, key) = target(&mut b, path);
                owner[&key] = value.clone();
            }
            if let Some(remove) = case["remove"].as_array() {
                for path in remove {
                    let (owner, key) = target(&mut b, path.as_str().unwrap());
                    owner.as_object_mut().unwrap().remove(&key);
                }
            }
            assert_eq!(
                decode(&serde_json::to_vec(&b).unwrap()).unwrap_err(),
                case["expect"].as_str().unwrap(),
                "{}",
                case["id"]
            );
        }
    }

    #[test]
    fn raw_parser_rejects_duplicate_nested_and_escaped_keys_and_extra_input() {
        assert_eq!(
            decode(br#"{"x":{"unit":"kg","\u0075nit":"g"}}"#),
            Err("DUPLICATE_KEY")
        );
        let mut input = serde_json::to_vec(&base(&golden(), &json!("weight"))).unwrap();
        input.extend(b" {}");
        assert_eq!(decode(&input), Err("JSON"));
        assert!(decode(&vec![b' '; 2 * 1024 * 1024 + 1]).is_err());
    }

    #[test]
    fn full_days_in_a_midnight_fold_use_the_first_local_midnight() {
        let mut b = base(&golden(), &json!("steps-fall"));
        let p = &mut b["events"][0]["payload"];
        // Cuba no longer repeats this midnight in 2026f; use the 2025 fold.
        p["date"] = json!("2025-11-02");
        p["start"] =
            json!({"utc":"2025-11-02T04:00:00.000Z","zone":"America/Havana","offset_min":-240});
        p["end"] =
            json!({"utc":"2025-11-03T05:00:00.000Z","zone":"America/Havana","offset_min":-300});
        p["value"] = json!(MAX_EXACT);
        let input = serde_json::to_vec(&b).unwrap();
        let (_, views) = decode(&input).unwrap();
        assert_eq!(views[0]["count"], MAX_EXACT);
        assert_eq!(views[0]["elapsed_minutes"], 1500);
        let inexact = String::from_utf8(input)
            .unwrap()
            .replace("9007199254740991", "9007199254740991.01");
        assert_eq!(decode(inexact.as_bytes()), Err("SCHEMA"));
        let p = &mut b["events"][0]["payload"];
        p["start"]["offset_min"] = json!(-300);
        p["start"]["utc"] = json!("2025-11-02T05:00:00.000Z");
        assert_eq!(decode(&serde_json::to_vec(&b).unwrap()), Err("DAY"));
    }

    #[test]
    fn parses_schema_integers_exactly_not_by_rounding() {
        let batch = base(&golden(), &json!("steps-spring"));
        let input = serde_json::to_string(&batch).unwrap();
        let valid = input.replace(r#""schema_version":1"#, r#""schema_version":10e-1"#);
        let (raw, _) = decode(valid.as_bytes()).unwrap();
        assert_eq!(raw, batch);
        let invalid = input.replace(
            r#""schema_version":1"#,
            r#""schema_version":1.00000000000000001"#,
        );
        assert_eq!(decode(invalid.as_bytes()), Err("SCHEMA"));
    }
}

#[cfg(test)]
mod raw_json_representation_tests {
    use super::*;
    #[test]
    fn raw_lone_surrogate_is_not_mislabelled_as_a_valid_json_schema_instance() {
        assert_eq!(decode(br#""\uD800""#).unwrap_err(), "JSON");
        assert_eq!(decode(br#"{"x":"\uD800"}"#).unwrap_err(), "JSON");
        assert_eq!(decode(br#"{"\uD800":0}"#).unwrap_err(), "JSON");
    }
}

#[cfg(test)]
mod pinned_zone_tests {
    use super::*;

    #[test]
    fn vancouver_uses_2026f_offsets_and_explicit_zone_names() {
        let rows: Vec<Value> =
            serde_json::from_str(include_str!("../../fixtures/mobile-ingest-r0/golden.json"))
                .unwrap();
        let mut batch = rows[0]["batch"].clone();
        batch["events"][0]["payload"]["at"] = json!({
            "utc":"2026-11-15T07:30:00.000Z","zone":"America/Vancouver","offset_min":-420
        });
        let (original, views) = decode(&serde_json::to_vec(&batch).unwrap()).unwrap();
        assert_eq!(original, batch);
        assert_eq!(views[0]["date"], "2026-11-15");

        batch["events"][0]["payload"]["at"]["offset_min"] = json!(-480);
        assert_eq!(decode(&serde_json::to_vec(&batch).unwrap()), Err("TIME"));
        for zone in ["localtime", "america/vancouver", "posix/UTC", "right/UTC"] {
            batch["events"][0]["payload"]["at"]["zone"] = json!(zone);
            assert_eq!(decode(&serde_json::to_vec(&batch).unwrap()), Err("TIME"));
        }

        batch["events"][0]["payload"]["at"] = json!({
            "utc":"9999-12-31T23:30:00.000Z","zone":"UTC","offset_min":0
        });
        let (_, views) = decode(&serde_json::to_vec(&batch).unwrap()).unwrap();
        assert_eq!(views[0]["date"], "9999-12-31");
    }
}

#[cfg(test)]
#[test]
fn byte_boundary_is_strict_utf8_without_bom_and_capped_at_two_mib() {
    let examples: Value =
        serde_json::from_str(include_str!("../../fixtures/mobile-ingest-r0/golden.json")).unwrap();
    let input = examples[0]["batch"].to_string();
    let mut boundary = vec![b' '; MAX_WIRE_BYTES - input.len()];
    boundary.extend_from_slice(input.as_bytes());
    assert!(decode(&boundary).is_ok());
    boundary.push(b' ');
    assert_eq!(decode(&boundary), Err("TOO_LARGE"));
    let bom: Vec<_> = [0xef, 0xbb, 0xbf]
        .into_iter()
        .chain(input.bytes())
        .collect();
    let utf16: Vec<_> = [0xff, 0xfe]
        .into_iter()
        .chain(input.encode_utf16().flat_map(u16::to_le_bytes))
        .collect();
    let utf32: Vec<_> = [0xff, 0xfe, 0, 0]
        .into_iter()
        .chain(input.chars().flat_map(|ch| (ch as u32).to_le_bytes()))
        .collect();
    for non_utf8 in [bom, utf16, utf32] {
        assert_eq!(decode(&non_utf8), Err("JSON"));
    }
}
