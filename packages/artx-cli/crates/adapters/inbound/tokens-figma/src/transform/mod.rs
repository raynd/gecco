//! Figma variables normalized into the shared token registry.
//!
//! Collection filters select output; scopes and optional type mappings determine
//! token types. Themes produce separate registries; responsive modes carry viewport scopes.

mod aliases;
mod collections;
mod foundation;
mod mapping;
mod modes;
mod naming;
mod numeric;
mod responsive;

pub use mapping::FigmaTypeMapping;

use crate::types::{FigmaVariable, FigmaVariablesResponse};
use anyhow::{anyhow, Result};
use artx_domain_tokens::ast::{ResolvedToken, TokenRegistry};
use std::collections::HashMap;

use naming::{normalize_path, normalize_segment};

/// Registry name used when no collection has multiple modes.
pub const DEFAULT_MODE_NAME: &str = "default";

/// Transforms Figma variables using DTCG-compatible alias references.
pub struct FigmaTransformer<'a> {
    response: &'a FigmaVariablesResponse,
    id_to_path: HashMap<String, String>,
    mode_id_to_canonical: HashMap<String, String>,
    collections: Vec<String>,
    scope_filter: Vec<String>,
    type_mappings: Vec<FigmaTypeMapping>,
}

impl<'a> FigmaTransformer<'a> {
    pub fn new(response: &'a FigmaVariablesResponse) -> Self {
        Self::with_mode_aliases(response, &HashMap::new())
    }

    /// Map raw mode names to canonical labels; unmapped names become kebab-case.
    pub fn with_mode_aliases(
        response: &'a FigmaVariablesResponse,
        mode_aliases: &HashMap<String, String>,
    ) -> Self {
        Self::with_options(response, mode_aliases, &[], &[])
    }

    /// Configure mode aliases and exact-name collection/scope allow-lists.
    /// Empty allow-lists include all collections/scopes. Transforming fails if
    /// any configured collection name is absent from the API response.
    pub fn with_options(
        response: &'a FigmaVariablesResponse,
        mode_aliases: &HashMap<String, String>,
        collections: &[String],
        scope_filter: &[String],
    ) -> Self {
        let id_to_path = response
            .meta
            .variables
            .iter()
            .map(|(id, variable)| (id.clone(), normalize_path(&variable.name)))
            .collect();

        let mode_id_to_canonical = response
            .meta
            .variable_collections
            .values()
            .flat_map(|collection| collection.modes.iter())
            .map(|mode| {
                let canonical = mode_aliases
                    .get(&mode.name)
                    .cloned()
                    .unwrap_or_else(|| normalize_segment(&mode.name));
                (mode.mode_id.clone(), canonical)
            })
            .collect();

        Self {
            response,
            id_to_path,
            mode_id_to_canonical,
            collections: collections.to_vec(),
            scope_filter: scope_filter.to_vec(),
            type_mappings: Vec::new(),
        }
    }

    /// Override scope-based defaults; emit only variables matching a mapping.
    pub fn with_type_mappings(mut self, mappings: Vec<FigmaTypeMapping>) -> Self {
        self.type_mappings = mappings;
        self
    }

    /// Use each collection default mode, falling back to the smallest mode ID.
    pub fn transform(&self) -> Result<TokenRegistry> {
        self.transform_with(|variable| self.default_mode_value(variable))
    }

    fn transform_with<'v, F>(&'v self, pick_value: F) -> Result<TokenRegistry>
    where
        F: Fn(&'v FigmaVariable) -> Option<&'v serde_json::Value>,
    {
        self.validate_collections()?;

        let mut ids: Vec<&String> = self.response.meta.variables.keys().collect();
        ids.sort();

        let mut tokens = Vec::with_capacity(ids.len());
        for id in ids {
            let variable = &self.response.meta.variables[id];
            if variable.hidden_from_publishing.unwrap_or(false) {
                continue;
            }
            if !self.passes_filters(variable) {
                continue;
            }
            if !self.type_mappings.is_empty() && self.resolve_token_type(variable).is_none() {
                continue;
            }

            let raw_value = pick_value(variable).ok_or_else(|| {
                anyhow!("variable '{}' has no values for any mode", variable.name)
            })?;
            tokens.push(self.build_token(variable, raw_value, &pick_value, None)?);
        }

        tokens.sort_by(|a, b| {
            a.path.cmp(&b.path).then_with(|| {
                a.scope
                    .as_deref()
                    .unwrap_or("")
                    .cmp(b.scope.as_deref().unwrap_or(""))
            })
        });

        Ok(TokenRegistry {
            tokens,
            metadata: HashMap::new(),
        })
    }

    fn build_token<F>(
        &self,
        variable: &FigmaVariable,
        raw_value: &serde_json::Value,
        pick_value: &F,
        scope: Option<String>,
    ) -> Result<ResolvedToken>
    where
        F: Fn(&'a FigmaVariable) -> Option<&'a serde_json::Value>,
    {
        let path = normalize_path(&variable.name);
        let name = path.rsplit('.').next().unwrap_or(path.as_str()).to_string();

        let token_type = self.resolve_token_type(variable).ok_or_else(|| {
            anyhow!(
                "unsupported figma variable type '{}' (scopes={:?}) for '{}'; \
                 supported: COLOR, FLOAT, STRING+FONT_FAMILY",
                variable.resolved_type,
                variable.scopes,
                variable.name
            )
        })?;

        let value = self.transform_value(raw_value, token_type, variable, pick_value, 0)?;

        Ok(ResolvedToken {
            path,
            name,
            token_type,
            value,
            scope,
            description: Some(format!("figma:{}", variable.name)),
        })
    }
}

#[cfg(test)]
mod tests;
