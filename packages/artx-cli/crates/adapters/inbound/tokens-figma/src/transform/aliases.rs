//! Shared alias handling before foundation value conversion.

use super::{foundation, FigmaTransformer};
use crate::types::FigmaVariable;
use anyhow::{anyhow, Result};
use artx_domain_tokens::ast::{TokenType, TokenValue};

// Bound recursion when a filtered-out alias chain cannot reach the domain resolver.
const MAX_ALIAS_DEPTH: usize = 32;

impl<'a> FigmaTransformer<'a> {
    // Inline excluded targets; included targets remain domain alias references.
    pub(super) fn transform_value<F>(
        &self,
        raw: &serde_json::Value,
        token_type: TokenType,
        variable: &FigmaVariable,
        pick_value: &F,
        depth: usize,
    ) -> Result<TokenValue>
    where
        F: Fn(&'a FigmaVariable) -> Option<&'a serde_json::Value>,
    {
        if let Some((target_id, alias_path)) = self.alias_target(raw)? {
            let target_variable = self.response.meta.variables.get(&target_id);

            if let Some(target_variable) = target_variable {
                if !self.passes_filters(target_variable) {
                    if depth > MAX_ALIAS_DEPTH {
                        return Err(anyhow!(
                            "alias chain from '{}' exceeds max depth {} (possible cycle)",
                            variable.name,
                            MAX_ALIAS_DEPTH
                        ));
                    }

                    let target_raw = pick_value(target_variable).ok_or_else(|| {
                        anyhow!(
                            "alias target '{}' (referenced by '{}') has no values for any mode",
                            target_variable.name,
                            variable.name
                        )
                    })?;

                    return self.transform_value(
                        target_raw,
                        token_type,
                        target_variable,
                        pick_value,
                        depth + 1,
                    );
                }
            }

            return Ok(TokenValue::String(format!("{{{alias_path}}}")));
        }

        foundation::transform_value(raw, token_type, &variable.name)
    }

    fn alias_target(&self, raw: &serde_json::Value) -> Result<Option<(String, String)>> {
        let Some(obj) = raw.as_object() else {
            return Ok(None);
        };
        let Some(kind) = obj.get("type").and_then(|v| v.as_str()) else {
            return Ok(None);
        };
        if kind != "VARIABLE_ALIAS" {
            return Ok(None);
        }

        let id = obj
            .get("id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("variable alias value missing 'id' field"))?;

        let path =
            self.id_to_path.get(id).cloned().ok_or_else(|| {
                anyhow!("alias target '{}' not found in fetched variable set", id)
            })?;

        Ok(Some((id.to_string(), path)))
    }
}
