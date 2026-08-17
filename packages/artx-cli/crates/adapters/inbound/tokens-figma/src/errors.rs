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
