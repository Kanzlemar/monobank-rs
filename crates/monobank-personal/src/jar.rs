//! Jar endpoints (unofficial/community-documented).

use serde::Deserialize;

/// Client for unofficial jar endpoints.
#[derive(Debug, Clone)]
pub struct JarClient {
    client: reqwest::Client,
}

impl Default for JarClient {
    fn default() -> Self {
        Self::new()
    }
}

impl JarClient {
    /// Creates a new `JarClient`.
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
        }
    }

    /// Fetches a jar by its long ID (`GET https://api.monobank.ua/bank/jar/{longJarId}`).
    ///
    /// Unofficial endpoint that can change.
    #[doc(alias = "by_long_id")]
    pub async fn by_long_id(&self, long_id: &str) -> Result<JarInfo, Error> {
        let url = format!("https://api.monobank.ua/bank/jar/{}", long_id);
        let resp = self.client.get(&url).send().await?.error_for_status()?;
        let jar = resp.json().await?;
        Ok(jar)
    }

    /// Fetches a jar by its short ID (`POST https://send.monobank.ua/api/handler`).
    ///
    /// send.monobank.ua has tighter limits; users should cache the long ID.
    #[doc(alias = "by_short_id")]
    pub async fn by_short_id(&self, short_id: &str) -> Result<JarInfo, Error> {
        let url = "https://send.monobank.ua/api/handler";
        let body = serde_json::json!({ "clientId": short_id });
        let resp = self.client.post(url).json(&body).send().await?.error_for_status()?;
        let jar = resp.json().await?;
        Ok(jar)
    }
}

/// Jar information structure.
#[derive(Debug, Clone, Deserialize)]
pub struct JarInfo {
    pub id: String,
    #[serde(rename = "sendId")]
    pub send_id: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub currency: u32,
    pub balance: i64,
    pub goal: i64,
}

/// Errors that can occur when calling jar endpoints.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
}
