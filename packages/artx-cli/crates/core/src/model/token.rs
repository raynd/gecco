//! Token primitives — agnostic core model.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// A design token in the agnostic core model.
#[derive(Debug, Clone)]
pub struct Token {
    /// Token name/path in the hierarchy (e.g., "colors.primary.base")
    pub path: String,
    /// Token type indicator
    pub token_type: TokenType,
    /// The computed/resolved value (varies by type)
    pub value: TokenValue,
    /// Optional human-readable description
    pub description: Option<String>,
    /// Optional extensions (e.g., artx-specific metadata)
    pub extensions: Option<HashMap<String, String>>,
}

/// Union of supported token value types.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TokenValue {
    Color(ColorValue),
    Dimension(DimensionValue),
    FontFamily(FontFamilyValue),
    FontWeight(FontWeightValue),
    Duration(DurationValue),
    CubicBezier(CubicBezierValue),
    Number(f64),
    String(String),
    Typography(TypographyValue),
    Shadow(ShadowValue),
    Border(BorderValue),
    Transition(TransitionValue),
    Gradient(GradientValue),
    StrokeStyle(StrokeStyleValue),
}

/// Token type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TokenType {
    Color,
    Dimension,
    FontFamily,
    FontWeight,
    Duration,
    CubicBezier,
    Number,
    Typography,
    Shadow,
    Border,
    Transition,
    Gradient,
    StrokeStyle,
}

/// Color token value.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ColorValue {
    /// Object form with colorSpace and components
    Object {
        color_space: String,
        components: [f64; 3],
        alpha: Option<f64>,
        hex: Option<String>,
    },
    /// Hex string shorthand
    Hex(String),
}

/// Dimension token value.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DimensionValue {
    pub value: f64,
    pub unit: String,
}

/// Font family token value.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FontFamilyValue {
    Single(String),
    Multiple(Vec<String>),
}

/// Font weight token value.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FontWeightValue {
    Number(u16),
    Named(String),
}

/// Duration token value.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DurationValue {
    pub value: f64,
    pub unit: String,
}

/// Cubic Bézier token value.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CubicBezierValue(pub [f64; 4]);

/// Typography composite token value.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypographyValue {
    pub font_family: Option<FontFamilyValue>,
    pub font_size: Option<DimensionValue>,
    pub font_weight: Option<FontWeightValue>,
    pub letter_spacing: Option<DimensionValue>,
    pub line_height: Option<f64>,
}

/// Shadow composite token value.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShadowValue {
    pub color: String,
    pub offset_x: DimensionValue,
    pub offset_y: DimensionValue,
    pub blur: DimensionValue,
    pub spread: Option<DimensionValue>,
}

/// Border composite token value.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BorderValue {
    pub color: String,
    pub width: DimensionValue,
    pub style: String,
}

/// Transition composite token value.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransitionValue {
    pub duration: DurationValue,
    pub delay: Option<DurationValue>,
    pub timing_function: String,
}

/// Gradient composite token value.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GradientValue {
    pub stops: Vec<GradientStop>,
}

/// Single stop in a gradient.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GradientStop {
    pub color: String,
    pub position: f64,
}

/// Stroke style token value.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StrokeStyleValue {
    String(String),
    Object {
        dash_array: Option<Vec<f64>>,
        line_cap: Option<String>,
    },
}
