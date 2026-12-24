//! Synthetic, nonstreaming response validators. No HTTP, credentials, provider text in
//! diagnostics, or medical-data path. The caller supplies the *frozen* protocol/model;
//! this is only the validate step of an E1c job, not an authority/cache or publish gate.
//! No SDK convenience output_text, server-provided tools, or message prose is trusted.
use crate::{error_codes as ec, network_policy::credentials::Protocol};
use serde::{
    de::{value::MapAccessDeserializer, IgnoredAny, MapAccess, Visitor},
    Deserialize, Deserializer,
};
use std::collections::HashSet;

// Much narrower than E1c's 1 MiB wire limit: a probe's reply is one short token.
const MAX_PROBE: usize = 64 * 1024;
const MAX_MODELS: usize = 512;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ProbeFailure {
    Authentication,
    Permission,
    EndpointMethod,
    ModelUnavailable,
    InvalidParameters,
    RateLimited,
    Quota,
    Service,
    /// Known HTTP rejection, but its cause was not established. Contains only 400..499.
    Rejected(u16),
    Incompatible,
    /// Gateway aliases may be legitimate, but cannot prove the exact selected model.
    ModelIdentityUnverified,
}
impl ProbeFailure {
    pub(crate) fn code(&self) -> &'static str {
        match self {
            Self::Authentication => ec::AI_AUTHENTICATION_FAILED,
            Self::Permission => ec::AI_PERMISSION_DENIED,
            Self::EndpointMethod => ec::AI_ENDPOINT_NOT_FOUND,
            Self::ModelUnavailable => ec::AI_MODEL_UNAVAILABLE,
            Self::InvalidParameters => ec::AI_INVALID_PARAMETERS,
            Self::RateLimited => ec::AI_RATE_LIMITED,
            Self::Quota => ec::AI_QUOTA_EXCEEDED,
            Self::Service => ec::AI_SERVICE_UNAVAILABLE,
            Self::Rejected(_) => ec::AI_REQUEST_REJECTED,
            Self::Incompatible | Self::ModelIdentityUnverified => ec::AI_INCOMPATIBLE_RESPONSE,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ListEvidence {
    SelectedOnPage,
    NotOnThisPage,
    Unsupported,
}

// Deserialize *one* JSON value and its relevant fields directly: serde rejects duplicate
// known fields (Value would silently take the last), trailing JSON, and malformed UTF-8.
// Borrowed tokens do not copy provider strings, unknown metadata isn't copied or returned.
// Serde's derived struct visitor also accepts positional arrays. API objects
// must have named keys; force map decoding even inside lists / error envelopes.
struct Object<T>(T);
impl<T> std::ops::Deref for Object<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct OnlyMap<T>(std::marker::PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for OnlyMap<T> {
            type Value = Object<T>;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("an API object")
            }
            fn visit_map<A: MapAccess<'de>>(self, m: A) -> Result<Self::Value, A::Error> {
                T::deserialize(MapAccessDeserializer::new(m)).map(Object)
            }
        }
        d.deserialize_map(OnlyMap(std::marker::PhantomData))
    }
}
fn parse<'a, T: Deserialize<'a>>(bytes: &'a [u8]) -> Result<T, ProbeFailure> {
    if bytes.len() > MAX_PROBE {
        return Err(ProbeFailure::Incompatible);
    }
    serde_json::from_slice::<Object<T>>(bytes)
        .map(|v| v.0)
        .map_err(|_| ProbeFailure::Incompatible)
}
fn model_id(s: &str) -> bool {
    (1..=128).contains(&s.len())
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_' | b':' | b'/'))
}

#[derive(Deserialize)]
struct Choice<'a> {
    index: u32,
    finish_reason: &'a str,
    #[serde(borrow)]
    message: Object<Message<'a>>,
}
#[derive(Deserialize)]
struct Message<'a> {
    role: &'a str,
    #[serde(borrow)]
    content: std::borrow::Cow<'a, str>,
    refusal: Option<IgnoredAny>,
    tool_calls: Option<IgnoredAny>,
    function_call: Option<IgnoredAny>,
    audio: Option<IgnoredAny>,
}
#[derive(Deserialize)]
struct Block<'a> {
    #[serde(rename = "type")]
    kind: &'a str,
    #[serde(borrow)]
    text: std::borrow::Cow<'a, str>,
}
#[derive(Deserialize)]
struct Output<'a> {
    #[serde(rename = "type")]
    kind: &'a str,
    role: &'a str,
    status: &'a str,
    #[serde(borrow)]
    content: [Object<Block<'a>>; 1],
}
#[derive(Deserialize)]
struct Answer<'a> {
    model: &'a str,
    object: Option<&'a str>,
    #[serde(rename = "type")]
    kind: Option<&'a str>,
    error: Option<IgnoredAny>,
    incomplete_details: Option<IgnoredAny>,
    #[serde(borrow)]
    choices: Option<[Object<Choice<'a>>; 1]>,
    status: Option<&'a str>,
    #[serde(borrow)]
    output: Option<[Object<Output<'a>>; 1]>,
    role: Option<&'a str>,
    stop_reason: Option<&'a str>,
    #[serde(borrow)]
    content: Option<[Object<Block<'a>>; 1]>,
}
/// A pass means only that this selected service returned a completed, same-model,
/// single assistant text with the exact synthetic token. Never run this on health data.
pub(crate) fn validate_inference(
    protocol: Protocol,
    expected_model: &str,
    status: u16,
    bytes: &[u8],
) -> Result<(), ProbeFailure> {
    if !model_id(expected_model) {
        return Err(ProbeFailure::Incompatible);
    }
    if status != 200 {
        return Err(classify(protocol, status, bytes));
    }
    if completed_text(protocol, expected_model, bytes)?.as_ref() != "TEST_OK" {
        return Err(ProbeFailure::Incompatible);
    }
    Ok(())
}
/// Complete provider envelope, never an SDK shortcut. The caller must validate the
/// inner protocol before delivery. Reject mixed envelopes, tool use and truncation.
pub(crate) fn completed_text<'a>(
    protocol: Protocol,
    expected_model: &str,
    bytes: &'a [u8],
) -> Result<std::borrow::Cow<'a, str>, ProbeFailure> {
    let a: Answer = parse(bytes)?;
    if a.error.is_some() || a.incomplete_details.is_some() {
        return Err(ProbeFailure::Incompatible);
    }
    let text = match protocol {
        Protocol::ChatCompletions
            if a.object == Some("chat.completion")
                && a.kind.is_none()
                && a.output.is_none()
                && a.content.is_none()
                && a.status.is_none()
                && a.stop_reason.is_none()
                && a.role.is_none() =>
        {
            let [Object(c)] = a.choices.ok_or(ProbeFailure::Incompatible)?;
            let m = c.message.0;
            if c.index != 0
                || c.finish_reason != "stop"
                || m.role != "assistant"
                || m.refusal.is_some()
                || m.tool_calls.is_some()
                || m.function_call.is_some()
                || m.audio.is_some()
            {
                return Err(ProbeFailure::Incompatible);
            }
            m.content
        }
        Protocol::Responses
            if a.object == Some("response")
                && a.kind.is_none()
                && a.choices.is_none()
                && a.content.is_none()
                && a.role.is_none()
                && a.stop_reason.is_none()
                && a.status == Some("completed") =>
        {
            let [Object(m)] = a.output.ok_or(ProbeFailure::Incompatible)?;
            let [Object(b)] = m.content;
            if m.kind != "message"
                || m.role != "assistant"
                || m.status != "completed"
                || b.kind != "output_text"
            {
                return Err(ProbeFailure::Incompatible);
            }
            b.text
        }
        Protocol::Messages
            if a.kind == Some("message")
                && a.object.is_none()
                && a.choices.is_none()
                && a.output.is_none()
                && a.status.is_none()
                && a.role == Some("assistant")
                && a.stop_reason == Some("end_turn") =>
        {
            let [Object(b)] = a.content.ok_or(ProbeFailure::Incompatible)?;
            if b.kind != "text" {
                return Err(ProbeFailure::Incompatible);
            }
            b.text
        }
        _ => return Err(ProbeFailure::Incompatible),
    };
    if a.model != expected_model {
        return Err(ProbeFailure::ModelIdentityUnverified);
    }
    Ok(text)
}

#[derive(Deserialize)]
struct Model<'a> {
    id: &'a str,
    object: Option<&'a str>,
    #[serde(rename = "type")]
    kind: Option<&'a str>,
}
#[derive(Deserialize)]
struct List<'a> {
    object: Option<&'a str>,
    error: Option<IgnoredAny>,
    has_more: Option<bool>,
    #[serde(borrow)]
    data: Vec<Object<Model<'a>>>,
}
/// A listing pass never implies permission for inference, nor complete pagination.
/// 404 is ambiguous; only an actual "method not allowed"/"not implemented" response
/// means discovery is unsupported *at this route*. An inference POST is never sent here.
pub(crate) fn validate_model_page(
    protocol: Protocol,
    selected: &str,
    status: u16,
    bytes: &[u8],
) -> Result<ListEvidence, ProbeFailure> {
    if !model_id(selected) {
        return Err(ProbeFailure::Incompatible);
    }
    if matches!(status, 405 | 501) {
        return Ok(ListEvidence::Unsupported);
    }
    if status != 200 {
        return Err(classify(protocol, status, bytes));
    }
    let page: List = parse(bytes)?;
    let messages = protocol == Protocol::Messages;
    if page.data.len() > MAX_MODELS
        || page.error.is_some()
        || (messages && (page.object.is_some() || page.has_more.is_none()))
        || (!messages && page.object != Some("list"))
    {
        return Err(ProbeFailure::Incompatible);
    }
    let mut seen = HashSet::new();
    for m in page.data {
        if !model_id(m.id)
            || !seen.insert(m.id)
            || (messages && (m.kind != Some("model") || m.object.is_some()))
            || (!messages && (m.object != Some("model") || m.kind.is_some()))
        {
            return Err(ProbeFailure::Incompatible);
        }
    }
    Ok(if seen.contains(selected) {
        ListEvidence::SelectedOnPage
    } else {
        ListEvidence::NotOnThisPage
    })
}

#[derive(Deserialize)]
struct ErrorEnvelope<'a> {
    #[serde(rename = "type")]
    kind: Option<&'a str>,
    #[serde(borrow)]
    error: Object<ErrorTag<'a>>,
    choices: Option<IgnoredAny>,
    content: Option<IgnoredAny>,
    output: Option<IgnoredAny>,
    data: Option<IgnoredAny>,
}
#[derive(Deserialize)]
struct ErrorTag<'a> {
    code: Option<&'a str>,
    #[serde(rename = "type")]
    kind: Option<&'a str>,
    #[serde(borrow)]
    details: Option<Object<ErrorDetails<'a>>>,
}
#[derive(Deserialize)]
struct ErrorDetails<'a> {
    error_code: Option<&'a str>,
}

/// Classify a complete HTTP rejection without retaining or returning provider prose.
/// The raw response is only inspected for bounded, structured error tags.
pub(crate) fn classify_http_error(protocol: Protocol, status: u16, raw: &[u8]) -> &'static str {
    classify(protocol, status, raw).code()
}

fn classify(protocol: Protocol, status: u16, bytes: &[u8]) -> ProbeFailure {
    use ProbeFailure as F;
    match status {
        401 => return F::Authentication,
        403 => return F::Permission,
        405 => return F::EndpointMethod,
        500..=599 => return F::Service,
        400 | 404 | 429 => (),
        400..=499 => return F::Rejected(status),
        _ => return F::Incompatible,
    }
    let Ok(e) = parse::<ErrorEnvelope>(bytes) else {
        return F::Rejected(status);
    };
    if e.content.is_some() || e.choices.is_some() || e.output.is_some() || e.data.is_some() {
        return F::Rejected(status);
    }
    if protocol == Protocol::Messages {
        // Messages rate_limit_error is also used for a spend cap. Never infer quota
        // or rate from an unqualified 429 or from a free-text error message.
        return if e.kind == Some("error")
            && status == 429
            && e.error.kind == Some("rate_limit_error")
            && e.error.details.as_ref().and_then(|d| d.error_code)
                == Some("enforced_spend_limit_reached")
        {
            F::Quota
        } else {
            F::Rejected(status)
        };
    }
    if e.kind.is_some_and(|k| k != "error") {
        return F::Rejected(status);
    }
    match (status, e.error.code) {
        (404, Some("model_not_found")) => F::ModelUnavailable,
        (
            400,
            Some(
                "invalid_parameter"
                | "unsupported_parameter"
                | "unsupported_value"
                | "invalid_type"
                | "missing_required_parameter",
            ),
        ) => F::InvalidParameters,
        (429, Some("rate_limit_exceeded" | "slow_down")) => F::RateLimited,
        (
            429,
            Some(
                "insufficient_quota"
                | "credit_balance_exhausted"
                | "api_key_spend_limit_exceeded"
                | "organization_usage_limit_exceeded"
                | "organization_spend_limit_exceeded"
                | "project_spend_limit_exceeded",
            ),
        ) => F::Quota,
        _ => F::Rejected(status),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};
    use Protocol::{ChatCompletions as Chat, Messages, Responses};
    const MODEL: &str = "synthetic-v1";
    fn body(p: Protocol) -> Value {
        match p {
            Chat => {
                json!({"object":"chat.completion","model":MODEL,"choices":[{"index":0,"finish_reason":"stop","message":{"role":"assistant","content":"TEST_OK"}}]})
            }
            Messages => {
                json!({"type":"message","role":"assistant","model":MODEL,"stop_reason":"end_turn","content":[{"type":"text","text":"TEST_OK"}]})
            }
            Responses => {
                json!({"object":"response","model":MODEL,"status":"completed","error":null,"incomplete_details":null,"output":[{"type":"message","status":"completed","role":"assistant","content":[{"type":"output_text","text":"TEST_OK"}]}]})
            }
        }
    }
    fn go(p: Protocol, b: Value) -> Result<(), ProbeFailure> {
        validate_inference(p, MODEL, 200, &serde_json::to_vec(&b).unwrap())
    }
    #[test]
    fn protocol_and_selected_model_must_agree() {
        for p in [Chat, Messages, Responses] {
            assert_eq!(go(p, body(p)), Ok(()));
            for q in [Chat, Messages, Responses] {
                if p != q {
                    assert!(go(p, body(q)).is_err());
                }
            }
            let mut b = body(p);
            b["model"] = json!("synthetic-unconfirmed-alias");
            assert_eq!(go(p, b), Err(ProbeFailure::ModelIdentityUnverified));
            let mut b = body(p);
            b.as_object_mut().unwrap().remove("model");
            assert!(go(p, b).is_err());
            let mut b = body(p);
            b["error"] = json!({"message":"synthetic secret"});
            assert!(go(p, b).is_err());
        }
    }
    #[test]
    fn chat_rejects_truncated_refused_tool_and_ambiguous_choices() {
        for finish in ["length", "tool_calls", "content_filter", ""] {
            let mut v = body(Chat);
            v["choices"][0]["finish_reason"] = json!(finish);
            assert!(go(Chat, v).is_err());
        }
        for (key, x) in [
            ("content", json!(" TEST_OK")),
            ("role", json!("user")),
            ("refusal", json!("declined")),
            ("tool_calls", json!([{}])),
            ("function_call", json!({})),
            ("audio", json!({})),
        ] {
            let mut v = body(Chat);
            v["choices"][0]["message"][key] = x;
            assert!(go(Chat, v).is_err());
        }
        let mut v = body(Chat);
        let c = v["choices"][0].clone();
        v["choices"].as_array_mut().unwrap().push(c);
        assert!(go(Chat, v).is_err());
        let mut v = body(Chat);
        v["choices"][0]["index"] = json!(1);
        assert!(go(Chat, v).is_err());
    }
    #[test]
    fn responses_require_completed_envelope_and_single_text_output() {
        for (key, x) in [
            ("status", json!("in_progress")),
            ("incomplete_details", json!({"reason":"max_output_tokens"})),
            ("output", json!([])),
        ] {
            let mut v = body(Responses);
            v[key] = x;
            assert!(go(Responses, v).is_err());
        }
        for (key, x) in [
            ("status", json!("incomplete")),
            ("type", json!("reasoning")),
            ("role", json!("user")),
        ] {
            let mut v = body(Responses);
            v["output"][0][key] = x;
            assert!(go(Responses, v).is_err());
        }
        for block in [
            json!({"type":"refusal","text":"TEST_OK"}),
            json!({"type":"output_text","text":"TEST_OK\n"}),
        ] {
            let mut v = body(Responses);
            v["output"][0]["content"][0] = block;
            assert!(go(Responses, v).is_err());
        }
        let mut v = body(Responses);
        v["output"]
            .as_array_mut()
            .unwrap()
            .push(json!({"type":"function_call"}));
        assert!(go(Responses, v).is_err());
    }
    #[test]
    fn messages_require_end_turn_and_no_other_blocks() {
        for reason in ["max_tokens", "tool_use", "refusal", "pause_turn"] {
            let mut v = body(Messages);
            v["stop_reason"] = json!(reason);
            assert!(go(Messages, v).is_err());
        }
        let mut v = body(Messages);
        v["content"]
            .as_array_mut()
            .unwrap()
            .push(json!({"type":"thinking","thinking":"test only"}));
        assert!(go(Messages, v).is_err());
        let mut v = body(Messages);
        v["content"][0]["type"] = json!("tool_use");
        assert!(go(Messages, v).is_err());
    }
    #[test]
    fn bad_shapes_stream_trailing_duplicate_and_size_are_rejected() {
        let good = body(Chat).to_string();
        for bad in [
            format!("data: {good}\n\n"),
            format!("{good} {{}}"),
            good.replace("\"role\":", "\"role\":\"user\",\"role\":"),
            good.replace("\"model\":", "\"model\":null,\"model\":"),
            format!("{}{}", " ".repeat(65_536), good),
        ] {
            assert_eq!(
                validate_inference(Chat, MODEL, 200, bad.as_bytes()),
                Err(ProbeFailure::Incompatible)
            );
        }
        for s in [101, 201, 204, 302] {
            assert!(validate_inference(Chat, MODEL, s, good.as_bytes()).is_err());
        }
    }
    fn failed(p: Protocol, status: u16, err: Value) -> ProbeFailure {
        validate_inference(p, MODEL, status, &serde_json::to_vec(&err).unwrap()).unwrap_err()
    }
    #[test]
    fn coarse_http_status_does_not_echo_or_guess() {
        let noisy =
            json!({"message":"synthetic-customer-id secret-value quota billing model_not_found"});
        for (status, want) in [
            (400, ProbeFailure::Rejected(400)),
            (401, ProbeFailure::Authentication),
            (403, ProbeFailure::Permission),
            (404, ProbeFailure::Rejected(404)),
            (418, ProbeFailure::Rejected(418)),
            (429, ProbeFailure::Rejected(429)),
            (503, ProbeFailure::Service),
        ] {
            assert_eq!(failed(Chat, status, noisy.clone()), want);
            assert!(!format!("{want:?} {}", want.code()).contains("synthetic"));
        }
    }
    #[test]
    fn errors_only_accept_matching_structured_machine_evidence() {
        for (s, k, w) in [
            (404, "model_not_found", ProbeFailure::ModelUnavailable),
            (429, "rate_limit_exceeded", ProbeFailure::RateLimited),
            (429, "insufficient_quota", ProbeFailure::Quota),
            (429, "credit_balance_exhausted", ProbeFailure::Quota),
            (
                400,
                "unsupported_parameter",
                ProbeFailure::InvalidParameters,
            ),
        ] {
            assert_eq!(
                failed(Chat, s, json!({"error":{"code":k,"message":"ignore me"}})),
                w
            );
            assert_eq!(
                failed(Messages, s, json!({"error":{"code":k}})),
                ProbeFailure::Rejected(s)
            );
        }
        assert_eq!(
            failed(Chat, 400, json!({"error":{"code":"model_not_found"}})),
            ProbeFailure::Rejected(400)
        );
        assert_eq!(
            failed(
                Chat,
                429,
                json!({"error":{"code":"NEW_CODE","message":"insufficient_quota"}})
            ),
            ProbeFailure::Rejected(429)
        );
        assert_eq!(
            failed(
                Chat,
                404,
                json!({"error":{"type":"invalid_request_error","message":"no such endpoint"}})
            ),
            ProbeFailure::Rejected(404)
        );
        assert_eq!(failed(Chat, 405, json!({})), ProbeFailure::EndpointMethod);
        assert_eq!(
            failed(
                Messages,
                429,
                json!({"type":"error","error":{"type":"rate_limit_error","details":{"error_code":"enforced_spend_limit_reached"}}})
            ),
            ProbeFailure::Quota
        );
        assert_eq!(
            failed(
                Messages,
                429,
                json!({"type":"error","error":{"type":"rate_limit_error"}})
            ),
            ProbeFailure::Rejected(429)
        );
    }
    #[test]
    fn ambiguous_error_body_cannot_upgrade_diagnosis() {
        let raw = br#"{"error":{"code":"insufficient_quota","code":"rate_limit_exceeded"}}"#;
        assert_eq!(
            validate_inference(Chat, MODEL, 429, raw),
            Err(ProbeFailure::Rejected(429))
        );
    }
    #[test]
    fn discovery_membership_is_not_inference_or_global_absence() {
        for p in [Chat, Responses, Messages] {
            let page = if p == Messages {
                json!({"data":[{"id":MODEL,"type":"model"}],"has_more":true})
            } else {
                json!({"object":"list","data":[{"id":MODEL,"object":"model"}]})
            };
            let raw = serde_json::to_vec(&page).unwrap();
            assert_eq!(
                validate_model_page(p, MODEL, 200, &raw),
                Ok(ListEvidence::SelectedOnPage)
            );
            assert_eq!(
                validate_model_page(p, "other", 200, &raw),
                Ok(ListEvidence::NotOnThisPage)
            );
            assert_eq!(
                validate_model_page(p, MODEL, 405, b""),
                Ok(ListEvidence::Unsupported)
            );
            assert_eq!(
                validate_model_page(p, MODEL, 501, b""),
                Ok(ListEvidence::Unsupported)
            );
            assert_eq!(
                validate_model_page(p, MODEL, 404, b""),
                Err(ProbeFailure::Rejected(404))
            );
            assert!(
                validate_model_page(p, MODEL, 200, &serde_json::to_vec(&body(p)).unwrap()).is_err()
            );
        }
    }
    #[test]
    fn structured_fields_require_json_objects_not_positional_arrays() {
        let mut c = body(Chat);
        c["choices"][0]["message"] = json!(["assistant", "TEST_OK", null, null, null, null]);
        assert_eq!(go(Chat, c), Err(ProbeFailure::Incompatible));
        let mut m = body(Messages);
        m["content"][0] = json!(["text", "TEST_OK"]);
        assert!(go(Messages, m).is_err());
        let raw =
            serde_json::to_vec(&json!({"object":"list","data":[[MODEL,"model",null]]})).unwrap();
        assert!(validate_model_page(Chat, MODEL, 200, &raw).is_err());
        assert_eq!(
            failed(Chat, 429, json!({"error":["insufficient_quota",null,null]})),
            ProbeFailure::Rejected(429)
        );
    }
    #[test]
    fn discovery_rejects_ambiguous_controls_and_overflow() {
        for bad in [
            json!({"object":"list","data":[{"object":"model","id":"a\nb"}]}),
            json!({"object":"list","data":[{"object":"model","id":"a"},{"object":"model","id":"a"}]}),
            json!({"object":"list","data":[{"id":MODEL,"object":"file"}]}),
            json!({"object":"list","data":[],"error":{}}),
        ] {
            assert_eq!(
                validate_model_page(Chat, MODEL, 200, &serde_json::to_vec(&bad).unwrap()),
                Err(ProbeFailure::Incompatible)
            );
        }
        let v = json!({"object":"list","data":(0..513).map(|i|json!({"object":"model","id":i.to_string()})).collect::<Vec<_>>()});
        assert!(validate_model_page(Chat, MODEL, 200, &serde_json::to_vec(&v).unwrap()).is_err());
    }
}
