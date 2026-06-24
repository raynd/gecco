//! Typography-specific token models.
//!
//! Defines structures for representing typography tokens, including
//! font scales, responsive multipliers, and metadata.

use serde::{Serialize, Deserialize};
use std::collections::HashMap;

/// A single typography token with computed values.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TypographyToken {
    /// Token name (e.g., "heading-1", "body-sm")
    pub name: String,

    /// Optional group name for organization
    pub group: Option<String>,

    /// Step in the modular scale (e.g., -1, 0, 1, 2)
    pub step: i32,

    /// Base font size (e.g., "1rem", "16px")
    pub base: String,

    /// Font family name or reference
    pub font_family: String,

    /// Font weight (100-900)
    pub font_weight: u32,

    /// Font size at each viewport (computed or specified)
    pub sizes: HashMap<String, String>,

    /// Line height (unitless or with units)
    pub line_height: String,

    /// Optional letter spacing
    pub letter_spacing: Option<String>,

    /// Optional responsive multipliers per viewport
    pub responsive_multipliers: Option<HashMap<String, f64>>,
}

impl TypographyToken {
    /// Create a new typography token.
    pub fn new(
        name: impl Into<String>,
        step: i32,
        font_family: impl Into<String>,
        font_weight: u32,
        line_height: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            group: None,
            step,
            base: "1rem".to_string(),
            font_family: font_family.into(),
            font_weight,
            sizes: HashMap::new(),
            line_height: line_height.into(),
            letter_spacing: None,
            responsive_multipliers: None,
        }
    }

    /// Set the base font size.
    pub fn with_base(mut self, base: impl Into<String>) -> Self {
        self.base = base.into();
        self
    }

    /// Set the group.
    pub fn with_group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// Set letter spacing.
    pub fn with_letter_spacing(mut self, spacing: impl Into<String>) -> Self {
        self.letter_spacing = Some(spacing.into());
        self
    }

    /// Add a viewport-specific size.
    pub fn add_size(mut self, viewport: impl Into<String>, size: impl Into<String>) -> Self {
        self.sizes.insert(viewport.into(), size.into());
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

/// Metadata about typography processing.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TypographyMetadata {
    /// Modular scale ratio used (e.g., 1.25 for major-third)
    pub scale_ratio: Option<f64>,

    /// Base viewport (e.g., "mobile", "desktop")
    pub base_viewport: Option<String>,

    /// All viewports processed
    pub viewports: Vec<String>,

    /// Font families referenced
    pub font_families: Vec<String>,

    /// Min/max font sizes found
    pub font_size_range: Option<(String, String)>,
}

impl TypographyMetadata {
    /// Create new metadata.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a viewport to metadata.
    pub fn add_viewport(mut self, viewport: impl Into<String>) -> Self {
        let vp = viewport.into();
        if !self.viewports.contains(&vp) {
            self.viewports.push(vp);
        }
        self
    }

    /// Add a font family to metadata.
    pub fn add_font_family(mut self, family: impl Into<String>) -> Self {
        let fam = family.into();
        if !self.font_families.contains(&fam) {
            self.font_families.push(fam);
        }
        self
    }

    /// Set the scale ratio.
    pub fn with_scale_ratio(mut self, ratio: f64) -> Self {
        self.scale_ratio = Some(ratio);
        self
    }

    /// Set the base viewport.
    pub fn with_base_viewport(mut self, viewport: impl Into<String>) -> Self {
        self.base_viewport = Some(viewport.into());
        self
    }
}

/// Complete typography token batch.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypographyTokenBatch {
    /// All processed typography tokens
    pub tokens: Vec<TypographyToken>,

    /// Metadata about the batch
    pub metadata: TypographyMetadata,
}

impl TypographyTokenBatch {
    /// Create a new token batch.
    pub fn new() -> Self {
        Self {
            tokens: Vec::new(),
            metadata: TypographyMetadata::new(),
        }
    }

    /// Add a token to the batch.
    pub fn add_token(mut self, token: TypographyToken) -> Self {
        self.tokens.push(token);
        self
    }

    /// Add multiple tokens.
    pub fn add_tokens(mut self, tokens: Vec<TypographyToken>) -> Self {
        self.tokens.extend(tokens);
        self
    }

    /// Set metadata.
    pub fn with_metadata(mut self, metadata: TypographyMetadata) -> Self {
        self.metadata = metadata;
        self
    }
}

impl Default for TypographyTokenBatch {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_typography_token_new() {
        let token = TypographyToken::new("heading", 2, "system-ui", 700, "1.2");
        assert_eq!(token.name, "heading");
        assert_eq!(token.step, 2);
        assert_eq!(token.font_weight, 700);
        assert_eq!(token.line_height, "1.2");
    }

    #[test]
    fn test_typography_token_builder() {
        let token = TypographyToken::new("body", 0, "sans-serif", 400, "1.5")
            .with_base("16px")
            .with_group("text")
            .with_letter_spacing("0.5px");

        assert_eq!(token.base, "16px");
        assert_eq!(token.group, Some("text".to_string()));
        assert_eq!(token.letter_spacing, Some("0.5px".to_string()));
    }

    #[test]
    fn test_typography_token_sizes() {
        let token = TypographyToken::new("heading", 1, "system-ui", 700, "1.2")
            .add_size("mobile", "24px")
            .add_size("desktop", "32px");

        assert_eq!(token.sizes.get("mobile"), Some(&"24px".to_string()));
        assert_eq!(token.sizes.get("desktop"), Some(&"32px".to_string()));
    }

    #[test]
    fn test_typography_metadata() {
        let metadata = TypographyMetadata::new()
            .add_viewport("mobile")
            .add_viewport("desktop")
            .add_font_family("system-ui")
            .with_scale_ratio(1.25);

        assert_eq!(metadata.viewports, vec!["mobile", "desktop"]);
        assert_eq!(metadata.font_families, vec!["system-ui"]);
        assert_eq!(metadata.scale_ratio, Some(1.25));
    }

    #[test]
    fn test_typography_batch() {
        let token = TypographyToken::new("heading", 1, "system-ui", 700, "1.2");
        let batch = TypographyTokenBatch::new()
            .add_token(token.clone())
            .with_metadata(TypographyMetadata::new().add_viewport("mobile"));

        assert_eq!(batch.tokens.len(), 1);
        assert_eq!(batch.metadata.viewports, vec!["mobile"]);
    }
}
