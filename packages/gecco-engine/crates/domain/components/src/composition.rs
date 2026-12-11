//! L4 — Scoped Compositions: focused, reusable component compositions.
//!
//! A composition is a named, independently importable configuration of the base
//! component's slots and constraints. A composition MUST NOT add interaction
//! states, events, or accessibility requirements beyond the base component's
//! contract — it may only constrain which slots are filled and reference
//! existing accessibility constraints.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A named composition of a component (Layer 4).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct Composition {
    /// Stable composition identifier (e.g. `"button-with-text"`).
    pub id: String,

    /// Human/agent-readable description.
    #[serde(default)]
    pub description: Option<String>,

    /// Slot requirements for this composition, keyed by slot name.
    #[serde(default)]
    pub slots: BTreeMap<String, SlotRequirement>,

    /// Existing accessibility constraint ids that apply to this composition.
    /// Must reference constraints declared on the base component (validated).
    #[serde(default)]
    pub constraints: Vec<String>,

    /// Property defaults that apply only to this composition (may not
    /// contradict the base property's declared type or values).
    #[serde(default)]
    pub defaults: BTreeMap<String, String>,
}

impl Composition {
    /// A composition with no slot requirements.
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            description: None,
            slots: BTreeMap::new(),
            constraints: Vec::new(),
            defaults: BTreeMap::new(),
        }
    }

    /// Builder: set a slot requirement.
    pub fn with_slot(mut self, name: impl Into<String>, required: bool) -> Self {
        let mut requirement = SlotRequirement::default();
        requirement.required = required;
        self.slots.insert(name.into(), requirement);
        self
    }

    /// Builder: reference an accessibility constraint.
    pub fn with_constraint(mut self, id: impl Into<String>) -> Self {
        self.constraints.push(id.into());
        self
    }

    /// All slot names, sorted.
    pub fn slot_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.slots.keys().cloned().collect();
        names.sort();
        names.dedup();
        names
    }

    /// Slots that must be filled.
    pub fn required_slots(&self) -> Vec<&str> {
        self.slots
            .iter()
            .filter(|(_, r)| r.required)
            .map(|(name, _)| name.as_str())
            .collect()
    }
}

/// How a slot participates in a composition.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct SlotRequirement {
    /// Whether content must be provided for this slot.
    #[serde(default)]
    pub required: bool,

    /// Whether content may be provided at all (false = slot hidden).
    #[serde(default = "default_true")]
    pub allowed: bool,
}

fn default_true() -> bool {
    true
}

impl Default for SlotRequirement {
    fn default() -> Self {
        Self {
            required: false,
            allowed: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_compositions() {
        let with_text = Composition::new("button-with-text")
            .with_slot("content", true)
            .with_slot("icon", false);

        let with_icon = Composition::new("button-with-icon")
            .with_slot("icon", true)
            .with_constraint("icon-only-requires-name");

        assert_eq!(with_text.required_slots(), vec!["content"]);
        assert_eq!(with_icon.required_slots(), vec!["icon"]);
        assert_eq!(
            with_icon.constraints,
            vec!["icon-only-requires-name".to_string()]
        );
    }

    #[test]
    fn composition_round_trips() {
        let composition = Composition::new("button-with-text").with_slot("content", true);
        let json = serde_json::to_string(&composition).unwrap();
        let parsed: Composition = serde_json::from_str(&json).unwrap();
        assert!(parsed.slots["content"].required);
    }

    #[test]
    fn slot_hidden_by_default_allowed() {
        let requirement = SlotRequirement::default();
        assert!(requirement.allowed);
        assert!(!requirement.required);
    }
}
