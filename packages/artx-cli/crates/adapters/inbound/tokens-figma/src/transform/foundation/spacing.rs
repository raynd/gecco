use artx_domain_tokens::ast::TokenType;

pub(super) fn token_type_from_scope(scope: &str) -> Option<TokenType> {
    match scope {
        "GAP" => Some(TokenType::Dimension),
        _ => None,
    }
}

pub(super) fn domain_type_to_token_type(domain_type: &str) -> Option<TokenType> {
    match domain_type {
        "spacing" => Some(TokenType::Dimension),
        _ => None,
    }
}
