use reqwest::StatusCode;
use serde::de::DeserializeOwned;
use serde_json::Error as SerdeError;
use std::time::Duration;

mod models;

pub use models::{Decision, DecisionsQuery, DeleteDecisionResponse};

#[derive(Debug, thiserror::Error)]
pub enum LapiError {
    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("unexpected status {status} from lapi: {body}")]
    UnexpectedStatus { status: StatusCode, body: String },
    #[error("failed to decode lapi response ({status}): {source} | body: {body}")]
    Decode {
        status: StatusCode,
        body: String,
        source: SerdeError,
    },
}

#[derive(Clone)]
pub struct LapiClient {
    base_url: String,
    token: String,
    http: reqwest::Client,
}

impl LapiClient {
    pub fn new(base_url: impl Into<String>, token: impl Into<String>) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .expect("reqwest client");
        let base_url = normalize_base_url(base_url.into());
        Self {
            base_url,
            token: token.into(),
            http,
        }
    }

    pub async fn get_decisions(&self, query: &DecisionsQuery) -> Result<Vec<Decision>, LapiError> {
        let url = format!("{}/decisions", self.base_url);
        self.get_json_default(&url, query).await
    }

    pub async fn delete_decisions(
        &self,
        query: &DecisionsQuery,
    ) -> Result<DeleteDecisionResponse, LapiError> {
        let url = format!("{}/decisions", self.base_url);
        self.delete_json(&url, query).await
    }

    async fn get_json_default<T: DeserializeOwned + Default, Q: serde::Serialize>(
        &self,
        url: &str,
        query: &Q,
    ) -> Result<T, LapiError> {
        let response = self
            .http
            .get(url)
            .header("X-Api-Key", &self.token)
            .query(query)
            .send()
            .await?;
        let status = response.status();
        let body = response.text().await?;
        if !status.is_success() {
            return Err(LapiError::UnexpectedStatus { status, body });
        }
        if body.trim() == "null" {
            return Ok(T::default());
        }
        serde_json::from_str(&body).map_err(|source| LapiError::Decode {
            status,
            body,
            source,
        })
    }

    async fn delete_json<T: DeserializeOwned, Q: serde::Serialize>(
        &self,
        url: &str,
        query: &Q,
    ) -> Result<T, LapiError> {
        let response = self
            .http
            .delete(url)
            .header("X-Api-Key", &self.token)
            .query(query)
            .send()
            .await?;
        let status = response.status();
        let body = response.text().await?;
        if !status.is_success() {
            return Err(LapiError::UnexpectedStatus { status, body });
        }
        serde_json::from_str(&body).map_err(|source| LapiError::Decode {
            status,
            body,
            source,
        })
    }
}

fn normalize_base_url(mut base_url: String) -> String {
    base_url = base_url.trim_end_matches('/').to_string();
    if base_url.ends_with("/v1") {
        return base_url;
    }
    format!("{base_url}/v1")
}
