//! Compilation targets and the target capability model.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A declared compilation target for a component.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct TargetDeclaration {
    /// The target name (e.g. `"react"`, `"handlebars"`).
    pub name: String,

    /// Capabilities the target is expected to provide for this component.
    #[serde(default)]
    pub capabilities: Vec<TargetCapability>,

    /// Documented fallbacks for capabilities the target cannot fully provide.
    #[serde(default)]
    pub fallbacks: Vec<Fallback>,
}

/// A capability a target may or may not provide. Closed set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum TargetCapability {
    /// Runtime event emission (e.g. `onPress` handlers).
    Events,
    /// Content injection into named slots.
    Slots,
    /// CSS-native interaction states (`:hover`, `:focus-visible`).
    CssNativeStates,
    /// Attribute-driven states (`[disabled]`, `[data-loading]`).
    AttributeStates,
    /// JavaScript-driven states (requires a runtime).
    JsStates,
    /// Focus management policies beyond native.
    FocusManagement,
    /// Live-region announcements.
    Announcements,
}

impl std::fmt::Display for TargetCapability {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            TargetCapability::Events => "events",
            TargetCapability::Slots => "slots",
            TargetCapability::CssNativeStates => "css-native-states",
            TargetCapability::AttributeStates => "attribute-states",
            TargetCapability::JsStates => "js-states",
            TargetCapability::FocusManagement => "focus-management",
            TargetCapability::Announcements => "announcements",
        };
        f.write_str(name)
    }
}

/// A documented fallback for a capability the target cannot fully provide.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct Fallback {
    /// The capability being substituted.
    pub capability: TargetCapability,

    /// What the target does instead (must be explicit — never silent).
    pub strategy: String,

    /// Human/agent-readable explanation of the behavioral difference.
    pub note: String,
}

/// The resolved capability profile of a target, used during compilation.
#[derive(Debug, Clone)]
pub struct TargetProfile {
    /// The target name (e.g. `"react"`).
    pub name: String,

    /// Capabilities this target fully supports.
    pub capabilities: Vec<TargetCapability>,

    /// Documented fallbacks for partially supported or unsupported features.
    pub fallbacks: Vec<Fallback>,
}

impl TargetProfile {
    /// Whether the target fully supports a capability.
    pub fn supports(&self, capability: TargetCapability) -> bool {
        self.capabilities.contains(&capability)
    }

    /// The documented fallback for a capability, if one exists.
    pub fn fallback_for(&self, capability: TargetCapability) -> Option<&Fallback> {
        self.fallbacks.iter().find(|f| f.capability == capability)
    }

    /// The React target profile (full capability set).
    pub fn react() -> Self {
        Self {
            name: "react".to_string(),
            capabilities: vec![
                TargetCapability::Events,
                TargetCapability::Slots,
                TargetCapability::CssNativeStates,
                TargetCapability::AttributeStates,
                TargetCapability::JsStates,
                TargetCapability::FocusManagement,
                TargetCapability::Announcements,
            ],
            fallbacks: Vec::new(),
        }
    }

    /// The Handlebars target profile.
    pub fn handlebars() -> Self {
        Self {
            name: "handlebars".to_string(),
            capabilities: vec![
                TargetCapability::Events,
                TargetCapability::Slots,
                TargetCapability::CssNativeStates,
                TargetCapability::AttributeStates,
            ],
            fallbacks: vec![Fallback {
                capability: TargetCapability::JsStates,
                strategy: "attribute-state".to_string(),
                note: "JS-driven states are emitted as data-attributes; a \
                        consumer-side script is required for runtime transitions."
                    .to_string(),
            }],
        }
    }

    /// The native HTML target profile (framework-agnostic, consumer-side wiring).
    pub fn native_html() -> Self {
        Self {
            name: "native-html".to_string(),
            capabilities: vec![
                TargetCapability::Events,
                TargetCapability::Slots,
                TargetCapability::CssNativeStates,
                TargetCapability::AttributeStates,
            ],
            fallbacks: vec![
                Fallback {
                    capability: TargetCapability::JsStates,
                    strategy: "attribute-state".to_string(),
                    note: "JS-driven states are emitted as data-attributes; a \
                            consumer-side script is required for runtime transitions."
                        .to_string(),
                },
                Fallback {
                    capability: TargetCapability::FocusManagement,
                    strategy: "native-focus".to_string(),
                    note: "Focus management is delegated to the native element; \
                            no programmatic focus ring or trap."
                        .to_string(),
                },
                Fallback {
                    capability: TargetCapability::Announcements,
                    strategy: "aria-live".to_string(),
                    note: "Live-region elements are emitted as static markup; \
                            a consumer-side script must update their content on state changes."
                        .to_string(),
                },
            ],
        }
    }

    /// Look up a built-in profile by name.
    pub fn builtin(name: &str) -> Option<Self> {
        match name {
            "react" => Some(Self::react()),
            "handlebars" => Some(Self::handlebars()),
            "native-html" => Some(Self::native_html()),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_profiles() {
        let react = TargetProfile::builtin("react").unwrap();
        assert!(react.supports(TargetCapability::JsStates));

        let hbs = TargetProfile::builtin("handlebars").unwrap();
        assert!(!hbs.supports(TargetCapability::JsStates));
        assert!(hbs.fallback_for(TargetCapability::JsStates).is_some());
    }

    #[test]
    fn unknown_target_is_none() {
        assert!(TargetProfile::builtin("vue").is_none());
    }

    #[test]
    fn capability_serialization() {
        let cap = TargetCapability::CssNativeStates;
        assert_eq!(serde_json::to_value(&cap).unwrap(), "css-native-states");
    }
}
