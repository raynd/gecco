use crate::errors::FigmaError;
use crate::types::FigmaVariablesResponse;
use anyhow::{Context, Result};
use reqwest::StatusCode;
use std::thread;
use std::time::Duration;

const BASE_URL: &str = "https://api.figma.com/v1";
const MAX_RETRIES: usize = 3;

#[derive(Debug, Clone)]
pub struct FigmaClientConfig {
    pub token: String,
    pub file_key: String,
    pub published_only: bool,
}

impl FigmaClientConfig {
    pub fn validate(&self) -> Result<()> {
        if self.token.trim().is_empty() {
            return Err(FigmaError::Config { field: "token" }.into());
        }
        if self.file_key.trim().is_empty() {
            return Err(FigmaError::Config { field: "file_key" }.into());
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct FigmaClient {
    http: reqwest::blocking::Client,
    config: FigmaClientConfig,
}

impl FigmaClient {
    pub fn new(config: FigmaClientConfig) -> Result<Self> {
        config.validate()?;

        let http = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(20))
            .build()
            .context("failed to build figma http client")?;

        Ok(Self { http, config })
    }

    pub fn from_env(file_key: String, pat_env: &str, published_only: bool) -> Result<Self> {
        let token = std::env::var(pat_env).map_err(|_| FigmaError::Config { field: "pat_env" })?;
        Self::new(FigmaClientConfig {
            token,
            file_key,
            published_only,
        })
    }

    /// Fetches the raw JSON response body for the configured variables
    /// endpoint. Transport-only: callers (e.g. [`crate::FigmaAdapter`])
    /// perform deserialization/transformation, keeping fetch and parse
    /// concerns separate.
    pub fn fetch_variables_raw(&self) -> Result<String> {
        let endpoint = if self.config.published_only {
            "variables/published"
        } else {
            "variables/local"
        };

        let url = format!("{BASE_URL}/files/{}/{}", self.config.file_key, endpoint);
        let token = self.config.token.clone();

        let mut attempt = 0usize;
        loop {
            attempt += 1;

            let resp = self
                .http
                .get(&url)
                .header("X-Figma-Token", token.as_str())
                .send()
                .with_context(|| format!("failed to call figma variables endpoint: {url}"))?;

            if resp.status() == StatusCode::TOO_MANY_REQUESTS && attempt < MAX_RETRIES {
                let backoff = Duration::from_millis((attempt as u64) * 500);
                thread::sleep(backoff);
                continue;
            }

            if resp.status() == StatusCode::UNAUTHORIZED || resp.status() == StatusCode::FORBIDDEN {
                return Err(FigmaError::Auth {
                    message: format!(
                        "invalid figma credentials (token={})",
                        FigmaError::redact(&token)
                    ),
                }
                .into());
            }

            if resp.status().is_client_error() || resp.status().is_server_error() {
                let status = resp.status().as_u16();
                let body = resp.text().unwrap_or_else(|_| "<unreadable body>".to_string());
                return Err(FigmaError::Api {
                    status,
                    message: body,
                }
                .into());
            }

            return resp.text().map_err(|e| {
                FigmaError::Decode {
                    message: e.to_string(),
                }
                .into()
            });
        }
    }

    /// Convenience wrapper: fetches and deserializes into the typed response
    /// model (used internally/by tests; adapters typically prefer
    /// [`Self::fetch_variables_raw`] + `FigmaAdapter::parse`).
    pub fn fetch_variables(&self) -> Result<FigmaVariablesResponse> {
        let body = self.fetch_variables_raw()?;
        serde_json::from_str(&body).map_err(|e| {
            FigmaError::Decode {
                message: e.to_string(),
            }
            .into()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::FigmaError;

    #[test]
    fn config_validation_rejects_empty_fields() {
        let cfg = FigmaClientConfig {
            token: "".into(),
            file_key: "".into(),
            published_only: false,
        };

        assert!(cfg.validate().is_err());
    }

    #[test]
    fn redaction_obscures_secret() {
        let redacted = FigmaError::redact("figd_abcdefghijklmnopqrstuvwxyz");
        assert!(redacted.starts_with("figd"));
        assert!(redacted.contains('…'));
        assert!(!redacted.contains("abcdefghijklmnopqrstuvwxyz"));
    }
}
