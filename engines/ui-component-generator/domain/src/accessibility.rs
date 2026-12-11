//! Accessibility contracts: explicit, machine-readable, enforceable.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The accessibility contract of a component.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct Accessibility {
    /// The semantic role. `"native"` means the platform element's built-in
    /// semantics apply (no ARIA role override). Otherwise an ARIA role name.
    #[serde(default = "default_role")]
    pub role: String,

    /// How the accessible name is derived. Sources are tried in order;
    /// the first non-empty wins.
    #[serde(default)]
    pub accessible_name: Option<AccessibleName>,

    /// Accessible description source, if any.
    #[serde(default)]
    pub accessible_description: Option<String>,

    /// State announcements (e.g. loading progress for screen readers).
    #[serde(default)]
    pub announcements: Vec<Announcement>,

    /// Machine-readable accessibility constraints, enforceable by validation.
    #[serde(default)]
    pub constraints: Vec<A11yConstraint>,
}

fn default_role() -> String {
    "native".to_string()
}

impl Default for Accessibility {
    fn default() -> Self {
        Self {
            role: "native".to_string(),
            accessible_name: None,
            accessible_description: None,
            announcements: Vec::new(),
            constraints: Vec::new(),
        }
    }
}

impl Accessibility {
    /// Native semantics with no extra constraints.
    pub fn native() -> Self {
        Self::default()
    }

    /// Builder: set the accessible-name derivation.
    pub fn with_name_sources(
        mut self,
        sources: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.accessible_name = Some(AccessibleName {
            sources: sources.into_iter().map(|s| s.into()).collect(),
        });
        self
    }

    /// Builder: add a constraint.
    pub fn with_constraint(mut self, constraint: A11yConstraint) -> Self {
        self.constraints.push(constraint);
        self
    }

    /// Look up a constraint by id.
    pub fn constraint(&self, id: &str) -> Option<&A11yConstraint> {
        self.constraints.iter().find(|c| c.id == id)
    }

    /// All constraint ids, sorted.
    pub fn constraint_ids(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.constraints.iter().map(|c| c.id.clone()).collect();
        ids.sort();
        ids.dedup();
        ids
    }
}

/// How the accessible name is derived, in priority order.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct AccessibleName {
    /// Ordered sources: property names or `"content"`. The first non-empty
    /// source provides the accessible name.
    pub sources: Vec<String>,
}

/// A state announcement for assistive technology.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct Announcement {
    /// The interaction state that triggers the announcement.
    pub state: String,

    /// What is announced (may reference a property via `$prop`).
    pub message: String,

    /// Politeness level (WAI-ARIA live region semantics).
    #[serde(default = "default_politeness")]
    pub politeness: String, // "polite" | "assertive" | "off"
}

fn default_politeness() -> String {
    "polite".to_string()
}

/// A machine-readable accessibility constraint.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct A11yConstraint {
    /// Stable constraint identifier (referenced by compositions).
    pub id: String,

    /// The rule body.
    pub rule: A11yRule,

    /// Human/agent-readable explanation (used in diagnostics).
    pub message: String,
}

/// The body of an accessibility rule.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct A11yRule {
    /// The condition under which the rule applies.
    pub when: A11yCondition,

    /// What must hold when the condition matches.
    pub require: A11yRequirement,
}

/// A condition over properties and slots.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct A11yCondition {
    /// Properties that must be present (non-empty).
    #[serde(default)]
    pub props: Vec<String>,

    /// Properties that must be absent (empty).
    #[serde(default)]
    pub not_props: Vec<String>,

    /// Slots that must be filled.
    #[serde(default)]
    pub slots: Vec<String>,

    /// Slots that must be empty.
    #[serde(default)]
    pub not_slots: Vec<String>,
}

/// A requirement that must hold.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
#[schemars(deny_unknown_fields)]
pub enum A11yRequirement {
    /// An attribute must be present (e.g. `aria-label`).
    Attribute { attr: String },

    /// A property must be present (e.g. `label`).
    Prop { prop: String },

    /// A slot must be filled.
    Slot { slot: String },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_only_constraint() {
        let constraint = A11yConstraint {
            id: "icon-only-requires-name".to_string(),
            rule: A11yRule {
                when: A11yCondition {
                    props: vec![String::from("icon")],
                    not_props: vec![String::from("label")],
                    slots: Vec::new(),
                    not_slots: Vec::new(),
                },
                require: A11yRequirement::Attribute {
                    attr: "aria-label".to_string(),
                },
            },
            message: "Icon-only buttons must have an accessible name.".to_string(),
        };

        let a11y = Accessibility::native()
            .with_name_sources(["label", "icon"])
            .with_constraint(constraint.clone());

        assert!(a11y.constraint("icon-only-requires-name").is_some());
    }

    #[test]
    fn requirement_serialization() {
        let req = A11yRequirement::Prop {
            prop: "label".to_string(),
        };
        let json = serde_json::to_value(&req).unwrap();
        assert_eq!(json["prop"], "label");
    }

    #[test]
    fn default_role_is_native() {
        let a11y = Accessibility::default();
        assert_eq!(a11y.role, "native");
    }

    #[test]
    fn constraint_ids_sorted() {
        let a11y = Accessibility::native()
            .with_constraint(A11yConstraint {
                id: String::from("b"),
                rule: A11yRule {
                    when: A11yCondition::default(),
                    require: A11yRequirement::Prop {
                        prop: String::from("x"),
                    },
                },
                message: String::new(),
            })
            .with_constraint(A11yConstraint {
                id: String::from("a"),
                rule: A11yRule {
                    when: A11yCondition::default(),
                    require: A11yRequirement::Prop {
                        prop: String::from("y"),
                    },
                },
                message: String::new(),
            });
        assert_eq!(
            a11y.constraint_ids(),
            vec![String::from("a"), String::from("b")]
        );
    }
}
