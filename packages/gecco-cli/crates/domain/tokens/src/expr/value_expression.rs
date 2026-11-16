//! Value expression AST for future computed token support.

use serde::{Deserialize, Serialize};

use crate::ast::token::TokenValue;

/// Math operators supported by expression nodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MathOp {
    Add,
    Sub,
    Mul,
    Div,
}

/// A token value that may contain expressions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ValueExpression {
    /// Literal value — no computation needed.
    Literal(TokenValue),

    /// Reference to another token path, e.g. `{colors.primary}`.
    Reference(String),

    /// Binary operation.
    BinaryOp {
        left: Box<ValueExpression>,
        op: MathOp,
        right: Box<ValueExpression>,
    },

    /// Function call, e.g. `calc(...)`, `clamp(...)`.
    Function {
        name: String,
        args: Vec<ValueExpression>,
    },
}
