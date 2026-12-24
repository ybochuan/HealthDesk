//! Versioned native E3a candidate catalog. Resolving a profile is a pure, offline operation.
//! A documented protocol is not a verified model, SLA, price, authorization or proof of routing.
//! This module neither opens a connection nor reads a secret. It can freeze only E1c's fixed,
//! synthetic probe. No production IPC or health-analysis constructor is defined here.

use crate::network_policy::endpoint::{
    EndpointPolicy, FrozenRequest, NetworkClass, ProbeProtocol as Protocol,
};
use crate::{error_codes as ec, Result};

pub(crate) const CATALOG_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AuthKind {
    NoKey,
    Bearer,
    /// x-api-key and the native adapter's fixed anthropic-version, never free-form headers.
    AnthropicKey,
}

#[derive(Clone, Copy)]
pub(crate) enum AuthPolicy {
    Required(AuthKind),
    OptionalBearer,
    /// Custom protocol/credential combination must be selected explicitly.
    Explicit,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Route {
    NamedService,
    /// The aggregator may choose a third party. A synthetic probe does not approve that party.
    AggregatorNeedsUpstream,
    /// Local address is only the first hop, not a guarantee of local inference.
    LoopbackMayForward,
    UnknownUpstream,
}

enum Destination {
    Fixed(&'static str, &'static str, NetworkClass),
    DashScopeWorkspace,
    Custom,
}

pub(crate) struct Preset {
    pub(crate) id: &'static str,
    pub(crate) label: &'static str,
    pub(crate) docs: Option<&'static str>,
    pub(crate) protocols: &'static [Protocol],
    pub(crate) auth: AuthPolicy,
    pub(crate) route: Route,
    destination: Destination,
}

use AuthKind::{AnthropicKey, Bearer, NoKey};
use AuthPolicy::{Explicit, OptionalBearer, Required};
use Destination::Fixed;
use NetworkClass::{LoopbackHttp, PublicHttps};
use Protocol::{ChatCompletions, Messages, Responses};
use Route::{AggregatorNeedsUpstream, LoopbackMayForward, NamedService, UnknownUpstream};

const CHAT: &[Protocol] = &[ChatCompletions];

macro_rules! preset {
    ($id:literal, $label:literal, $docs:expr, $protocols:expr, $auth:expr, $route:expr, $dest:expr) => {
        Preset {
            id: $id,
            label: $label,
            docs: $docs,
            protocols: $protocols,
            auth: $auth,
            route: $route,
            destination: $dest,
        }
    };
}

// URL examples from the approved E0 catalog (2026-12-24); contract-parity test guards drift.
// Neither model discovery nor inference has an assumed success value, and no model ID is bundled.
pub(crate) static PRESETS: &[Preset] = &[
    preset!(
        "openai",
        "OpenAI",
        Some("https://platform.openai.com/docs/api-reference"),
        &[Responses, ChatCompletions],
        Required(Bearer),
        NamedService,
        Fixed("https://api.openai.com", "/v1", PublicHttps)
    ),
    preset!(
        "anthropic",
        "Anthropic",
        Some("https://platform.claude.com/docs/en/api/messages"),
        &[Messages],
        Required(AnthropicKey),
        NamedService,
        Fixed("https://api.anthropic.com", "/v1", PublicHttps)
    ),
    preset!(
        "gemini",
        "Gemini",
        Some("https://ai.google.dev/gemini-api/docs/openai"),
        CHAT,
        Required(Bearer),
        NamedService,
        Fixed(
            "https://generativelanguage.googleapis.com",
            "/v1beta/openai",
            PublicHttps
        )
    ),
    preset!(
        "deepseek",
        "DeepSeek",
        Some("https://api-docs.deepseek.com/"),
        CHAT,
        Required(Bearer),
        NamedService,
        Fixed("https://api.deepseek.com", "", PublicHttps)
    ),
    preset!(
        "dashscope",
        "Qwen / DashScope",
        Some("https://help.aliyun.com/zh/model-studio/base-url"),
        CHAT,
        Required(Bearer),
        NamedService,
        Destination::DashScopeWorkspace
    ),
    preset!(
        "kimi",
        "Kimi",
        Some("https://platform.moonshot.cn/docs/guide/start-using-kimi-api"),
        CHAT,
        Required(Bearer),
        NamedService,
        Fixed("https://api.moonshot.cn", "/v1", PublicHttps)
    ),
    preset!(
        "doubao",
        "Doubao",
        Some("https://docs.volcengine.com/docs/ark/compatible-with-openai-sdk?lang=zh"),
        CHAT,
        Required(Bearer),
        NamedService,
        Fixed("https://ark.cn-beijing.volces.com", "/api/v3", PublicHttps)
    ),
    preset!(
        "glm",
        "GLM",
        Some("https://docs.bigmodel.cn/cn/api/introduction"),
        CHAT,
        Required(Bearer),
        NamedService,
        Fixed("https://open.bigmodel.cn", "/api/paas/v4", PublicHttps)
    ),
    preset!(
        "siliconflow",
        "SiliconFlow",
        Some("https://docs.siliconflow.cn/docs/userguide/quickstart"),
        CHAT,
        Required(Bearer),
        NamedService,
        Fixed("https://api.siliconflow.cn", "/v1", PublicHttps)
    ),
    preset!(
        "openrouter",
        "OpenRouter",
        Some("https://openrouter.ai/docs/quickstart"),
        CHAT,
        Required(Bearer),
        AggregatorNeedsUpstream,
        Fixed("https://openrouter.ai", "/api/v1", PublicHttps)
    ),
    preset!(
        "ollama",
        "Ollama",
        Some("https://docs.ollama.com/api/openai-chat-completions"),
        CHAT,
        OptionalBearer,
        LoopbackMayForward,
        Fixed("http://127.0.0.1:11434", "/v1", LoopbackHttp)
    ),
    preset!(
        "lmstudio",
        "LM Studio",
        Some("https://lmstudio.ai/docs/developer/openai-compat"),
        CHAT,
        OptionalBearer,
        LoopbackMayForward,
        Fixed("http://127.0.0.1:1234", "/v1", LoopbackHttp)
    ),
    preset!(
        "custom",
        "Custom API",
        None,
        &[ChatCompletions, Responses, Messages],
        Explicit,
        UnknownUpstream,
        Destination::Custom
    ),
];

fn find(id: &str) -> Result<&'static Preset> {
    PRESETS
        .iter()
        .find(|preset| preset.id == id)
        .ok_or(ec::INPUT_INVALID)
}

/// Workspace domains documented separately from trial, shared, Coding Plan and Token Plan hosts.
/// This preset deliberately supports only the workspace-scoped pay-as-you-go form.
#[derive(Clone, Copy)]
pub(crate) enum Region {
    Beijing,
    Singapore,
    Tokyo,
    Frankfurt,
    Virginia,
    HongKong,
}
impl Region {
    fn slug(self) -> &'static str {
        match self {
            Self::Beijing => "cn-beijing",
            Self::Singapore => "ap-southeast-1",
            Self::Tokyo => "ap-northeast-1",
            Self::Frankfurt => "eu-central-1",
            Self::Virginia => "us-east-1",
            Self::HongKong => "cn-hongkong",
        }
    }
}

pub(crate) enum EndpointInput<'a> {
    Preset,
    Workspace {
        region: Region,
        workspace: &'a str,
    },
    /// Separate canonical origin and base-path fields; never a full request URL.
    Custom {
        origin: &'a str,
        prefix: &'a str,
        class: NetworkClass,
    },
}

pub(crate) struct ServiceTarget {
    version: u32,
    preset: &'static Preset,
    endpoint: EndpointPolicy,
    path_prefix: String,
    class: NetworkClass,
    protocol: Protocol,
    auth: AuthKind,
}

impl ServiceTarget {
    pub(crate) fn preset(&self) -> &'static Preset {
        self.preset
    }
    pub(crate) fn protocol(&self) -> Protocol {
        self.protocol
    }
    pub(crate) fn auth_kind(&self) -> AuthKind {
        self.auth
    }
    pub(crate) fn catalog_version(&self) -> u32 {
        self.version
    }
    pub(crate) fn endpoint_policy(&self) -> &EndpointPolicy {
        &self.endpoint
    }
    pub(crate) fn origin(&self) -> &str {
        self.endpoint.origin()
    }
    pub(crate) fn path_prefix(&self) -> &str {
        &self.path_prefix
    }
    pub(crate) fn network_class(&self) -> NetworkClass {
        self.class
    }

    /// A necessary (not sufficient) check for retaining authorization. Account, service identity,
    /// model selection, credential/endpoint revisions, session and consent are checked elsewhere.
    pub(crate) fn same_recipient(&self, other: &Self) -> bool {
        self.version == other.version
            && self.preset.id == other.preset.id
            && self.origin() == other.origin()
            && self.path_prefix == other.path_prefix
            && self.class == other.class
            && self.protocol == other.protocol
            && self.auth == other.auth
    }

    /// Profile owner supplies the exact model previously chosen by the user (manual ID, or a
    /// user-selected discovery result). Discovery is optional. Freezing isn't dispatch/consent.
    #[cfg(test)]
    pub(crate) fn synthetic_probe(&self, selected_model: &str) -> Result<FrozenRequest> {
        FrozenRequest::model_probe(&self.endpoint, self.protocol, selected_model)
    }
}

/// Resolve a profile draft only; changing the public catalog cannot silently rewrite a profile.
/// Saved configurations from a different catalog revision need native owner review.
pub(crate) fn configure_target(
    version: u32,
    id: &str,
    protocol: Protocol,
    auth: AuthKind,
    input: EndpointInput<'_>,
) -> Result<ServiceTarget> {
    if version != CATALOG_VERSION {
        return Err(ec::INPUT_INVALID);
    }
    let preset = find(id)?;
    let auth_matches = match preset.auth {
        Required(kind) => auth == kind,
        OptionalBearer => matches!(auth, NoKey | Bearer),
        Explicit => match (auth, protocol) {
            (NoKey, _) | (AnthropicKey, Messages) | (Bearer, ChatCompletions | Responses) => true,
            _ => false,
        },
    };
    if !preset.protocols.contains(&protocol) || !auth_matches {
        return Err(ec::INPUT_INVALID);
    }
    let workspace_origin;
    let (origin, prefix, class) = match (&preset.destination, input) {
        (Fixed(origin, prefix, class), EndpointInput::Preset) => (*origin, *prefix, *class),
        (Destination::DashScopeWorkspace, EndpointInput::Workspace { region, workspace }) => {
            let suffix = workspace.strip_prefix("ws-").ok_or(ec::INPUT_INVALID)?;
            if workspace.len() > 63
                || suffix.is_empty()
                || suffix.starts_with('-')
                || suffix.ends_with('-')
                || !suffix
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            {
                return Err(ec::INPUT_INVALID);
            }
            workspace_origin = format!("https://{workspace}.{}.maas.aliyuncs.com", region.slug());
            (
                workspace_origin.as_str(),
                "/compatible-mode/v1",
                PublicHttps,
            )
        }
        (
            Destination::Custom,
            EndpointInput::Custom {
                origin,
                prefix,
                class,
            },
        ) => {
            // Empty string is the canonical root prefix. Do not introduce two identities for '/'.
            if prefix == "/" {
                return Err(ec::INPUT_INVALID);
            }
            (origin, prefix, class)
        }
        _ => return Err(ec::INPUT_INVALID),
    };
    let endpoint = EndpointPolicy::new(origin, prefix, class)?;
    Ok(ServiceTarget {
        version,
        preset,
        endpoint,
        path_prefix: prefix.to_owned(),
        class,
        protocol,
        auth,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use NetworkClass::*;

    fn custom<'a>(origin: &'a str, prefix: &'a str, class: NetworkClass) -> EndpointInput<'a> {
        EndpointInput::Custom {
            origin,
            prefix,
            class,
        }
    }
    fn configure<'a>(
        id: &str,
        protocol: Protocol,
        auth: AuthKind,
        input: EndpointInput<'a>,
    ) -> Result<ServiceTarget> {
        configure_target(CATALOG_VERSION, id, protocol, auth, input)
    }

    #[test]
    fn native_catalog_matches_approved_preset_contract_without_guaranteeing_capabilities() {
        let contract: serde_json::Value =
            serde_json::from_str(include_str!("../../../docs/p4/p4-contract-v1.json")).unwrap();
        let entries = contract["providers"].as_array().unwrap();
        assert_eq!(PRESETS.len(), 13);
        assert_eq!(entries.len(), PRESETS.len());
        let mut seen = std::collections::HashSet::new();
        for entry in entries {
            let id = entry["id"].as_str().unwrap();
            assert!(seen.insert(id));
            let p = find(id).unwrap();
            assert_eq!(p.id, id);
            assert_eq!(p.docs, entry["docs"].as_str());
            assert!(!p.label.is_empty());
            assert!(entry["defaultModel"].is_null());
            let protocols: Vec<_> = p
                .protocols
                .iter()
                .map(|x| match x {
                    ChatCompletions => "chatCompletions",
                    Responses => "responses",
                    Messages => "messages",
                })
                .collect();
            assert_eq!(serde_json::json!(protocols), entry["protocols"]);
            if let Some(base) = entry["base"].as_str() {
                let auth = match p.auth {
                    AuthPolicy::Required(a) => a,
                    AuthPolicy::OptionalBearer => NoKey,
                    _ => panic!(),
                };
                let target = configure(id, p.protocols[0], auth, EndpointInput::Preset).unwrap();
                assert_eq!(
                    format!("{}{}", target.endpoint.origin(), target.path_prefix),
                    base.trim_end_matches('/')
                );
                assert_eq!(target.catalog_version(), CATALOG_VERSION);
            }
        }
        assert!(find("OpenAI").is_err());
    }

    #[test]
    fn protocol_request_paths_are_resolved_once_and_model_is_explicit() {
        for (id, proto, auth, host, path) in [
            (
                "anthropic",
                Messages,
                AnthropicKey,
                "api.anthropic.com",
                "/v1/messages",
            ),
            (
                "gemini",
                ChatCompletions,
                Bearer,
                "generativelanguage.googleapis.com",
                "/v1beta/openai/chat/completions",
            ),
            (
                "openai",
                Responses,
                Bearer,
                "api.openai.com",
                "/v1/responses",
            ),
            (
                "deepseek",
                ChatCompletions,
                Bearer,
                "api.deepseek.com",
                "/chat/completions",
            ),
        ] {
            let t = configure(id, proto, auth, EndpointInput::Preset).unwrap();
            assert!(t.synthetic_probe("").is_err());
            assert!(t.synthetic_probe("unconfirmed\nmodel").is_err());
            let req = t.synthetic_probe("fixture/model:tag").unwrap();
            assert_eq!(req.host_header(), host);
            assert_eq!(req.request_target(), path);
            let body: serde_json::Value = serde_json::from_slice(req.body()).unwrap();
            assert_eq!(body["model"], "fixture/model:tag");
        }
    }

    #[test]
    fn refuses_unknown_version_confused_provider_auth_or_protocol_and_overrides() {
        assert!(configure_target(0, "openai", Responses, Bearer, EndpointInput::Preset).is_err());
        assert!(configure("none", Responses, Bearer, EndpointInput::Preset).is_err());
        assert!(configure("anthropic", Responses, AnthropicKey, EndpointInput::Preset).is_err());
        assert!(configure("openai", Responses, NoKey, EndpointInput::Preset).is_err());
        assert!(configure("anthropic", Messages, Bearer, EndpointInput::Preset).is_err());
        assert!(configure(
            "openai",
            Responses,
            Bearer,
            custom("https://example.org", "/v1", PublicHttps)
        )
        .is_err());
        assert!(configure("custom", ChatCompletions, Bearer, EndpointInput::Preset).is_err());
    }

    #[test]
    fn dashscope_is_explicitly_workspace_and_region_bound_never_trial_or_plan_hosts() {
        for (region, slug) in [
            (Region::Beijing, "cn-beijing"),
            (Region::Singapore, "ap-southeast-1"),
            (Region::Tokyo, "ap-northeast-1"),
            (Region::Frankfurt, "eu-central-1"),
            (Region::Virginia, "us-east-1"),
            (Region::HongKong, "cn-hongkong"),
        ] {
            let t = configure(
                "dashscope",
                ChatCompletions,
                Bearer,
                EndpointInput::Workspace {
                    region,
                    workspace: "ws-synthetic8",
                },
            )
            .unwrap();
            assert_eq!(
                t.endpoint.origin(),
                format!("https://ws-synthetic8.{slug}.maas.aliyuncs.com")
            );
            assert_eq!(
                t.synthetic_probe("fixture").unwrap().request_target(),
                "/compatible-mode/v1/chat/completions"
            );
        }
        assert!(configure("dashscope", ChatCompletions, Bearer, EndpointInput::Preset).is_err());
        for workspace in [
            "",
            "ws-",
            "ws-a-",
            "ws-A",
            "ws-a.x",
            "ws-a@fake",
            "ws-a//",
            "trial",
            "token-plan",
            &format!("ws-{}", "x".repeat(61)),
        ] {
            assert!(configure(
                "dashscope",
                ChatCompletions,
                Bearer,
                EndpointInput::Workspace {
                    region: Region::Beijing,
                    workspace
                }
            )
            .is_err());
        }
    }

    #[test]
    fn custom_requires_canonical_class_correct_endpoint_and_compatible_auth() {
        for (o, p, c) in [
            ("http://example.org", "/v1", PublicHttps),
            ("https://127.0.0.1", "/v1", PublicHttps),
            ("http://127.0.0.1", "/v1", PublicHttps),
            ("https://example.org", "/v1", LoopbackHttps),
            ("http://192.168.1.20", "/v1", LoopbackHttp),
            ("https://example.org/ignored", "/v1", PublicHttps),
            ("https://example.org", "/v1/../v2", PublicHttps),
            ("https://example.org", "/%2f", PublicHttps),
            ("https://example.org", "/", PublicHttps),
        ] {
            assert!(configure("custom", Responses, NoKey, custom(o, p, c)).is_err());
        }
        assert!(configure(
            "custom",
            Responses,
            AnthropicKey,
            custom("https://example.org", "/v1", PublicHttps)
        )
        .is_err());
        assert!(configure(
            "custom",
            Messages,
            Bearer,
            custom("https://example.org", "/v1", PublicHttps)
        )
        .is_err());
        let good = configure(
            "custom",
            Messages,
            NoKey,
            custom("http://[::1]:1234", "/project-a", LoopbackHttp),
        )
        .unwrap();
        assert_eq!(
            good.synthetic_probe("m").unwrap().request_target(),
            "/project-a/messages"
        );
    }

    #[test]
    fn typed_routes_distinguish_direct_aggregator_loopback_and_unknown_recipient() {
        assert_eq!(find("openai").unwrap().route, Route::NamedService);
        assert_eq!(
            find("openrouter").unwrap().route,
            Route::AggregatorNeedsUpstream
        );
        for id in ["ollama", "lmstudio"] {
            let p = find(id).unwrap();
            assert_eq!(p.route, Route::LoopbackMayForward);
            assert!(configure(id, ChatCompletions, NoKey, EndpointInput::Preset).is_ok());
            assert!(configure(id, ChatCompletions, Bearer, EndpointInput::Preset).is_ok());
        }
        assert_eq!(find("custom").unwrap().route, Route::UnknownUpstream);
    }

    #[test]
    fn matching_origin_alone_is_not_the_same_recipient_configuration() {
        let custom_at = |prefix, protocol, auth| {
            configure(
                "custom",
                protocol,
                auth,
                custom("https://example.org", prefix, PublicHttps),
            )
            .unwrap()
        };
        let a = custom_at("/a", Responses, Bearer);
        assert!(a.same_recipient(&custom_at("/a", Responses, Bearer)));
        assert!(!a.same_recipient(&custom_at("/b", Responses, Bearer)));
        assert!(!a.same_recipient(&custom_at("/a", ChatCompletions, Bearer)));
        assert!(!a.same_recipient(&custom_at("/a", Responses, NoKey)));
        let official = configure("openai", Responses, Bearer, EndpointInput::Preset).unwrap();
        let custom_official = configure(
            "custom",
            Responses,
            Bearer,
            custom("https://api.openai.com", "/v1", PublicHttps),
        )
        .unwrap();
        assert!(!official.same_recipient(&custom_official));
    }
}
