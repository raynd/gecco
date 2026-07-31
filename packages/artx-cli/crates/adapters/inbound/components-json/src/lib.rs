use anyhow::Result;
use artx_port_inbound::ComponentSpecSource;
use serde::{Deserialize, Serialize};

/// JSON-based component specification source adapter.
/// Implements the ComponentSpecSource port for reading component definitions from JSON files.
#[allow(dead_code)]
pub struct JsonAdapter {
    config: JsonConfig,
}

impl JsonAdapter {
    pub fn new(config: JsonConfig) -> Self {
        Self { config }
    }
}

/// Configuration for the JSON adapter.
#[derive(Debug, Clone)]
pub struct JsonConfig {
    pub allow_unknown_fields: bool,
}

impl Default for JsonConfig {
    fn default() -> Self {
        Self {
            allow_unknown_fields: false,
        }
    }
}

impl ComponentSpecSource for JsonAdapter {
    fn parse_spec(&self, _input: &str) -> Result<()> {
        // Implementation will use self.config.allow_unknown_fields when JSON parsing is complete
        Ok(())
    }

    fn name(&self) -> &'static str {
        "component-json"
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[allow(dead_code)]
struct RawComponentSpec {
    components: Vec<RawComponent>,
}

#[derive(Debug, Serialize, Deserialize)]
#[allow(dead_code)]
struct RawComponent {
    name: String,
    description: Option<String>,
    props: std::collections::HashMap<String, RawProperty>,
}

#[derive(Debug, Serialize, Deserialize)]
#[allow(dead_code)]
struct RawProperty {
    #[serde(rename = "type")]
    prop_type: String,
    default_value: Option<String>,
    description: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_json_adapter_creation() {
        let config = JsonConfig::default();
        let adapter = JsonAdapter::new(config);
        assert_eq!(adapter.name(), "component-json");
    }
}
