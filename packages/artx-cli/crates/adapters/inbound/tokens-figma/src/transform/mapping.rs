use super::foundation::{domain_type_to_token_type, token_type_from_scope};
use super::naming::normalize_path;
use super::FigmaTransformer;
use crate::types::FigmaVariable;
use artx_domain_tokens::ast::TokenType;

/// An explicit `source.figma.types` mapping; entries with no selector never match.
#[derive(Debug, Clone, Default)]
pub struct FigmaTypeMapping {
    /// Match a Figma scope. `ALL_SCOPES` matches compatible resolved types.
    pub scope: Option<String>,
    /// Tail pattern for `ALL_SCOPES` variables only; `*` matches one whole segment.
    /// When set, this takes precedence over `scope` on the same entry.
    pub name: Option<String>,
    /// Target type such as `color`, `fontSize`, `spacing`, or `fontFamily`.
    pub domain_type: String,
}

impl<'a> FigmaTransformer<'a> {
    pub(super) fn resolve_token_type(&self, variable: &FigmaVariable) -> Option<TokenType> {
        if !self.type_mappings.is_empty() {
            let has_all_scopes = variable.scopes.iter().any(|s| s == "ALL_SCOPES");

            if has_all_scopes {
                let path = normalize_path(&variable.name);
                for mapping in &self.type_mappings {
                    let Some(pattern) = mapping.name.as_deref() else {
                        continue;
                    };
                    if name_matches_pattern(&path, pattern)
                        && resolved_type_compatible(&variable.resolved_type, &mapping.domain_type)
                    {
                        return domain_type_to_token_type(&mapping.domain_type);
                    }
                }
            }

            for mapping in &self.type_mappings {
                if mapping.name.is_some() {
                    continue;
                }
                let Some(scope) = mapping.scope.as_deref() else {
                    continue;
                };
                if has_all_scopes || variable.scopes.iter().any(|s| s == scope) {
                    if has_all_scopes
                        && !resolved_type_compatible(&variable.resolved_type, &mapping.domain_type)
                    {
                        continue;
                    }
                    return domain_type_to_token_type(&mapping.domain_type);
                }
            }

            return None;
        }

        map_token_type(&variable.resolved_type, &variable.scopes)
    }
}

// Conflicting or unavailable scopes fall back to the generic resolved type.
fn map_token_type(resolved_type: &str, scopes: &[String]) -> Option<TokenType> {
    let mut scoped_type = None;
    for scope in scopes {
        let Some(candidate) = token_type_from_scope(scope) else {
            continue;
        };

        match scoped_type {
            None => scoped_type = Some(candidate),
            Some(current) if current == candidate => {}
            Some(_) => return resolved_type_to_token_type(resolved_type, scopes),
        }
    }

    scoped_type.or_else(|| resolved_type_to_token_type(resolved_type, scopes))
}

// Preserve the generic STRING + ALL_SCOPES font-family fallback.
fn resolved_type_to_token_type(resolved_type: &str, scopes: &[String]) -> Option<TokenType> {
    let has_all_scopes = scopes.iter().any(|scope| scope == "ALL_SCOPES");

    match resolved_type {
        "COLOR" => Some(TokenType::Color),
        "FLOAT" => Some(TokenType::Dimension),
        "STRING" if has_all_scopes || scopes.iter().any(|s| s == "FONT_FAMILY") => {
            Some(TokenType::FontFamily)
        }
        _ => None,
    }
}

fn resolved_type_compatible(resolved_type: &str, domain_type: &str) -> bool {
    match domain_type {
        "color" => resolved_type == "COLOR",
        "fontFamily" => resolved_type == "STRING",
        "fontWeight" => matches!(resolved_type, "FLOAT" | "STRING"),
        _ => resolved_type == "FLOAT",
    }
}

// Wildcards occupy a whole segment and match against the path tail.
fn name_matches_pattern(path: &str, pattern: &str) -> bool {
    let path_segments: Vec<&str> = path.split('.').filter(|s| !s.is_empty()).collect();
    let pattern_segments: Vec<&str> = pattern.split('.').filter(|s| !s.is_empty()).collect();

    if pattern_segments.is_empty() {
        return false;
    }
    if path_segments.len() < pattern_segments.len() {
        return false;
    }

    let offset = path_segments.len() - pattern_segments.len();
    pattern_segments
        .iter()
        .enumerate()
        .all(|(i, segment)| *segment == "*" || path_segments[offset + i] == *segment)
}
