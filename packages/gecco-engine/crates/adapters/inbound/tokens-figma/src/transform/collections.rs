use super::FigmaTransformer;
use crate::errors::FigmaError;
use crate::types::FigmaVariable;
use anyhow::Result;

impl<'a> FigmaTransformer<'a> {
    pub(super) fn validate_collections(&self) -> Result<()> {
        if self.collections.is_empty() {
            return Ok(());
        }

        let mut available: Vec<String> = self
            .response
            .meta
            .variable_collections
            .values()
            .map(|collection| collection.name.clone())
            .collect();
        available.sort();
        available.dedup();

        let mut requested: Vec<String> = self
            .collections
            .iter()
            .filter(|name| available.binary_search(name).is_err())
            .cloned()
            .collect();
        requested.sort();
        requested.dedup();

        if !requested.is_empty() {
            return Err(FigmaError::MissingCollections {
                requested,
                available,
            }
            .into());
        }

        Ok(())
    }

    pub(super) fn passes_filters(&self, variable: &FigmaVariable) -> bool {
        if !self.collections.is_empty() {
            let collection_name = self
                .response
                .meta
                .variable_collections
                .get(&variable.variable_collection_id)
                .map(|c| c.name.as_str());
            if !collection_name.is_some_and(|name| self.collections.iter().any(|c| c == name)) {
                return false;
            }
        }

        if !self.scope_filter.is_empty()
            && !variable
                .scopes
                .iter()
                .any(|scope| self.scope_filter.iter().any(|allowed| allowed == scope))
        {
            return false;
        }

        true
    }

    fn normalize_name(s: &str) -> String {
        s.chars()
            .filter(|c| c.is_alphanumeric())
            .map(|c| c.to_ascii_lowercase())
            .collect()
    }

    /// Discover by exact name, then case-insensitive alphanumeric name.
    /// This helper does not change the exact-name output allow-list.
    pub fn find_collection_id_by_name(&self, name: &str) -> Option<String> {
        let collections = &self.response.meta.variable_collections;

        if let Some((id, _)) = collections.iter().find(|(_, c)| c.name == name) {
            return Some(id.clone());
        }

        let normalized = Self::normalize_name(name);
        collections
            .iter()
            .find(|(_, c)| Self::normalize_name(&c.name) == normalized)
            .map(|(id, _)| id.clone())
    }
}
