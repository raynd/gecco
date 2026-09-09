use super::naming::normalize_segment;
use super::{FigmaTransformer, DEFAULT_MODE_NAME};
use crate::types::FigmaVariable;
use anyhow::Result;
use artx_domain_tokens::ast::TokenRegistry;

impl<'a> FigmaTransformer<'a> {
    /// Sorted, unique mode names from all multi-mode collections in the response.
    pub fn available_modes(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .response
            .meta
            .variable_collections
            .values()
            .filter(|collection| collection.modes.len() > 1)
            .flat_map(|collection| collection.modes.iter())
            .map(|mode| {
                self.mode_id_to_canonical
                    .get(&mode.mode_id)
                    .cloned()
                    .unwrap_or_else(|| normalize_segment(&mode.name))
            })
            .collect();

        names.sort();
        names.dedup();
        names
    }

    /// Select a canonical theme, falling back to each collection default mode.
    pub fn transform_for_mode(&self, canonical_mode_name: &str) -> Result<TokenRegistry> {
        self.transform_with(|variable| self.mode_value(variable, canonical_mode_name))
    }

    /// One registry per available mode, or a single default registry when themeless.
    pub fn transform_all_modes(&self) -> Result<Vec<(String, TokenRegistry)>> {
        let modes = self.available_modes();

        if modes.is_empty() {
            return Ok(vec![(DEFAULT_MODE_NAME.to_string(), self.transform()?)]);
        }

        modes
            .into_iter()
            .map(|mode| {
                let registry = self.transform_for_mode(&mode)?;
                Ok((mode, registry))
            })
            .collect()
    }

    fn mode_value<'v>(
        &self,
        variable: &'v FigmaVariable,
        canonical_mode_name: &str,
    ) -> Option<&'v serde_json::Value> {
        if let Some(collection) = self
            .response
            .meta
            .variable_collections
            .get(&variable.variable_collection_id)
        {
            let matching_mode_id = collection.modes.iter().find_map(|mode| {
                let canonical = self.mode_id_to_canonical.get(&mode.mode_id)?;
                (canonical == canonical_mode_name).then_some(&mode.mode_id)
            });

            if let Some(mode_id) = matching_mode_id {
                if let Some(v) = variable.values_by_mode.get(mode_id) {
                    return Some(v);
                }
            }
        }

        self.default_mode_value(variable)
    }

    /// Missing default values fall back to the lexicographically smallest mode ID.
    pub(super) fn default_mode_value<'v>(
        &self,
        variable: &'v FigmaVariable,
    ) -> Option<&'v serde_json::Value> {
        if let Some(collection) = self
            .response
            .meta
            .variable_collections
            .get(&variable.variable_collection_id)
        {
            if let Some(v) = variable.values_by_mode.get(&collection.default_mode_id) {
                return Some(v);
            }
        }

        variable
            .values_by_mode
            .iter()
            .min_by(|(a, _), (b, _)| a.cmp(b))
            .map(|(_, v)| v)
    }
}
