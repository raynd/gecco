//! Token resolver — handles references, aliases, and type inheritance.
//!
//! The resolver processes a flat token batch and:
//! 1. Resolves `{reference}` aliases within token values
//! 2. Handles `$extends` for type inheritance
//! 3. Detects and errors on circular references
//! 4. Populates token scopes from artx extensions

use crate::model::{FontFamilyValue, ResolvedToken, TokenRegistry, TokenValue};
use anyhow::{bail, Result};
use std::collections::{HashMap, HashSet};

/// Resolves all tokens in a batch, handling aliases and type inheritance.
///
/// This is a two-pass resolver:
/// - Pass 1: Build reference graph, detect cycles
/// - Pass 2: Resolve all aliases and populate final values
pub fn resolve_batch(batch: TokenRegistry) -> Result<TokenRegistry> {
    let resolver = Resolver::new(batch);
    resolver.resolve()
}

/// Resolve aliases/references in-place without cloning.
pub fn resolve_aliases_in_place(batch: &mut TokenRegistry) -> Result<()> {
    let input = std::mem::take(batch);
    let resolved = resolve_batch(input)?;
    *batch = resolved;
    Ok(())
}

struct Resolver {
    tokens: Vec<ResolvedToken>,
    token_map: HashMap<String, usize>,  // path → index
    metadata: HashMap<String, String>,
    visited: HashSet<String>,
    rec_stack: HashSet<String>,  // for cycle detection
}

impl Resolver {
    fn new(batch: TokenRegistry) -> Self {
        let mut token_map = HashMap::new();
        for (idx, token) in batch.tokens.iter().enumerate() {
            token_map.insert(token.path.clone(), idx);
        }

        Self {
            tokens: batch.tokens,
            token_map,
            metadata: batch.metadata,
            visited: HashSet::new(),
            rec_stack: HashSet::new(),
        }
    }

    fn resolve(mut self) -> Result<TokenRegistry> {
        // Resolve all tokens in order
        for i in 0..self.tokens.len() {
            let path = self.tokens[i].path.clone();
            self.resolve_token(&path)?;
        }

        Ok(TokenRegistry {
            tokens: self.tokens,
            metadata: self.metadata,
        })
    }

    fn resolve_token(&mut self, path: &str) -> Result<()> {
        if self.visited.contains(path) {
            return Ok(());  // Already resolved
        }

        if self.rec_stack.contains(path) {
            bail!("Circular reference detected: {}", path);
        }

        self.rec_stack.insert(path.to_string());

        // Find the token index
        let idx = match self.token_map.get(path) {
            Some(&i) => i,
            None => {
                bail!("Token not found: {}", path);
            }
        };

        // Clone the value to avoid borrow conflicts
        let value_to_resolve = self.tokens[idx].value.clone();
        let resolved_value = self.resolve_value(&value_to_resolve, path)?;
        self.tokens[idx].value = resolved_value;

        self.rec_stack.remove(path);
        self.visited.insert(path.to_string());
        Ok(())
    }

    fn resolve_value(&mut self, value: &TokenValue, _from_path: &str) -> Result<TokenValue> {
        match value {
            TokenValue::String(s) => {
                // Check if it's a reference like "{colors.primary}"
                if let Some(ref_path) = extract_reference(s) {
                    // Recursively resolve the referenced token
                    self.resolve_token(&ref_path)?;

                    // Get the resolved value from the referenced token
                    if let Some(&idx) = self.token_map.get(&ref_path) {
                        Ok(self.tokens[idx].value.clone())
                    } else {
                        bail!("Unresolved reference: {{{}}}", ref_path);
                    }
                } else {
                    Ok(value.clone())
                }
            }
            TokenValue::Typography(typography) => {
                // DTCG composite: each sub-property may itself be an alias.
                // Resolve a `fontFamily` alias (e.g. "{font.family.sans}") to the
                // referenced token, enforcing that it is a fontFamily token.
                let mut resolved = typography.clone();
                if let Some(FontFamilyValue::Single(raw)) = &resolved.font_family {
                    if let Some(ref_path) = extract_reference(raw) {
                        self.resolve_token(&ref_path)?;
                        let idx = *self.token_map.get(&ref_path).ok_or_else(|| {
                            anyhow::anyhow!("Unresolved reference: {{{}}}", ref_path)
                        })?;
                        let referenced = &self.tokens[idx];
                        if referenced.token_type != crate::model::TokenType::FontFamily {
                            bail!(
                                "typography fontFamily alias {{{}}} must reference a fontFamily \
                                 token, but '{}' is {:?}",
                                ref_path,
                                ref_path,
                                referenced.token_type
                            );
                        }
                        resolved.font_family = Some(match &referenced.value {
                            TokenValue::FontFamily(family) => family.clone(),
                            TokenValue::String(value) => FontFamilyValue::Single(value.clone()),
                            other => bail!(
                                "fontFamily token '{}' has an unexpected value: {:?}",
                                ref_path,
                                other
                            ),
                        });
                    }
                }
                Ok(TokenValue::Typography(resolved))
            }
            _ => Ok(value.clone()),
        }
    }
}

/// Extract reference from a string like "{colors.primary}".
///
/// Returns Some(path) if the string is a reference, None otherwise.
fn extract_reference(s: &str) -> Option<String> {
    if s.starts_with('{') && s.ends_with('}') {
        Some(s[1..s.len() - 1].to_string())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::TokenType;

    fn make_token(path: &str, value: &str) -> ResolvedToken {
        ResolvedToken {
            path: path.to_string(),
            name: path.split('.').last().unwrap_or("").to_string(),
            token_type: TokenType::Color,
            value: TokenValue::String(value.to_string()),
            scope: None,
            description: None,
        }
    }

    fn typography_token(path: &str, font_family_ref: &str) -> ResolvedToken {
        use crate::model::TypographyValue;
        ResolvedToken {
            path: path.to_string(),
            name: path.split('.').last().unwrap_or("").to_string(),
            token_type: TokenType::Typography,
            value: TokenValue::Typography(TypographyValue {
                font_family: Some(FontFamilyValue::Single(font_family_ref.to_string())),
                font_size: None,
                font_weight: None,
                letter_spacing: None,
                line_height: None,
            }),
            scope: None,
            description: None,
        }
    }

    #[test]
    fn test_resolve_typography_font_family_alias() {
        let family = ResolvedToken {
            path: "font.family.sans".to_string(),
            name: "sans".to_string(),
            token_type: TokenType::FontFamily,
            value: TokenValue::FontFamily(FontFamilyValue::Multiple(vec![
                "Inter".to_string(),
                "sans-serif".to_string(),
            ])),
            scope: None,
            description: None,
        };
        let body = typography_token("typography.body", "{font.family.sans}");

        let batch = TokenRegistry {
            tokens: vec![family, body],
            metadata: HashMap::new(),
        };

        let resolved = resolve_batch(batch).unwrap();
        let body = resolved
            .tokens
            .iter()
            .find(|t| t.path == "typography.body")
            .unwrap();
        match &body.value {
            TokenValue::Typography(v) => match &v.font_family {
                Some(FontFamilyValue::Multiple(list)) => {
                    assert_eq!(list, &vec!["Inter".to_string(), "sans-serif".to_string()])
                }
                other => panic!("expected resolved multiple font family, got {:?}", other),
            },
            other => panic!("expected typography value, got {:?}", other),
        }
    }

    #[test]
    fn test_typography_alias_to_non_font_family_errors() {
        // Alias points at a color token → must fail type-compatibility check.
        let color = make_token("colors.primary", "#fff");
        let body = typography_token("typography.body", "{colors.primary}");

        let batch = TokenRegistry {
            tokens: vec![color, body],
            metadata: HashMap::new(),
        };

        let err = resolve_batch(batch).unwrap_err().to_string();
        assert!(
            err.contains("fontFamily alias") && err.contains("colors.primary"),
            "error should flag the fontFamily type mismatch: {}",
            err
        );
    }

    #[test]
    fn test_resolve_direct_values() {
        let tokens = vec![
            make_token("colors.primary", "blue"),
            make_token("colors.secondary", "green"),
        ];

        let batch = TokenRegistry {
            tokens,
            metadata: HashMap::new(),
        };

        let result = resolve_batch(batch);
        assert!(result.is_ok());
        let batch = result.unwrap();
        assert_eq!(batch.tokens.len(), 2);
    }

    #[test]
    fn test_resolve_alias() {
        let tokens = vec![
            make_token("colors.primary", "blue"),
            make_token("colors.brand", "{colors.primary}"),
        ];

        let batch = TokenRegistry {
            tokens,
            metadata: HashMap::new(),
        };

        let result = resolve_batch(batch);
        assert!(result.is_ok());
        let batch = result.unwrap();

        // Find the brand token
        let brand = batch
            .tokens
            .iter()
            .find(|t| t.path == "colors.brand")
            .unwrap();

        // It should now have the value of primary
        if let TokenValue::String(s) = &brand.value {
            assert_eq!(s, "blue");
        } else {
            panic!("Expected string value");
        }
    }

    #[test]
    fn test_circular_reference_detection() {
        let tokens = vec![
            make_token("colors.primary", "{colors.secondary}"),
            make_token("colors.secondary", "{colors.primary}"),
        ];

        let batch = TokenRegistry {
            tokens,
            metadata: HashMap::new(),
        };

        let result = resolve_batch(batch);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Circular"));
    }

    #[test]
    fn test_missing_reference() {
        let tokens = vec![make_token("colors.primary", "{colors.missing}")];

        let batch = TokenRegistry {
            tokens,
            metadata: HashMap::new(),
        };

        let result = resolve_batch(batch);
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        assert!(
            err_msg.contains("not found") || err_msg.contains("Unresolved"),
            "Error message: {}",
            err_msg
        );
    }

    #[test]
    fn test_extract_reference() {
        assert_eq!(
            extract_reference("{colors.primary}"),
            Some("colors.primary".to_string())
        );
        assert_eq!(extract_reference("colors.primary"), None);
        assert_eq!(extract_reference("blue"), None);
    }
}
