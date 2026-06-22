//! Typography computation engine.
//!
//! Computes font sizes and line heights for typography tokens using
//! modular scales with per-token responsive multipliers.
//!
//! # Algorithm
//!
//! For each token × viewport combination:
//!
//! 1. Compute base scale: `base × scale^step`
//! 2. Apply responsive multiplier: `× responsive[viewport]`
//! 3. Resolve line height with mobile-first cascade
//!
//! # Mobile-First Cascade
//!
//! Missing viewport values inherit from the previous viewport:
//!
//! ```text
//! responsive: { vps: 1.0, vpxxl: 2.0 }
//! →  vps=1.0, vpm=1.0, vpl=1.0, vpxl=1.0, vpxxl=2.0
//! ```

use crate::domain::errors::DomainError;
use crate::domain::models::{ComputedToken, Token, TokenBatch, TokenScope, TypographyInput};

/// Computes all typography tokens for every type × viewport combination.
///
/// Returns a token batch with one Token per property (font-size, line-height)
/// per type × viewport combination.
///
/// **Note:** Also returns the old `Vec<ComputedToken>` for backwards compatibility
/// during migration.
pub fn compute_all(input: &TypographyInput) -> Result<Vec<ComputedToken>, DomainError> {
    if input.types.is_empty() {
        return Err(DomainError::EmptyTypeList);
    }

    let (base_value, unit) = parse_dimension(&input.base_font_size);
    let mut tokens = Vec::new();

    for type_def in &input.types {
        let scale_factor = input.scale.powi(type_def.step);

        let mut last_multiplier = 1.0_f64;
        let mut last_line_height = 1.5_f64;

        for viewport in &input.viewports {
            let multiplier = type_def
                .responsive
                .get(viewport)
                .copied()
                .unwrap_or(last_multiplier);
            last_multiplier = multiplier;

            let line_height = type_def
                .line_height
                .get(viewport)
                .copied()
                .unwrap_or(last_line_height);
            last_line_height = line_height;

            let computed_value = base_value * scale_factor * multiplier;
            let font_size = format_dimension(computed_value, unit);

            tokens.push(ComputedToken {
                name: type_def.name.clone(),
                group: type_def.group.clone(),
                viewport: viewport.clone(),
                font_size,
                line_height,
            });
        }
    }

    Ok(tokens)
}

/// Computes all typography tokens as a generic TokenBatch.
///
/// Emits one Token per property (font-size, line-height) per type × viewport.
pub fn compute_all_batch(input: &TypographyInput) -> Result<TokenBatch, DomainError> {
    if input.types.is_empty() {
        return Err(DomainError::EmptyTypeList);
    }

    let (base_value, unit) = parse_dimension(&input.base_font_size);
    let mut tokens = Vec::new();

    for type_def in &input.types {
        let scale_factor = input.scale.powi(type_def.step);

        let mut last_multiplier = 1.0_f64;
        let mut last_line_height = 1.5_f64;

        for viewport in &input.viewports {
            let multiplier = type_def
                .responsive
                .get(viewport)
                .copied()
                .unwrap_or(last_multiplier);
            last_multiplier = multiplier;

            let line_height = type_def
                .line_height
                .get(viewport)
                .copied()
                .unwrap_or(last_line_height);
            last_line_height = line_height;

            let computed_value = base_value * scale_factor * multiplier;
            let font_size = format_dimension(computed_value, unit);
            let line_height_str = crate::domain::format::format_number(line_height);

            tokens.push(Token {
                name: type_def.name.clone(),
                group: type_def.group.clone(),
                property: "font-size".to_string(),
                value: font_size,
                scope: TokenScope::Responsive {
                    viewport: viewport.clone(),
                },
            });

            tokens.push(Token {
                name: type_def.name.clone(),
                group: type_def.group.clone(),
                property: "line-height".to_string(),
                value: line_height_str,
                scope: TokenScope::Responsive {
                    viewport: viewport.clone(),
                },
            });
        }
    }

    Ok(TokenBatch::new(tokens))
}

/// Parses a CSS dimension string into numeric value and unit.
///
/// # Examples
///
/// ```ignore
/// parse_dimension("1.6rem") // → (1.6, "rem")
/// parse_dimension("16px")   // → (16.0, "px")
/// ```
fn parse_dimension(s: &str) -> (f64, &str) {
    let num_end = s.chars().position(|c| c.is_alphabetic()).unwrap_or(s.len());
    let value: f64 = s[..num_end].parse().unwrap_or(0.0);
    let unit = &s[num_end..];
    (value, unit)
}

/// Formats a dimension value with minimal decimal places.
fn format_dimension(value: f64, unit: &str) -> String {
    let rounded = (value * 1000.0).round() / 1000.0;
    let formatted = format!("{:.3}", rounded);
    let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
    format!("{}{}", trimmed, unit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::models::TypeDefinition;
    use std::collections::HashMap;

    fn make_type(name: &str, step: i32, responsive: HashMap<String, f64>) -> TypeDefinition {
        TypeDefinition {
            name: name.to_string(),
            group: "test".to_string(),
            step,
            responsive,
            line_height: HashMap::new(),
        }
    }

    #[test]
    fn compute_basic_scale() {
        let input = TypographyInput {
            base_font_size: "1.5rem".to_string(),
            scale: 1.25,
            types: vec![make_type("body", 0, HashMap::new())],
            viewports: vec!["vps".to_string()],
            breakpoints: HashMap::new(),
        };

        let tokens = compute_all(&input).unwrap();
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].font_size, "1.5rem");
    }

    #[test]
    fn compute_scale_step_up() {
        let input = TypographyInput {
            base_font_size: "1.5rem".to_string(),
            scale: 1.25,
            types: vec![make_type("heading", 2, HashMap::new())],
            viewports: vec!["vps".to_string()],
            breakpoints: HashMap::new(),
        };

        let tokens = compute_all(&input).unwrap();
        assert_eq!(tokens[0].font_size, "2.344rem");
    }

    #[test]
    fn compute_scale_step_down() {
        let input = TypographyInput {
            base_font_size: "1.5rem".to_string(),
            scale: 1.25,
            types: vec![make_type("small", -2, HashMap::new())],
            viewports: vec!["vps".to_string()],
            breakpoints: HashMap::new(),
        };

        let tokens = compute_all(&input).unwrap();
        assert_eq!(tokens[0].font_size, "0.96rem");
    }

    #[test]
    fn compute_with_responsive_multiplier() {
        let mut responsive = HashMap::new();
        responsive.insert("vpxxl".to_string(), 2.4);

        let input = TypographyInput {
            base_font_size: "1.5rem".to_string(),
            scale: 1.25,
            types: vec![make_type("atlas", 6, responsive)],
            viewports: vec!["vpxxl".to_string()],
            breakpoints: HashMap::new(),
        };

        let tokens = compute_all(&input).unwrap();
        assert!(tokens[0].font_size.starts_with("13.7"));
    }

    #[test]
    fn mobile_first_cascade() {
        let mut responsive = HashMap::new();
        responsive.insert("vps".to_string(), 1.5);

        let input = TypographyInput {
            base_font_size: "1rem".to_string(),
            scale: 1.0,
            types: vec![make_type("test", 0, responsive)],
            viewports: vec!["vps".to_string(), "vpm".to_string()],
            breakpoints: HashMap::new(),
        };

        let tokens = compute_all(&input).unwrap();
        assert_eq!(tokens[0].font_size, "1.5rem");
        assert_eq!(tokens[1].font_size, "1.5rem");
    }

    #[test]
    fn parse_dimension_works() {
        assert_eq!(parse_dimension("1.6rem"), (1.6, "rem"));
        assert_eq!(parse_dimension("16px"), (16.0, "px"));
        assert_eq!(parse_dimension("1em"), (1.0, "em"));
    }
}
