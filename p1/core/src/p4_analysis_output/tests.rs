use super::*;
use serde_json::{json, Value};

fn fact(id: &str, source: &str, value: &str) -> EvidenceFact {
    EvidenceFact {
        evidence_id: id.into(),
        source_alias: source.into(),
        metric_code: "m1".into(),
        date: "2026-01-01".into(),
        value: value.into(),
        unit: "u1".into(),
    }
}
fn pair(id: &str, from: &str, to: &str) -> EvidenceComparison {
    EvidenceComparison {
        comparison_id: id.into(),
        from_evidence_id: from.into(),
        to_evidence_id: to.into(),
    }
}
fn body() -> Value {
    json!({"schema":"analysisObservationsV1","observations":[{"template":"reportedValue","evidenceId":"e1"}],"comparisons":[],"limitations":[],"clinicianQuestions":["measurementConditions"]})
}
fn check_value<'a>(
    v: &Value,
    s: &EvidenceScope,
    f: &'a [EvidenceFact],
    c: &'a [EvidenceComparison],
) -> Result<ValidatedAnalysis<'a>, EvidenceRejected> {
    check(&serde_json::to_vec(v).unwrap(), s, f, c)
}
#[test]
fn valid_output_borrows_native_value_does_not_echo_provider_text_or_drop_safety_labels() {
    let f = [fact("e1", "s1", "0.00")];
    let r = check_value(&body(), &EvidenceScope::SingleReport, &f, &[])
        .ok()
        .expect("selected native fact");
    assert!(std::ptr::eq(r.observations[0], &f[0]));
    assert_eq!(r.observations[0].value, "0.00");
    assert_eq!(
        r.limitations,
        [Limitation::SelectedRecordsOnly, Limitation::NotDiagnostic]
    );
    assert_eq!(
        r.clinician_questions,
        [ClinicianQuestion::MeasurementConditions]
    );
    assert!(r.comparisons.is_empty());
}
#[test]
fn only_native_comparable_pair_and_both_cited_endpoints_in_comparison_scope() {
    let mut f = [fact("e1", "s1", "0.00"), fact("e2", "s2", "3.0")];
    let pairs = [pair("c1", "e1", "e2")];
    let mut v = body();
    v["comparisons"] = json!([{"template":"sideBySide","comparisonId":"c1"}]);
    assert!(check_value(&v, &EvidenceScope::CompareReports, &f, &pairs).is_err()); // missing observation for endpoint
    v["observations"]
        .as_array_mut()
        .unwrap()
        .push(json!({"template":"reportedValue","evidenceId":"e2"}));
    let r = check_value(&v, &EvidenceScope::CompareReports, &f, &pairs).unwrap();
    assert!(std::ptr::eq(r.comparisons[0], &pairs[0]));
    assert!(check_value(&v, &EvidenceScope::SingleReport, &f, &pairs).is_err());
    assert!(check_value(&v, &EvidenceScope::CompareReports, &f, &[]).is_err()); // two raw readings do not create eligibility
    for invalid in [
        pair("c1", "e1", "e1"),
        pair("c1", "e1", "e3"),
        pair("otherJob", "e1", "e2"),
    ] {
        assert!(check_value(&v, &EvidenceScope::CompareReports, &f, &[invalid]).is_err());
    }
    f[1].unit = "u2".into();
    assert!(check_value(&v, &EvidenceScope::CompareReports, &f, &pairs).is_err());
    f[1].unit = "u1".into();
    f[1].metric_code = "m2".into();
    assert!(check_value(&v, &EvidenceScope::CompareReports, &f, &pairs).is_err());
    f[1].metric_code = "m1".into();
    f[1].source_alias = "s1".into();
    assert!(check_value(&v, &EvidenceScope::CompareReports, &f, &pairs).is_err());
}
#[test]
fn rejects_entire_reply_instead_of_partial_observation_or_model_instruction() {
    let f = [fact("e1", "s1", "0")];
    for obs in [
        json!({"template":"reportedValue","evidenceId":"other-job"}),
        json!({"template":"reportedValue","evidenceId":"e1","value":999,"unit":"abc"}),
        json!({"template":"reportedValue","evidenceId":"e1","summary":"# text"}),
        json!({"template":"reportedValue","evidenceId":"e1","tool_calls":[]}),
        json!({"template":"take medication","evidenceId":"e1"}),
        json!({"template":{"reportedValue":null},"evidenceId":"e1"}),
        json!(["reportedValue", "e1"]),
        json!(null),
    ] {
        let mut v = body();
        v["observations"].as_array_mut().unwrap().push(obs);
        assert!(check_value(&v, &EvidenceScope::SingleReport, &f, &[]).is_err());
    }
    for (field, value) in [
        ("diagnosis", json!("clinical text")),
        ("tool_calls", json!([])),
        ("score", json!(50)),
        ("schema", json!(2)),
        ("limitations", json!(["## untrusted"])),
        ("clinicianQuestions", json!(["change medication"])),
        ("observations", json!([])),
    ] {
        let mut v = body();
        v[field] = value;
        assert!(check_value(&v, &EvidenceScope::SingleReport, &f, &[]).is_err());
    }
}
#[test]
fn rejects_duplicate_keys_at_every_level_and_trailing_or_positional_json() {
    let f = [fact("e1", "s1", "0")];
    let raw = serde_json::to_string(&body()).unwrap();
    for candidate in [
        raw.replace("\"schema\":", "\"schema\":\"forged\",\"schema\":"),
        raw.replace("\"template\":", "\"template\":\"fake\",\"template\":"),
        raw.replace("\"evidenceId\":", "\"evidenceId\":\"e1\",\"evidenceId\":"),
        format!("{raw} true"),
        format!("\u{feff}{raw}"),
        r#"["analysisObservationsV1",[{"template":"reportedValue","evidenceId":"e1"}],[],[],[]]"#
            .into(),
    ] {
        assert!(check(candidate.as_bytes(), &EvidenceScope::SingleReport, &f, &[]).is_err());
    }
    assert!(check(&[0xff], &EvidenceScope::SingleReport, &f, &[]).is_err());
    for field in [
        "schema",
        "observations",
        "comparisons",
        "limitations",
        "clinicianQuestions",
    ] {
        let mut v = body();
        v[field] = Value::Null;
        assert!(check_value(&v, &EvidenceScope::SingleReport, &f, &[]).is_err());
        v.as_object_mut().unwrap().remove(field);
        assert!(check_value(&v, &EvidenceScope::SingleReport, &f, &[]).is_err());
    }
}
#[test]
fn rejects_repeated_ids_enums_unsupported_inference_and_oversize() {
    let f = [fact("e1", "s1", "0"), fact("e2", "s2", "2")];
    let pairs = [pair("c1", "e1", "e2")];
    let mut v = body();
    v["observations"]
        .as_array_mut()
        .unwrap()
        .push(json!({"template":"reportedValue","evidenceId":"e2"}));
    for (field, a) in [
        ("observations", v["observations"][0].clone()),
        ("clinicianQuestions", json!("measurementConditions")),
    ] {
        let mut cp = v.clone();
        cp[field].as_array_mut().unwrap().push(a);
        assert!(check_value(&cp, &EvidenceScope::CompareReports, &f, &pairs).is_err());
    }
    v["limitations"] = json!(["notDiagnostic", "notDiagnostic"]);
    assert!(check_value(&v, &EvidenceScope::CompareReports, &f, &pairs).is_err());
    v["limitations"] = json!([]);
    for comparisons in [
        json!([{"template":"sideBySide","comparisonId":"c1"},{"template":"sideBySide","comparisonId":"c1"}]),
        json!([{"template":"increase","comparisonId":"c1"}]),
        json!([{"template":"sideBySide","comparisonId":"c1","delta":"2"}]),
        json!([["sideBySide", "c1"]]),
    ] {
        v["comparisons"] = comparisons;
        assert!(check_value(&v, &EvidenceScope::CompareReports, &f, &pairs).is_err());
    }
    let mut bytes = serde_json::to_vec(&body()).unwrap();
    bytes.resize(MAX_BODY_BYTES, b' ');
    assert!(check(&bytes, &EvidenceScope::SingleReport, &f, &[]).is_ok());
    bytes.push(b' ');
    assert!(check(&bytes, &EvidenceScope::SingleReport, &f, &[]).is_err());
}
#[test]
fn bounded_arrays_include_limit_and_reject_next_even_when_all_items_are_eligible() {
    let f: Vec<_> = (0..=MAX_OBSERVATIONS)
        .map(|i| fact(&format!("e{i}"), "s1", "0"))
        .collect();
    let mut v = body();
    v["observations"] = Value::Array(
        f.iter()
            .map(|e| json!({"template":"reportedValue","evidenceId":e.evidence_id}))
            .collect(),
    );
    assert!(check_value(&v, &EvidenceScope::SingleReport, &f, &[]).is_err());
    v["observations"].as_array_mut().unwrap().pop();
    assert_eq!(
        check_value(&v, &EvidenceScope::SingleReport, &f, &[])
            .unwrap()
            .observations
            .len(),
        MAX_OBSERVATIONS
    );
    let repeated = [fact("e1", "s1", "0"), fact("e1", "s2", "9")];
    assert!(check_value(&body(), &EvidenceScope::SingleReport, &repeated, &[]).is_err());
}

#[test]
fn canonical_public_boundary_binds_to_exact_job_and_never_echoes_bad_payloads() {
    use crate::p4_evidence::EvidenceSource;
    let make = |id: &str| FactBundleV1 {
        schema: 1,
        scope: EvidenceScope::SingleReport,
        sources: vec![EvidenceSource {
            source_alias: "s1".into(),
        }],
        facts: vec![fact(id, "s1", "0.00")],
        comparisons: vec![],
    };
    let legitimate = make("e1");
    let mut other = make("another-job");
    let bytes = serde_json::to_vec(&body()).unwrap();
    assert!(validate_output(&bytes, &legitimate).is_ok());
    assert_eq!(
        validate_output(&bytes, &other).err(),
        Some(crate::error_codes::AI_EVIDENCE_REJECTED)
    );
    other.schema = 2;
    assert_eq!(
        validate_output(&bytes, &other).err(),
        Some(crate::error_codes::AI_EVIDENCE_REJECTED)
    );
    assert_eq!(
        validate_output(b"SECRET bad raw response", &legitimate).err(),
        Some(crate::error_codes::AI_EVIDENCE_REJECTED)
    );
}
