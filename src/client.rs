use anyhow::{Context, Result};
use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderValue};
use reqwest::{Client, Response, StatusCode};

use crate::config::{AuthMethod, Config};

#[derive(Debug, Clone)]
pub struct DtClient {
    client: Client,
    pub base_url: String,
}

impl DtClient {
    pub fn new(config: &Config) -> Result<Self> {
        let mut headers = HeaderMap::new();
        match &config.auth {
            AuthMethod::ApiKey(key) => {
                headers.insert(
                    "X-API-Key",
                    HeaderValue::from_str(key).context("Invalid API key")?,
                );
            }
            AuthMethod::BearerToken(token) => {
                headers.insert(
                    AUTHORIZATION,
                    HeaderValue::from_str(&format!("Bearer {token}"))
                        .context("Invalid bearer token")?,
                );
            }
        }

        let client = Client::builder()
            .default_headers(headers)
            .build()
            .context("Failed to build HTTP client")?;

        Ok(DtClient {
            client,
            base_url: config.base_url.clone(),
        })
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    pub async fn get(&self, path: &str) -> Result<Response> {
        let resp = self
            .client
            .get(self.url(path))
            .send()
            .await
            .context("HTTP GET request failed")?;
        check_status(resp).await
    }

    pub async fn get_with_query<T: serde::Serialize + ?Sized>(
        &self,
        path: &str,
        query: &T,
    ) -> Result<Response> {
        let resp = self
            .client
            .get(self.url(path))
            .query(query)
            .send()
            .await
            .context("HTTP GET request failed")?;
        check_status(resp).await
    }

    #[allow(dead_code)]
    pub async fn post<T: serde::Serialize>(&self, path: &str, body: &T) -> Result<Response> {
        let resp = self
            .client
            .post(self.url(path))
            .json(body)
            .send()
            .await
            .context("HTTP POST request failed")?;
        check_status(resp).await
    }

    pub async fn put<T: serde::Serialize>(&self, path: &str, body: &T) -> Result<Response> {
        let resp = self
            .client
            .put(self.url(path))
            .json(body)
            .send()
            .await
            .context("HTTP PUT request failed")?;
        check_status(resp).await
    }

    pub async fn delete(&self, path: &str) -> Result<Response> {
        let resp = self
            .client
            .delete(self.url(path))
            .send()
            .await
            .context("HTTP DELETE request failed")?;
        check_status(resp).await
    }
}

async fn check_status(resp: Response) -> Result<Response> {
    let status = resp.status();
    if status.is_success() {
        return Ok(resp);
    }

    let url = resp.url().clone();
    let body = resp.text().await.unwrap_or_default();
    let body_truncated = if body.len() > 500 {
        format!("{}... (truncated)", &body[..500])
    } else {
        body
    };

    match status {
        StatusCode::UNAUTHORIZED => {
            anyhow::bail!("Unauthorized (401): Check your API key or token. {url}")
        }
        StatusCode::FORBIDDEN => {
            anyhow::bail!("Forbidden (403): Insufficient permissions. {url}")
        }
        StatusCode::NOT_FOUND => anyhow::bail!("Not Found (404): {url}"),
        StatusCode::CONFLICT => anyhow::bail!("Conflict (409): {body_truncated}"),
        _ => anyhow::bail!("HTTP {status}: {body_truncated} ({url})"),
    }
}
