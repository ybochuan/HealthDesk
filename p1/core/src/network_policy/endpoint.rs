//! Native-only endpoint and message identity. No DNS, socket, permission or key lookup here.
//! Only the business constructors below can create bytes consumed by the wire encoder.
mod ai;
pub(crate) use super::credentials::Protocol as ProbeProtocol;
use super::grants::{Binding, Payload, Purpose, RequestStamp, Target};
use crate::{error_codes as ec, Result};
use ai::ProbeIdentity;
pub(crate) use ai::ProbeStage;
pub(super) use ai::ANTHROPIC_VERSION_HEADER;
use sha2::{Digest, Sha256};
use std::{
    net::{IpAddr, SocketAddr},
    time::Instant,
};
use zeroize::Zeroizing;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum NetworkClass {
    PublicHttps,
    LoopbackHttp,
    LoopbackHttps,
}

// LAN requires separately provisioned TLS trust and explicit remote-device authorization.
// There is intentionally no way to "allow private addresses" on a public endpoint.
#[derive(Clone)]
pub(crate) struct EndpointPolicy {
    origin: String,
    host: String, // unbracketed DNS name/address, never used as a whole request target
    authority: String,
    port: u16,
    prefix: String,
    class: NetworkClass,
    literal: Option<IpAddr>,
}

fn public_address(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => {
            let [a, b, c, _] = v.octets();
            !matches!(
                (a, b, c),
                (0 | 10 | 127, _, _)
                    | (100, 64..=127, _)
                    | (169, 254, _)
                    | (172, 16..=31, _)
                    | (192, 0, 0 | 2)
                    | (192, 31, 196)
                    | (192, 52, 193)
                    | (192, 88, 99)
                    | (192, 168, _)
                    | (192, 175, 48)
                    | (198, 18..=19, _)
                    | (198, 51, 100)
                    | (203, 0, 113)
                    | (224..=255, _, _)
            )
        }
        IpAddr::V6(v) => {
            let [a, b, c, ..] = v.segments();
            (0x2000..=0x3fff).contains(&a)
                && !matches!(
                    (a, b, c),
                    (0x2001, 0..=0x1ff | 0xdb8, _)
                        | (0x2002 | 0x3ffe, _, _)
                        | (0x3fff, 0..=0xfff, _)
                        | (0x2620, 0x4f, 0x8000)
                )
        }
    }
}
fn valid_dns(host: &str) -> bool {
    !host.is_empty()
        && host.len() <= 253
        && host.split('.').all(|s| {
            !s.is_empty()
                && s.len() <= 63
                && !s.starts_with("xn--")
                && !s.starts_with('-')
                && !s.ends_with('-')
                && s.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
}
fn public_dns(host: &str) -> bool {
    host.contains('.')
        && ![
            "localhost",
            "local",
            "localdomain",
            "internal",
            "home.arpa",
            "onion",
        ]
        .iter()
        .any(|s| host == *s || host.strip_suffix(s).is_some_and(|p| p.ends_with('.')))
}
fn valid_prefix(prefix: &str) -> bool {
    prefix.is_empty()
        || prefix == "/"
        || (prefix.len() <= 256
            && prefix.strip_prefix('/').is_some_and(|path| {
                path.split('/').all(|s| {
                    !s.is_empty()
                        && s != "."
                        && s != ".."
                        && s.len() <= 64
                        && s.bytes().all(|b| {
                            b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~')
                        })
                })
            }))
}

impl EndpointPolicy {
    /// Called by trusted native profiles only. Reject noncanonical spelling instead of repairing it.
    pub(crate) fn new(origin: &str, prefix: &str, class: NetworkClass) -> Result<Self> {
        if origin.len() > 512
            || !origin.is_ascii()
            || !valid_prefix(prefix)
            || origin.bytes().any(|b| {
                b.is_ascii_control()
                    || b.is_ascii_whitespace()
                    || matches!(b, b'%' | b'\\' | b'@' | b'#' | b'?')
            })
        {
            return Err(ec::INPUT_INVALID);
        }
        let url = url::Url::parse(origin).map_err(|_| ec::INPUT_INVALID)?;
        if url.origin().ascii_serialization() != origin
            || url.path() != "/"
            || url.query().is_some()
            || url.fragment().is_some()
            || !url.username().is_empty()
            || url.password().is_some()
        {
            return Err(ec::INPUT_INVALID);
        }
        let (host, literal) = match url.host().ok_or(ec::INPUT_INVALID)? {
            url::Host::Domain(name) if valid_dns(name) => (name.to_owned(), None),
            url::Host::Ipv4(v) => (v.to_string(), Some(IpAddr::V4(v))),
            url::Host::Ipv6(v) => (v.to_string(), Some(IpAddr::V6(v))),
            _ => return Err(ec::INPUT_INVALID),
        };
        let permit = match class {
            NetworkClass::PublicHttps => {
                url.scheme() == "https"
                    && literal
                        .map(public_address)
                        .unwrap_or_else(|| public_dns(&host))
            }
            NetworkClass::LoopbackHttp | NetworkClass::LoopbackHttps => {
                url.scheme()
                    == (if class == NetworkClass::LoopbackHttp {
                        "http"
                    } else {
                        "https"
                    })
                    && (host == "localhost" || literal.is_some_and(|ip| ip.is_loopback()))
            }
        };
        let port = url
            .port_or_known_default()
            .filter(|p| *p != 0)
            .ok_or(ec::INPUT_INVALID)?;
        if !permit {
            return Err(ec::AI_PERMISSION_DENIED);
        }
        let authority = origin
            .split_once("://")
            .ok_or(ec::INPUT_INVALID)?
            .1
            .to_owned();
        Ok(Self {
            origin: origin.to_owned(),
            host,
            authority,
            port,
            prefix: prefix.trim_end_matches('/').to_owned(),
            class,
            literal,
        })
    }
    pub(crate) fn origin(&self) -> &str {
        &self.origin
    }
    pub(crate) fn host(&self) -> &str {
        &self.host
    }
    pub(crate) fn authority(&self) -> &str {
        &self.authority
    }
    pub(crate) fn port(&self) -> u16 {
        self.port
    }
    pub(crate) fn tls(&self) -> bool {
        self.class != NetworkClass::LoopbackHttp
    }
    fn permits(&self, addr: &SocketAddr) -> bool {
        if addr.port() != self.port
            || self.literal.is_some_and(|v| v != addr.ip())
            || matches!(addr,SocketAddr::V6(v) if v.scope_id()!=0 || v.flowinfo()!=0)
        {
            return false;
        }
        match self.class {
            NetworkClass::PublicHttps => public_address(addr.ip()),
            NetworkClass::LoopbackHttp | NetworkClass::LoopbackHttps => addr.ip().is_loopback(),
        }
    }
    /// Never drop individual nonconforming DNS answers; the entire answer set is refused.
    pub(crate) fn validate_answers(&self, answers: &[SocketAddr]) -> Result<()> {
        if answers.is_empty() || answers.len() > 32 || !answers.iter().all(|a| self.permits(a)) {
            Err(ec::AI_PERMISSION_DENIED)
        } else {
            Ok(())
        }
    }
    /// Dialer passes the concrete selected address from the approved answer set, not a host re-resolution.
    pub(crate) fn validate_peer(&self, selected: SocketAddr, actual: SocketAddr) -> Result<()> {
        if selected != actual || !self.permits(&actual) {
            Err(ec::AI_PERMISSION_DENIED)
        } else {
            Ok(())
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum WeatherProduct {
    Current,
    Hourly,
    Daily,
    AirQuality,
    Alerts,
}
impl WeatherProduct {
    const ALL: [Self; 5] = [
        Self::Current,
        Self::Hourly,
        Self::Daily,
        Self::AirQuality,
        Self::Alerts,
    ];
    fn query(self) -> &'static str {
        match self {
            Self::Current => "current",
            Self::Hourly => "hourly",
            Self::Daily => "daily",
            Self::AirQuality => "aqi",
            Self::Alerts => "alerts",
        }
    }
}
#[derive(Clone, Copy)]
enum Operation {
    Weather,
    QWeather(u128),
    WeatherApi(u128),
    Analysis(ProbeProtocol),
    Probe(ProbeProtocol),
    #[cfg(test)]
    AnalysisFixture,
}
impl Operation {
    fn path(self) -> &'static str {
        match self {
            Self::Weather | Self::QWeather(_) => "/weather",
            Self::WeatherApi(_) => "/forecast.json",
            Self::Probe(ProbeProtocol::ChatCompletions)
            | Self::Analysis(ProbeProtocol::ChatCompletions) => "/chat/completions",
            Self::Probe(ProbeProtocol::Responses) | Self::Analysis(ProbeProtocol::Responses) => {
                "/responses"
            }
            Self::Probe(ProbeProtocol::Messages) | Self::Analysis(ProbeProtocol::Messages) => {
                "/messages"
            }
            #[cfg(test)]
            Self::AnalysisFixture => "/responses",
        }
    }
    fn id(self) -> u8 {
        match self {
            Self::Weather => 1,
            Self::QWeather(_) => 7,
            Self::WeatherApi(_) => 8,
            Self::Analysis(_) => 6,
            Self::Probe(ProbeProtocol::ChatCompletions) => 2,
            Self::Probe(ProbeProtocol::Responses) => 3,
            Self::Probe(ProbeProtocol::Messages) => 4,
            #[cfg(test)]
            Self::AnalysisFixture => 5,
        }
    }
}
/// Not Deserialize, Debug or Clone. No free-form URL, payload bytes, headers, or secret input.
pub(crate) struct FrozenRequest {
    probe: Option<ProbeIdentity>,
    analysis: Option<analysis::AnalysisIdentity>,
    endpoint: EndpointPolicy,
    operation: Operation,
    target: String,
    body: Zeroizing<Vec<u8>>,
}

impl FrozenRequest {
    /// City ID from a native public-city table (never device coordinates, member id or free text).
    /// This is the candidate grammar; mapping actual provider contracts belongs to E2.
    #[cfg(test)]
    pub(crate) fn weather(
        ep: &EndpointPolicy,
        city_id: &str,
        products: &[WeatherProduct],
    ) -> Result<Self> {
        crate::require_legacy_weather_access()?;
        if !(1..=12).contains(&city_id.len())
            || !city_id.bytes().all(|b| b.is_ascii_digit())
            || products.is_empty()
            || products.len() > WeatherProduct::ALL.len()
        {
            return Err(ec::INPUT_INVALID);
        }
        let list: Vec<_> = WeatherProduct::ALL
            .into_iter()
            .filter(|p| products.contains(p))
            .map(|p| p.query())
            .collect();
        if list.len() != products.len() {
            return Err(ec::INPUT_INVALID);
        }
        let op = Operation::Weather;
        Ok(Self {
            probe: None,
            analysis: None,
            endpoint: ep.clone(),
            operation: op,
            target: format!(
                "{}{}?city={}&products={}",
                ep.prefix,
                op.path(),
                city_id,
                list.join(",")
            ),
            body: Zeroizing::new(Vec::new()),
        })
    }

    /// E3a must resolve the model ID from a trusted, confirmed native profile. It is only used as JSON data.
    #[cfg(test)]
    pub(crate) fn model_probe(
        ep: &EndpointPolicy,
        protocol: ProbeProtocol,
        model: &str,
    ) -> Result<Self> {
        Self::synthetic_inference(ep, protocol, model, None)
    }
    fn synthetic_inference(
        ep: &EndpointPolicy,
        protocol: ProbeProtocol,
        model: &str,
        preset: Option<&'static str>,
    ) -> Result<Self> {
        ai::validate_model(model)?;
        let op = Operation::Probe(protocol);
        const FIXTURE: &str = "Reply only TEST_OK.";
        let j = match protocol {
            // OpenAI Chat deprecated max_tokens; the compatible adapters are distinct.
            // Never retry a potentially billable probe with another token field or model.
            ProbeProtocol::ChatCompletions if preset == Some("openai") => {
                serde_json::json!({"model":model,"messages":[{"role":"user","content":FIXTURE}],"max_completion_tokens":32})
            }
            ProbeProtocol::ChatCompletions => {
                serde_json::json!({"model":model,"messages":[{"role":"user","content":FIXTURE}],"max_tokens":8})
            }
            ProbeProtocol::Responses => {
                // Typed wire field, not the retired desktop "input" error literal.
                #[derive(serde::Serialize)]
                struct ResponsesProbe<'a> {
                    model: &'a str,
                    input: &'static str,
                    max_output_tokens: u8,
                }
                serde_json::to_value(ResponsesProbe {
                    model,
                    input: FIXTURE,
                    max_output_tokens: 32,
                })
                .map_err(|_| ec::INPUT_INVALID)?
            }
            ProbeProtocol::Messages => {
                serde_json::json!({"model":model,"messages":[{"role":"user","content":FIXTURE}],"max_tokens":8})
            }
        };
        let body = Zeroizing::new(serde_json::to_vec(&j).map_err(|_| ec::INPUT_INVALID)?);
        Ok(Self {
            probe: None,
            analysis: None,
            endpoint: ep.clone(),
            operation: op,
            target: format!("{}{}", ep.prefix, op.path()),
            body,
        })
    }
    /// No production AI-analysis constructor until E3b's actual reviewed fact and revision producer exists.
    #[cfg(test)]
    pub(crate) fn analysis_fixture(ep: &EndpointPolicy) -> Self {
        let op = Operation::AnalysisFixture;
        Self {
            probe: None,
            analysis: None,
            endpoint: ep.clone(),
            operation: op,
            target: format!("{}{}", ep.prefix, op.path()),
            body: Zeroizing::new(br#"{"fixture":"SYNTHETIC","facts":[]}"#.to_vec()),
        }
    }
    pub(crate) fn qweather_instance(&self) -> Option<u128> {
        match self.operation {
            Operation::QWeather(instance) => Some(instance),
            _ => None,
        }
    }
    pub(crate) fn weatherapi_instance(&self) -> Option<u128> {
        match self.operation { Operation::WeatherApi(instance)=>Some(instance), _=>None }
    }
    pub(crate) fn endpoint(&self) -> &EndpointPolicy {
        &self.endpoint
    }
    pub(crate) fn request_target(&self) -> &str {
        &self.target
    }
    pub(crate) fn host_header(&self) -> &str {
        self.endpoint.authority()
    }
    pub(crate) fn body(&self) -> &[u8] {
        self.body.as_slice()
    }
    pub(crate) fn method(&self) -> &'static str {
        if self.probe_stage() == Some(ProbeStage::Reachability) {
            "" // transport-only: there is no HTTP method
        } else if matches!(self.operation, Operation::Weather | Operation::QWeather(_) | Operation::WeatherApi(_))
            || self.probe_stage() == Some(ProbeStage::ListModels)
        {
            "GET"
        } else {
            "POST"
        }
    }
    pub(crate) fn purpose(&self) -> Purpose {
        match self.operation {
            Operation::Weather => Purpose::WeatherQuery,
            Operation::QWeather(_) | Operation::WeatherApi(_) => Purpose::WeatherCredentialedQuery,
            Operation::Probe(_) => Purpose::AiModelTest,
            Operation::Analysis(_) => Purpose::AiAnalysis,
            #[cfg(test)]
            Operation::AnalysisFixture => Purpose::AiAnalysis,
        }
    }
    fn payload(&self) -> Payload {
        match self.operation {
            Operation::Weather | Operation::QWeather(_) | Operation::WeatherApi(_) => Payload::PublicCity,
            Operation::Probe(_) => Payload::SyntheticProbe,
            Operation::Analysis(_) => Payload::ConfirmedFacts,
            #[cfg(test)]
            Operation::AnalysisFixture => Payload::ConfirmedFacts,
        }
    }
    pub(crate) fn digest(&self) -> [u8; 32] {
        // Length framing preserves boundaries. HTTP Host + target are exactly those exposed to wire.
        let mut h = Sha256::new();
        h.update(b"HealthDesk/P4/request/v1\0");
        h.update([
            self.operation.id(),
            match self.endpoint.class {
                NetworkClass::PublicHttps => 1,
                NetworkClass::LoopbackHttp => 2,
                NetworkClass::LoopbackHttps => 3,
            },
        ]);
        for part in [
            self.purpose().id().as_bytes(),
            self.endpoint.origin().as_bytes(),
            self.host_header().as_bytes(),
            self.method().as_bytes(),
            self.request_target().as_bytes(),
            self.body(),
        ] {
            h.update((part.len() as u64).to_be_bytes());
            h.update(part);
        }
        if let Some(instance) = self.qweather_instance().or_else(||self.weatherapi_instance()) {
            // Distinct prepared native weather requests must never share one-use credential authority.
            h.update(instance.to_be_bytes());
        }
        if let Some(profile) = &self.analysis {
            profile.extend_digest(&mut h);
        }
        if let Some(probe) = &self.probe {
            probe.extend_digest(&mut h);
        }
        h.finalize().into()
    }
    pub(crate) fn stamp(
        &self,
        binding: &Binding,
        task_id: u128,
        expires_at: Instant,
    ) -> Result<RequestStamp> {
        if !self.purpose().legacy_weather_allowed()
            || task_id == 0
            || binding.purpose != self.purpose()
            || !matches!(&binding.target,Target::Service(origin) if origin==self.endpoint.origin())
        {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        let request_digest = self.digest();
        if request_digest == [0; 32] {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        Ok(RequestStamp {
            binding: binding.clone(),
            task_id,
            request_digest,
            payload: self.payload(),
            expires_at,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::grants::{decide, test_request_for, Target};
    use super::*;
    use std::str::FromStr;

    #[test]
    fn endpoint_is_canonical_classified_and_scoped() {
        let local = EndpointPolicy::new(
            "https://[::1]:7443",
            "/compat/v1",
            NetworkClass::LoopbackHttps,
        )
        .unwrap();
        assert_eq!(local.host(), "::1");
        assert_eq!(local.authority(), "[::1]:7443");
        for s in [
            "https://a.example/",
            "https://A.example",
            "https://u@a.example",
            "https://a.example:443",
            "https://a.example:0",
            "https://a.example?x",
            "https://a.example#x",
            "https://a.example.",
            "https://xn--bcher-kva.example",
            "https://bücher.example",
            "http://a.example",
            "https://localhost",
            "https://192.168.1.3",
            "https://[::ffff:7f00:1]",
            "https://name.local",
        ] {
            assert!(
                EndpointPolicy::new(s, "", NetworkClass::PublicHttps).is_err(),
                "{s}"
            );
        }
        assert!(EndpointPolicy::new("http://a.example", "", NetworkClass::LoopbackHttp).is_err());
        for prefix in [
            "/../v1",
            "/v1/%2e",
            "/v1/%252f",
            "//v1",
            "https://other.example",
            "/v1\\next",
            "/v1?x",
            "/v1/",
            "/v1#x",
        ] {
            assert!(
                EndpointPolicy::new("https://a.example", prefix, NetworkClass::PublicHttps)
                    .is_err(),
                "{prefix}"
            );
        }
    }
    #[test]
    fn every_resolved_endpoint_and_connected_peer_must_match() {
        let ep = EndpointPolicy::new("https://provider.example", "/v1", NetworkClass::PublicHttps)
            .unwrap();
        let good = SocketAddr::from_str("8.8.8.8:443").unwrap();
        assert!(ep.validate_answers(&[good]).is_ok());
        assert!(ep.validate_answers(&[]).is_err());
        for host in [
            "127.0.0.1:443",
            "10.0.0.2:443",
            "100.64.0.1:443",
            "169.254.169.254:443",
            "192.0.0.11:443",
            "198.18.0.1:443",
            "203.0.113.4:443",
            "224.0.0.1:443",
            "255.255.255.255:443",
            "[::ffff:808:808]:443",
            "[64:ff9b::808:808]:443",
            "[2001:db8::1]:443",
            "[3fff::1]:443",
            "[fc00::1]:443",
            "[2002:808:808::1]:443",
            "8.8.8.8:444",
        ] {
            let bad = host.parse().unwrap();
            assert!(ep.validate_answers(&[good, bad]).is_err(), "{host}");
        }
        assert!(ep.validate_peer(good, good).is_ok());
        assert!(ep
            .validate_peer(good, "8.8.4.4:443".parse().unwrap())
            .is_err());
        let lit = EndpointPolicy::new("https://8.8.8.8", "", NetworkClass::PublicHttps).unwrap();
        assert!(lit
            .validate_answers(&["8.8.4.4:443".parse().unwrap()])
            .is_err());
        let lp =
            EndpointPolicy::new("http://127.0.0.1:8877", "", NetworkClass::LoopbackHttp).unwrap();
        assert!(lp
            .validate_answers(&["127.0.0.1:8877".parse().unwrap()])
            .is_ok());
        assert!(lp
            .validate_answers(&["127.0.0.2:8877".parse().unwrap()])
            .is_err());
    }
    #[test]
    fn fixed_operations_only_and_canonical_weather_selection() {
        let _legacy_fixture = crate::weather_access::legacy_fixture_scope();
        let ep =
            EndpointPolicy::new("https://p4.invalid", "/v1", NetworkClass::PublicHttps).unwrap();
        let w = FrozenRequest::weather(
            &ep,
            "101280601",
            &[WeatherProduct::Hourly, WeatherProduct::Current],
        )
        .unwrap();
        assert_eq!(w.method(), "GET");
        assert_eq!(
            w.request_target(),
            "/v1/weather?city=101280601&products=current,hourly"
        );
        assert!(w.body().is_empty());
        for city in ["", "medical note", "33&x=4", "101.1,108.2"] {
            assert!(FrozenRequest::weather(&ep, city, &[WeatherProduct::Daily]).is_err());
        }
        assert!(FrozenRequest::weather(&ep, "101", &[]).is_err());
        assert!(FrozenRequest::weather(
            &ep,
            "101",
            &[WeatherProduct::Daily, WeatherProduct::Daily]
        )
        .is_err());
        for (protocol, path) in [
            (ProbeProtocol::ChatCompletions, "/v1/chat/completions"),
            (ProbeProtocol::Responses, "/v1/responses"),
            (ProbeProtocol::Messages, "/v1/messages"),
        ] {
            let p = FrozenRequest::model_probe(&ep, protocol, "unit-test-v2").unwrap();
            assert_eq!(p.method(), "POST");
            assert_eq!(p.request_target(), path);
            let v: serde_json::Value = serde_json::from_slice(p.body()).unwrap();
            assert_eq!(v["model"], "unit-test-v2");
            assert!(std::str::from_utf8(p.body()).unwrap().contains("TEST_OK"));
        }
        assert!(FrozenRequest::model_probe(&ep, ProbeProtocol::Responses, "x\r\nheader").is_err());
    }
    #[test]
    fn grant_commits_to_exact_request_and_target() {
        let ep =
            EndpointPolicy::new("https://p4.invalid", "/v1", NetworkClass::PublicHttps).unwrap();
        let a =
            FrozenRequest::model_probe(&ep, ProbeProtocol::ChatCompletions, "unit-test").unwrap();
        let b =
            FrozenRequest::model_probe(&ep, ProbeProtocol::ChatCompletions, "unit-test2").unwrap();
        let px =
            EndpointPolicy::new("https://p4.invalid", "/v2", NetworkClass::PublicHttps).unwrap();
        let c =
            FrozenRequest::model_probe(&px, ProbeProtocol::ChatCompletions, "unit-test").unwrap();
        let d = FrozenRequest::model_probe(&ep, ProbeProtocol::Responses, "unit-test").unwrap();
        let other =
            EndpointPolicy::new("https://other.example", "/v1", NetworkClass::PublicHttps).unwrap();
        let z = FrozenRequest::model_probe(&other, ProbeProtocol::ChatCompletions, "unit-test")
            .unwrap();
        let (mut snapshot, template) = test_request_for(Purpose::AiModelTest, 1);
        let s = a
            .stamp(&template.binding, template.task_id, template.expires_at)
            .unwrap();
        assert_ne!(s.request_digest, [0; 32]);
        snapshot.confirmed = Some(s.clone());
        let g = decide(&snapshot, &s).unwrap();
        for req in [&b, &c, &d] {
            assert_ne!(a.digest(), req.digest());
            assert!(g
                .verify_request(
                    &req.stamp(&template.binding, 1, template.expires_at)
                        .unwrap()
                )
                .is_err());
        }
        assert_ne!(a.digest(), z.digest());
        assert!(z.stamp(&template.binding, 1, template.expires_at).is_err());
        let mut invalid = template.binding.clone();
        invalid.target = Target::LocalAction;
        assert!(a.stamp(&invalid, 1, template.expires_at).is_err());
        invalid = template.binding.clone();
        invalid.purpose = Purpose::AiAnalysis;
        assert!(a.stamp(&invalid, 1, template.expires_at).is_err());
        assert!(a.stamp(&template.binding, 0, template.expires_at).is_err());
    }
}

pub(crate) mod open_meteo;

mod analysis;

pub(crate) mod open_meteo_air;

pub(crate) mod visual_crossing;

pub(crate) mod qweather;

pub(crate) mod weatherapi;

pub(crate) mod met_norway;
