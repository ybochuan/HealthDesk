//! Native-only, exact-request credential headers. No generic header or secret constructor.
use super::{write_part, WireError};
use crate::network_policy::{
    credentials::SendSecret,
    endpoint::{FrozenRequest, ProbeProtocol, ProbeStage},
    grants::{Authority, Payload, Purpose, RequestStamp},
};
use crate::p4_ai_registry::{AuthKind, ServiceTarget};
use crate::{error_codes as ec, Result};
use std::{cell::Cell, io::Write, sync::Arc, time::Instant};
use zeroize::Zeroizing;

// Intentionally not Debug/Display/Clone/Serialize. No shared header map, no formatted copy
// of the secret. The source bytes are consumed directly and get wiped on Drop.
pub(crate) struct HeaderAuth {
    digest: [u8; 32],
    instance: Option<Arc<()>>,
    qweather_instance: Option<u128>,
    spent: Cell<bool>,
    expires_at: Option<Instant>,
    protocol: Option<ProbeProtocol>,
    form: SecretForm,
}
enum SecretForm {
    None,
    Bearer(Zeroizing<Vec<u8>>),
    ApiKey(Zeroizing<Vec<u8>>),
    #[cfg(any(
        test,
        all(
            windows,
            debug_assertions,
            feature = "p4-weather-commercial-live-candidate"
        )
    ))]
    QWeatherKey(Zeroizing<Vec<u8>>),
}

impl HeaderAuth {
    fn seal(
        req: &FrozenRequest,
        form: SecretForm,
        expires_at: Option<Instant>,
    ) -> std::result::Result<Self, WireError> {
        let (protocol, instance) = match req.analysis_auth() {
            Some((_, protocol, instance)) => (protocol, instance),
            None if matches!(
                req.probe_stage(),
                Some(ProbeStage::ListModels | ProbeStage::SyntheticInference)
            ) =>
            {
                (
                    req.probe_protocol().ok_or(WireError::Incompatible)?,
                    req.probe_instance().ok_or(WireError::Incompatible)?,
                )
            }
            None => return Err(WireError::Incompatible),
        };
        Ok(Self {
            digest: req.digest(),
            instance: Some(Arc::clone(instance)),
            qweather_instance: None,
            spent: Cell::new(false),
            expires_at,
            protocol: Some(protocol),
            form,
        })
    }
    pub(crate) fn no_key(req: &FrozenRequest) -> std::result::Result<Self, WireError> {
        if req.probe_auth_kind() != Some(AuthKind::NoKey) {
            return Err(WireError::Incompatible);
        }
        Self::seal(req, SecretForm::None, None)
    }
    pub(crate) fn from_secret(
        req: &FrozenRequest,
        stamp: &RequestStamp,
        recipient: &ServiceTarget,
        secret: SendSecret,
    ) -> Result<Self> {
        if stamp.expires_at <= Instant::now()
            || stamp.payload != Payload::SyntheticProbe
            || stamp.binding.purpose != Purpose::AiModelTest
            || stamp.request_digest != req.digest()
            || !req.matches_service(recipient)
            || !matches!(
                req.probe_stage(),
                Some(ProbeStage::ListModels | ProbeStage::SyntheticInference)
            )
            || recipient.auth_kind() == AuthKind::NoKey
        {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        Self::seal_secret(req, secret.consume_for(stamp, recipient)?, stamp.expires_at)
    }
    fn exact_analysis(
        req: &FrozenRequest,
        stamp: &RequestStamp,
        recipient: &ServiceTarget,
    ) -> Result<()> {
        if !req.is_analysis_for(recipient)
            || stamp.binding.purpose != Purpose::AiAnalysis
            || !matches!(stamp.binding.actor, Authority::Member { .. })
            || stamp.payload != Payload::ConfirmedFacts
            || stamp.expires_at <= Instant::now()
            || req.stamp(&stamp.binding, stamp.task_id, stamp.expires_at)? != *stamp
        {
            Err(ec::AI_AUTHORIZATION_CHANGED)
        } else {
            Ok(())
        }
    }
    pub(crate) fn analysis_no_key(
        req: &FrozenRequest,
        stamp: &RequestStamp,
        recipient: &ServiceTarget,
    ) -> Result<Self> {
        Self::exact_analysis(req, stamp, recipient)?;
        if recipient.auth_kind() != AuthKind::NoKey {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        Self::seal(req, SecretForm::None, Some(stamp.expires_at))
            .map_err(|_| ec::AI_AUTHORIZATION_CHANGED)
    }
    pub(crate) fn analysis_from_secret(
        req: &FrozenRequest,
        stamp: &RequestStamp,
        recipient: &ServiceTarget,
        secret: SendSecret,
    ) -> Result<Self> {
        Self::exact_analysis(req, stamp, recipient)?;
        if recipient.auth_kind() == AuthKind::NoKey {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        Self::seal_secret(req, secret.consume_for(stamp, recipient)?, stamp.expires_at)
    }
    // Private, so only the checked OS-secret path above can supply bytes outside this module.
    fn seal_secret(
        req: &FrozenRequest,
        secret: Zeroizing<Vec<u8>>,
        expires_at: Instant,
    ) -> Result<Self> {
        if secret.is_empty() || secret.len() > 2560 || !secret.iter().all(u8::is_ascii_graphic) {
            return Err(ec::AI_INVALID_PARAMETERS);
        }
        let form = match req
            .analysis_auth()
            .map(|a| a.0)
            .or_else(|| req.probe_auth_kind())
        {
            Some(AuthKind::Bearer) => {
                // RFC 6750 b64token (padding, if present, is terminal).
                let n = secret
                    .iter()
                    .position(|b| *b == b'=')
                    .unwrap_or(secret.len());
                if n == 0
                    || !secret[..n].iter().all(|b| {
                        b.is_ascii_alphanumeric()
                            || matches!(b, b'-' | b'.' | b'_' | b'~' | b'+' | b'/')
                    })
                    || !secret[n..].iter().all(|b| *b == b'=')
                {
                    return Err(ec::AI_INVALID_PARAMETERS);
                }
                SecretForm::Bearer(secret)
            }
            Some(AuthKind::AnthropicKey)
                if req
                    .analysis_auth()
                    .map(|a| a.1)
                    .or_else(|| req.probe_protocol())
                    == Some(ProbeProtocol::Messages) =>
            {
                SecretForm::ApiKey(secret)
            }
            _ => return Err(ec::AI_AUTHORIZATION_CHANGED),
        };
        Self::seal(req, form, Some(expires_at)).map_err(|_| ec::AI_AUTHORIZATION_CHANGED)
    }
    pub(super) fn take(&self, req: &FrozenRequest) -> std::result::Result<(), WireError> {
        let same_instance = match (&self.instance, self.qweather_instance) {
            (None, Some(q)) => req.qweather_instance() == Some(q),
            (Some(ai), None) => {
                req.qweather_instance().is_none()
                    && req
                        .probe_instance()
                        .or_else(|| req.analysis_auth().map(|a| a.2))
                        .is_some_and(|instance| Arc::ptr_eq(instance, ai))
            }
            _ => false,
        };
        if self.digest != req.digest()
            || !same_instance
            || self
                .expires_at
                .is_some_and(|expires| expires <= Instant::now())
            || self.spent.replace(true)
        {
            return Err(WireError::Incompatible);
        }
        Ok(())
    }
    pub(super) fn write<W: Write>(&self, w: &mut W) -> std::result::Result<(), WireError> {
        // Pinned Messages API revision used by the stage-one validator, not "latest".
        // https://platform.claude.com/docs/en/api/versioning
        if self.protocol == Some(ProbeProtocol::Messages) {
            write_part(w, crate::network_policy::endpoint::ANTHROPIC_VERSION_HEADER)?;
        }
        let (key_prefix, value): (&[u8], &[u8]) = match &self.form {
            SecretForm::None => return Ok(()),
            SecretForm::Bearer(s) => (b"Authorization: Bearer ", s),
            SecretForm::ApiKey(s) => (b"x-api-key: ", s),
            #[cfg(any(
                test,
                all(
                    windows,
                    debug_assertions,
                    feature = "p4-weather-commercial-live-candidate"
                )
            ))]
            SecretForm::QWeatherKey(s) => (b"X-QW-Api-Key: ", s),
        };
        write_part(w, key_prefix)?;
        write_part(w, value)?;
        write_part(w, b"\r\n")
    }
    // Production weather keys are accepted only from the separate native one-use
    // credential path, never an AI SendSecret or generic header map.
    #[cfg(any(
        test,
        all(
            windows,
            debug_assertions,
            feature = "p4-weather-commercial-live-candidate"
        )
    ))]
    pub(in crate::network_policy) fn qweather_from_secret(
        req: &FrozenRequest,
        stamp: &RequestStamp,
        secret: crate::network_policy::credentials::WeatherSendSecret,
    ) -> Result<Self> {
        crate::require_legacy_weather_access()?;
        use crate::p4_weather_credentials::WeatherCredentialProvider;
        Self::seal_qweather(
            req,
            stamp,
            secret.consume_for(
                stamp,
                WeatherCredentialProvider::Qweather,
                req.endpoint().host(),
            )?,
        )
    }
    #[cfg(test)]
    pub(in crate::network_policy) fn qweather_synthetic(
        req: &FrozenRequest,
        stamp: &RequestStamp,
        secret: Zeroizing<Vec<u8>>,
    ) -> Result<Self> {
        Self::seal_qweather(req, stamp, secret)
    }
    #[cfg(any(
        test,
        all(
            windows,
            debug_assertions,
            feature = "p4-weather-commercial-live-candidate"
        )
    ))]
    fn seal_qweather(
        req: &FrozenRequest,
        stamp: &RequestStamp,
        secret: Zeroizing<Vec<u8>>,
    ) -> Result<Self> {
        crate::require_legacy_weather_access()?;
        let q = req
            .qweather_instance()
            .ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
        if stamp.binding.purpose != Purpose::WeatherCredentialedQuery
            || stamp.payload != Payload::PublicCity
            || !matches!(stamp.binding.actor, Authority::Account { .. })
            || stamp.binding.endpoint_revision == 0
            || stamp.binding.secret_revision == 0
            || stamp.binding.installation == 0
            || stamp.binding.service
                != crate::p4_weather_credentials::WeatherCredentialProvider::Qweather.service()
            || stamp.expires_at <= Instant::now()
            || req.stamp(&stamp.binding, stamp.task_id, stamp.expires_at)? != *stamp
        {
            return Err(ec::AI_AUTHORIZATION_CHANGED);
        }
        if secret.is_empty() || secret.len() > 128 || !secret.iter().all(u8::is_ascii_alphanumeric)
        {
            return Err(ec::AI_INVALID_PARAMETERS);
        }
        Ok(Self {
            digest: req.digest(),
            instance: None,
            qweather_instance: Some(q),
            spent: Cell::new(false),
            expires_at: Some(stamp.expires_at),
            protocol: None,
            form: SecretForm::QWeatherKey(secret),
        })
    }
    #[cfg(any(
        test,
        all(
            windows,
            debug_assertions,
            feature = "p4-weather-commercial-live-candidate"
        )
    ))]
    pub(super) fn reject_qweather_header_echo(
        &self,
        head: &[u8],
    ) -> std::result::Result<(), WireError> {
        let SecretForm::QWeatherKey(key) = &self.form else {
            return Err(WireError::Incompatible);
        };
        if key.is_empty() || head.windows(key.len()).any(|v| v == key.as_slice()) {
            Err(WireError::Incompatible)
        } else {
            Ok(())
        }
    }
    /// Only the specialized weather transport retains this header through response read.
    /// Ordinary AI keys still drop immediately after the write.
    #[cfg(any(
        test,
        all(
            windows,
            debug_assertions,
            feature = "p4-weather-commercial-live-candidate"
        )
    ))]
    pub(in crate::network_policy) fn reject_qweather_echo(
        &self,
        response: &mut super::BoundedResponse,
    ) -> std::result::Result<(), WireError> {
        let SecretForm::QWeatherKey(key) = &self.form else {
            return Err(WireError::Incompatible);
        };
        super::reject_weather_echo(response, key)
    }
    #[cfg(test)]
    pub(super) fn synthetic(req: &FrozenRequest, secret: &[u8]) -> Result<Self> {
        Self::seal_secret(
            req,
            Zeroizing::new(secret.to_vec()),
            Instant::now() + std::time::Duration::from_secs(10),
        )
    }
}
