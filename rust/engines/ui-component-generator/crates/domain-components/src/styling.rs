//! L3 — Token-to-CSS Binding: token *references* only.
//!
//! The existing DTCG token system remains authoritative for values. This layer
//! declares *which* tokens a component consumes and *how* they map to CSS
//! properties. No design-system values are hardcoded here; resolution happens
//! in the application layer against an injected token registry.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The styling contract of a component (Layer 3).
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct Styling {
    /// The CSS scope identifier. Generated selectors are derived from this
    /// (e.g. `[data-gecco="button"]`). Must be stable across versions.
    pub scope: String,

    /// Always-applied token bindings (css-property → binding).
    #[serde(default)]
    pub base: BTreeMap<String, StyleBinding>,

    /// Variant dispatch: property → value → css-property → binding, merged
    /// over `base` when the property takes that value.
    #[serde(default)]
    pub variants: BTreeMap<String, BTreeMap<String, BTreeMap<String, StyleBinding>>>,

    /// Interaction-state dispatch (L1 × L3 handshake): state name → bindings.
    #[serde(default)]
    pub states: BTreeMap<String, BTreeMap<String, StyleBinding>>,
}

impl Styling {
    /// A styling contract scoped to the given identifier.
    pub fn new(scope: impl Into<String>) -> Self {
        Self {
            scope: scope.into(),
            base: BTreeMap::new(),
            variants: BTreeMap::new(),
            states: BTreeMap::new(),
        }
    }

    /// Builder: add a base binding.
    pub fn with_base(mut self, css_property: impl Into<String>, binding: StyleBinding) -> Self {
        self.base.insert(css_property.into(), binding);
        self
    }

    /// Builder: add a variant value's bindings (property → value → css-property → binding).
    pub fn with_variant(
        mut self,
        property: &str,
        value: impl Into<String>,
        bindings: BTreeMap<String, StyleBinding>,
    ) -> Self {
        self.variants
            .entry(property.to_string())
            .or_default()
            .insert(value.into(), bindings);
        self
    }

    /// Builder: add a state's bindings.
    pub fn with_state(
        mut self,
        state: impl Into<String>,
        bindings: BTreeMap<String, StyleBinding>,
    ) -> Self {
        self.states.insert(state.into(), bindings);
        self
    }

    /// All token paths referenced anywhere in this contract, sorted and deduped.
    pub fn token_paths(&self) -> Vec<String> {
        let mut paths = Vec::new();
        collect_paths(&self.base, &mut paths);
        for values in self.variants.values() {
            for bindings in values.values() {
                collect_paths(bindings, &mut paths);
            }
        }
        for bindings in self.states.values() {
            collect_paths(bindings, &mut paths);
        }
        paths.sort();
        paths.dedup();
        paths
    }

    /// All state names referenced, sorted. (For L1×L3 cross-validation.)
    pub fn state_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.states.keys().cloned().collect();
        names.sort();
        names.dedup();
        names
    }

    /// All variant properties referenced, sorted. (For L3×contract cross-validation.)
    pub fn variant_properties(&self) -> Vec<String> {
        let mut names: Vec<String> = self.variants.keys().cloned().collect();
        names.sort();
        names.dedup();
        names
    }
}

fn collect_paths(bindings: &BTreeMap<String, StyleBinding>, out: &mut Vec<String>) {
    for binding in bindings.values() {
        // Static token paths and dispatch templates (with their `{value}`
        // placeholder); literals are not token references.
        if let Some(path) = binding.token_template() {
            out.push(path.to_string());
        }
    }
}

/// A single CSS-property binding to a design token.
///
/// The closed set of binding operators (no executable code):
/// - `Token { path }` — a static token reference.
/// - `VariantDispatch { property, template }` — the token path is selected by a
///   declared property's value via `{value}` interpolation in `template`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
#[schemars(deny_unknown_fields)]
pub enum StyleBinding {
    /// A property-dispatched token reference. The declared property's value is
    /// interpolated into `template` (e.g. `"spacing.y.{value}"`).
    ///
    /// Declared before `Token` because untagged deserialization tries variants
    /// in order: a serialized dispatch carries both `$prop` and `$token`, so it
    /// must be matched before the narrower `Token` shape.
    Dispatch {
        /// The declared property whose value selects the token.
        #[serde(rename = "$prop")]
        prop: String,
        /// Token path template with a single `{value}` placeholder.
        #[serde(rename = "$token")]
        template: String,
    },

    /// A static token reference (e.g. `"colors.action.primary"`).
    Token {
        /// The design-token path (resolved against the token registry).
        #[serde(rename = "$token")]
        path: String,
    },

    /// A static literal value (escape hatch for values with no token equivalent,
    /// e.g. `transparent`, `none`). Must be a valid CSS value; never a token path.
    Literal {
        /// The literal CSS value.
        #[serde(rename = "$value")]
        value: String,
    },
}

impl StyleBinding {
    /// A static token reference.
    pub fn token(path: impl Into<String>) -> Self {
        StyleBinding::Token { path: path.into() }
    }

    /// A property-dispatched token reference.
    pub fn dispatch(prop: impl Into<String>, template: impl Into<String>) -> Self {
        StyleBinding::Dispatch {
            prop: prop.into(),
            template: template.into(),
        }
    }

    /// A static literal CSS value.
    pub fn literal(value: impl Into<String>) -> Self {
        StyleBinding::Literal {
            value: value.into(),
        }
    }

    /// The static token path, if this is a `Token` binding.
    pub fn token_path(&self) -> Option<&str> {
        match self {
            StyleBinding::Token { path } => Some(path),
            _ => None,
        }
    }

    /// The property name this binding dispatches on, if any.
    pub fn dispatch_prop(&self) -> Option<&str> {
        match self {
            StyleBinding::Dispatch { prop, .. } => Some(prop),
            _ => None,
        }
    }

    /// The dispatch property and token template together (`None` for
    /// non-dispatch bindings). Convenience for callers that need the pair.
    pub fn dispatch_pair(&self) -> Option<(&str, &str)> {
        match self {
            StyleBinding::Dispatch { prop, template } => Some((prop.as_str(), template.as_str())),
            _ => None,
        }
    }

    /// The token path template (static or dispatched), if any.
    pub fn token_template(&self) -> Option<&str> {
        match self {
            StyleBinding::Token { path } => Some(path),
            StyleBinding::Dispatch { template, .. } => Some(template),
            StyleBinding::Literal { .. } => None,
        }
    }

    /// The literal value, if any.
    pub fn literal_value(&self) -> Option<&str> {
        match self {
            StyleBinding::Literal { value } => Some(value),
            _ => None,
        }
    }

    /// All token paths this binding can resolve to (dispatched templates are
    /// returned as-is with the placeholder; resolution happens in the app layer).
    pub fn token_paths(&self) -> Vec<String> {
        match self {
            StyleBinding::Token { path } => vec![path.clone()],
            StyleBinding::Dispatch { template, .. } => vec![template.clone()],
            StyleBinding::Literal { .. } => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn button_styling() -> Styling {
        let mut styling = Styling::new("button");

        styling.base.insert(
            "font-family".to_string(),
            StyleBinding::token("typography.fontFamily.sans"),
        );
        styling.base.insert(
            "padding-block".to_string(),
            StyleBinding::dispatch("size", "spacing.y.{value}"),
        );

        let mut primary = BTreeMap::new();
        primary.insert(
            "background-color".to_string(),
            StyleBinding::token("colors.action.primary"),
        );
        primary.insert(
            "color".to_string(),
            StyleBinding::token("colors.text.onActionPrimary"),
        );
        styling = styling.with_variant("variant", "primary", primary);

        let mut disabled = BTreeMap::new();
        disabled.insert(
            "opacity".to_string(),
            StyleBinding::token("opacity.disabled"),
        );
        disabled.insert("pointer-events".to_string(), StyleBinding::literal("none"));
        styling.states.insert("disabled".to_string(), disabled);

        styling
    }

    #[test]
    fn token_paths_are_collected() {
        let paths = button_styling().token_paths();
        assert!(paths.contains(&"colors.action.primary".to_string()));
        assert!(paths.contains(&"spacing.y.{value}".to_string()));
        // Literals are not token paths.
        assert!(!paths.iter().any(|p| p == "none"));
    }

    #[test]
    fn binding_serialization_is_tagged_by_operator() {
        let token = StyleBinding::token("colors.x");
        assert_eq!(serde_json::to_value(&token).unwrap()["$token"], "colors.x");

        let dispatch = StyleBinding::dispatch("size", "spacing.y.{value}");
        let value = serde_json::to_value(&dispatch).unwrap();
        assert_eq!(value["$prop"], "size");
        assert_eq!(value["$token"], "spacing.y.{value}");

        let literal = StyleBinding::literal("none");
        assert_eq!(serde_json::to_value(&literal).unwrap()["$value"], "none");
    }

    #[test]
    fn binding_round_trips() {
        let original = button_styling();
        let json = serde_json::to_string(&original).unwrap();
        let parsed: Styling = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.token_paths(), original.token_paths());
    }

    #[test]
    fn state_and_variant_names() {
        let styling = button_styling();
        assert_eq!(styling.state_names(), vec!["disabled".to_string()]);
        assert_eq!(styling.variant_properties(), vec!["variant".to_string()]);
    }
}
