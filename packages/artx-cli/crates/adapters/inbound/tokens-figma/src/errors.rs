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

    #[error("PAT environment variable '{name}' is not set (source.figma.pat_env) — export it and re-run")]
    PatEnvNotSet { name: String },

    /// The configured PAT is empty or whitespace-only.
    #[error("Figma PAT is empty — environment variable '{name}' (source.figma.pat_env) must contain a personal access token")]
    PatEmpty { name: String },

    #[error("configured Figma collection(s) {requested:?} not available in the API response. Available collections: {available:?}. Update source.figma.collection or source.figma.collections to match the API names exactly.")]
    MissingCollections {
        requested: Vec<String>,
        available: Vec<String>,
    },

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
