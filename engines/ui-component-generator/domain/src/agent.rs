//! AI-agent capability metadata.
//!
//! Most of what an agent needs (identity, description, properties with types,
//! defaults and values, events, slots, accessibility constraints) is already in
//! the canonical specification. This section carries only what is NOT
//! structurally derivable: instantiation policy and action allowlists.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Agent-facing capability metadata for a component.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct AgentCapabilities {
    /// Whether an agent may instantiate this component at all.
    #[serde(default = "default_true")]
    pub instantiable: bool,

    /// Properties an agent must always provide (subset of required properties;
    /// derived from the contract when omitted).
    #[serde(default)]
    pub required_props: Vec<String>,

    /// Actions an agent is permitted to trigger. Must reference declared events
    /// or interaction states (validated). Empty = no actions permitted.
    #[serde(default)]
    pub allowed_actions: Vec<String>,

    /// Free-form agent guidance (e.g. usage notes for LLM context).
    #[serde(default)]
    pub guidance: Option<String>,

    /// Additional machine-readable metadata for protocol adapters.
    #[serde(default)]
    pub extensions: BTreeMap<String, serde_json::Value>,
}

fn default_true() -> bool {
    true
}

impl Default for AgentCapabilities {
    fn default() -> Self {
        Self {
            instantiable: true,
            required_props: Vec::new(),
            allowed_actions: Vec::new(),
            guidance: None,
            extensions: BTreeMap::new(),
        }
    }
}

impl AgentCapabilities {
    /// Fully open capabilities (instantiable, no action restrictions).
    pub fn open() -> Self {
        Self::default()
    }

    /// Builder: restrict to the given actions.
    pub fn with_actions(mut self, actions: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.allowed_actions
            .extend(actions.into_iter().map(|a| a.into()));
        self
    }

    /// Builder: set guidance.
    pub fn with_guidance(mut self, guidance: impl Into<String>) -> Self {
        self.guidance = Some(guidance.into());
        self
    }

    /// Whether the given action is permitted.
    pub fn permits_action(&self, action: &str) -> bool {
        self.allowed_actions.is_empty() || self.allowed_actions.iter().any(|a| a == action)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_instantiable() {
        assert!(AgentCapabilities::default().instantiable);
    }

    #[test]
    fn action_allowlist() {
        let caps = AgentCapabilities::open().with_actions(["press"]);
        assert!(caps.permits_action("press"));
        assert!(!caps.permits_action("hover"));

        let open = AgentCapabilities::open();
        assert!(open.permits_action("anything")); // empty allowlist = unrestricted
    }

    #[test]
    fn round_trip() {
        let caps = AgentCapabilities::open()
            .with_actions(["press"])
            .with_guidance("Use for primary actions.");
        let json = serde_json::to_string(&caps).unwrap();
        let parsed: AgentCapabilities = serde_json::from_str(&json).unwrap();
        assert!(parsed.instantiable);
        assert_eq!(parsed.allowed_actions, vec!["press".to_string()]);
    }
}
