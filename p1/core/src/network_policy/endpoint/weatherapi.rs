//! WeatherAPI credentialed GET candidate. There is deliberately no production
//! credential seal or execute entry yet. The future owner must consume an exact
//! Weatherapi WeatherSendSecret AND the move-only durable quota permit after
//! authenticated TLS, then wire the response guard into E1c before activation.
//! No generic URL with a query Key can be created by this module.
mod secret_wire;
use super::{EndpointPolicy, FrozenRequest, NetworkClass, Operation};
use crate::{
    error_codes as ec,
    network_policy::{
        dial::BoundedStream,
        grants::{Authority, Binding, Payload, Purpose, RequestStamp},
        wire::BoundedResponse,
    },
    p4_weather::{
        alternative_forecasts::{
            decode_weatherapi, weatherapi_public_descriptor, WeatherApiForecast, MAX_BODY,
        },
        open_meteo::PublicCity,
    },
    Result,
};
use secret_wire::{CheckedSink, EchoBytes, SecretBytes};
use std::{io::Write, time::Instant};
use zeroize::Zeroizing;

const ORIGIN: &str = "https://api.weatherapi.com";
const HOST: &str = "api.weatherapi.com";
const PATH: &str = "/v1/forecast.json";

pub(crate) struct WeatherApiPlan {
    city: PublicCity,
    request: FrozenRequest,
}
impl WeatherApiPlan {
    /// Still disabled even if QWeather or other provider runtime is enabled.
    pub(crate) fn prepare(_city: PublicCity) -> Result<Self> {
        Err(ec::AI_PERMISSION_DENIED)
    }
    /// Secret-free immutable native candidate. Its public digest is bound to a
    /// distinct instance and later to the exact credential revision by the stamp.
    pub(crate) fn candidate(city: PublicCity) -> Result<Self> {
        let (origin, path, public_query) = weatherapi_public_descriptor(city);
        if origin != ORIGIN || path != PATH {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        let id = u128::from_str_radix(&crate::id()?, 16).map_err(|_| ec::INTERNAL_UNAVAILABLE)?;
        if id == 0 {
            return Err(ec::INTERNAL_UNAVAILABLE);
        }
        Ok(Self {
            city,
            request: FrozenRequest {
                endpoint: EndpointPolicy::new(ORIGIN, "/v1", NetworkClass::PublicHttps)?,
                operation: Operation::WeatherApi(id),
                probe: None,
                analysis: None,
                target: format!("{PATH}?{public_query}"),
                body: Zeroizing::new(Vec::new()),
            },
        })
    }
    pub(crate) fn request(&self) -> &FrozenRequest {
        &self.request
    }
    pub(crate) fn origin(&self) -> &str {
        self.request.endpoint().origin()
    }
    pub(crate) fn target(&self) -> &str {
        self.request.request_target()
    }
    pub(crate) fn stamp(
        &self,
        binding: &Binding,
        task_id: u128,
        expires_at: Instant,
    ) -> Result<RequestStamp> {
        self.request.stamp(binding, task_id, expires_at)
    }
    fn check_stamp(&self, stamp: &RequestStamp) -> Result<u128> {
        let req = &self.request;
        let (_, path, query) = weatherapi_public_descriptor(self.city);
        let instance = req
            .weatherapi_instance()
            .filter(|i| *i != 0)
            .ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
        if req.endpoint().origin() != ORIGIN
            || req.endpoint().host() != HOST
            || req.host_header() != HOST
            || !req.endpoint().tls()
            || req.endpoint().port() != 443
            || req.method() != "GET"
            || !req.body().is_empty()
            || req.request_target() != format!("{path}?{query}")
            || req.purpose() != Purpose::WeatherCredentialedQuery
            || stamp.payload != Payload::PublicCity
            || !matches!(stamp.binding.actor,Authority::Account{account,principal,..} if account!=0&&principal!=0)
            || stamp.binding.installation == 0
            || stamp.binding.service == 0
            || stamp.binding.secret_revision == 0
            || stamp.expires_at <= Instant::now()
            || self.stamp(&stamp.binding, stamp.task_id, stamp.expires_at)? != *stamp
        {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        Ok(instance)
    }
}
/// No public constructor and no Clone, Debug, Display, Serialize. This is not
/// a ReadPermit; the raw input constructor is exclusively a synthetic test.
struct SecretQuery {
    stamp: RequestStamp,
    instance: u128,
    bytes: SecretBytes,
}
impl SecretQuery {
    #[cfg(test)]
    fn seal_test(
        plan: &WeatherApiPlan,
        stamp: &RequestStamp,
        synthetic: Zeroizing<Vec<u8>>,
    ) -> Result<Self> {
        Ok(Self {
            instance: plan.check_stamp(stamp)?,
            stamp: stamp.clone(),
            bytes: SecretBytes::new(synthetic)?,
        })
    }
    fn exact(&self, plan: &WeatherApiPlan, stamp: &RequestStamp) -> Result<()> {
        if self.instance != plan.check_stamp(stamp)? || &self.stamp != stamp {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        Ok(())
    }
    /// Only future scoped native owner may plumb this private method. Do not
    /// weaken the dial-layer proof to endpoint.tls() or a caller boolean.
    fn write(
        self,
        plan: &WeatherApiPlan,
        stamp: &RequestStamp,
        stream: &mut BoundedStream<'_>,
    ) -> Result<ResponseGuard> {
        self.exact(plan, stamp)?;
        if !stream.exact_tls_origin(ORIGIN) || stream.may_have_sent() {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        let mut sink = TlsSink {
            stream,
            expires: stamp.expires_at,
        };
        sink.check()?;
        let echo = self.bytes.emit(plan.city, &mut sink)?;
        Ok(ResponseGuard {
            stamp: self.stamp,
            instance: self.instance,
            echo,
            header: HeaderState::Pending,
        })
    }
    #[cfg(test)]
    fn simulate_checked_sink(
        self,
        plan: &WeatherApiPlan,
        stamp: &RequestStamp,
        sink: &mut impl CheckedSink,
    ) -> Result<ResponseGuard> {
        self.exact(plan, stamp)?;
        let echo = self.bytes.emit(plan.city, sink)?;
        Ok(ResponseGuard {
            stamp: self.stamp,
            instance: self.instance,
            echo,
            header: HeaderState::Pending,
        })
    }
}
/// Actual production sink checks immutable authenticated recipient and live
/// policy for every fragment, including final flush. No generic Write entry.
struct TlsSink<'s, 'g> {
    stream: &'s mut BoundedStream<'g>,
    expires: Instant,
}
impl CheckedSink for TlsSink<'_, '_> {
    fn check(&mut self) -> Result<()> {
        if Instant::now() >= self.expires || !self.stream.exact_tls_origin(ORIGIN) {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        self.stream.check()
    }
    fn write(&mut self, part: &[u8]) -> Result<usize> {
        Write::write(self.stream, part)
            .map_err(|_| self.stream.io_code().unwrap_or(ec::AI_NETWORK_UNAVAILABLE))
    }
    fn flush(&mut self) -> Result<()> {
        Write::flush(self.stream)
            .map_err(|_| self.stream.io_code().unwrap_or(ec::AI_NETWORK_UNAVAILABLE))
    }
}
#[derive(PartialEq, Eq)]
enum HeaderState {
    Pending,
    Accepted,
    Rejected,
}
/// Secret can only be used for a one-response echo guard after writing. A
/// failed/repeated header check poisons the guard; omission also prevents
/// publication. Future codec integration must pass the actual bounded header,
/// not a synthetic or preselected subset. Normal HTTP parser checks still apply.
struct ResponseGuard {
    stamp: RequestStamp,
    instance: u128,
    echo: EchoBytes,
    header: HeaderState,
}
impl ResponseGuard {
    fn reject_header_echo(&mut self, head: &[u8]) -> Result<()> {
        if std::mem::replace(&mut self.header, HeaderState::Rejected) != HeaderState::Pending {
            return Err(ec::AI_INCOMPATIBLE_RESPONSE);
        }
        if self.stamp.expires_at <= Instant::now() {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        self.echo.reject_header_echo(head)?;
        self.header = HeaderState::Accepted;
        Ok(())
    }
    /// Caller must also repeat real owner/live/cancel/current task guard before
    /// this step and before final delivery. Neither provider body nor Key is
    /// returned, including 4xx/5xx and malformed response.
    fn decode(
        self,
        plan: &WeatherApiPlan,
        stamp: &RequestStamp,
        r: BoundedResponse,
        received_at: i64,
    ) -> Result<WeatherApiForecast> {
        if self.instance != plan.check_stamp(stamp)? || &self.stamp != stamp {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        if self.header != HeaderState::Accepted || r.gzip || r.body.len() > MAX_BODY {
            return Err(ec::AI_INCOMPATIBLE_RESPONSE);
        }
        if !r.body.is_empty() {
            self.echo.reject_body_echo(r.body.as_slice())?;
        }
        match r.status {
            200 => {}
            429 => return Err(ec::AI_RATE_LIMITED),
            _ => return Err(ec::AI_REQUEST_REJECTED),
        }
        let decoded = decode_weatherapi(plan.city, &r.body, received_at)
            .map_err(|_| ec::AI_INCOMPATIBLE_RESPONSE)?;
        plan.check_stamp(stamp)?;
        Ok(decoded)
    }
}
#[cfg(test)]
mod tests;
