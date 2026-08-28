use thiserror::Error;

#[derive(Debug, Error)]
pub enum FigmaError {
    #[error("authentication failed: {message}")]
    Auth { message: String },

    #[error("request failed: {message}")]
    Request { message: String },

    #[error("api error ({status}): {message}")]
    Api { status: u16, message: String },

    #[error("response decode failed: {message}")]
    Decode { message: String },

    /// The environment variable named by `source.figma.pat_env` is not set.
    #[error("PAT environment variable '{name}' is not set (source.figma.pat_env) — export it and re-run")]
    PatEnvNotSet { name: String },

    /// The PAT environment variable is set but resolves to an empty value.
    #[error("Figma PAT is empty — environment variable '{name}' (source.figma.pat_env) must contain a personal access token")]
    PatEmpty { name: String },

    #[error("missing required config: {field}")]
    Config { field: &'static str },
}

impl FigmaError {
    pub fn redact(secret: &str) -> String {
        if secret.len() <= 8 {
            return "[REDACTED]".to_string();
        }

        let head = &secret[..4];
        let tail = &secret[secret.len() - 2..];
        format!("{head}…{tail}")
    }
}
