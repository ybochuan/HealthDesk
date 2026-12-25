//! Native recipient metadata is frozen with each stage. Credentials are intentionally absent.
use super::*;
use crate::p4_ai_registry::{AuthKind, ServiceTarget};
use std::sync::Arc;

pub(in crate::network_policy) const ANTHROPIC_VERSION_HEADER: &[u8] =
    b"anthropic-version: 2023-06-01\r\n";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ProbeStage {
    Reachability,
    ListModels,
    SyntheticInference,
}

pub(super) struct ProbeIdentity {
    stage: ProbeStage,
    protocol: ProbeProtocol,
    auth: AuthKind,
    catalog: u32,
    preset: &'static str,
    model: String,
    instance: Arc<()>,
}

pub(super) fn validate_model(model: &str) -> Result<()> {
    if model.is_empty()
        || model.len() > 128
        || !model
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'/' | b'.' | b':'))
    {
        return Err(ec::INPUT_INVALID);
    }
    Ok(())
}

impl ProbeIdentity {
    pub(super) fn extend_digest(&self, h: &mut Sha256) {
        h.update(b"HealthDesk/P4/service-probe/v1\0");
        h.update(self.catalog.to_be_bytes());
        h.update([
            match self.stage {
                ProbeStage::Reachability => 1,
                ProbeStage::ListModels => 2,
                ProbeStage::SyntheticInference => 3,
            },
            match self.protocol {
                ProbeProtocol::ChatCompletions => 1,
                ProbeProtocol::Responses => 2,
                ProbeProtocol::Messages => 3,
            },
            match self.auth {
                AuthKind::NoKey => 0,
                AuthKind::Bearer => 1,
                AuthKind::AnthropicKey => 2,
            },
        ]);
        let version_header =
            if self.protocol == ProbeProtocol::Messages && self.stage != ProbeStage::Reachability {
                ANTHROPIC_VERSION_HEADER
            } else {
                &[]
            };
        for part in [
            self.preset.as_bytes(),
            self.model.as_bytes(),
            version_header,
        ] {
            h.update((part.len() as u64).to_be_bytes());
            h.update(part);
        }
    }
}

impl FrozenRequest {
    /// Optional discovery, not provider/credential/model verification. Custom API explicitly
    /// selects one of the supported wire protocols; a server may still reply 404/405.
    pub(crate) fn supports_model_list(target: &ServiceTarget) -> bool {
        matches!(
            target.preset().id,
            "openai" | "anthropic" | "deepseek" | "ollama" | "lmstudio" | "custom"
        )
    }
    pub(crate) fn service_probe(
        target: &ServiceTarget,
        stage: ProbeStage,
        model: &str,
    ) -> Result<Self> {
        validate_model(model)?;
        let ep = target.endpoint_policy();
        let protocol = target.protocol();
        let mut req = match stage {
            ProbeStage::SyntheticInference => {
                Self::synthetic_inference(ep, protocol, model, Some(target.preset().id))?
            }
            ProbeStage::Reachability | ProbeStage::ListModels => {
                if stage == ProbeStage::ListModels && !Self::supports_model_list(target) {
                    return Err(ec::AI_ENDPOINT_NOT_FOUND);
                }
                Self {
                    endpoint: ep.clone(),
                    operation: Operation::Probe(protocol),
                    probe: None,
                    analysis: None,
                    target: if stage == ProbeStage::ListModels {
                        format!("{}/models", ep.prefix)
                    } else {
                        ep.prefix.clone()
                    },
                    body: Zeroizing::new(Vec::new()),
                }
            }
        };
        req.probe = Some(ProbeIdentity {
            stage,
            protocol,
            auth: target.auth_kind(),
            catalog: target.catalog_version(),
            preset: target.preset().id,
            model: model.to_owned(),
            instance: Arc::new(()),
        });
        Ok(req)
    }
    pub(crate) fn probe_stage(&self) -> Option<ProbeStage> {
        self.probe.as_ref().map(|s| s.stage)
    }
    pub(crate) fn probe_auth_kind(&self) -> Option<AuthKind> {
        self.probe.as_ref().map(|s| s.auth)
    }
    pub(in crate::network_policy) fn probe_protocol(&self) -> Option<ProbeProtocol> {
        self.probe.as_ref().map(|s| s.protocol)
    }
    pub(in crate::network_policy) fn probe_instance(&self) -> Option<&Arc<()>> {
        self.probe.as_ref().map(|s| &s.instance)
    }
    pub(crate) fn requires_authorized_writer(&self) -> bool {
        self.probe.is_some() || self.analysis.is_some() || self.qweather_instance().is_some() || self.weatherapi_instance().is_some()
    }
    pub(crate) fn matches_service(&self, target: &ServiceTarget) -> bool {
        self.probe.as_ref().is_some_and(|p| {
            p.protocol == target.protocol()
                && p.auth == target.auth_kind()
                && p.catalog == target.catalog_version()
                && p.preset == target.preset().id
                && self.endpoint.origin() == target.origin()
                && self.endpoint.prefix == target.path_prefix()
                && self.endpoint.class == target.network_class()
        })
    }
    pub(crate) fn probe_for(&self, target: &ServiceTarget, model: &str, stage: ProbeStage) -> bool {
        self.matches_service(target)
            && self
                .probe
                .as_ref()
                .is_some_and(|p| p.stage == stage && p.model == model)
    }
}
