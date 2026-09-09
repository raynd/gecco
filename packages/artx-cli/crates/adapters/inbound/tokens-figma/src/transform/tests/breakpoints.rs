use super::assert_numeric_mapping;
use artx_domain_tokens::ast::TokenType;

#[test]
fn configured_viewport_preserves_px_rounding_zero_negatives_and_numeric_errors() {
    assert_numeric_mapping("viewport", "WIDTH_HEIGHT", TokenType::Dimension);
}
