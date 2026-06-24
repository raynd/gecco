//! Expression evaluation engine for token values.

use std::collections::{HashMap, HashSet};

use anyhow::{Context, Result, anyhow, bail};

use super::{DimensionValue, MathOp, TokenRegistry, TokenValue, ValueExpression};

#[derive(Debug, Clone, PartialEq)]
enum LexToken {
    Number(f64),
    Dimension(f64, String),
    Reference(String),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    LParen,
    RParen,
    Comma,
}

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
    let evaluated = evaluate_token_value(&token.value, registry, index, memo, visiting)
        .with_context(|| format!("Failed to evaluate expression for token '{}'", token.path))?;

    visiting.remove(path);
    memo.insert(path.to_string(), evaluated.clone());
    Ok(evaluated)
}

fn evaluate_token_value(
    value: &TokenValue,
    registry: &TokenRegistry,
    index: &HashMap<String, usize>,
    memo: &mut HashMap<String, TokenValue>,
    visiting: &mut HashSet<String>,
) -> Result<TokenValue> {
    match value {
        TokenValue::String(raw) if looks_like_expression(raw) => {
            let expr = parse_value_expression(raw)?;
            evaluate_expr_with_index(&expr, registry, index, memo, visiting)
        }
        _ => Ok(value.clone()),
    }
}

fn looks_like_expression(input: &str) -> bool {
    input.contains('{')
        || input.contains('(')
        || input.contains(')')
        || input.starts_with("calc(")
        || input.starts_with("clamp(")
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
            bail!("Cannot add dimensions with different units: '{}' and '{}'", a.unit, b.unit)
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
            bail!("Cannot subtract dimensions with different units: '{}' and '{}'", a.unit, b.unit)
        }
        _ => bail!("Unsupported '-' operation for token value types"),
    }
}

fn mul(left: &TokenValue, right: &TokenValue) -> Result<TokenValue> {
    match (left, right) {
        (TokenValue::Number(a), TokenValue::Number(b)) => Ok(TokenValue::Number(a * b)),
        (TokenValue::Number(a), TokenValue::Dimension(b)) => Ok(TokenValue::Dimension(
            DimensionValue {
                value: a * b.value,
                unit: b.unit.clone(),
            },
        )),
        (TokenValue::Dimension(a), TokenValue::Number(b)) => Ok(TokenValue::Dimension(
            DimensionValue {
                value: a.value * b,
                unit: a.unit.clone(),
            },
        )),
        _ => bail!("Unsupported '*' operation for token value types"),
    }
}

fn div(left: &TokenValue, right: &TokenValue) -> Result<TokenValue> {
    match (left, right) {
        (_, TokenValue::Number(0.0)) => bail!("Division by zero"),
        (TokenValue::Number(a), TokenValue::Number(b)) => Ok(TokenValue::Number(a / b)),
        (TokenValue::Dimension(a), TokenValue::Number(b)) => Ok(TokenValue::Dimension(
            DimensionValue {
                value: a.value / b,
                unit: a.unit.clone(),
            },
        )),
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

fn parse_value_expression(input: &str) -> Result<ValueExpression> {
    let tokens = lex(input)?;
    let mut parser = ParserState { tokens, index: 0 };
    let expr = parser.parse_expression()?;
    if parser.index != parser.tokens.len() {
        bail!("Malformed expression: trailing tokens")
    }
    Ok(expr)
}

fn lex(input: &str) -> Result<Vec<LexToken>> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }

        match c {
            '+' => {
                tokens.push(LexToken::Plus);
                i += 1;
            }
            '-' => {
                let next_is_digit = i + 1 < chars.len() && (chars[i + 1].is_ascii_digit());
                let prev_allows_unary = tokens.is_empty()
                    || matches!(
                        tokens.last(),
                        Some(
                            LexToken::Plus
                                | LexToken::Minus
                                | LexToken::Star
                                | LexToken::Slash
                                | LexToken::LParen
                                | LexToken::Comma
                        )
                    );
                if next_is_digit && prev_allows_unary {
                    let (next_i, token) = lex_number_or_dimension(&chars, i)?;
                    tokens.push(token);
                    i = next_i;
                } else {
                    tokens.push(LexToken::Minus);
                    i += 1;
                }
            }
            '*' => {
                tokens.push(LexToken::Star);
                i += 1;
            }
            '/' => {
                tokens.push(LexToken::Slash);
                i += 1;
            }
            '(' => {
                tokens.push(LexToken::LParen);
                i += 1;
            }
            ')' => {
                tokens.push(LexToken::RParen);
                i += 1;
            }
            ',' => {
                tokens.push(LexToken::Comma);
                i += 1;
            }
            '{' => {
                let start = i + 1;
                let mut end = start;
                while end < chars.len() && chars[end] != '}' {
                    end += 1;
                }
                if end >= chars.len() {
                    bail!("Malformed expression: missing closing '}}'");
                }
                let path: String = chars[start..end].iter().collect();
                tokens.push(LexToken::Reference(path));
                i = end + 1;
            }
            d if d.is_ascii_digit() => {
                let (next_i, token) = lex_number_or_dimension(&chars, i)?;
                tokens.push(token);
                i = next_i;
            }
            a if a.is_ascii_alphabetic() || a == '_' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '-') {
                    i += 1;
                }
                let ident: String = chars[start..i].iter().collect();
                tokens.push(LexToken::Ident(ident));
            }
            _ => bail!("Malformed expression: unexpected character '{}'", c),
        }
    }
    Ok(tokens)
}

fn lex_number_or_dimension(chars: &[char], start: usize) -> Result<(usize, LexToken)> {
    let mut i = start;
    if chars[i] == '-' {
        i += 1;
    }
    let mut has_dot = false;
    while i < chars.len() {
        let c = chars[i];
        if c == '.' && !has_dot {
            has_dot = true;
            i += 1;
            continue;
        }
        if c.is_ascii_digit() {
            i += 1;
            continue;
        }
        break;
    }
    let number_str: String = chars[start..i].iter().collect();
    let number = number_str.parse::<f64>().with_context(|| format!("Invalid number '{}'", number_str))?;

    let unit_start = i;
    while i < chars.len() && (chars[i].is_ascii_alphabetic() || chars[i] == '%') {
        i += 1;
    }
    if i > unit_start {
        let unit: String = chars[unit_start..i].iter().collect();
        return Ok((i, LexToken::Dimension(number, unit)));
    }

    Ok((i, LexToken::Number(number)))
}

struct ParserState {
    tokens: Vec<LexToken>,
    index: usize,
}

impl ParserState {
    fn parse_expression(&mut self) -> Result<ValueExpression> {
        self.parse_add_sub()
    }

    fn parse_add_sub(&mut self) -> Result<ValueExpression> {
        let mut left = self.parse_mul_div()?;
        loop {
            let op = match self.peek() {
                Some(LexToken::Plus) => MathOp::Add,
                Some(LexToken::Minus) => MathOp::Sub,
                _ => break,
            };
            self.index += 1;
            let right = self.parse_mul_div()?;
            left = ValueExpression::BinaryOp {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_mul_div(&mut self) -> Result<ValueExpression> {
        let mut left = self.parse_primary()?;
        loop {
            let op = match self.peek() {
                Some(LexToken::Star) => MathOp::Mul,
                Some(LexToken::Slash) => MathOp::Div,
                _ => break,
            };
            self.index += 1;
            let right = self.parse_primary()?;
            left = ValueExpression::BinaryOp {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_primary(&mut self) -> Result<ValueExpression> {
        let token = self
            .next()
            .ok_or_else(|| anyhow!("Malformed expression: unexpected end of input"))?;
        match token {
            LexToken::Number(value) => Ok(ValueExpression::Literal(TokenValue::Number(value))),
            LexToken::Dimension(value, unit) => Ok(ValueExpression::Literal(TokenValue::Dimension(
                DimensionValue { value, unit },
            ))),
            LexToken::Reference(path) => Ok(ValueExpression::Reference(path)),
            LexToken::Ident(name) => {
                if matches!(self.peek(), Some(LexToken::LParen)) {
                    self.index += 1; // consume '('
                    let mut args = Vec::new();
                    if !matches!(self.peek(), Some(LexToken::RParen)) {
                        loop {
                            args.push(self.parse_expression()?);
                            if matches!(self.peek(), Some(LexToken::Comma)) {
                                self.index += 1;
                                continue;
                            }
                            break;
                        }
                    }
                    self.expect_rparen()?;
                    Ok(ValueExpression::Function { name, args })
                } else {
                    Ok(ValueExpression::Literal(TokenValue::String(name)))
                }
            }
            LexToken::LParen => {
                let expr = self.parse_expression()?;
                self.expect_rparen()?;
                Ok(expr)
            }
            LexToken::Minus => {
                let inner = self.parse_primary()?;
                Ok(ValueExpression::BinaryOp {
                    left: Box::new(ValueExpression::Literal(TokenValue::Number(0.0))),
                    op: MathOp::Sub,
                    right: Box::new(inner),
                })
            }
            _ => bail!("Malformed expression: unexpected token"),
        }
    }

    fn expect_rparen(&mut self) -> Result<()> {
        match self.next() {
            Some(LexToken::RParen) => Ok(()),
            _ => bail!("Malformed expression: missing closing ')'"),
        }
    }

    fn peek(&self) -> Option<&LexToken> {
        self.tokens.get(self.index)
    }

    fn next(&mut self) -> Option<LexToken> {
        let value = self.tokens.get(self.index).cloned();
        if value.is_some() {
            self.index += 1;
        }
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ResolvedToken, TokenType};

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
