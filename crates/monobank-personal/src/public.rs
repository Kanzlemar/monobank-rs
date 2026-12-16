//! Public endpoints: currency rates and server key.

use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
k256::elliptic_curve::sec1::ToEncodedPoint;
use serde::Deserialize;
use time::OffsetDateTime;

/// Client for token-free public endpoints.
#[derive(Debug, Clone)]
pub struct PublicClient {
    client: reqwest::Client,
    base_url: String,
}

impl Default for PublicClient {
    fn default() -> Self {
        Self::new()
    }
}

impl PublicClient {
    /// Creates a new `PublicClient`.
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: "https://api.api.monobank.ua".to_string(),
        }
    }

    /// Fetches currency rates (`GET /bank/currency`).
    ///
    /// Cached by the bank for 5 minutes and rate-limited.
    /// Official docs: <https://api.monobank.ua/docs/#tag/Public/pers_currency>
    #[doc(alias = "rates")]
    pub async fn rates(&self) -> Result<Rates, Error> {
        let url = format!("{}/bank/currency", self.base_url);
        let resp = self.client.get(&url).send().await?.error_for_status()?;
        let list: Vec<Rate> = resp.json().await?;
        Ok(Rates { rates: list })
    }

    /// Fetches the bank's public key (`GET /bank/sync`).
    ///
    /// Official docs: <https://api.monobank.ua/docs/#tag/Public/pers_sync>
    #[doc(alias = "server_key")]
    pub async fn server_key(&self) -> Result<ServerKey, Error> {
        let url = format!("{}/bank/sync", self.base_url);
        let resp = self.client.get(&url).send().await?.error_for_status()?;
        let raw: RawServerKey = resp.json().await?;
        let decoded = BASE64.decode(&raw.server_pub_key)?;
        let public_key = k256::PublicKey::from_sec1_bytes(&decoded)
            .map_err(|e| Error::InvalidPublicKey(e.to_string()))?;
        let server_time = OffsetDateTime::from_unix_timestamp_nanos(
            i128::from(raw.server_time_msec) * 1_000_000,
        )
        .map_err(|_| Error::InvalidTimestamp(raw.server_time_msec))?;
        Ok(ServerKey {
            key_id: raw.server_key_id,
            public_key,
            server_time,
        })
    }
}

/// Currency rate entry.
#[derive(Debug, Clone, Deserialize)]
pub struct Rate {
    #[serde(rename = "currencyCodeA")]
    pub currency_code_a: u32,
    #[serde(rename = "currencyCodeB")]
    pub currency_code_b: u32,
    pub date: i64,
    #[serde(rename = "rateBuy")]
    pub rate_buy: Option<f64>,
    #[serde(rename = "rateSell")]
    pub rate_sell: Option<f64>,
    #[serde(rename = "rateCross")]
    pub rate_cross: Option<f64>,
}

/// A collection of currency rates.
#[derive(Debug, Clone)]
pub struct Rates {
    pub rates: Vec<Rate>,
}

/// Server key information.
#[derive(Debug, Clone)]
pub struct ServerKey {
    pub key_id: String,
    pub public_key: k256::PublicKey,
    pub server_time: OffsetDateTime,
}

#[derive(Debug, Deserialize)]
struct RawServerKey {
    #[serde(rename = "serverKeyId")]
    server_key_id: String,
    #[serde(rename = "serverPubKey")]
    server_pub_key: String,
    #[serde(rename = "serverTimeMsec")]
    server_time_msec: u64,
}

/// Errors that can occur when calling public endpoints.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Base64 decode error: {0}")]
    Base64(#[from] base64::DecodeError),
    #[error("Invalid public key: {0}")]
    InvalidPublicKey(String),
    #[error("Invalid timestamp: {0}")]
    InvalidTimestamp(u64),
}
