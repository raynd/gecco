//! L1 — Headless Interaction: framework-independent behavior.
//!
//! Defines interaction state machines, events, keyboard and focus behavior
//! independently of visual rendering and framework implementation.
//! Must be testable without a browser or any rendering target.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The interaction contract of a component (Layer 1).
///
/// `Default` is manual (not derived): a derived `Default` would leave
/// `activation` as the empty string, which validation rejects — the intended
/// default is native platform activation.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct Interaction {
    /// How the component is activated. `"native"` means the platform element's
    /// built-in activation (no custom click logic). Other values must name a
    /// declared state transition.
    #[serde(default = "default_activation")]
    pub activation: String,

    /// Independent interaction facts. These are NOT mutually exclusive states:
    /// hover and focus can both be true at once. Styling (L3) reads these;
    /// JS-driven ones require runtime support in the target.
    #[serde(default)]
    pub states: Vec<InteractionState>,

    /// Events the component emits, with optional guard conditions.
    #[serde(default)]
    pub events: Vec<Event>,

    /// Keyboard activation behavior.
    #[serde(default)]
    pub keyboard: Option<Keyboard>,

    /// Focus behavior.
    #[serde(default)]
    pub focus: Option<Focus>,
}

fn default_activation() -> String {
    "native".to_string()
}

impl Default for Interaction {
    fn default() -> Self {
        Self {
            activation: default_activation(),
            states: Vec::new(),
            events: Vec::new(),
            keyboard: None,
            focus: None,
        }
    }
}

impl Interaction {
    /// Native activation with no custom states or events.
    pub fn native() -> Self {
        Self::default()
    }

    /// Builder: add an interaction state.
    pub fn with_state(mut self, state: InteractionState) -> Self {
        self.states.push(state);
        self
    }

    /// Builder: add an event.
    pub fn with_event(mut self, event: Event) -> Self {
        self.events.push(event);
        self
    }

    /// Look up a state by name.
    pub fn state(&self, name: &str) -> Option<&InteractionState> {
        self.states.iter().find(|s| s.name == name)
    }

    /// All state names, in declaration order.
    ///
    /// Declaration order is semantic: the shared CSS cascade treats it as
    /// ascending priority (the first declared state is the weakest). Callers
    /// that need a sorted view can sort the result themselves.
    pub fn state_names(&self) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        for state in &self.states {
            if !names.contains(&state.name) {
                names.push(state.name.clone());
            }
        }
        names
    }

    /// All event names, sorted.
    pub fn event_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.events.iter().map(|e| e.name.clone()).collect();
        names.sort();
        names.dedup();
        names
    }
}

/// An independent interaction fact (not a mutually exclusive state).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct InteractionState {
    /// Stable state name (e.g. `"hover"`, `"loading"`).
    pub name: String,

    /// Where this state comes from. Closed set — determines what a target
    /// must support to render it.
    pub source: StateSource,

    /// For `Attribute` sources: the property that drives this state.
    #[serde(default)]
    pub prop: Option<String>,

    /// For `Attribute` sources: the attribute name emitted when active
    /// (defaults to `"data-<name>"`).
    #[serde(default)]
    pub attribute: Option<String>,

    /// Human/agent-readable description.
    #[serde(default)]
    pub description: Option<String>,
}

impl InteractionState {
    /// A CSS-native state (e.g. `:hover`) — no JS, no attribute needed.
    pub fn css_native(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            source: StateSource::CssNative,
            prop: None,
            attribute: None,
            description: None,
        }
    }

    /// A state driven by a property value (e.g. `disabled` prop → `[disabled]`).
    pub fn from_prop(name: impl Into<String>, prop: impl Into<String>) -> Self {
        let name = name.into();
        Self {
            attribute: Some(format!("data-{name}")),
            name,
            source: StateSource::Attribute,
            prop: Some(prop.into()),
            description: None,
        }
    }

    /// The attribute name emitted when this state is active.
    pub fn effective_attribute(&self) -> Option<String> {
        match self.source {
            StateSource::CssNative => None,
            StateSource::Attribute | StateSource::Js => Some(
                self.attribute
                    .clone()
                    .unwrap_or_else(|| format!("data-{}", self.name)),
            ),
        }
    }
}

/// Where an interaction state comes from. Closed set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum StateSource {
    /// Pure CSS pseudo-class (`:hover`, `:focus-visible`, `:active`). No JS.
    CssNative,
    /// Driven by a property value via an element attribute (`[disabled]`, `[data-loading]`).
    Attribute,
    /// Requires runtime JavaScript (e.g. a JS-managed open/closed state).
    Js,
}

/// An event the component emits.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct Event {
    /// Stable event name (e.g. `"press"`).
    pub name: String,

    /// Guard conditions; the event only fires when all hold.
    #[serde(default)]
    pub condition: Option<EventCondition>,

    /// Human/agent-readable description.
    #[serde(default)]
    pub description: Option<String>,
}

impl Event {
    /// An unconditional event.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            condition: None,
            description: None,
        }
    }

    /// Builder: only fire when none of the given states are active.
    pub fn unless_states(mut self, states: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let mut condition = EventCondition::default();
        condition
            .not_states
            .extend(states.into_iter().map(|s| s.into()));
        self.condition = Some(condition);
        self
    }

    /// Builder: only fire when all of the given states are active.
    pub fn when_states(mut self, states: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let mut condition = EventCondition::default();
        condition
            .states
            .extend(states.into_iter().map(|s| s.into()));
        self.condition = Some(condition);
        self
    }
}

/// Guard conditions for an event. All listed constraints must hold.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct EventCondition {
    /// States that must all be active.
    #[serde(default)]
    pub states: Vec<String>,

    /// States that must all be inactive.
    #[serde(default)]
    pub not_states: Vec<String>,

    /// Properties that must equal the given values.
    #[serde(default)]
    pub props: BTreeMap<String, String>,
}

/// Keyboard activation behavior.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct Keyboard {
    /// Keys that activate the component (e.g. `["Enter", "Space"]`).
    #[serde(default)]
    pub activation_keys: Vec<String>,

    /// Other key behaviors (e.g. `"Escape"` closes a dialog).
    #[serde(default)]
    pub keys: BTreeMap<String, String>, // key -> action name
}

/// Focus behavior.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct Focus {
    /// Whether a visible focus indicator is required.
    #[serde(default = "default_true")]
    pub visible: bool,

    /// Focus management policy (e.g. `"native"`, `"trap"`).
    #[serde(default = "default_focus_policy")]
    pub policy: String,
}

fn default_true() -> bool {
    true
}

fn default_focus_policy() -> String {
    "native".to_string()
}

impl Default for Focus {
    fn default() -> Self {
        Self {
            visible: true,
            policy: "native".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_interaction() {
        let interaction = Interaction::native()
            .with_state(InteractionState::css_native("hover"))
            .with_state(InteractionState::from_prop("disabled", "disabled"))
            .with_event(Event::new("press").unless_states(["disabled", "loading"]));

        // Declaration order (hover first): the CSS cascade reads it as
        // ascending priority, so this ordering is observable behavior.
        assert_eq!(
            interaction.state_names(),
            vec![String::from("hover"), String::from("disabled")]
        );
        assert_eq!(interaction.event_names(), vec![String::from("press")]);

        let disabled = interaction.state("disabled").unwrap();
        assert_eq!(
            disabled.effective_attribute().as_deref(),
            Some("data-disabled")
        );
    }

    #[test]
    fn css_native_states_have_no_attribute() {
        let state = InteractionState::css_native("hover");
        assert!(state.effective_attribute().is_none());
    }

    #[test]
    fn event_conditions_round_trip() {
        let event = Event::new("press").unless_states(["disabled"]);
        let json = serde_json::to_string(&event).unwrap();
        let parsed: Event = serde_json::from_str(&json).unwrap();
        assert_eq!(
            parsed.condition.unwrap().not_states,
            vec![String::from("disabled")]
        );
    }
}
