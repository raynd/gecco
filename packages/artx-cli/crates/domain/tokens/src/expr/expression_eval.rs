//! Expression evaluation engine for token values.

use std::collections::{HashMap, HashSet};

use anyhow::{anyhow, bail, Context, Result};

use crate::ast::{DimensionValue, TokenRegistry, TokenType, TokenValue};
use crate::expr::{parse_value_expression, MathOp, ValueExpression};

/// Evaluate a parsed expression node into a concrete token value.
pub fn evaluate_expression(expr: &ValueExpression, registry: &TokenRegistry) -> Result<TokenValue> {
    let mut memo = HashMap::new();
    let mut visiting = HashSet::new();
    evaluate_expr(expr, registry, &mut memo, &mut visiting)
}

/// Evaluate all expression-like tokens in-place.
pub fn evaluate_registry_expressions(registry: &mut TokenRegistry) -> Result<()> {
    let index = registry
        .tokens
        .iter()
        .enumerate()
        .map(|(idx, token)| (token.path.clone(), idx))
        .collect::<HashMap<_, _>>();

    let mut memo = HashMap::new();
    let mut visiting = HashSet::new();
    for path in index.keys() {
        let value = evaluate_token_by_path(path, registry, &index, &mut memo, &mut visiting)?;
        if let Some(idx) = index.get(path) {
            registry.tokens[*idx].value = value;
        }
    }
    Ok(())
}

fn evaluate_token_by_path(
    path: &str,
    registry: &TokenRegistry,
    index: &HashMap<String, usize>,
    memo: &mut HashMap<String, TokenValue>,
    visiting: &mut HashSet<String>,
) -> Result<TokenValue> {
    if let Some(value) = memo.get(path) {
        return Ok(value.clone());
    }
    if visiting.contains(path) {
        bail!("Circular expression evaluation detected at '{}'", path);
    }

    let idx = index
        .get(path)
        .copied()
        .ok_or_else(|| anyhow!("Unknown reference path '{}'", path))?;
    visiting.insert(path.to_string());

    let token = &registry.tokens[idx];
    let evaluated = evaluate_token_value(token, registry, index, memo, visiting)
        .with_context(|| format!("Failed to evaluate expression for token '{}'", token.path))?;

    visiting.remove(path);
    memo.insert(path.to_string(), evaluated.clone());
    Ok(evaluated)
}

fn evaluate_token_value(
    token: &crate::ast::resolved::ResolvedToken,
    registry: &TokenRegistry,
    index: &HashMap<String, usize>,
    memo: &mut HashMap<String, TokenValue>,
    visiting: &mut HashSet<String>,
) -> Result<TokenValue> {
    match token.token_type {
        TokenType::Typography
        | TokenType::Shadow
        | TokenType::Border
        | TokenType::Transition
        | TokenType::Gradient
        | TokenType::StrokeStyle => return Ok(token.value.clone()),
        _ => {}
    }

    match &token.value {
        TokenValue::String(raw) if looks_like_expression(raw) => {
            let expr = parse_value_expression(raw)?;
            evaluate_expr_with_index(&expr, registry, index, memo, visiting)
        }
        _ => Ok(token.value.clone()),
    }
}

fn looks_like_expression(input: &str) -> bool {
    input.contains('{')
        || input.contains('(')
        || input.contains(')')
        || input.contains('+')
        || input.contains('-')
        || input.contains('*')
        || input.contains('/')
}

fn evaluate_expr(
    expr: &ValueExpression,
    registry: &TokenRegistry,
    memo: &mut HashMap<String, TokenValue>,
    visiting: &mut HashSet<String>,
) -> Result<TokenValue> {
    let index = registry
        .tokens
        .iter()
        .enumerate()
        .map(|(idx, token)| (token.path.clone(), idx))
        .collect::<HashMap<_, _>>();
    evaluate_expr_with_index(expr, registry, &index, memo, visiting)
}

fn evaluate_expr_with_index(
    expr: &ValueExpression,
    registry: &TokenRegistry,
    index: &HashMap<String, usize>,
    memo: &mut HashMap<String, TokenValue>,
    visiting: &mut HashSet<String>,
) -> Result<TokenValue> {
    match expr {
        ValueExpression::Literal(value) => Ok(value.clone()),
        ValueExpression::Reference(path) => {
            evaluate_token_by_path(path, registry, index, memo, visiting)
        }
        ValueExpression::BinaryOp { left, op, right } => {
            let left = evaluate_expr_with_index(left, registry, index, memo, visiting)?;
            let right = evaluate_expr_with_index(right, registry, index, memo, visiting)?;
            apply_binary_op(&left, *op, &right)
        }
        ValueExpression::Function { name, args } => {
            if name == "calc" {
                if args.len() != 1 {
                    bail!("Function 'calc' expects exactly 1 argument");
                }
                return evaluate_expr_with_index(&args[0], registry, index, memo, visiting);
            }
            if name == "clamp" {
                if args.len() != 3 {
                    bail!("Function 'clamp' expects exactly 3 arguments");
                }
                let min = evaluate_expr_with_index(&args[0], registry, index, memo, visiting)?;
                let preferred =
                    evaluate_expr_with_index(&args[1], registry, index, memo, visiting)?;
                let max = evaluate_expr_with_index(&args[2], registry, index, memo, visiting)?;
                return apply_clamp(&min, &preferred, &max);
            }
            bail!("Unsupported function '{}'", name);
        }
    }
}

fn apply_binary_op(left: &TokenValue, op: MathOp, right: &TokenValue) -> Result<TokenValue> {
    match op {
        MathOp::Add => add(left, right),
        MathOp::Sub => sub(left, right),
        MathOp::Mul => mul(left, right),
        MathOp::Div => div(left, right),
    }
}

fn add(left: &TokenValue, right: &TokenValue) -> Result<TokenValue> {
    match (left, right) {
        (TokenValue::Number(a), TokenValue::Number(b)) => Ok(TokenValue::Number(a + b)),
        (TokenValue::Dimension(a), TokenValue::Dimension(b)) if a.unit == b.unit => {
            Ok(TokenValue::Dimension(DimensionValue {
                value: a.value + b.value,
                unit: a.unit.clone(),
            }))
        }
        (TokenValue::Dimension(a), TokenValue::Dimension(b)) => {
            bail!(
                "Cannot add dimensions with different units: '{}' and '{}'",
                a.unit,
                b.unit
            )
        }
        _ => bail!("Unsupported '+' operation for token value types"),
    }
}

fn sub(left: &TokenValue, right: &TokenValue) -> Result<TokenValue> {
    match (left, right) {
        (TokenValue::Number(a), TokenValue::Number(b)) => Ok(TokenValue::Number(a - b)),
        (TokenValue::Dimension(a), TokenValue::Dimension(b)) if a.unit == b.unit => {
            Ok(TokenValue::Dimension(DimensionValue {
                value: a.value - b.value,
                unit: a.unit.clone(),
            }))
        }
        (TokenValue::Dimension(a), TokenValue::Dimension(b)) => {
            bail!(
                "Cannot subtract dimensions with different units: '{}' and '{}'",
                a.unit,
                b.unit
            )
        }
        _ => bail!("Unsupported '-' operation for token value types"),
    }
}

fn mul(left: &TokenValue, right: &TokenValue) -> Result<TokenValue> {
    match (left, right) {
        (TokenValue::Number(a), TokenValue::Number(b)) => Ok(TokenValue::Number(a * b)),
        (TokenValue::Number(a), TokenValue::Dimension(b)) => {
            Ok(TokenValue::Dimension(DimensionValue {
                value: a * b.value,
                unit: b.unit.clone(),
            }))
        }
        (TokenValue::Dimension(a), TokenValue::Number(b)) => {
            Ok(TokenValue::Dimension(DimensionValue {
                value: a.value * b,
                unit: a.unit.clone(),
            }))
        }
        _ => bail!("Unsupported '*' operation for token value types"),
    }
}

fn div(left: &TokenValue, right: &TokenValue) -> Result<TokenValue> {
    match (left, right) {
        (_, TokenValue::Number(0.0)) => bail!("Division by zero"),
        (TokenValue::Number(a), TokenValue::Number(b)) => Ok(TokenValue::Number(a / b)),
        (TokenValue::Dimension(a), TokenValue::Number(b)) => {
            Ok(TokenValue::Dimension(DimensionValue {
                value: a.value / b,
                unit: a.unit.clone(),
            }))
        }
        _ => bail!("Unsupported '/' operation for token value types"),
    }
}

fn apply_clamp(min: &TokenValue, preferred: &TokenValue, max: &TokenValue) -> Result<TokenValue> {
    match (min, preferred, max) {
        (TokenValue::Number(min), TokenValue::Number(preferred), TokenValue::Number(max)) => {
            Ok(TokenValue::Number(preferred.max(*min).min(*max)))
        }
        (
            TokenValue::Dimension(min),
            TokenValue::Dimension(preferred),
            TokenValue::Dimension(max),
        ) if min.unit == preferred.unit && preferred.unit == max.unit => {
            Ok(TokenValue::Dimension(DimensionValue {
                value: preferred.value.max(min.value).min(max.value),
                unit: min.unit.clone(),
            }))
        }
        (
            TokenValue::Dimension(min),
            TokenValue::Dimension(preferred),
            TokenValue::Dimension(max),
        ) => bail!(
            "clamp() requires matching units, got '{}', '{}', '{}'",
            min.unit,
            preferred.unit,
            max.unit
        ),
        _ => bail!("Unsupported clamp() argument types"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{ResolvedToken, TokenType};

    fn registry_with_tokens(tokens: Vec<ResolvedToken>) -> TokenRegistry {
        TokenRegistry {
            tokens,
            metadata: HashMap::new(),
        }
    }

    #[test]
    fn evaluates_reference_multiply_number() {
        let mut registry = registry_with_tokens(vec![
            ResolvedToken {
                path: "spacing.base".to_string(),
                name: "base".to_string(),
                token_type: TokenType::Dimension,
                value: TokenValue::Dimension(DimensionValue {
                    value: 1.0,
                    unit: "rem".to_string(),
                }),
                scope: None,
                description: None,
            },
            ResolvedToken {
                path: "spacing.lg".to_string(),
                name: "lg".to_string(),
                token_type: TokenType::Dimension,
                value: TokenValue::String("{spacing.base} * 1.5".to_string()),
                scope: None,
                description: None,
            },
        ]);

        evaluate_registry_expressions(&mut registry).expect("evaluation should succeed");
        match &registry.tokens[1].value {
            TokenValue::Dimension(v) => {
                assert_eq!(v.unit, "rem");
                assert_eq!(v.value, 1.5);
            }
            _ => panic!("expected dimension value"),
        }
    }

    #[test]
    fn evaluates_calc_expression() {
        let mut registry = registry_with_tokens(vec![
            ResolvedToken {
                path: "spacing.sm".to_string(),
                name: "sm".to_string(),
                token_type: TokenType::Dimension,
                value: TokenValue::Dimension(DimensionValue {
                    value: 0.5,
                    unit: "rem".to_string(),
                }),
                scope: None,
                description: None,
            },
            ResolvedToken {
                path: "spacing.md".to_string(),
                name: "md".to_string(),
                token_type: TokenType::Dimension,
                value: TokenValue::Dimension(DimensionValue {
                    value: 1.0,
                    unit: "rem".to_string(),
                }),
                scope: None,
                description: None,
            },
            ResolvedToken {
                path: "spacing.total".to_string(),
                name: "total".to_string(),
                token_type: TokenType::Dimension,
                value: TokenValue::String("calc({spacing.md} + {spacing.sm})".to_string()),
                scope: None,
                description: None,
            },
        ]);

        evaluate_registry_expressions(&mut registry).expect("evaluation should succeed");
        match &registry.tokens[2].value {
            TokenValue::Dimension(v) => assert_eq!(v.value, 1.5),
            _ => panic!("expected dimension value"),
        }
    }

    #[test]
    fn evaluates_clamp_expression() {
        let mut registry = registry_with_tokens(vec![ResolvedToken {
            path: "type.body".to_string(),
            name: "body".to_string(),
            token_type: TokenType::Dimension,
            value: TokenValue::String("clamp(1rem, 1.5rem, 2rem)".to_string()),
            scope: None,
            description: None,
        }]);

        evaluate_registry_expressions(&mut registry).expect("evaluation should succeed");
        match &registry.tokens[0].value {
            TokenValue::Dimension(v) => assert_eq!(v.value, 1.5),
            _ => panic!("expected dimension value"),
        }
    }

    #[test]
    fn rejects_mixed_units() {
        let mut registry = registry_with_tokens(vec![ResolvedToken {
            path: "space.bad".to_string(),
            name: "bad".to_string(),
            token_type: TokenType::Dimension,
            value: TokenValue::String("1rem + 2px".to_string()),
            scope: None,
            description: None,
        }]);
        assert!(evaluate_registry_expressions(&mut registry).is_err());
    }

    #[test]
    fn rejects_divide_by_zero() {
        let mut registry = registry_with_tokens(vec![ResolvedToken {
            path: "space.bad".to_string(),
            name: "bad".to_string(),
            token_type: TokenType::Dimension,
            value: TokenValue::String("1rem / 0".to_string()),
            scope: None,
            description: None,
        }]);
        assert!(evaluate_registry_expressions(&mut registry).is_err());
    }

    #[test]
    fn rejects_unknown_function() {
        let mut registry = registry_with_tokens(vec![ResolvedToken {
            path: "space.bad".to_string(),
            name: "bad".to_string(),
            token_type: TokenType::Dimension,
            value: TokenValue::String("foo(1rem)".to_string()),
            scope: None,
            description: None,
        }]);
        assert!(evaluate_registry_expressions(&mut registry).is_err());
    }

    #[test]
    fn leaves_non_expression_values_unchanged() {
        let mut registry = registry_with_tokens(vec![ResolvedToken {
            path: "color.primary".to_string(),
            name: "primary".to_string(),
            token_type: TokenType::Color,
            value: TokenValue::String("#6366f1".to_string()),
            scope: None,
            description: None,
        }]);
        evaluate_registry_expressions(&mut registry).expect("evaluation should succeed");
        match &registry.tokens[0].value {
            TokenValue::String(value) => assert_eq!(value, "#6366f1"),
            _ => panic!("expected string color"),
        }
    }
}
