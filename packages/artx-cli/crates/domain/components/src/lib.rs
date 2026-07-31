use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Root component specification structure.
pub struct ComponentSpec {
    pub components: Vec<Component>,
    pub metadata: HashMap<String, String>,
}

impl ComponentSpec {
    pub fn new() -> Self {
        Self {
            components: Vec::new(),
            metadata: HashMap::new(),
        }
    }

    pub fn add_component(&mut self, component: Component) {
        self.components.push(component);
    }
}

/// A UI component with configurable properties and states.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Component {
    /// Unique component name (e.g., "Button", "Card", "Modal")
    pub name: String,

    /// Description of the component's purpose
    pub description: Option<String>,

    /// Component properties (configurable via props)
    pub props: HashMap<String, Property>,

    /// Component states (e.g., "default", "hover", "active")
    pub states: Vec<State>,

    /// Named slots for content composition
    pub slots: Vec<Slot>,

    /// Default state name (usually "default" or "base")
    pub default_state: String,
}

impl Component {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: None,
            props: HashMap::new(),
            states: vec![State::new("default")],
            slots: Vec::new(),
            default_state: "default".to_string(),
        }
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn add_prop(mut self, name: impl Into<String>, prop: Property) -> Self {
        self.props.insert(name.into(), prop);
        self
    }

    pub fn add_state(mut self, state: State) -> Self {
        if !self.states.iter().any(|s| s.name == state.name) {
            self.states.push(state);
        }
        self
    }

    pub fn set_default_state(mut self, name: impl Into<String>) -> Self {
        self.default_state = name.into();
        self
    }

    pub fn add_slot(mut self, slot: Slot) -> Self {
        if !self.slots.iter().any(|s| s.name == slot.name) {
            self.slots.push(slot);
        }
        self
    }
}

/// A configurable property with type information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Property {
    pub r#type: PropertyType,
    pub default_value: Option<String>,
    pub description: Option<String>,
    pub required: bool,
}

impl Property {
    pub fn new(typ: PropertyType) -> Self {
        Self {
            r#type: typ,
            default_value: None,
            description: None,
            required: false,
        }
    }

    pub fn with_default(mut self, value: impl Into<String>) -> Self {
        self.default_value = Some(value.into());
        self
    }
}

/// Property types that components can accept.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PropertyType {
    /// String value (e.g., color names, text content)
    String,

    /// Numeric value (dimensions, weights, etc.)
    Number,

    /// Boolean flag
    Boolean,

    /// Token reference (resolved via tokens domain)
    TokenReference(String),
}

/// Component state with variant-specific styling.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct State {
    pub name: String,
    pub description: Option<String>,
    pub overrides: HashMap<String, String>, // property -> value override
}

impl State {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: None,
            overrides: HashMap::new(),
        }
    }
}

/// Named slot for content composition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Slot {
    pub name: String,
    pub description: Option<String>,
    pub required: bool,
}

impl Slot {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: None,
            required: false,
        }
    }
}

/// Component processing and validation utilities.
pub mod processor {
    use super::*;

    /// Validate component specification structure.
    pub fn validate_spec(spec: &ComponentSpec) -> Result<()> {
        if spec.components.is_empty() {
            bail!("ComponentSpec must contain at least one component");
        }

        for component in &spec.components {
            validate_component(component)?;
        }

        Ok(())
    }

    /// Validate individual component structure.
    fn validate_component(component: &Component) -> Result<()> {
        if component.name.trim().is_empty() {
            bail!("Component must have a non-empty name");
        }

        // Ensure default state exists
        if !component
            .states
            .iter()
            .any(|s| s.name == component.default_state)
        {
            bail!(
                "Component '{}' has non-existent default state: {}",
                component.name,
                component.default_state
            );
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_component_creation() {
        let mut button = Component::new("Button");
        button = button.with_description("Primary action button");

        let size_prop = Property::new(PropertyType::TokenReference("spacing-size-4".to_string()))
            .with_default("medium".to_string());
        button = button.add_prop("size", size_prop);

        assert_eq!(button.name, "Button");
        assert_eq!(
            button.description,
            Some("Primary action button".to_string())
        );
        assert!(button.props.contains_key("size"));
    }

    #[test]
    fn test_spec_validation() {
        let mut spec = ComponentSpec::new();
        spec.add_component(Component::new("Button"));

        processor::validate_spec(&spec).unwrap();
    }

    #[test]
    fn test_state_overrides() {
        let mut state = State::new("hover");
        state
            .overrides
            .insert("background-color".to_string(), "#007bff".to_string());

        assert_eq!(
            state.overrides.get("background-color"),
            Some(&"#007bff".to_string())
        );
    }
}
