use super::super::*;
use crate::network_policy::wire::{self, HeaderAuth};
use crate::p4_ai_registry::{
    configure_target, AuthKind, EndpointInput, ServiceTarget, CATALOG_VERSION,
};
use crate::p4_evidence::{EvidenceFact, EvidenceScope, EvidenceSource, FactBundleV1};
use serde_json::json;
fn target(p: ProbeProtocol) -> ServiceTarget {
    let (preset, auth) = if p == ProbeProtocol::Messages {
        ("anthropic", AuthKind::AnthropicKey)
    } else {
        ("openai", AuthKind::Bearer)
    };
    configure_target(CATALOG_VERSION, preset, p, auth, EndpointInput::Preset).unwrap()
}
fn bundle() -> FactBundleV1 {
    let s = "a".repeat(32);
    FactBundleV1 {
        schema: 1,
        scope: EvidenceScope::SingleReport,
        sources: vec![EvidenceSource {
            source_alias: s.clone(),
        }],
        facts: vec![EvidenceFact {
            evidence_id: "b".repeat(32),
            source_alias: s,
            metric_code: "ldl-c".into(),
            date: "2026-01-01".into(),
            value: "2.3".into(),
            unit: "mmol/L".into(),
        }],
        comparisons: vec![],
    }
}
#[test]
fn frozen_provider_envelope_and_separate_probe() {
    for p in [
        ProbeProtocol::ChatCompletions,
        ProbeProtocol::Responses,
        ProbeProtocol::Messages,
    ] {
        let t = target(p);
        let b = bundle();
        let req = FrozenRequest::service_analysis(&t, "model", &b).unwrap();
        assert!(req.analysis_for(&t, "model"));
        assert_eq!(req.purpose().id(), "ai.analysis");
        assert!(wire::write_request(&mut vec![], &req).is_err());
        assert!(HeaderAuth::no_key(&req).is_err());
        assert!(req.probe_stage().is_none());
        let q: serde_json::Value = serde_json::from_slice(req.body()).unwrap();
        let contents = match p {
            ProbeProtocol::ChatCompletions => &q["messages"][1]["content"],
            ProbeProtocol::Responses => &q["input"],
            ProbeProtocol::Messages => &q["messages"][0]["content"],
        };
        assert_eq!(
            contents.as_str().unwrap(),
            serde_json::to_string(&b).unwrap()
        );
        assert_eq!(q["stream"], false);
        assert!(q.get("tools").is_none());
        assert_ne!(
            req.digest(),
            FrozenRequest::service_probe(&t, ProbeStage::SyntheticInference, "model")
                .unwrap()
                .digest()
        );
        let inner=json!({"schema":"analysisObservationsV1","observations":[{"template":"reportedValue","evidenceId":"b".repeat(32)}],"comparisons":[],"limitations":[],"clinicianQuestions":[]}).to_string();
        let good = match p {
            ProbeProtocol::ChatCompletions => {
                json!({"object":"chat.completion","model":"model","choices":[{"index":0,"finish_reason":"stop","message":{"role":"assistant","content":inner}}]})
            }
            ProbeProtocol::Responses => {
                json!({"object":"response","status":"completed","model":"model","output":[{"type":"message","role":"assistant","status":"completed","content":[{"type":"output_text","text":inner}]}]})
            }
            ProbeProtocol::Messages => {
                json!({"type":"message","role":"assistant","stop_reason":"end_turn","model":"model","content":[{"type":"text","text":inner}]})
            }
        };
        let raw = good.to_string();
        assert_eq!(
            req.validate_analysis_response(raw.as_bytes(), &b)
                .unwrap()
                .observations
                .len(),
            1
        );
        let mut changed = b.clone();
        changed.facts[0].value = "999".into();
        assert!(req
            .validate_analysis_response(raw.as_bytes(), &changed)
            .is_err());
        for bad in [
            raw.replace("reportedValue", "diagnosis"),
            raw.replace("\"model\":\"model\"", "\"model\":\"different\""),
            raw.replace("\"model\":", "\"model\":\"model\",\"model\":"),
            raw.replace("\"stop\"", "\"length\"")
                .replace("\"end_turn\"", "\"max_tokens\"")
                .replace("\"completed\"", "\"incomplete\""),
        ] {
            assert!(req.validate_analysis_response(bad.as_bytes(), &b).is_err());
        }
    }
}

fn local(auth: AuthKind) -> ServiceTarget {
    configure_target(
        1,
        "custom",
        ProbeProtocol::ChatCompletions,
        auth,
        EndpointInput::Custom {
            origin: "http://127.0.0.1:7153",
            prefix: "/v2",
            class: NetworkClass::LoopbackHttp,
        },
    )
    .unwrap()
}
#[test]
fn analysis_authorization_is_instance_bound_one_shot_even_without_key() {
    use crate::network_policy::grants::{test_request_for, Authority};
    let t = local(AuthKind::NoKey);
    let req = FrozenRequest::service_analysis(&t, "test", &bundle()).unwrap();
    let copy = FrozenRequest::service_analysis(&t, "test", &bundle()).unwrap();
    let (_, tmp) = test_request_for(Purpose::AiAnalysis, 1);
    let mut bind = tmp.binding;
    bind.target = Target::Service(t.origin().into());
    let stamp = req.stamp(&bind, 1, tmp.expires_at).unwrap();
    let auth = HeaderAuth::analysis_no_key(&req, &stamp, &t).unwrap();
    assert!(HeaderAuth::no_key(&req).is_err());
    assert!(HeaderAuth::analysis_no_key(&req, &stamp, &local(AuthKind::Bearer)).is_err());
    let mut w = vec![];
    assert!(wire::write_authorized_request(&mut w, &copy, &auth).is_err());
    assert!(w.is_empty());
    wire::write_authorized_request(&mut w, &req, &auth).unwrap();
    assert!(w.ends_with(req.body()));
    let size = w.len();
    assert!(wire::write_authorized_request(&mut w, &req, &auth).is_err());
    assert_eq!(w.len(), size);
    for edit in 0..4 {
        let mut invalid = stamp.clone();
        match edit {
            0 => invalid.request_digest = [1; 32],
            1 => invalid.payload = Payload::SyntheticProbe,
            2 => invalid.binding.actor = Authority::Device,
            _ => invalid.expires_at = Instant::now(),
        };
        assert!(HeaderAuth::analysis_no_key(&req, &invalid, &t).is_err());
    }
}
#[test]
fn no_unknown_public_recipient_no_arbitrary_strings_no_previous_context() {
    let p = ProbeProtocol::ChatCompletions;
    let t = target(p);
    for blocked in [
        configure_target(
            1,
            "custom",
            p,
            AuthKind::Bearer,
            EndpointInput::Custom {
                origin: "https://example.org",
                prefix: "/v1",
                class: NetworkClass::PublicHttps,
            },
        )
        .unwrap(),
        configure_target(1, "openrouter", p, AuthKind::Bearer, EndpointInput::Preset).unwrap(),
    ] {
        assert!(FrozenRequest::service_analysis(&blocked, "test", &bundle()).is_err());
    }
    for edit in 0..9 {
        let mut b = bundle();
        match edit {
            0 => b.schema = 9,
            1 => b.facts.clear(),
            2 => b.facts[0].metric_code = "consult me".into(),
            3 => b.facts[0].value = "arbitrary".into(),
            4 => b.facts[0].unit = "patient address".into(),
            5 => b.facts[0].date = "yesterday".into(),
            6 => b.facts[0].evidence_id = "record #1".into(),
            7 => b.facts[0].source_alias = "c".repeat(32),
            _ => b.scope = EvidenceScope::CompareReports,
        };
        assert!(FrozenRequest::service_analysis(&t, "test", &b).is_err());
    }
    let b = bundle();
    let req = FrozenRequest::service_analysis(&t, "test", &b).unwrap();
    let v: serde_json::Value = serde_json::from_slice(req.body()).unwrap();
    assert_eq!(v["store"], false);
    for k in [
        "previous_response_id",
        "tools",
        "metadata",
        "conversation",
        "user",
        "service_id",
    ] {
        assert!(v.get(k).is_none());
    }
    assert_eq!(v["stream"], false);
    let deep = configure_target(1, "deepseek", p, AuthKind::Bearer, EndpointInput::Preset).unwrap();
    let c = FrozenRequest::service_analysis(&deep, "test", &b).unwrap();
    let v: serde_json::Value = serde_json::from_slice(c.body()).unwrap();
    assert!(v.get("store").is_none());
    assert!(v.get("max_completion_tokens").is_none());
    assert_eq!(v["max_tokens"], 2048);
}
