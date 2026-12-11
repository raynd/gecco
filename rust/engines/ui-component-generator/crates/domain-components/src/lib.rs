//! GECCO component domain.
//!
//! The canonical, framework-independent model of a UI component specification.
//! This is the single source of truth from which GECCO validates, resolves,
//! composes and compiles components for multiple targets.
//!
//! The model is organized around the five conceptual component layers:
//!
//! - **L1 Headless Interaction** — [`interaction`]: states, events, keyboard, focus.
//! - **L2 Universal Templates** — [`structure`]: semantic element tree and slots.
//! - **L3 Token-to-CSS Binding** — [`styling`]: token *references* only (values live
//!   in the token domain; resolution happens in the application layer).
//! - **L4 Scoped Compositions** — [`composition`]: reusable, independently importable
//!   compositions that must not escalate the base contract.
//! - **L5 Domain Assembly** — a consumer-side concern; the compiler supports it via
//!   scoped CSS and never owns it.
//!
//! The domain is infrastructure-independent: no filesystem, network, CLI or
//! framework dependencies. Token *resolution* is an application-layer concern
//! behind a port; the domain only models token *references*.

pub mod accessibility;
pub mod agent;
pub mod compiled;
pub mod composition;
pub mod diagnostics;
pub mod interaction;
pub mod property;
pub mod structure;
pub mod styling;
pub mod target;
pub mod validation;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub use accessibility::*;
pub use agent::*;
pub use compiled::*;
pub use composition::*;
pub use diagnostics::*;
pub use interaction::*;
pub use property::*;
pub use structure::*;
pub use styling::*;
pub use target::*;

pub mod schema;
pub use schema::component_spec_json_schema;

/// The current component specification schema version.
pub const SCHEMA_VERSION: &str = "1";

/// Root component specification document (the canonical, serialized form).
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct ComponentSpec {
    /// Schema version discriminator (e.g. `"gecco/component-spec/1"`).
    #[serde(rename = "$schema")]
    pub schema: String,

    /// Components defined by this document.
    #[serde(default)]
    pub components: Vec<Component>,

    /// Free-form document metadata (generator, source provenance).
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
}

impl ComponentSpec {
    /// Create an empty specification with the current schema version.
    pub fn new() -> Self {
        Self {
            schema: format!("gecco/component-spec/{SCHEMA_VERSION}"),
            components: Vec::new(),
            metadata: BTreeMap::new(),
        }
    }

    /// Validate the whole document. Returns all diagnostics (empty = valid).
    pub fn validate(&self) -> Vec<Diagnostic> {
        let mut diags = validation::validate_spec(self);
        for component in &self.components {
            diags.extend(component.validate());
        }
        diags
    }

    /// Validate and fail: returns an error if any diagnostic is a hard error.
    pub fn validate_or_err(&self) -> Result<(), String> {
        let diags = self.validate();
        match diags.iter().find(|d| d.severity == Severity::Error) {
            Some(d) => Err(format!("{}: {}", d.code, d.message)),
            None => Ok(()),
        }
    }

    /// Look up a component by its stable identifier.
    pub fn get(&self, id: &str) -> Option<&Component> {
        self.components.iter().find(|c| c.id == id)
    }
}

/// A single canonical component definition.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct Component {
    // ── Identity & metadata ────────────────────────────────────────────────
    /// Stable, kebab-case identifier (e.g. `"button"`).
    pub id: String,
    /// Display name (e.g. `"Button"`).
    pub name: String,
    /// Semver of the component's public contract.
    pub version: String,
    /// Human/agent-readable purpose description.
    #[serde(default)]
    pub description: Option<String>,
    /// Catalog grouping (e.g. `"action"`, `"input"`).
    #[serde(default)]
    pub category: Option<String>,
    /// Deprecation metadata, if the component is deprecated.
    #[serde(default)]
    pub deprecated: Option<Deprecation>,

    // ── L2: Universal Templates (semantic structure) ──────────────────────
    #[serde(default)]
    pub structure: Option<Structure>,

    // ── Public contract ────────────────────────────────────────────────────
    /// Declared properties, keyed by name (sorted for determinism).
    #[serde(default)]
    pub properties: BTreeMap<String, Property>,

    // ── L1: Headless Interaction ───────────────────────────────────────────
    #[serde(default)]
    pub interaction: Option<Interaction>,

    // ── Accessibility (explicit, machine-readable) ─────────────────────────
    #[serde(default)]
    pub accessibility: Option<Accessibility>,

    // ── L3: Token-to-CSS Binding (references only) ─────────────────────────
    #[serde(default)]
    pub styling: Option<Styling>,

    // ── L4: Scoped Compositions ────────────────────────────────────────────
    #[serde(default)]
    pub compositions: Vec<Composition>,

    // ── Compilation targets & capability model ─────────────────────────────
    #[serde(default)]
    pub targets: Vec<TargetDeclaration>,

    // ── AI-agent capability metadata ───────────────────────────────────────
    #[serde(default)]
    pub agent: Option<AgentCapabilities>,
}

impl Component {
    /// Validate this component across all levels that the domain can check.
    /// (Token-reference resolution and target compatibility are application-level.)
    pub fn validate(&self) -> Vec<Diagnostic> {
        validation::validate_component(self)
    }

    /// Validate and fail: returns an error if any diagnostic is a hard error.
    pub fn validate_or_err(&self) -> Result<(), String> {
        let diags = self.validate();
        match diags.iter().find(|d| d.severity == Severity::Error) {
            Some(d) => Err(format!("{}: {}", d.code, d.message)),
            None => Ok(()),
        }
    }
}

/// Deprecation metadata for a component.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct Deprecation {
    /// Version in which the component was deprecated.
    pub since: String,
    /// Replacement component identifier, if any.
    #[serde(default)]
    pub replacement: Option<String>,
}

/// Compatibility metadata for a component.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Compatibility {
    /// Minimum GECCO compiler version required.
    #[serde(default)]
    pub min_compiler: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn minimal_button() -> Component {
        let mut component = Component {
            id: "button".to_string(),
            name: "Button".to_string(),
            version: "1.0.0".to_string(),
            description: Some("Triggers an action when activated.".into()),
            category: Some("action".into()),
            deprecated: None,
            structure: None,
            properties: BTreeMap::new(),
            interaction: None,
            accessibility: None,
            styling: None,
            compositions: Vec::new(),
            targets: Vec::new(),
            agent: None,
        };

        component.properties.insert(
            "label".to_string(),
            Property {
                r#type: PropertyType::String,
                values: None,
                default: None,
                required: true,
                nullable: false,
                description: Some("Visible text label.".into()),
            },
        );

        component
    }

    #[test]
    fn minimal_component_is_valid() {
        let component = minimal_button();
        assert!(
            component.validate().is_empty(),
            "{:?}",
            component.validate()
        );
    }

    #[test]
    fn empty_id_fails() {
        let mut component = minimal_button();
        component.id.clear();
        assert!(component.validate_or_err().is_err());
    }

    #[test]
    fn spec_round_trips_through_json() {
        let mut spec = ComponentSpec::new();
        spec.components.push(minimal_button());

        let json = serde_json::to_string(&spec).unwrap();
        let parsed: ComponentSpec = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.components.len(), 1);
        assert_eq!(parsed.get("button").unwrap().name, "Button");
    }

    #[test]
    fn spec_validation_aggregates_component_diagnostics() {
        let mut spec = ComponentSpec::new();
        let mut component = minimal_button();
        component.id.clear(); // invalid
        spec.components.push(component);

        let diags = spec.validate();
        assert!(diags.iter().any(|d| d.severity == Severity::Error));
    }
}
