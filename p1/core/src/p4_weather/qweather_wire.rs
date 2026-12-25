//! QWeather official alert host grammar and bounded gzip candidate. NO network,
//! credentials, arbitrary URL input, IPC or changes to shared HTTP transport.
//! https://dev.qweather.com/en/docs/configuration/api-host/
//! https://dev.qweather.com/en/docs/api/warning/weather-alert/
//! https://dev.qweather.com/en/docs/best-practices/gzip/
//! Syntax does not establish ownership, terms acceptance, TLS connection or
//! provider authorization. Future runtime must bind the exact origin to its own
//! reviewed native credential, policy revision and consent.
use super::model::{valid, WeatherError};
use super::open_meteo::PublicCity;
use flate2::bufread::GzDecoder;
use std::io::Read;

/// Max compressed HTTP body bytes, before constructing the decompressor.
/// Future transport must enforce this before allocation/receipt, not just here.
pub(crate) const MAX_GZIP_BYTES: usize = 64 * 1024;
/// Independent limit for expanded bytes; same ceiling as the alert JSON decoder.
pub(crate) const MAX_JSON_BYTES: usize = 128 * 1024;

/// No formatting/serialization trait: the account-specific host is not a log or
/// IPC field. Input is a canonical bare DNS hostname, not a URL.
pub(crate) struct DedicatedHost(String);
impl DedicatedHost {
    pub(crate) fn parse(host: &str) -> Result<Self, WeatherError> {
        valid(host.len() <= 253)?;
        let prefix = host
            .strip_suffix(".qweatherapi.com")
            .ok_or(WeatherError::Invalid)?;
        let mut labels = 0;
        for label in prefix.split('.') {
            labels += 1;
            // Narrowly support the one-label request example and the two-label
            // assigned-host example. Do not assume undocumented label formats.
            // This rejects mixed case, IPs, IDNA/percent encodings; no URL parser
            // is allowed to normalize ambiguous input into an accepted host.
            valid(
                labels <= 2
                    && (1..=63).contains(&label.len())
                    && label
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()),
            )?;
        }
        Ok(Self(host.to_owned()))
    }
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
    /// Single public gazetteer reference point. No free-form coordinates, time,
    /// language, query parameters or user-selected path. UTC is API default.
    pub(crate) fn alert_at(&self, city: PublicCity) -> AlertRequest<'_> {
        AlertRequest { host: self, city }
    }
}

/// Sole constructor is DedicatedHost::alert_at. No arbitrary request target,
/// body, credential or redirect can be inserted by an input DTO.
pub(crate) struct AlertRequest<'a> {
    host: &'a DedicatedHost,
    city: PublicCity,
}
impl AlertRequest<'_> {
    pub(crate) fn host(&self) -> &str {
        self.host.as_str()
    }
    pub(crate) fn method(&self) -> &'static str {
        "GET"
    }
    pub(crate) fn origin(&self) -> String {
        format!("https://{}", self.host())
    }
    pub(crate) fn path(&self) -> String {
        let (lat, lon) = self.city.rounded_hundredths();
        format!(
            "/weatheralert/v1/current/{}.{:02}/{}.{:02}",
            lat / 100,
            lat % 100,
            lon / 100,
            lon % 100
        )
    }
    pub(crate) fn url(&self) -> String {
        format!("{}{}", self.origin(), self.path())
    }
}

/// Decode exactly one complete RFC1952 member, not a negotiated HTTP parser.
/// Native caller must already have checked a single supported Content-Encoding;
/// this never sniffs or recursively decompresses, and does not enable gzip in
/// the shared transport. CRC32/footer size and EOS are checked by GzDecoder.
/// bufread decoder (not read or multi decoder) leaves any unread trailing bytes
/// observable. A full cap still triggers one additional read to establish EOF.
pub(crate) fn decompress_gzip(body: &[u8]) -> Result<Vec<u8>, WeatherError> {
    valid(!body.is_empty() && body.len() <= MAX_GZIP_BYTES)?;
    let mut decoder = GzDecoder::new(body);
    let mut output = Vec::with_capacity(MAX_JSON_BYTES);
    let mut chunk = [0u8; 4096];
    loop {
        let remaining = MAX_JSON_BYTES - output.len();
        let want = (remaining + 1).min(chunk.len());
        let n = decoder
            .read(&mut chunk[..want])
            .map_err(|_| WeatherError::Invalid)?;
        valid(n <= remaining)?;
        if n == 0 {
            break;
        }
        output.extend_from_slice(&chunk[..n]);
    }
    // Empty bodies are not a weather JSON response. Reject all extra bytes,
    // including zero padding and concatenated empty or nonempty gzip members.
    valid(!output.is_empty() && decoder.into_inner().is_empty())?;
    Ok(output)
}

#[cfg(test)]
#[path = "qweather_wire_tests.rs"]
mod tests;
