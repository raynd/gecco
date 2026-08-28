use crate::errors::FigmaError;
use crate::types::FigmaVariablesResponse;
use anyhow::{Context, Result};
use reqwest::StatusCode;
use std::thread;
use std::time::Duration;

/// Default Figma REST API base URL. Overridable via
/// [`FigmaClientConfig::base_url`] (e.g. `source.figma.base_url` in config)
/// for testing against a mock server or an enterprise/proxy endpoint.
pub const DEFAULT_BASE_URL: &str = "https://api.figma.com/v1";
const MAX_RETRIES: usize = 3;

#[derive(Debug, Clone)]
pub struct FigmaClientConfig {
    pub token: String,
    pub file_key: String,
    pub published_only: bool,
    /// Figma REST API base URL. Defaults to [`DEFAULT_BASE_URL`] when empty.
    pub base_url: String,
}

impl FigmaClientConfig {
    pub fn validate(&self) -> Result<()> {
        // A live fetch requires a token; the adapter no longer supports
        // offline fixtures, so the PAT is always mandatory.
        if self.token.trim().is_empty() {
            return Err(FigmaError::Config { field: "token" }.into());
        }
        if self.file_key.trim().is_empty() {
            return Err(FigmaError::Config { field: "file_key" }.into());
        }
        Ok(())
    }

    fn effective_base_url(&self) -> &str {
        if self.base_url.trim().is_empty() {
            DEFAULT_BASE_URL
        } else {
            self.base_url.trim_end_matches('/')
        }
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
        Self::from_env_with_base_url(file_key, pat_env, published_only, String::new())
    }

    /// Same as [`Self::from_env`], but with an explicit (optional) base URL
    /// override; pass an empty string to use [`DEFAULT_BASE_URL`].
    pub fn from_env_with_base_url(
        file_key: String,
        pat_env: &str,
        published_only: bool,
        base_url: String,
    ) -> Result<Self> {
        let token = match std::env::var(pat_env) {
            Ok(value) if value.trim().is_empty() => {
                return Err(FigmaError::PatEmpty {
                    name: pat_env.to_string(),
                }
                .into())
            }
            Ok(value) => value,
            Err(_) => {
                return Err(FigmaError::PatEnvNotSet {
                    name: pat_env.to_string(),
                }
                .into())
            }
        };
        Self::new(FigmaClientConfig {
            token,
            file_key,
            published_only,
            base_url,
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

        let base_url = self.config.effective_base_url();
        let url = format!("{base_url}/files/{}/{}", self.config.file_key, endpoint);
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
                let body = resp
                    .text()
                    .unwrap_or_else(|_| "<unreadable body>".to_string());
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
            base_url: String::new(),
        };

        assert!(cfg.validate().is_err());
    }

    #[test]
    fn effective_base_url_defaults_when_empty() {
        let cfg = FigmaClientConfig {
            token: "t".into(),
            file_key: "f".into(),
            published_only: false,
            base_url: String::new(),
        };
        assert_eq!(cfg.effective_base_url(), DEFAULT_BASE_URL);
    }

    #[test]
    fn effective_base_url_uses_override_and_trims_trailing_slash() {
        let cfg = FigmaClientConfig {
            token: "t".into(),
            file_key: "f".into(),
            published_only: false,
            base_url: "https://figma.internal.example.com/v1/".into(),
        };
        assert_eq!(
            cfg.effective_base_url(),
            "https://figma.internal.example.com/v1"
        );
    }

    #[test]
    fn redaction_obscures_secret() {
        let redacted = FigmaError::redact("figd_abcdefghijklmnopqrstuvwxyz");
        assert!(redacted.starts_with("figd"));
        assert!(redacted.contains('…'));
        assert!(!redacted.contains("abcdefghijklmnopqrstuvwxyz"));
    }

    #[test]
    fn base_url_override_actually_routes_requests_to_it() {
        // This test binds a local mock HTTP server. Skip gracefully when the
        // environment forbids binding a local port (e.g. a restricted sandbox);
        // in a normal environment or CI the probe succeeds and the full routing
        // assertion below runs, so the test stays full-strength where it matters.
        if std::net::TcpListener::bind("127.0.0.1:0").is_err() {
            eprintln!(
                "skipping base_url_override test: cannot bind a local port in this environment"
            );
            return;
        }

        let mut server = mockito::Server::new();
        let mock = server
            .mock("GET", "/v1/files/test-file/variables/local")
            .match_header("X-Figma-Token", "test-token")
            .with_status(200)
            .with_body(
                r#"{"status":200,"error":false,"meta":{"variableCollections":{},"variables":{}}}"#,
            )
            .create();

        let client = FigmaClient::new(FigmaClientConfig {
            token: "test-token".into(),
            file_key: "test-file".into(),
            published_only: false,
            base_url: format!("{}/v1", server.url()),
        })
        .expect("client should build");

        let body = client
            .fetch_variables_raw()
            .expect("request should succeed against mock server");

        mock.assert();
        assert!(body.contains("\"status\":200"));
    }
}
