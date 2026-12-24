//! One fixed nonstreaming request from a confirmed, native projection. No tools,
//! attachments, arbitrary prompt, SDK conveniences, free URL or credential fields.
use super::*;
use crate::{
    p4_ai_registry::{AuthKind, Route, ServiceTarget},
    p4_analysis_output::{validate_output, ValidatedAnalysis},
    p4_evidence::{analysis_metric_unit, EvidenceScope, FactBundleV1, MAX_SELECTED},
};
use std::sync::Arc;

const INSTRUCTIONS: &str = include_str!("analysis-instructions-v1.txt");
const MAX_REQUEST_BYTES: usize = 48 * 1024;
pub(super) struct AnalysisIdentity {
    preset: &'static str,
    catalog: u32,
    protocol: ProbeProtocol,
    auth: AuthKind,
    model: String,
    bundle_digest: [u8; 32],
    instance: Arc<()>,
}
impl AnalysisIdentity {
    pub(super) fn extend_digest(&self, h: &mut Sha256) {
        h.update(b"HealthDesk/P4/service-analysis/v1\0");
        h.update(self.catalog.to_be_bytes());
        h.update([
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
        for part in [
            self.preset.as_bytes(),
            self.model.as_bytes(),
            if self.protocol == ProbeProtocol::Messages {
                ai::ANTHROPIC_VERSION_HEADER
            } else {
                &[]
            },
        ] {
            h.update((part.len() as u64).to_be_bytes());
            h.update(part);
        }
    }
}
/// Native builder issues random 32-hex aliases. No private identifiers, operator text,
/// unconfirmed lab rows or numeric comparison/delta are representable on this route.
fn encode_facts(b: &FactBundleV1) -> Result<Zeroizing<String>> {
    let count = match b.scope {
        EvidenceScope::SingleReport => 1,
        EvidenceScope::CompareReports => 2,
    };
    if b.schema != 1
        || b.sources.len() != count
        || !(1..=MAX_SELECTED).contains(&b.facts.len())
        || !b.comparisons.is_empty()
    {
        return Err(ec::AI_EVIDENCE_REJECTED);
    }
    let mut ids = std::collections::BTreeSet::new();
    for s in &b.sources {
        if !crate::is_id(&s.source_alias)
            || !ids.insert(&s.source_alias)
            || !b.facts.iter().any(|f| f.source_alias == s.source_alias)
        {
            return Err(ec::AI_EVIDENCE_REJECTED);
        }
    }
    for f in &b.facts {
        if !crate::is_id(&f.evidence_id)
            || !ids.insert(&f.evidence_id)
            || !b.sources.iter().any(|s| s.source_alias == f.source_alias)
            || !analysis_metric_unit(&f.metric_code, &f.unit)
            || !crate::decimal(&f.value)
            || f.date.len() != 10
            || !chrono::NaiveDate::parse_from_str(&f.date, "%Y-%m-%d")
                .is_ok_and(|d| d.to_string() == f.date)
        {
            return Err(ec::AI_EVIDENCE_REJECTED);
        }
    }
    serde_json::to_string(b)
        .map(Zeroizing::new)
        .map_err(|_| ec::AI_EVIDENCE_REJECTED)
}

impl FrozenRequest {
    pub(crate) fn service_analysis(
        target: &ServiceTarget,
        model: &str,
        bundle: &FactBundleV1,
    ) -> Result<Self> {
        ai::validate_model(model)?;
        if !(target.preset().route == Route::NamedService
            || matches!(
                target.preset().route,
                Route::UnknownUpstream | Route::LoopbackMayForward
            ) && matches!(
                target.network_class(),
                NetworkClass::LoopbackHttp | NetworkClass::LoopbackHttps
            ))
        {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        let facts = encode_facts(bundle)?;
        let bundle_digest = Sha256::digest(facts.as_bytes()).into();
        let protocol = target.protocol();
        let op = Operation::Analysis(protocol);
        #[derive(serde::Serialize)]
        struct Message<'a> {
            role: &'static str,
            content: &'a str,
        }
        #[derive(serde::Serialize)]
        struct Chat<'a> {
            model: &'a str,
            messages: [Message<'a>; 2],
            stream: bool,
            #[serde(skip_serializing_if = "Option::is_none")]
            max_completion_tokens: Option<u16>,
            #[serde(skip_serializing_if = "Option::is_none")]
            max_tokens: Option<u16>,
            #[serde(skip_serializing_if = "Option::is_none")]
            store: Option<bool>,
        }
        #[derive(serde::Serialize)]
        struct Responses<'a> {
            model: &'a str,
            instructions: &'static str,
            input: &'a str,
            max_output_tokens: u16,
            store: bool,
            stream: bool,
        }
        #[derive(serde::Serialize)]
        struct Messages<'a> {
            model: &'a str,
            system: &'static str,
            messages: [Message<'a>; 1],
            max_tokens: u16,
            stream: bool,
        }
        let message = Message {
            role: "user",
            content: &facts,
        };
        let body = Zeroizing::new(
            match protocol {
                ProbeProtocol::ChatCompletions => {
                    let native = target.preset().id == "openai";
                    serde_json::to_vec(&Chat {
                        model,
                        messages: [
                            Message {
                                role: "system",
                                content: INSTRUCTIONS,
                            },
                            message,
                        ],
                        stream: false,
                        max_completion_tokens: native.then_some(2048),
                        max_tokens: (!native).then_some(2048),
                        store: native.then_some(false),
                    })
                }
                ProbeProtocol::Responses => serde_json::to_vec(&Responses {
                    model,
                    instructions: INSTRUCTIONS,
                    input: &facts,
                    max_output_tokens: 2048,
                    store: false,
                    stream: false,
                }),
                ProbeProtocol::Messages => serde_json::to_vec(&Messages {
                    model,
                    system: INSTRUCTIONS,
                    messages: [message],
                    max_tokens: 2048,
                    stream: false,
                }),
            }
            .map_err(|_| ec::AI_EVIDENCE_REJECTED)?,
        );
        if body.len() > MAX_REQUEST_BYTES {
            return Err(ec::AI_EVIDENCE_REJECTED);
        }
        Ok(Self {
            endpoint: target.endpoint_policy().clone(),
            operation: op,
            probe: None,
            target: format!("{}{}", target.path_prefix(), op.path()),
            body,
            analysis: Some(AnalysisIdentity {
                preset: target.preset().id,
                catalog: target.catalog_version(),
                protocol,
                auth: target.auth_kind(),
                model: model.to_owned(),
                bundle_digest,
                instance: Arc::new(()),
            }),
        })
    }
    pub(crate) fn is_analysis_for(&self, t: &ServiceTarget) -> bool {
        self.analysis.as_ref().is_some_and(|a| {
            a.catalog == t.catalog_version()
                && a.preset == t.preset().id
                && a.auth == t.auth_kind()
                && a.protocol == t.protocol()
                && self.endpoint.origin() == t.origin()
                && self.endpoint.prefix == t.path_prefix()
                && self.endpoint.class == t.network_class()
        })
    }
    pub(crate) fn analysis_for(&self, t: &ServiceTarget, model: &str) -> bool {
        self.is_analysis_for(t) && self.analysis.as_ref().is_some_and(|a| a.model == model)
    }
    pub(in crate::network_policy) fn analysis_auth(
        &self,
    ) -> Option<(AuthKind, ProbeProtocol, &Arc<()>)> {
        self.analysis
            .as_ref()
            .map(|a| (a.auth, a.protocol, &a.instance))
    }
    pub(crate) fn validate_analysis_response<'a>(
        &self,
        body: &[u8],
        frozen: &'a FactBundleV1,
    ) -> Result<ValidatedAnalysis<'a>> {
        let a = self.analysis.as_ref().ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
        let exact: [u8; 32] = Sha256::digest(encode_facts(frozen)?.as_bytes()).into();
        if exact != a.bundle_digest {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        let text =
            crate::p4_ai_probe::completed_text(a.protocol, &a.model, body).map_err(|e| e.code())?;
        match text {
            std::borrow::Cow::Owned(s) => validate_output(Zeroizing::new(s).as_bytes(), frozen),
            std::borrow::Cow::Borrowed(s) => validate_output(s.as_bytes(), frozen),
        }
    }
}
#[cfg(test)]
mod tests;
