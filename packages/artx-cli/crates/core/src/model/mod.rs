//! Agnostic token model for the core pipeline.
//!
//! Phase 3 introduces this module as the canonical model surface.
//! During migration, types are re-exported from `domain::dtcg` to preserve
//! backward compatibility.

pub mod registry;
pub mod resolved;
pub mod token;

pub use registry::{ResolvedTokenBatch, TokenRegistry};
pub use resolved::ResolvedToken;
pub use token::{
    BorderValue, ColorValue, CubicBezierValue, DimensionValue, DurationValue, FontFamilyValue,
    FontWeightValue, GradientStop, GradientValue, ShadowValue, StrokeStyleValue, Token, TokenType,
    TokenValue, TransitionValue, TypographyValue,
};
