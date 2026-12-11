//! The canonical compiled component (IR).
//!
//! This is the normalized, validated, target-independent representation that all
//! backends consume. It is DERIVED from the canonical specification plus a
//! resolved token context — never hand-maintained, and it must not become a
//! second source of truth.

use crate::{
    accessibility::Accessibility,
    agent::AgentCapabilities,
    composition::Composition,
    diagnostics::Diagnostic,
    interaction::Interaction,
    property::Property,
    structure::Structure,
    styling::Styling,
    target::{Fallback, TargetCapability},
    Component,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The version of the compiled IR format. Bumped when the shape changes in a
/// way that requires re-derivation (never a manual migration).
pub const IR_VERSION: &str = "1";

/// A compiled component: the validated spec with token references resolved and
/// per-target capability gaps annotated. This is what backends render from.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompiledComponent {
    /// IR format version.
    pub ir_version: String,

    /// The source specification's schema version (provenance).
    pub spec_schema: String,

    /// The source component (validated; token references still present for
    /// provenance and re-resolution).
    pub component: Component,

    /// Resolved token values for every binding in the styling contract.
    /// Keyed by (css-property, selector-context) — see [`ResolvedStyle`].
    pub styles: Vec<ResolvedStyle>,

    /// Compositions, each independently compilable.
    pub compositions: Vec<CompiledComposition>,

    /// Per-target capability gaps, with their documented fallbacks.
    pub target_gaps: Vec<TargetGap>,

    /// Diagnostics produced during compilation (warnings and info; hard errors
    /// abort compilation before a `CompiledComponent` exists).
    pub diagnostics: Vec<Diagnostic>,
}

impl CompiledComponent {
    /// The component's stable identifier.
    pub fn id(&self) -> &str {
        &self.component.id
    }

    /// The component's display name.
    pub fn name(&self) -> &str {
        &self.component.name
    }

    /// The component's version.
    pub fn version(&self) -> &str {
        &self.component.version
    }

    /// Whether compilation produced any diagnostics.
    pub fn has_diagnostics(&self) -> bool {
        !self.diagnostics.is_empty()
    }

    /// The capability gaps for a specific target.
    pub fn gaps_for(&self, target: &str) -> Vec<&TargetGap> {
        self.target_gaps
            .iter()
            .filter(|g| g.target == target)
            .collect()
    }

    /// A composition by id.
    pub fn composition(&self, id: &str) -> Option<&CompiledComposition> {
        self.compositions.iter().find(|c| c.id == id)
    }

    /// The agent capability metadata (if declared).
    pub fn agent(&self) -> Option<&AgentCapabilities> {
        self.component.agent.as_ref()
    }

    /// The interaction contract (if declared).
    pub fn interaction(&self) -> Option<&Interaction> {
        self.component.interaction.as_ref()
    }

    /// The accessibility contract (if declared).
    pub fn accessibility(&self) -> Option<&Accessibility> {
        self.component.accessibility.as_ref()
    }

    /// The structure (if declared).
    pub fn structure(&self) -> Option<&Structure> {
        self.component.structure.as_ref()
    }

    /// The styling contract (if declared).
    pub fn styling(&self) -> Option<&Styling> {
        self.component.styling.as_ref()
    }

    /// All declared properties.
    pub fn properties(&self) -> &BTreeMap<String, Property> {
        &self.component.properties
    }

    /// The scope identifier for generated CSS selectors.
    pub fn scope(&self) -> Option<&str> {
        self.component.styling.as_ref().map(|s| s.scope.as_str())
    }

    /// The resolved style rules for a given selector context, in deterministic order.
    pub fn styles_for(&self, context: &str) -> Vec<&ResolvedStyle> {
        self.styles
            .iter()
            .filter(|s| s.context == context)
            .collect()
    }
}

/// A compiled composition: the base component with a specific slot configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompiledComposition {
    /// The composition's stable identifier.
    pub id: String,

    /// The source component this composition belongs to.
    pub component_id: String,

    /// The composition definition (from the spec).
    pub composition: Composition,

    /// Resolved style rules specific to this composition (if any differ from base).
    pub styles: Vec<ResolvedStyle>,

    /// Capability gaps specific to this composition.
    pub target_gaps: Vec<TargetGap>,

    /// Diagnostics specific to this composition.
    pub diagnostics: Vec<Diagnostic>,
}

impl CompiledComposition {
    /// The composition's display description.
    pub fn description(&self) -> Option<&str> {
        self.composition.description.as_deref()
    }

    /// Required slot names for this composition.
    pub fn required_slots(&self) -> Vec<&str> {
        self.composition.required_slots()
    }

    /// Whether this composition has any capability gaps for a target.
    pub fn has_gaps_for(&self, target: &str) -> bool {
        self.target_gaps.iter().any(|g| g.target == target)
    }
}

/// A resolved style rule: a CSS property with its concrete value, scoped to a
/// selector context. This is the output of token resolution — backends consume
/// these directly without re-resolving tokens.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolvedStyle {
    /// The selector context this rule applies to.
    /// Examples: `"base"`, `"variant:primary"`, `"state:hover"`,
    ///          `"state:focus+hover"` (combined).
    pub context: String,

    /// The CSS property name.
    pub property: String,

    /// The resolved value (a concrete CSS value, e.g. `"#007bff"`, `"8px"`).
    pub value: String,

    /// For a rule that was expanded for a specific property value (variant
    /// dispatch or a state binding dispatched on an enum property), the
    /// property the rule dispatches on. Backends emit the matching
    /// `[data-<prop>="<value>"]` selector group and the `data-<prop>`
    /// attribute the selector depends on. `None` for rules not tied to a
    /// property value.
    #[serde(default)]
    pub dispatch: Option<String>,

    /// The expanded property value paired with [`Self::dispatch`] (e.g.
    /// `"primary"` when `dispatch` is `"variant"`). Storing the value
    /// explicitly — rather than re-deriving it from the context string —
    /// keeps rules of one context distinct when a state dispatches per enum
    /// value. `None` when `dispatch` is `None`.
    #[serde(default)]
    pub dispatch_value: Option<String>,

    /// The token path this value was resolved from (provenance; `None` for literals).
    #[serde(default)]
    pub token_path: Option<String>,

    /// The CSS custom property name for this rule (e.g. `"--gecco-button-bg"`).
    /// Backends may emit these as custom properties for theming.
    #[serde(default)]
    pub custom_property: Option<String>,
}

impl ResolvedStyle {
    /// Create a resolved style rule.
    pub fn new(
        context: impl Into<String>,
        property: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        Self {
            context: context.into(),
            property: property.into(),
            value: value.into(),
            dispatch: None,
            dispatch_value: None,
            token_path: None,
            custom_property: None,
        }
    }

    /// Builder: set the dispatch property (for rules expanded per property
    /// value — variant contexts, or state rules dispatched on an enum).
    pub fn with_dispatch(mut self, prop: impl Into<String>) -> Self {
        self.dispatch = Some(prop.into());
        self
    }

    /// Builder: set the expanded dispatch value (see [`Self::dispatch_value`]).
    pub fn with_dispatch_value(mut self, value: impl Into<String>) -> Self {
        self.dispatch_value = Some(value.into());
        self
    }

    /// Builder: set the token provenance.
    pub fn with_token_path(mut self, path: impl Into<String>) -> Self {
        self.token_path = Some(path.into());
        self
    }

    /// The `(property, value)` pair this rule was expanded for, when the rule
    /// dispatches on a property value. Backends use it to emit the matching
    /// `[data-<prop>="<value>"]` selector group.
    pub fn dispatch_pair(&self) -> Option<(&str, &str)> {
        match (self.dispatch.as_deref(), self.dispatch_value.as_deref()) {
            (Some(prop), Some(value)) => Some((prop, value)),
            _ => None,
        }
    }

    /// Builder: set the custom property name.
    pub fn with_custom_property(mut self, name: impl Into<String>) -> Self {
        self.custom_property = Some(name.into());
        self
    }

    /// The CSS declaration string (e.g. `"background-color: #007bff;"`).
    pub fn declaration(&self) -> String {
        format!("{}: {};", self.property, self.value)
    }

    /// The CSS custom property declaration (e.g. `"--gecco-button-bg: #007bff"`).
    pub fn custom_property_declaration(&self) -> Option<String> {
        self.custom_property
            .as_ref()
            .map(|name| format!("{name}: {}", self.value))
    }
}

/// A capability gap: a feature the target cannot fully provide, with its fallback.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetGap {
    /// The target this gap applies to.
    pub target: String,

    /// The capability that is missing or partial.
    pub capability: TargetCapability,

    /// The documented fallback strategy.
    pub fallback: Fallback,
}

impl TargetGap {
    /// Create a gap for the given target and capability.
    pub fn new(
        target: impl Into<String>,
        capability: TargetCapability,
        fallback: Fallback,
    ) -> Self {
        Self {
            target: target.into(),
            capability,
            fallback,
        }
    }

    /// A human-readable description of this gap.
    pub fn describe(&self) -> String {
        format!(
            "[{}] {} — fallback: {}",
            self.target, self.capability, self.fallback.strategy
        )
    }
}

/// A token value resolved from the token registry, with its type.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolvedToken {
    /// The token path (e.g. `"colors.action.primary"`).
    pub path: String,

    /// The resolved value (e.g. `"#007bff"`).
    pub value: String,

    /// The token's type (e.g. `"color"`, `"dimension"`).
    #[serde(default)]
    pub token_type: Option<String>,
}

/// The resolved token context for a compilation run. This is the output of the
/// application-layer `TokenResolver` port — the domain does not resolve tokens,
/// it receives them already resolved.
#[derive(Debug, Clone, Default)]
pub struct TokenContext {
    /// All resolved tokens available for this compilation.
    pub tokens: BTreeMap<String, ResolvedToken>,
}

impl TokenContext {
    /// Look up a token by path.
    pub fn get(&self, path: &str) -> Option<&ResolvedToken> {
        self.tokens.get(path)
    }

    /// Resolve a token path, returning the value or an error string.
    pub fn resolve(&self, path: &str) -> Result<&str, String> {
        self.tokens
            .get(path)
            .map(|t| t.value.as_str())
            .ok_or_else(|| format!("unresolved token: {path}"))
    }

    /// Whether all the given paths resolve.
    pub fn resolves_all(&self, paths: &[String]) -> bool {
        paths.iter().all(|p| self.tokens.contains_key(p))
    }

    /// All unresolved paths from the given list.
    pub fn unresolved<'a>(&'a self, paths: &'a [String]) -> Vec<&'a str> {
        paths
            .iter()
            .filter(|p| !self.tokens.contains_key(*p))
            .map(|s| s.as_str())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::styling::StyleBinding;

    fn sample_compiled() -> CompiledComponent {
        let component = Component {
            id: "button".to_string(),
            name: "Button".to_string(),
            version: "1.0.0".to_string(),
            description: Some("A button.".into()),
            category: None,
            deprecated: None,
            structure: None,
            properties: BTreeMap::new(),
            interaction: None,
            accessibility: None,
            styling: Some(Styling::new("button")),
            compositions: Vec::new(),
            targets: Vec::new(),
            agent: None,
        };

        let mut styles = vec![
            ResolvedStyle::new("base", "font-family", "Inter, sans-serif")
                .with_token_path("typography.fontFamily.sans"),
        ];

        styles.push(
            ResolvedStyle::new("variant:primary", "background-color", "#007bff")
                .with_token_path("colors.action.primary"),
        );

        CompiledComponent {
            ir_version: IR_VERSION.to_string(),
            spec_schema: format!("gecco/component-spec/{}", crate::SCHEMA_VERSION),
            component,
            styles,
            compositions: Vec::new(),
            target_gaps: Vec::new(),
            diagnostics: Vec::new(),
        }
    }

    #[test]
    fn compiled_component_accessors() {
        let compiled = sample_compiled();
        assert_eq!(compiled.id(), "button");
        assert_eq!(compiled.name(), "Button");
        assert_eq!(compiled.scope(), Some("button"));
        assert!(!compiled.has_diagnostics());
    }

    #[test]
    fn styles_for_context() {
        let compiled = sample_compiled();
        assert_eq!(compiled.styles_for("base").len(), 1);
        assert_eq!(compiled.styles_for("variant:primary").len(), 1);
        assert_eq!(compiled.styles_for("state:hover").len(), 0);
    }

    #[test]
    fn resolved_style_declaration() {
        let style = ResolvedStyle::new("base", "color", "#fff");
        // A declaration is a complete CSS statement, terminating included.
        assert_eq!(style.declaration(), "color: #fff;");

        let with_cp = style.clone().with_custom_property("--gecco-button-color");
        assert_eq!(
            with_cp.custom_property_declaration().as_deref(),
            Some("--gecco-button-color: #fff")
        );
    }

    #[test]
    fn token_context_resolution() {
        let mut context = TokenContext::default();
        context.tokens.insert(
            "colors.action.primary".to_string(),
            ResolvedToken {
                path: "colors.action.primary".to_string(),
                value: "#007bff".to_string(),
                token_type: Some("color".to_string()),
            },
        );

        assert_eq!(context.resolve("colors.action.primary").unwrap(), "#007bff");
        assert!(context.resolve("colors.missing").is_err());

        let paths = vec![
            "colors.action.primary".to_string(),
            "colors.missing".to_string(),
        ];
        assert_eq!(context.unresolved(&paths), vec!["colors.missing"]);
    }

    #[test]
    fn target_gap_description() {
        let gap = TargetGap::new(
            "handlebars",
            crate::target::TargetCapability::JsStates,
            Fallback {
                capability: crate::target::TargetCapability::JsStates,
                strategy: "attribute-state".to_string(),
                note: "requires consumer script".to_string(),
            },
        );
        assert!(gap.describe().contains("handlebars"));
    }

    #[test]
    fn unused_binding_guard() {
        let _ = StyleBinding::token("x");
    }
}
