//! Mode/override merge service.
//!
//! DTCG expresses responsive (and other conditional) values through separate
//! files/modes rather than embedding conditions inside a single token value.
//! Artx models this as a base [`TokenRegistry`] plus an ordered list of
//! override registries. This module owns the single, deterministic merge
//! strategy shared by every command (build, validate, …) so the semantics
//! cannot drift between call sites.
//!
//! Merge semantics:
//! - Tokens are keyed by their fully-qualified `path`.
//! - Later registries win: an override token replaces any earlier token with
//!   the same `path`; new paths are added.
//! - Base metadata is preserved and extended by override metadata (later wins).
//! - Output tokens are sorted by `path` for deterministic downstream output.

use std::collections::BTreeMap;

use crate::ast::{ResolvedToken, TokenRegistry};

/// Merge a single override registry onto a base, returning the combined result.
///
/// Override tokens replace base tokens sharing the same `path`; new paths are
/// appended. The result is sorted by `path` for determinism.
pub fn merge_override(base: TokenRegistry, override_registry: TokenRegistry) -> TokenRegistry {
    merge_all(base, std::iter::once(override_registry))
}

/// Merge an ordered sequence of override registries onto a base.
///
/// Overrides are applied in iteration order (later overrides win). The result
/// is sorted by `path` for deterministic downstream output.
pub fn merge_all<I>(base: TokenRegistry, overrides: I) -> TokenRegistry
where
    I: IntoIterator<Item = TokenRegistry>,
{
    let mut by_path: BTreeMap<String, ResolvedToken> = BTreeMap::new();
    let mut metadata = base.metadata;

    for token in base.tokens {
        by_path.insert(token.path.clone(), token);
    }

    for override_registry in overrides {
        for (key, value) in override_registry.metadata {
            metadata.insert(key, value);
        }
        for token in override_registry.tokens {
            by_path.insert(token.path.clone(), token);
        }
    }

    TokenRegistry {
        tokens: by_path.into_values().collect(),
        metadata,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{TokenType, TokenValue};

    fn token(path: &str, value: &str) -> ResolvedToken {
        ResolvedToken {
            path: path.to_string(),
            name: path.split('.').last().unwrap_or("").to_string(),
            token_type: TokenType::Color,
            value: TokenValue::String(value.to_string()),
            scope: None,
            description: None,
        }
    }

    fn registry(tokens: Vec<ResolvedToken>) -> TokenRegistry {
        TokenRegistry {
            tokens,
            metadata: Default::default(),
        }
    }

    #[test]
    fn override_replaces_matching_path_and_adds_new() {
        let base = registry(vec![token("color.a", "#111"), token("color.b", "#222")]);
        let over = registry(vec![token("color.b", "#999"), token("color.c", "#333")]);

        let merged = merge_override(base, over);
        let get = |p: &str| {
            merged
                .tokens
                .iter()
                .find(|t| t.path == p)
                .map(|t| match &t.value {
                    TokenValue::String(s) => s.clone(),
                    _ => String::new(),
                })
        };

        assert_eq!(merged.tokens.len(), 3);
        assert_eq!(get("color.a").as_deref(), Some("#111"));
        assert_eq!(get("color.b").as_deref(), Some("#999")); // later wins
        assert_eq!(get("color.c").as_deref(), Some("#333"));
    }

    #[test]
    fn ordered_overrides_apply_last_wins_and_sorted() {
        let base = registry(vec![token("t.z", "0"), token("t.a", "0")]);
        let merged = merge_all(
            base,
            vec![
                registry(vec![token("t.a", "1")]),
                registry(vec![token("t.a", "2")]),
            ],
        );

        let paths: Vec<_> = merged.tokens.iter().map(|t| t.path.clone()).collect();
        assert_eq!(paths, vec!["t.a".to_string(), "t.z".to_string()]); // sorted
        let a = merged.tokens.iter().find(|t| t.path == "t.a").unwrap();
        assert!(matches!(&a.value, TokenValue::String(s) if s == "2"));
    }
}
