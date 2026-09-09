use artx_domain_tokens::ast::TokenType;

// Figma has no breakpoint-specific scope; explicit viewport mappings use dimensions.
pub(super) fn domain_type_to_token_type(domain_type: &str) -> Option<TokenType> {
    match domain_type {
        "viewport" => Some(TokenType::Dimension),
        _ => None,
    }
}
