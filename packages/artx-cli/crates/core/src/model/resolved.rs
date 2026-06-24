//! Resolved token type.

use serde::{Deserialize, Serialize};

use super::token::{TokenType, TokenValue};

/// A resolved token after alias/reference resolution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolvedToken {
    /// Full hierarchical path (e.g., "colors.primary.base")
    pub path: String,
    /// Name segment (last component of path)
    pub name: String,
    /// Token type
    pub token_type: TokenType,
    /// Resolved value (no unresolved references)
    pub value: TokenValue,
    /// Optional viewport/mode for responsive tokens (artx extension)
    pub scope: Option<String>,
    /// Description
    pub description: Option<String>,
}
