//! Agnostic token model for the core pipeline.
//!
//! Phase 3 introduces this module as the canonical model surface.
//! During migration, types are re-exported from `domain::dtcg` to preserve
//! backward compatibility.

pub mod expression_eval;
pub mod expression_parser;
pub mod registry;
pub mod render;
pub mod resolved;
pub mod token;
pub mod value_expression;

pub use registry::{ResolvedTokenBatch, TokenRegistry};
pub use expression_eval::evaluate_expression;
pub use expression_parser::{parse_or_literal, parse_value_expression, validate_expression};
pub use render::{RenderScope, RenderToken, collect_viewports, project_registry_tokens};
pub use resolved::ResolvedToken;
pub use token::{
    BorderValue, ColorValue, CubicBezierValue, DimensionValue, DurationValue, FontFamilyValue,
    FontWeightValue, GradientStop, GradientValue, ShadowValue, StrokeStyleValue, Token, TokenType,
    TokenValue, TransitionValue, TypographyValue,
};
pub use value_expression::{MathOp, ValueExpression};
