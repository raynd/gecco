//! JSON adapter for the component application's [`ComponentSpecLoader`] port.
//!
//! Deserializes a canonical component specification document (JSON) into the
//! domain [`ComponentSpec`]. Unknown fields are rejected by default so that
//! typos in spec documents surface as parse errors rather than silently
//! ignored content; `allow_unknown_fields` relaxes this for forward-compatible
//! documents.

use anyhow::{anyhow, Result};
use application_components::ComponentSpecLoader;
use domain_components::ComponentSpec;
use std::fs;
use std::path::Path;

/// JSON-based component specification source adapter.
pub struct JsonAdapter {
    config: JsonConfig,
}

impl JsonAdapter {
    pub fn new(config: JsonConfig) -> Self {
        Self { config }
    }

    /// The default adapter configuration (strict: unknown fields rejected).
    pub fn strict() -> Self {
        Self::new(JsonConfig::default())
    }

    /// Parse a JSON document into a canonical component specification.
    pub fn parse(&self, input: &str) -> Result<ComponentSpec> {
        let value =
            serde_json::from_str(input).map_err(|e| anyhow!("invalid component spec JSON: {e}"))?;

        if !self.config.allow_unknown_fields {
            reject_unknown_fields(&value)?;
        }

        serde_json::from_value(value).map_err(|e| anyhow!("invalid component spec JSON: {e}"))
    }
}

/// Configuration for the JSON adapter.
#[derive(Debug, Clone)]
pub struct JsonConfig {
    /// Whether unknown fields in the document are accepted (ignored) rather than rejected.
    pub allow_unknown_fields: bool,
}

impl Default for JsonConfig {
    fn default() -> Self {
        Self {
            allow_unknown_fields: false,
        }
    }
}

/// The known fields of the canonical specification shapes.
const SPEC_FIELDS: &[&str] = &["$schema", "components", "metadata"];
const COMPONENT_FIELDS: &[&str] = &[
    "id",
    "name",
    "version",
    "description",
    "category",
    "deprecated",
    "structure",
    "properties",
    "interaction",
    "accessibility",
    "styling",
    "compositions",
    "targets",
    "agent",
];

/// Reject unknown fields (strict mode) so typos surface as parse errors.
fn reject_unknown_fields(value: &serde_json::Value) -> Result<()> {
    let object = value
        .as_object()
        .ok_or_else(|| anyhow!("component spec must be a JSON object"))?;

    for key in object.keys() {
        if !SPEC_FIELDS.contains(&key.as_str()) {
            return Err(anyhow!(
                "unknown field {key:?} in component spec (known: $schema, components, metadata)"
            ));
        }
    }

    if let Some(components) = object.get("components") {
        for component in components.as_array().into_iter().flatten() {
            if let Some(fields) = component.as_object() {
                for key in fields.keys() {
                    if !COMPONENT_FIELDS.contains(&key.as_str()) {
                        return Err(anyhow!(
                            "unknown field {key:?} in component (known: id, name, version, description, category, deprecated, structure, properties, interaction, accessibility, styling, compositions, targets, agent)"
                        ));
                    }
                }
            }
        }
    }

    Ok(())
}

impl ComponentSpecLoader for JsonAdapter {
    fn load(&self, path: &Path) -> Result<ComponentSpec> {
        let input = fs::read_to_string(path).map_err(|error| {
            anyhow!("failed to read component spec {}: {error}", path.display())
        })?;
        self.parse(&input)
            .map_err(|error| anyhow!("failed to parse component spec {}: {error}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUTTON: &str = r#"
    {
      "$schema": "gecco/component-spec/1",
      "components": [
        {
          "id": "button",
          "name": "Button",
          "version": "1.0.0"
        }
      ]
    }
    "#;

    #[test]
    fn parses_valid_spec() {
        let adapter = JsonAdapter::strict();
        let spec = adapter.parse(BUTTON).unwrap();
        assert_eq!(spec.components.len(), 1);
        assert_eq!(spec.components[0].id, "button");
    }

    #[test]
    fn rejects_unknown_fields_by_default() {
        let adapter = JsonAdapter::strict();
        let input = r#"{"$schema": "gecco/component-spec/1", "components": [], "bogus": 1}"#;
        assert!(adapter.parse(input).is_err());
    }

    #[test]
    fn allows_unknown_fields_when_configured() {
        let adapter = JsonAdapter::new(JsonConfig {
            allow_unknown_fields: true,
        });
        let input = r#"{"$schema": "gecco/component-spec/1", "components": [], "bogus": 1}"#;
        assert!(adapter.parse(input).is_ok());
    }

    #[test]
    fn rejects_missing_schema() {
        let adapter = JsonAdapter::strict();
        assert!(adapter.parse(r#"{"components": []}"#).is_err());
    }

    #[test]
    fn rejects_malformed_json() {
        let adapter = JsonAdapter::strict();
        assert!(adapter.parse("{ not json").is_err());
    }
}
