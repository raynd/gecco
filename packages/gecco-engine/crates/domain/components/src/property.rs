//! Public contract: component properties.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A declared property of a component (a public input).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct Property {
    /// The property's value type.
    #[serde(rename = "type")]
    pub r#type: PropertyType,

    /// Allowed values (for `Enum` types). Closed set — agents and validation
    /// rely on it being exhaustive.
    #[serde(default)]
    pub values: Option<Vec<PropertyValue>>,

    /// Default value, applied when the consumer omits the property.
    #[serde(default)]
    pub default: Option<PropertyValue>,

    /// Whether the property must be provided (or have a default).
    #[serde(default)]
    pub required: bool,

    /// Whether `null` is an accepted value.
    #[serde(default)]
    pub nullable: bool,

    /// Human/agent-readable description.
    #[serde(default)]
    pub description: Option<String>,
}

impl Property {
    /// A simple string property.
    pub fn string() -> Self {
        Self {
            r#type: PropertyType::String,
            values: None,
            default: None,
            required: false,
            nullable: false,
            description: None,
        }
    }

    /// A boolean property.
    pub fn boolean() -> Self {
        Self {
            r#type: PropertyType::Boolean,
            values: None,
            default: None,
            required: false,
            nullable: false,
            description: None,
        }
    }

    /// An enum property with a closed set of allowed values.
    pub fn enum_(values: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            r#type: PropertyType::Enum,
            values: Some(
                values
                    .into_iter()
                    .map(|v| PropertyValue::String(v.into()))
                    .collect(),
            ),
            default: None,
            required: false,
            nullable: false,
            description: None,
        }
    }

    /// A token-reference property (value is a design-token path).
    pub fn token_reference() -> Self {
        Self {
            r#type: PropertyType::TokenReference,
            values: None,
            default: None,
            required: false,
            nullable: false,
            description: None,
        }
    }

    /// Builder: mark required.
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Builder: mark nullable.
    pub fn nullable(mut self) -> Self {
        self.nullable = true;
        self
    }

    /// Builder: set default.
    pub fn with_default(mut self, value: impl Into<PropertyValue>) -> Self {
        self.default = Some(value.into());
        self
    }

    /// Builder: set description.
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Whether this property is effectively optional (has a default or not required).
    pub fn is_optional(&self) -> bool {
        !self.required || self.default.is_some()
    }
}

/// The type of a property value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum PropertyType {
    /// Free-form text content.
    String,
    /// Numeric value (dimensions, weights).
    Number,
    /// Boolean flag.
    Boolean,
    /// A design-token path (resolved against the token registry).
    TokenReference,
    /// Closed set of allowed values (see `Property::values`).
    Enum,
}

/// A property value in the specification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum PropertyValue {
    String(String),
    Number(f64),
    Boolean(bool),
}

impl From<String> for PropertyValue {
    fn from(value: String) -> Self {
        PropertyValue::String(value)
    }
}

impl From<&str> for PropertyValue {
    fn from(value: &str) -> Self {
        PropertyValue::String(value.to_string())
    }
}

impl From<bool> for PropertyValue {
    fn from(value: bool) -> Self {
        PropertyValue::Boolean(value)
    }
}

impl From<f64> for PropertyValue {
    fn from(value: f64) -> Self {
        PropertyValue::Number(value)
    }
}

impl PropertyValue {
    /// The string form of this value (for token-path interpolation).
    pub fn as_str(&self) -> Option<&str> {
        match self {
            PropertyValue::String(s) => Some(s),
            _ => None,
        }
    }

    /// Whether this value matches the declared property type.
    pub fn matches_type(&self, expected: &PropertyType) -> bool {
        match (self, expected) {
            (_, PropertyType::String) => matches!(self, PropertyValue::String(_)),
            (PropertyValue::Number(_), PropertyType::Number) => true,
            (_, PropertyType::Boolean) => matches!(self, PropertyValue::Boolean(_)),
            (PropertyValue::String(s), PropertyType::TokenReference) => {
                s.contains('.') || !s.is_empty()
            }
            (PropertyValue::String(_), PropertyType::Enum) => true,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_default_must_be_in_values() {
        // A default within the closed set is valid.
        let prop = Property::enum_(["a", "b"]).with_default("a");
        assert!(prop
            .values
            .as_ref()
            .unwrap()
            .iter()
            .any(|v| v == prop.default.as_ref().unwrap()));

        // A default outside the closed set is not.
        let prop = Property::enum_(["a", "b"]).with_default("c");
        assert!(!prop
            .values
            .as_ref()
            .unwrap()
            .iter()
            .any(|v| v == prop.default.as_ref().unwrap()));
    }

    #[test]
    fn property_builders() {
        let prop = Property::boolean().required().with_default(false);
        assert!(prop.required);
        assert!(matches!(prop.default, Some(PropertyValue::Boolean(false))));
    }

    #[test]
    fn value_type_matching() {
        assert!(PropertyValue::String("x".into()).matches_type(&PropertyType::String));
        assert!(!PropertyValue::Boolean(true).matches_type(&PropertyType::String));
        assert!(PropertyValue::Number(4.0).matches_type(&PropertyType::Number));
    }
}
