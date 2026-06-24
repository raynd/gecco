//! Parser-specific error types.

use thiserror::Error;

#[derive(Error, Debug)]
pub enum ParseError {
    #[error("Invalid JSON: {0}")]
    InvalidJson(String),

    #[error("Invalid YAML: {0}")]
    InvalidYaml(String),

    #[error("Missing required field: {0}")]
    MissingField(String),

    #[error("Invalid token type: {0}")]
    InvalidTokenType(String),

    #[error("Invalid token value: {0}")]
    InvalidTokenValue(String),

    #[error("Reference resolution failed: {0}")]
    UnresolvedReference(String),

    #[error("Circular reference detected: {0}")]
    CircularReference(String),
}
