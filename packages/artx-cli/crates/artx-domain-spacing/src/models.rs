//! Spacing-specific token models.
//!
//! Defines structures for representing spacing tokens, including
//! responsive multipliers and layout use cases.

use serde::{Serialize, Deserialize};
use std::collections::HashMap;

/// Unit for spacing values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SpacingUnit {
    /// Pixels
    Px,
    /// Rem units (relative to font size)
    Rem,
    /// Em units (relative to element font size)
    Em,
}

impl std::fmt::Display for SpacingUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SpacingUnit::Px => write!(f, "px"),
            SpacingUnit::Rem => write!(f, "rem"),
            SpacingUnit::Em => write!(f, "em"),
        }
    }
}

/// A single spacing token.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SpacingToken {
    /// Token name (e.g., "xs", "md", "lg")
    pub name: String,

    /// Optional group name (e.g., "padding", "margin", "gap")
    pub group: Option<String>,

    /// Numeric value (base)
    pub value: f64,

    /// Unit for the value
    pub unit: SpacingUnit,

    /// Computed value as string (e.g., "0.25rem")
    pub computed: String,

    /// Optional description
    pub description: Option<String>,

    /// Responsive multipliers per viewport
    pub responsive_multipliers: Option<HashMap<String, f64>>,

    /// Common use cases for this spacing
    pub use_cases: Option<Vec<String>>,
}

impl SpacingToken {
    /// Create a new spacing token.
    pub fn new(
        name: impl Into<String>,
        value: f64,
        unit: SpacingUnit,
    ) -> Self {
        let computed = format!("{}{}", value, unit);
        Self {
            name: name.into(),
            group: None,
            value,
            unit,
            computed,
            description: None,
            responsive_multipliers: None,
            use_cases: None,
        }
    }

    /// Set the group.
    pub fn with_group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// Set the description.
    pub fn with_description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    /// Add a use case.
    pub fn add_use_case(mut self, use_case: impl Into<String>) -> Self {
        if self.use_cases.is_none() {
            self.use_cases = Some(Vec::new());
        }
        if let Some(uses) = &mut self.use_cases {
            uses.push(use_case.into());
        }
        self
    }

    /// Set responsive multipliers.
    pub fn with_responsive_multipliers(
        mut self,
        multipliers: HashMap<String, f64>,
    ) -> Self {
        self.responsive_multipliers = Some(multipliers);
        self
    }
}

/// Metadata about spacing processing.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SpacingMetadata {
    /// Unit used (px, rem, em)
    pub unit: Option<String>,

    /// Base unit value (e.g., "4px", "0.25rem")
    pub base_unit: Option<String>,

    /// All viewports with responsive multipliers
    pub viewports: Vec<String>,

    /// Min/max spacing found
    pub spacing_range: Option<(String, String)>,

    /// Total number of unique spacing tokens
    pub token_count: usize,

    /// Number of tokens with responsive variants
    pub responsive_tokens: usize,
}

impl SpacingMetadata {
    /// Create new metadata.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a viewport.
    pub fn add_viewport(mut self, viewport: impl Into<String>) -> Self {
        let vp = viewport.into();
        if !self.viewports.contains(&vp) {
            self.viewports.push(vp);
        }
        self
    }

    /// Set unit.
    pub fn with_unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// Set base unit.
    pub fn with_base_unit(mut self, base: impl Into<String>) -> Self {
        self.base_unit = Some(base.into());
        self
    }

    /// Set spacing range.
    pub fn with_spacing_range(
        mut self,
        min: impl Into<String>,
        max: impl Into<String>,
    ) -> Self {
        self.spacing_range = Some((min.into(), max.into()));
        self
    }

    /// Set token count.
    pub fn with_token_count(mut self, count: usize) -> Self {
        self.token_count = count;
        self
    }

    /// Set responsive token count.
    pub fn with_responsive_tokens(mut self, count: usize) -> Self {
        self.responsive_tokens = count;
        self
    }
}

/// Complete spacing token batch.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpacingTokenBatch {
    /// All processed spacing tokens
    pub tokens: Vec<SpacingToken>,

    /// Metadata about the batch
    pub metadata: SpacingMetadata,
}

impl SpacingTokenBatch {
    /// Create a new token batch.
    pub fn new() -> Self {
        Self {
            tokens: Vec::new(),
            metadata: SpacingMetadata::new(),
        }
    }

    /// Add a token to the batch.
    pub fn add_token(mut self, token: SpacingToken) -> Self {
        self.tokens.push(token);
        self
    }

    /// Add multiple tokens.
    pub fn add_tokens(mut self, tokens: Vec<SpacingToken>) -> Self {
        self.tokens.extend(tokens);
        self
    }

    /// Set metadata.
    pub fn with_metadata(mut self, metadata: SpacingMetadata) -> Self {
        self.metadata = metadata;
        self
    }
}

impl Default for SpacingTokenBatch {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spacing_token_new() {
        let token = SpacingToken::new("md", 1.0, SpacingUnit::Rem);
        assert_eq!(token.name, "md");
        assert_eq!(token.value, 1.0);
        assert_eq!(token.unit, SpacingUnit::Rem);
        assert_eq!(token.computed, "1rem");
    }

    #[test]
    fn test_spacing_token_builder() {
        let token = SpacingToken::new("lg", 2.0, SpacingUnit::Rem)
            .with_group("padding")
            .with_description("Large spacing")
            .add_use_case("component margins")
            .add_use_case("container gaps");

        assert_eq!(token.group, Some("padding".to_string()));
        assert_eq!(token.description, Some("Large spacing".to_string()));
        assert_eq!(token.use_cases, Some(vec!["component margins".to_string(), "container gaps".to_string()]));
    }

    #[test]
    fn test_spacing_token_responsive() {
        let mut multipliers = HashMap::new();
        multipliers.insert("mobile".to_string(), 1.0);
        multipliers.insert("desktop".to_string(), 1.5);

        let token = SpacingToken::new("md", 1.0, SpacingUnit::Rem)
            .with_responsive_multipliers(multipliers.clone());

        assert_eq!(token.responsive_multipliers, Some(multipliers));
    }

    #[test]
    fn test_spacing_metadata() {
        let metadata = SpacingMetadata::new()
            .add_viewport("mobile")
            .add_viewport("tablet")
            .add_viewport("desktop")
            .with_unit("rem")
            .with_base_unit("0.25rem")
            .with_token_count(12)
            .with_responsive_tokens(8);

        assert_eq!(metadata.viewports, vec!["mobile", "tablet", "desktop"]);
        assert_eq!(metadata.token_count, 12);
        assert_eq!(metadata.responsive_tokens, 8);
    }

    #[test]
    fn test_spacing_batch() {
        let token1 = SpacingToken::new("xs", 0.25, SpacingUnit::Rem);
        let token2 = SpacingToken::new("md", 1.0, SpacingUnit::Rem);
        let token3 = SpacingToken::new("lg", 2.0, SpacingUnit::Rem);

        let batch = SpacingTokenBatch::new()
            .add_token(token1)
            .add_token(token2)
            .add_token(token3)
            .with_metadata(SpacingMetadata::new().with_token_count(3));

        assert_eq!(batch.tokens.len(), 3);
        assert_eq!(batch.metadata.token_count, 3);
    }

    #[test]
    fn test_spacing_unit_display() {
        assert_eq!(format!("{}", SpacingUnit::Px), "px");
        assert_eq!(format!("{}", SpacingUnit::Rem), "rem");
        assert_eq!(format!("{}", SpacingUnit::Em), "em");
    }
}
