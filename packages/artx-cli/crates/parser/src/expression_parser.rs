//! Expression parser for future value-expression support.

use anyhow::{Result, bail};
use artx_core::model::{MathOp, TokenValue, ValueExpression};
use nom::Parser;
use nom::branch::alt;
use nom::bytes::complete::{take_until, take_while, take_while1};
use nom::character::complete::{char, digit1, multispace0};
use nom::combinator::{all_consuming, map, map_res, opt, recognize};
use nom::multi::separated_list0;
use nom::sequence::{delimited, pair};

/// Parse a string into a value expression AST.
pub fn parse_value_expression(input: &str) -> Result<ValueExpression> {
    let parsed = all_consuming(delimited(multispace0, expression, multispace0))
        .parse(input)
        .map_err(|e| anyhow::anyhow!("Failed to parse expression '{}': {}", input, e))?;
    Ok(parsed.1)
}

fn expression(input: &str) -> nom::IResult<&str, ValueExpression> {
    additive(input)
}

fn additive(input: &str) -> nom::IResult<&str, ValueExpression> {
    let (mut input, mut left) = multiplicative(input)?;
    loop {
        let op = opt(delimited(multispace0, alt((char('+'), char('-'))), multispace0)).parse(input)?;
        if let (next_input, Some(symbol)) = op {
            let (next_input, right) = multiplicative(next_input)?;
            let operator = if symbol == '+' { MathOp::Add } else { MathOp::Sub };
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
    let (mut input, mut left) = primary(input)?;
    loop {
        let op = opt(delimited(multispace0, alt((char('*'), char('/'))), multispace0)).parse(input)?;
        if let (next_input, Some(symbol)) = op {
            let (next_input, right) = primary(next_input)?;
            let operator = if symbol == '*' { MathOp::Mul } else { MathOp::Div };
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

fn primary(input: &str) -> nom::IResult<&str, ValueExpression> {
    alt((
        function_call,
        reference,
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

/// Parse if expression-like, otherwise keep as a plain string literal.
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
    Ok(ValueExpression::Literal(TokenValue::String(input.to_string())))
}

/// Best-effort validation helper for expression inputs.
pub fn validate_expression(input: &str) -> Result<()> {
    let _ = parse_value_expression(input)?;
    Ok(())
}

/// Ensures a function call has at least one argument.
pub fn validate_function_has_args(expr: &ValueExpression) -> Result<()> {
    if let ValueExpression::Function { name, args } = expr {
        if args.is_empty() {
            bail!("Function '{}' must contain at least one argument", name);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_reference() {
        let expr = parse_value_expression("{spacing.base}").expect("should parse");
        assert!(matches!(expr, ValueExpression::Reference(path) if path == "spacing.base"));
    }

    #[test]
    fn parses_binary_math() {
        let expr = parse_value_expression("{spacing.base} * 1.5").expect("should parse");
        assert!(matches!(expr, ValueExpression::BinaryOp { op: MathOp::Mul, .. }));
    }

    #[test]
    fn parses_function_calls() {
        let expr = parse_value_expression("clamp({type.min}, {type.mid}, {type.max})")
            .expect("should parse");
        assert!(matches!(expr, ValueExpression::Function { name, args } if name == "clamp" && args.len() == 3));
    }
}
