//! DTCG compatibility shim.
//!
//! Phase 3 moved concrete model definitions into `crate::model::*`.
//! This module keeps legacy import paths working during migration.

pub use crate::model::{
    BorderValue, ColorValue, CubicBezierValue, DimensionValue, DurationValue, FontFamilyValue,
    FontWeightValue, GradientStop, GradientValue, ResolvedToken, ResolvedTokenBatch, ShadowValue,
    StrokeStyleValue, Token, TokenRegistry, TokenType, TokenValue, TransitionValue,
    TypographyValue,
};
