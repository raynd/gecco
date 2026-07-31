//! Color-specific token models.
//!
//! Defines structures for representing color tokens, including
//! semantic colors, theme variants, and color space information.

use serde::{Serialize, Deserialize};
use std::collections::HashMap;

/// Color format for representation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorFormat {
    /// Hex format (e.g., "#FF0000")
    Hex,
    /// RGB format (e.g., "rgb(255, 0, 0)")
    Rgb,
    /// HSL format (e.g., "hsl(0, 100%, 50%)")
    Hsl,
    /// LCH format (e.g., "lch(50 50 0)")
    Lch,
}

/// Color accessibility level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum AccessibilityLevel {
    /// AA compliance (4.5:1 for normal text)
    AA,
    /// AAA compliance (7:1 for normal text)
    AAA,
}

/// A single color token.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ColorToken {
    /// Token name (e.g., "brand-primary", "semantic-error")
    pub name: String,

    /// Optional group name for organization
    pub group: Option<String>,

    /// Color value (e.g., "#0066CC")
    pub value: String,

    /// Color format of the value
    pub format: ColorFormat,

    /// Optional description of the color's purpose
    pub description: Option<String>,

    /// Optional theme variants (e.g., light/dark mode)
    pub themes: Option<HashMap<String, String>>,

    /// Optional accessible contrast information
    pub accessibility: Option<AccessibilityLevel>,

    /// Optional reference to another color
    pub reference: Option<String>,
}

impl ColorToken {
    /// Create a new color token.
    pub fn new(
        name: impl Into<String>,
        value: impl Into<String>,
        format: ColorFormat,
    ) -> Self {
        Self {
            name: name.into(),
            group: None,
            value: value.into(),
            format,
            description: None,
            themes: None,
            accessibility: None,
            reference: None,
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

    /// Add a theme variant.
    pub fn add_theme(mut self, theme: impl Into<String>, value: impl Into<String>) -> Self {
        if self.themes.is_none() {
            self.themes = Some(HashMap::new());
        }
        if let Some(themes) = &mut self.themes {
            themes.insert(theme.into(), value.into());
        }
        self
    }

    /// Set accessibility level.
    pub fn with_accessibility(mut self, level: AccessibilityLevel) -> Self {
        self.accessibility = Some(level);
        self
    }

    /// Set a reference to another token.
    pub fn with_reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(reference.into());
        self
    }
}

/// Color category for organization.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorCategory {
    /// Brand colors
    Brand,
    /// Semantic colors (success, error, warning, etc.)
    Semantic,
    /// UI/neutral colors
    Neutral,
    /// Custom category
    Custom,
}

/// Metadata about color processing.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ColorMetadata {
    /// Color format used (hex, rgb, hsl, lch)
    pub format: Option<String>,

    /// Color categories referenced
    pub categories: Vec<String>,

    /// Theme names (light, dark, etc.)
    pub themes: Vec<String>,

    /// Total unique colors
    pub color_count: usize,

    /// Number of tokens with theme variants
    pub themed_tokens: usize,

    /// Accessibility compliance level if specified
    pub accessibility: Option<String>,
}

impl ColorMetadata {
    /// Create new metadata.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a category.
    pub fn add_category(mut self, category: impl Into<String>) -> Self {
        let cat = category.into();
        if !self.categories.contains(&cat) {
            self.categories.push(cat);
        }
        self
    }

    /// Add a theme.
    pub fn add_theme(mut self, theme: impl Into<String>) -> Self {
        let t = theme.into();
        if !self.themes.contains(&t) {
            self.themes.push(t);
        }
        self
    }

    /// Set color format.
    pub fn with_format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    /// Set color count.
    pub fn with_color_count(mut self, count: usize) -> Self {
        self.color_count = count;
        self
    }

    /// Set themed token count.
    pub fn with_themed_tokens(mut self, count: usize) -> Self {
        self.themed_tokens = count;
        self
    }
}

/// Complete color token batch.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorTokenBatch {
    /// All processed color tokens
    pub tokens: Vec<ColorToken>,

    /// Metadata about the batch
    pub metadata: ColorMetadata,
}

impl ColorTokenBatch {
    /// Create a new token batch.
    pub fn new() -> Self {
        Self {
            tokens: Vec::new(),
            metadata: ColorMetadata::new(),
        }
    }

    /// Add a token to the batch.
    pub fn add_token(mut self, token: ColorToken) -> Self {
        self.tokens.push(token);
        self
    }

    /// Add multiple tokens.
    pub fn add_tokens(mut self, tokens: Vec<ColorToken>) -> Self {
        self.tokens.extend(tokens);
        self
    }

    /// Set metadata.
    pub fn with_metadata(mut self, metadata: ColorMetadata) -> Self {
        self.metadata = metadata;
        self
    }
}

impl Default for ColorTokenBatch {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_token_new() {
        let token = ColorToken::new("brand-primary", "#0066CC", ColorFormat::Hex);
        assert_eq!(token.name, "brand-primary");
        assert_eq!(token.value, "#0066CC");
        assert_eq!(token.format, ColorFormat::Hex);
    }

    #[test]
    fn test_color_token_builder() {
        let token = ColorToken::new("error", "#FF0000", ColorFormat::Hex)
            .with_group("semantic")
            .with_description("Error state color")
            .with_accessibility(AccessibilityLevel::AA);

        assert_eq!(token.group, Some("semantic".to_string()));
        assert_eq!(token.description, Some("Error state color".to_string()));
        assert_eq!(token.accessibility, Some(AccessibilityLevel::AA));
    }

    #[test]
    fn test_color_token_with_themes() {
        let token = ColorToken::new("background", "#FFFFFF", ColorFormat::Hex)
            .add_theme("light", "#FFFFFF")
            .add_theme("dark", "#1A1A1A");

        let themes = token.themes.unwrap();
        assert_eq!(themes.get("light"), Some(&"#FFFFFF".to_string()));
        assert_eq!(themes.get("dark"), Some(&"#1A1A1A".to_string()));
    }

    #[test]
    fn test_color_token_with_reference() {
        let token = ColorToken::new("success", "{brand-green}", ColorFormat::Hex)
            .with_reference("brand-green");

        assert_eq!(token.reference, Some("brand-green".to_string()));
    }

    #[test]
    fn test_color_metadata() {
        let metadata = ColorMetadata::new()
            .add_category("brand")
            .add_category("semantic")
            .add_theme("light")
            .add_theme("dark")
            .with_format("hex")
            .with_color_count(42)
            .with_themed_tokens(12);

        assert_eq!(metadata.categories, vec!["brand", "semantic"]);
        assert_eq!(metadata.themes, vec!["light", "dark"]);
        assert_eq!(metadata.color_count, 42);
        assert_eq!(metadata.themed_tokens, 12);
    }

    #[test]
    fn test_color_batch() {
        let token1 = ColorToken::new("primary", "#0066CC", ColorFormat::Hex);
        let token2 = ColorToken::new("secondary", "#FF6600", ColorFormat::Hex);
        
        let batch = ColorTokenBatch::new()
            .add_token(token1)
            .add_token(token2)
            .with_metadata(ColorMetadata::new().with_color_count(2));

        assert_eq!(batch.tokens.len(), 2);
        assert_eq!(batch.metadata.color_count, 2);
    }
}
