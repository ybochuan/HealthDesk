use super::*;
use crate::network_policy::endpoint::{NetworkClass, ProbeProtocol, ProbeStage};
use crate::p4_ai_registry::{
    configure_target, AuthKind, EndpointInput, ServiceTarget, CATALOG_VERSION,
};

fn target(origin: &str, prefix: &str, protocol: ProbeProtocol, auth: AuthKind) -> ServiceTarget {
    configure_target(
        CATALOG_VERSION,
        "custom",
        protocol,
        auth,
        EndpointInput::Custom {
            origin,
            prefix,
            class: NetworkClass::LoopbackHttp,
        },
    )
    .unwrap()
}
#[test]
fn exact_stages_and_models_cannot_share_approvals() {
    use ProbeStage::*;
    let t = target(
        "http://127.0.0.1:9876",
        "/v1",
        ProbeProtocol::Responses,
        AuthKind::NoKey,
    );
    let mut ids = std::collections::HashSet::new();
    for stage in [Reachability, ListModels, SyntheticInference] {
        for model in ["m", "other-model"] {
            let req = FrozenRequest::service_probe(&t, stage, model).unwrap();
            assert!(ids.insert(req.digest()));
            assert!(req.probe_for(&t, model, stage));
            assert!(req.matches_service(&t));
            let mut out = Vec::new();
            assert!(write_request(&mut out, &req).is_err());
            assert!(out.is_empty());
            if stage == Reachability {
                assert!(HeaderAuth::no_key(&req).is_err());
            }
        }
    }
}

fn frozen(t: &ServiceTarget, stage: ProbeStage) -> FrozenRequest {
    FrozenRequest::service_probe(t, stage, "fixture-model").unwrap()
}
#[test]
fn credential_forms_and_identity_do_not_cross() {
    use AuthKind::*;
    use ProbeProtocol::*;
    use ProbeStage::*;
    let base = "http://127.0.0.1:8100";
    let t = target(base, "/v1", ChatCompletions, Bearer);
    let req = frozen(&t, SyntheticInference);
    let auth = HeaderAuth::synthetic(&req, b"fixture.demonstration-key").unwrap();
    let mut sink = Vec::new();
    for wrong in [
        frozen(&t, SyntheticInference),
        frozen(&t, ListModels),
        frozen(
            &target(base, "/alt", ChatCompletions, Bearer),
            SyntheticInference,
        ),
        frozen(
            &target("http://127.0.0.1:8101", "/v1", ChatCompletions, Bearer),
            SyntheticInference,
        ),
        frozen(&target(base, "/v1", Responses, Bearer), SyntheticInference),
        frozen(
            &target(base, "/v1", ChatCompletions, NoKey),
            SyntheticInference,
        ),
    ] {
        assert!(write_authorized_request(&mut sink, &wrong, &auth).is_err());
        assert!(sink.is_empty());
    }
    assert!(HeaderAuth::no_key(&req).is_err());
    write_authorized_request(&mut sink, &req, &auth).unwrap();
    let n = sink.len();
    assert!(n > 0);
    assert!(write_authorized_request(&mut sink, &req, &auth).is_err());
    assert_eq!(sink.len(), n);
}
#[test]
fn invalid_credentials_never_make_header() {
    use AuthKind::*;
    for (protocol, auth) in [
        (ProbeProtocol::ChatCompletions, Bearer),
        (ProbeProtocol::Messages, AnthropicKey),
    ] {
        let t = target("http://localhost:8301", "/v1", protocol, auth);
        let r = frozen(&t, ProbeStage::ListModels);
        for secret in [
            b"".as_slice(),
            b"x\r\nInjected:z",
            b"a b",
            b"a\tb",
            b"a\0b",
            &[255],
            &vec![b'a'; 2561],
        ] {
            assert!(HeaderAuth::synthetic(&r, secret).is_err());
        }
    }
    let t = target(
        "http://localhost:8301",
        "/v1",
        ProbeProtocol::Responses,
        Bearer,
    );
    let r = frozen(&t, ProbeStage::SyntheticInference);
    for secret in [b"==".as_slice(), b"a=b", b"a,b"] {
        assert!(HeaderAuth::synthetic(&r, secret).is_err());
    }
}
#[test]
fn synthetic_loopback_verifies_exact_wire_for_each_protocol_and_stage() {
    use std::{
        net::{Shutdown, TcpListener, TcpStream},
        thread,
        time::Duration,
    };
    use AuthKind::*;
    use ProbeProtocol::*;
    use ProbeStage::*;
    // Fixture server only, no customer service, credentials, patient records or DNS.
    for (protocol, auth) in [
        (ChatCompletions, Bearer),
        (Responses, NoKey),
        (Messages, AnthropicKey),
        (Messages, NoKey),
    ] {
        for stage in [ListModels, SyntheticInference] {
            let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
            let addr = listener.local_addr().unwrap();
            let server = thread::spawn(move || {
                let (mut s, _) = listener.accept().unwrap();
                s.set_read_timeout(Some(Duration::from_secs(4))).unwrap();
                let mut received = Vec::new();
                s.read_to_end(&mut received).unwrap();
                String::from_utf8(received).unwrap()
            });
            let t = target(&format!("http://{addr}"), "/tenant/v1", protocol, auth);
            let req = frozen(&t, stage);
            let seal = if auth == NoKey {
                HeaderAuth::no_key(&req).unwrap()
            } else {
                HeaderAuth::synthetic(&req, b"test.example-token").unwrap()
            };
            let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(4)).unwrap();
            write_authorized_request(&mut stream, &req, &seal).unwrap();
            stream.shutdown(Shutdown::Write).unwrap();
            let wire = server.join().unwrap();
            let (head, body) = wire.split_once("\r\n\r\n").unwrap();
            let lines: Vec<_> = head.split("\r\n").collect();
            let expected = if stage == ListModels {
                "GET /tenant/v1/models HTTP/1.1"
            } else {
                match protocol {
                    ChatCompletions => "POST /tenant/v1/chat/completions HTTP/1.1",
                    Responses => "POST /tenant/v1/responses HTTP/1.1",
                    Messages => "POST /tenant/v1/messages HTTP/1.1",
                }
            };
            assert_eq!(lines[0], expected);
            assert_eq!(lines[1], format!("Host: {addr}"));
            assert_eq!(
                lines
                    .iter()
                    .filter(|h| h.starts_with("Authorization: "))
                    .count(),
                usize::from(auth == Bearer)
            );
            assert_eq!(
                lines.contains(&"Authorization: Bearer test.example-token"),
                auth == Bearer
            );
            assert_eq!(
                lines.contains(&"x-api-key: test.example-token"),
                auth == AnthropicKey
            );
            assert_eq!(
                lines.contains(&"anthropic-version: 2023-06-01"),
                protocol == Messages
            );
            if stage == ListModels {
                assert!(body.is_empty());
                assert!(!head.contains("Content-Length:"));
            } else {
                let actual: serde_json::Value = serde_json::from_str(body).unwrap();
                let content = "Reply only TEST_OK.";
                let expected = match protocol {
                    Responses => {
                        serde_json::json!({"model":"fixture-model","input":content,"max_output_tokens":32})
                    }
                    _ => {
                        serde_json::json!({"model":"fixture-model","messages":[{"role":"user","content":content}],"max_tokens":8})
                    }
                };
                assert_eq!(actual, expected);
            }
        }
    }
}
#[test]
fn undocumented_list_is_not_assumed_from_protocol() {
    let t = configure_target(
        CATALOG_VERSION,
        "dashscope",
        ProbeProtocol::ChatCompletions,
        AuthKind::Bearer,
        EndpointInput::Workspace {
            region: crate::p4_ai_registry::Region::Beijing,
            workspace: "ws-example",
        },
    )
    .unwrap();
    assert!(!FrozenRequest::supports_model_list(&t));
    assert!(FrozenRequest::service_probe(&t, ProbeStage::ListModels, "fixture").is_err());
    assert!(FrozenRequest::service_probe(&t, ProbeStage::SyntheticInference, "fixture").is_ok());
}

#[test]
fn openai_chat_uses_current_bounded_token_parameter_without_retry() {
    let t = configure_target(
        CATALOG_VERSION,
        "openai",
        ProbeProtocol::ChatCompletions,
        AuthKind::Bearer,
        EndpointInput::Preset,
    )
    .unwrap();
    let req = frozen(&t, ProbeStage::SyntheticInference);
    let body: serde_json::Value = serde_json::from_slice(req.body()).unwrap();
    assert_eq!(body["max_completion_tokens"].as_u64(), Some(32));
    assert!(body.get("max_tokens").is_none());
}
