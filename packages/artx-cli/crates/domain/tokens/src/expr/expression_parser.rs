//! Canonical expression parser for value-expression AST.

use anyhow::{anyhow, Result};
use nom::branch::alt;
use nom::bytes::complete::{take_until, take_while, take_while1};
use nom::character::complete::{char, digit1, multispace0};
use nom::combinator::{all_consuming, map, map_res, opt, recognize};
use nom::multi::separated_list0;
use nom::sequence::{delimited, pair};
use nom::Parser;

use crate::ast::{DimensionValue, TokenValue};
use crate::expr::{MathOp, ValueExpression};

/// Parse a string into a `ValueExpression` AST.
pub fn parse_value_expression(input: &str) -> Result<ValueExpression> {
    let parsed = all_consuming(delimited(multispace0, expression, multispace0))
        .parse(input)
        .map_err(|e| anyhow!("Failed to parse expression '{}': {}", input, e))?;
    Ok(parsed.1)
}

/// Parse as expression when it appears expression-like, otherwise return string literal.
pub fn parse_or_literal(input: &str) -> Result<ValueExpression> {
    if input.contains('{')
        || input.contains('(')
        || input.contains('+')
        || input.contains('-')
        || input.contains('*')
        || input.contains('/')
    {
        return parse_value_expression(input);
    }
    Ok(ValueExpression::Literal(TokenValue::String(
        input.to_string(),
    )))
}

/// Validate that expression syntax parses.
pub fn validate_expression(input: &str) -> Result<()> {
    let _ = parse_value_expression(input)?;
    Ok(())
}

fn expression(input: &str) -> nom::IResult<&str, ValueExpression> {
    additive(input)
}

fn additive(input: &str) -> nom::IResult<&str, ValueExpression> {
    let (mut input, mut left) = multiplicative(input)?;
    loop {
        let op = opt(delimited(
            multispace0,
            alt((char('+'), char('-'))),
            multispace0,
        ))
        .parse(input)?;
        if let (next_input, Some(symbol)) = op {
            let (next_input, right) = multiplicative(next_input)?;
            let operator = if symbol == '+' {
                MathOp::Add
            } else {
                MathOp::Sub
            };
            left = ValueExpression::BinaryOp {
                left: Box::new(left),
                op: operator,
                right: Box::new(right),
            };
            input = next_input;
        } else {
            break;
        }
    }
    Ok((input, left))
}

fn multiplicative(input: &str) -> nom::IResult<&str, ValueExpression> {
    let (mut input, mut left) = unary(input)?;
    loop {
        let op = opt(delimited(
            multispace0,
            alt((char('*'), char('/'))),
            multispace0,
        ))
        .parse(input)?;
        if let (next_input, Some(symbol)) = op {
            let (next_input, right) = unary(next_input)?;
            let operator = if symbol == '*' {
                MathOp::Mul
            } else {
                MathOp::Div
            };
            left = ValueExpression::BinaryOp {
                left: Box::new(left),
                op: operator,
                right: Box::new(right),
            };
            input = next_input;
        } else {
            break;
        }
    }
    Ok((input, left))
}

fn unary(input: &str) -> nom::IResult<&str, ValueExpression> {
    let negated = map(preceded_minus, |expr| ValueExpression::BinaryOp {
        left: Box::new(ValueExpression::Literal(TokenValue::Number(0.0))),
        op: MathOp::Sub,
        right: Box::new(expr),
    });
    alt((negated, primary)).parse(input)
}

fn preceded_minus(input: &str) -> nom::IResult<&str, ValueExpression> {
    let (input, _) = delimited(multispace0, char('-'), multispace0).parse(input)?;
    unary(input)
}

fn primary(input: &str) -> nom::IResult<&str, ValueExpression> {
    alt((
        function_call,
        reference,
        dimension_literal,
        number_literal,
        quoted_string_literal,
        parenthesized,
        bareword_literal,
    ))
    .parse(input)
}

fn parenthesized(input: &str) -> nom::IResult<&str, ValueExpression> {
    delimited(
        delimited(multispace0, char('('), multispace0),
        expression,
        delimited(multispace0, char(')'), multispace0),
    )
    .parse(input)
}

fn reference(input: &str) -> nom::IResult<&str, ValueExpression> {
    map(
        delimited(char('{'), take_until("}"), char('}')),
        |path: &str| ValueExpression::Reference(path.to_string()),
    )
    .parse(input)
}

fn identifier(input: &str) -> nom::IResult<&str, &str> {
    recognize(pair(
        take_while1(|c: char| c.is_ascii_alphabetic() || c == '_'),
        take_while(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-'),
    ))
    .parse(input)
}

fn function_call(input: &str) -> nom::IResult<&str, ValueExpression> {
    map(
        (
            identifier,
            delimited(
                delimited(multispace0, char('('), multispace0),
                separated_list0(delimited(multispace0, char(','), multispace0), expression),
                delimited(multispace0, char(')'), multispace0),
            ),
        ),
        |(name, args)| ValueExpression::Function {
            name: name.to_string(),
            args,
        },
    )
    .parse(input)
}

fn number_literal(input: &str) -> nom::IResult<&str, ValueExpression> {
    map(
        map_res(
            recognize((opt(char('-')), digit1, opt(pair(char('.'), digit1)))),
            str::parse::<f64>,
        ),
        |value| ValueExpression::Literal(TokenValue::Number(value)),
    )
    .parse(input)
}

fn dimension_literal(input: &str) -> nom::IResult<&str, ValueExpression> {
    map(
        pair(
            map_res(
                recognize((opt(char('-')), digit1, opt(pair(char('.'), digit1)))),
                str::parse::<f64>,
            ),
            take_while1(|c: char| c.is_ascii_alphabetic() || c == '%'),
        ),
        |(value, unit): (f64, &str)| {
            ValueExpression::Literal(TokenValue::Dimension(DimensionValue {
                value,
                unit: unit.to_string(),
            }))
        },
    )
    .parse(input)
}

fn quoted_string_literal(input: &str) -> nom::IResult<&str, ValueExpression> {
    map(
        delimited(char('"'), take_until("\""), char('"')),
        |value: &str| ValueExpression::Literal(TokenValue::String(value.to_string())),
    )
    .parse(input)
}

fn bareword_literal(input: &str) -> nom::IResult<&str, ValueExpression> {
    map(
        recognize(take_while1(|c: char| {
            !c.is_whitespace() && !matches!(c, '+' | '-' | '*' | '/' | '(' | ')' | ',')
        })),
        |value: &str| ValueExpression::Literal(TokenValue::String(value.to_string())),
    )
    .parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_precedence_correctly() {
        let parsed = parse_value_expression("1 + 2 * 3").expect("should parse");
        assert!(matches!(
            parsed,
            ValueExpression::BinaryOp {
                op: MathOp::Add,
                ..
            }
        ));
    }

    #[test]
    fn parses_unary_minus() {
        let parsed = parse_value_expression("-{spacing.base}").expect("should parse");
        assert!(matches!(
            parsed,
            ValueExpression::BinaryOp {
                op: MathOp::Sub,
                ..
            }
        ));
    }

    #[test]
    fn parses_nested_functions() {
        let parsed =
            parse_value_expression("calc(clamp(1rem, 2rem, 3rem) + 1rem)").expect("should parse");
        assert!(matches!(parsed, ValueExpression::Function { name, .. } if name == "calc"));
    }

    #[test]
    fn rejects_malformed_tail() {
        let parsed = parse_value_expression("1 + )");
        assert!(parsed.is_err());
    }
}
