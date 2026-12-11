//! JSON Schema generation for the versioned component specification contract.

use crate::{ComponentSpec, SCHEMA_VERSION};
use serde_json::{json, Value};

/// Generate the machine-readable contract for the canonical component spec.
pub fn component_spec_json_schema() -> serde_json::Result<Value> {
    let mut schema = serde_json::to_value(schemars::schema_for!(ComponentSpec))?;
    schema["$id"] = json!("urn:gecco:component-spec:1");
    schema["title"] = json!("Gecco Component Specification v1");

    let properties = schema
        .get_mut("properties")
        .and_then(Value::as_object_mut)
        .expect("ComponentSpec JSON Schema must have an object-valued properties field");
    let schema_field = properties
        .get_mut("$schema")
        .expect("ComponentSpec JSON Schema must declare the $schema field");
    *schema_field = json!({
        "type": "string",
        "const": format!("gecco/component-spec/{SCHEMA_VERSION}"),
        "description": "Version identifier for this component specification."
    });

    Ok(schema)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_schema_matches_the_versioned_contract_file() {
        let generated = component_spec_json_schema().unwrap();
        let committed: Value = serde_json::from_str(include_str!(
            "../../../../../../contracts/component-spec/v1.schema.json"
        ))
        .unwrap();
        assert_eq!(generated, committed);
    }
}
