use super::naming::normalize_segment;
use super::FigmaTransformer;
use crate::types::FigmaVariable;
use anyhow::{anyhow, Result};
use artx_domain_tokens::ast::{ResolvedToken, TokenRegistry};
use std::collections::HashMap;

impl<'a> FigmaTransformer<'a> {
    /// Emit defined multi-mode values with viewport scopes; single-mode values stay static.
    /// Materialization and re-ingestion use the shared DTCG resolver, whose
    /// mobile-first cascade carries missing values forward transitively.
    pub fn transform_responsive(&self) -> Result<TokenRegistry> {
        self.validate_collections()?;

        let mut ids: Vec<&String> = self.response.meta.variables.keys().collect();
        ids.sort();

        let mut tokens: Vec<ResolvedToken> = Vec::new();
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

            let collection = self
                .response
                .meta
                .variable_collections
                .get(&variable.variable_collection_id);

            if collection.is_some_and(|collection| collection.modes.len() > 1) {
                let collection = collection.expect("checked multi-mode above");
                let mut emitted = 0;
                for mode in &collection.modes {
                    let Some(raw_value) = variable.values_by_mode.get(&mode.mode_id) else {
                        continue;
                    };
                    let canonical = self
                        .mode_id_to_canonical
                        .get(&mode.mode_id)
                        .cloned()
                        .unwrap_or_else(|| normalize_segment(&mode.name));
                    let pick = |target: &'a FigmaVariable| -> Option<&'a serde_json::Value> {
                        target.values_by_mode.get(&mode.mode_id)
                    };
                    tokens.push(self.build_token(variable, raw_value, &pick, Some(canonical))?);
                    emitted += 1;
                }
                if emitted == 0 {
                    return Err(anyhow!(
                        "variable '{}' has no values for any mode",
                        variable.name
                    ));
                }
            } else {
                let raw_value = self.default_mode_value(variable).ok_or_else(|| {
                    anyhow!("variable '{}' has no values for any mode", variable.name)
                })?;
                let pick = |target: &'a FigmaVariable| -> Option<&'a serde_json::Value> {
                    self.default_mode_value(target)
                };
                tokens.push(self.build_token(variable, raw_value, &pick, None)?);
            }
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
}
