use super::*;
use domain_components::{
    CompiledComponent, Component, StyleBinding, TargetCapability, TargetProfile, SCHEMA_VERSION,
};
use domain_components::{Element, ElementNode, Interaction, Property, SlotRef, Structure};
use port_artifacts::FileSink;
use std::collections::HashMap;
use std::sync::Mutex;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

/// A simple in-memory resolver for tests.
struct MapResolver {
    tokens: HashMap<String, String>,
}

impl MapResolver {
    fn new(pairs: &[(&str, &str)]) -> Self {
        Self {
            tokens: pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        }
    }
}

impl TokenResolver for MapResolver {
    fn resolve(&self, path: &str) -> Option<ResolvedTokenValue> {
        self.tokens.get(path).map(|value| ResolvedTokenValue {
            path: path.to_string(),
            value: value.clone(),
            token_type: None,
        })
    }

    fn name(&self) -> &'static str {
        "test-map"
    }
}

fn button() -> Component {
    let mut component = Component {
        id: "button".to_string(),
        name: "Button".to_string(),
        version: "1.0.0".to_string(),
        description: None,
        category: None,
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
        "variant".to_string(),
        Property::enum_(["primary", "secondary"]).with_default("primary"),
    );
    component
}

struct MemorySpecs(domain_components::ComponentSpec);

impl ComponentSpecLoader for MemorySpecs {
    fn load(&self, _path: &Path) -> anyhow::Result<domain_components::ComponentSpec> {
        Ok(self.0.clone())
    }
}

struct MemoryCatalog(token_catalog::TokenCatalog);

impl TokenCatalogSource for MemoryCatalog {
    fn load(&self, _path: &Path) -> anyhow::Result<token_catalog::TokenCatalog> {
        Ok(self.0.clone())
    }
}

struct TestRenderer;

impl ComponentRenderer for TestRenderer {
    fn render_component(
        &self,
        compiled: &CompiledComponent,
        _target: &TargetProfile,
    ) -> anyhow::Result<RenderedArtifact> {
        Ok(RenderedArtifact::new(
            compiled
                .styles
                .first()
                .map(|style| style.value.clone())
                .unwrap_or_default(),
        ))
    }

    fn target_name(&self) -> &str {
        "react"
    }

    fn extension(&self) -> &str {
        "tsx"
    }
}

struct TestRenderers(TestRenderer);

impl ComponentRendererRegistry for TestRenderers {
    fn renderer(&self, target: &str) -> Option<&dyn ComponentRenderer> {
        (target == "react").then_some(&self.0)
    }
}

#[derive(Default)]
struct MemorySink(Mutex<Vec<(PathBuf, String)>>);

impl FileSink for MemorySink {
    fn write(&self, path: &Path, content: &str) -> anyhow::Result<()> {
        self.0
            .lock()
            .unwrap()
            .push((path.to_path_buf(), content.to_string()));
        Ok(())
    }

    fn ensure_dir(&self, _path: &Path) -> anyhow::Result<()> {
        Ok(())
    }

    fn name(&self) -> &'static str {
        "memory"
    }
}

#[test]
fn resolves_base_and_variant_bindings() {
    let mut component = button();
    let mut styling = domain_components::Styling::new("button");
    styling.base.insert(
        "font-family".to_string(),
        StyleBinding::token("typography.fontFamily.sans"),
    );
    styling = styling.with_variant(
        "variant",
        "primary",
        BTreeMap::from([(
            "background-color".to_string(),
            StyleBinding::token("colors.action.primary"),
        )]),
    );
    component.styling = Some(styling);

    let resolver = MapResolver::new(&[
        ("typography.fontFamily.sans", "Inter, sans-serif"),
        ("colors.action.primary", "#007bff"),
    ]);

    let result = compile_component(&component, &resolver);
    assert!(result.is_complete());

    let rules: Vec<_> = result
        .compiled
        .styles
        .iter()
        .map(|s| (s.context.as_str(), s.property.as_str(), s.value.as_str()))
        .collect();
    assert!(rules.contains(&("base", "font-family", "Inter, sans-serif")));
    assert!(rules.contains(&("variant:variant:primary", "background-color", "#007bff")));
    assert_eq!(result.compiled.styles.len(), 2);
}

#[test]
fn literals_resolve_without_tokens() {
    let mut component = button();
    let mut styling = domain_components::Styling::new("button");
    styling
        .base
        .insert("pointer-events".to_string(), StyleBinding::literal("none"));
    component.styling = Some(styling);

    let resolver = MapResolver::new(&[]);
    let result = compile_component(&component, &resolver);

    assert!(result.is_complete());
    assert_eq!(result.compiled.styles[0].value, "none");
    assert_eq!(result.compiled.styles[0].token_path, None);
}

#[test]
fn unresolved_tokens_are_reported_not_dropped_silently() {
    let mut component = button();
    let mut styling = domain_components::Styling::new("button");
    styling.base.insert(
        "background-color".to_string(),
        StyleBinding::token("colors.missing.token"),
    );
    component.styling = Some(styling);

    let resolver = MapResolver::new(&[]);
    let result = compile_component(&component, &resolver);

    assert!(!result.is_complete());
    assert_eq!(
        result.unresolved_tokens,
        vec!["colors.missing.token".to_string()]
    );
    // The missing rule is skipped; no bogus value is emitted.
    assert!(result.compiled.styles.is_empty());
}

#[test]
fn dispatch_templates_expand_per_enum_value() {
    let mut component = button();
    component.properties.insert(
        "size".to_string(),
        Property::enum_(["sm", "md"]).with_default("md"),
    );
    let mut styling = domain_components::Styling::new("button");
    styling = styling.with_variant(
        "size",
        "sm",
        BTreeMap::from([(
            "padding-block".to_string(),
            StyleBinding::dispatch("size", "spacing.y.{value}"),
        )]),
    );
    component.styling = Some(styling);

    let resolver = MapResolver::new(&[("spacing.y.sm", "4px")]);
    let result = compile_component(&component, &resolver);

    assert!(result.is_complete());
    assert_eq!(result.compiled.styles[0].context, "variant:size:sm");
    assert_eq!(result.compiled.styles[0].value, "4px");
    assert_eq!(
        result.compiled.styles[0].token_path.as_deref(),
        Some("spacing.y.sm")
    );
}

#[test]
fn unexpandable_dispatch_is_reported() {
    // A base-context dispatch on a non-enum property cannot be expanded:
    // the template is reported verbatim and no rule is emitted.
    let mut component = button();
    component
        .properties
        .insert("size".to_string(), Property::string());
    let mut styling = domain_components::Styling::new("button");
    styling.base.insert(
        "padding-block".to_string(),
        StyleBinding::dispatch("size", "spacing.y.{value}"),
    );
    component.styling = Some(styling);

    let resolver = MapResolver::new(&[]);
    let result = compile_component(&component, &resolver);

    assert_eq!(
        result.unresolved_tokens,
        vec!["spacing.y.{value}".to_string()]
    );
    assert!(result.compiled.styles.is_empty());
}

#[test]
fn base_dispatch_expands_per_enum_value() {
    // A base-context dispatch on an enum property expands into one rule per
    // declared enum value, in the variant:<prop>:<value> context.
    let mut component = button();
    component.properties.insert(
        "size".to_string(),
        Property::enum_(["sm", "md"]).with_default("md"),
    );
    let mut styling = domain_components::Styling::new("button");
    styling.base.insert(
        "padding-block".to_string(),
        StyleBinding::dispatch("size", "spacing.y.{value}"),
    );
    component.styling = Some(styling);

    let resolver = MapResolver::new(&[("spacing.y.sm", "4px"), ("spacing.y.md", "8px")]);
    let result = compile_component(&component, &resolver);

    assert!(result.is_complete());
    assert_eq!(
        result
            .compiled
            .styles
            .iter()
            .map(|s| (s.context.as_str(), s.value.as_str()))
            .collect::<Vec<_>>(),
        // Deterministic: contexts sort lexicographically ("md" < "sm").
        vec![("variant:size:md", "8px"), ("variant:size:sm", "4px"),]
    );
    assert_eq!(
        result.compiled.styles[0].token_path.as_deref(),
        Some("spacing.y.md")
    );
}

#[test]
fn explicit_variant_entry_wins_over_base_dispatch() {
    // The same (context, css-property) can be produced by both an explicit
    // variants entry and a base-context dispatch. The explicit entry wins.
    let mut component = button();
    let mut styling = domain_components::Styling::new("button");
    // Explicit variants entry.
    styling = styling.with_variant(
        "variant",
        "primary",
        BTreeMap::from([(
            "background-color".to_string(),
            StyleBinding::token("colors.explicit"),
        )]),
    );
    // Base dispatch that would also produce variant:variant:primary.
    styling.base.insert(
        "background-color".to_string(),
        StyleBinding::dispatch("variant", "colors.{value}"),
    );
    component.styling = Some(styling);

    let resolver = MapResolver::new(&[("colors.explicit", "#111"), ("colors.primary", "#222")]);
    let result = compile_component(&component, &resolver);

    let primary: Vec<_> = result
        .compiled
        .styles
        .iter()
        .filter(|s| s.context == "variant:variant:primary")
        .collect();
    assert_eq!(primary.len(), 1);
    assert_eq!(primary[0].value, "#111");
    assert_eq!(primary[0].token_path.as_deref(), Some("colors.explicit"));
}

#[test]
fn js_states_create_target_gaps() {
    let mut component = button();
    component.interaction = Some(Interaction::native().with_state(
        domain_components::InteractionState {
            name: "open".to_string(),
            source: domain_components::StateSource::Js,
            prop: None,
            attribute: None,
            description: None,
        },
    ));
    component.targets = vec![domain_components::TargetDeclaration {
        name: "handlebars".to_string(),
        capabilities: vec![TargetCapability::AttributeStates],
        fallbacks: vec![domain_components::Fallback {
            capability: TargetCapability::JsStates,
            strategy: "attribute-state".to_string(),
            note: "consumer script required".to_string(),
        }],
    }];

    let resolver = MapResolver::new(&[]);
    let result = compile_component(&component, &resolver);

    assert_eq!(result.compiled.target_gaps.len(), 1);
    assert_eq!(result.compiled.target_gaps[0].target, "handlebars");
}

#[test]
fn structure_only_component_compiles_without_tokens() {
    let mut component = button();
    component.structure = Some(Structure {
        root: ElementNode::Element(
            Element::new("button").with_child(ElementNode::Slot(SlotRef::new("content"))),
        ),
    });

    let resolver = MapResolver::new(&[]);
    let result = compile_component(&component, &resolver);

    assert!(result.is_complete());
    assert!(result.compiled.structure().is_some());
    assert!(result.compiled.styles.is_empty());
    assert_eq!(
        result.compiled.spec_schema,
        format!("gecco/component-spec/{SCHEMA_VERSION}")
    );
}

#[test]
fn ir_serialization_round_trips() {
    let mut component = button();
    let mut styling = domain_components::Styling::new("button");
    styling.base.insert(
        "color".to_string(),
        StyleBinding::token("colors.text.primary"),
    );
    component.styling = Some(styling);

    let resolver = MapResolver::new(&[("colors.text.primary", "#111111")]);
    let result = compile_component(&component, &resolver);

    let json = serde_json::to_string(&result.compiled).unwrap();
    let parsed: CompiledComponent = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed.id(), "button");
    assert_eq!(parsed.styles.len(), 1);
}

#[test]
fn compile_project_resolves_requested_viewport_before_delivering_artifact() {
    let mut component = button();
    let mut styling = domain_components::Styling::new("button");
    styling.base.insert(
        "background-color".to_string(),
        StyleBinding::token("colors.action.primary"),
    );
    component.styling = Some(styling);
    let mut spec = domain_components::ComponentSpec::new();
    spec.components.push(component);

    let catalog = token_catalog::TokenCatalog {
        schema: token_catalog::SCHEMA.to_string(),
        version: token_catalog::VERSION,
        domain: "colors".to_string(),
        viewports: vec!["vps".to_string(), "vpm".to_string()],
        tokens: [(
            "colors.action.primary".to_string(),
            token_catalog::CatalogToken {
                token_type: "color".to_string(),
                values: [
                    (
                        token_catalog::STATIC_SCOPE.to_string(),
                        "#111111".to_string(),
                    ),
                    ("vps".to_string(), "#222222".to_string()),
                    ("vpm".to_string(), "#333333".to_string()),
                ]
                .into_iter()
                .collect(),
            },
        )]
        .into_iter()
        .collect(),
    };
    let sink = MemorySink::default();
    let report = compile_project(
        &CompileRequest {
            input: PathBuf::from("button.json"),
            output: Some(PathBuf::from("out")),
            target: Some("react".to_string()),
            token_catalog: Some(PathBuf::from("catalog.json")),
            viewport: Some("vpm".to_string()),
        },
        &MemorySpecs(spec),
        &MemoryCatalog(catalog),
        &TestRenderers(TestRenderer),
        &sink,
    )
    .unwrap();

    assert_eq!(report.component_count, 1);
    assert_eq!(
        sink.0.lock().unwrap().as_slice(),
        &[(PathBuf::from("out/button.tsx"), "#333333".to_string())]
    );
}

#[test]
fn compile_project_rejects_unresolved_tokens_without_writing() {
    let mut component = button();
    let mut styling = domain_components::Styling::new("button");
    styling.base.insert(
        "background-color".to_string(),
        StyleBinding::token("colors.missing"),
    );
    component.styling = Some(styling);
    let mut spec = domain_components::ComponentSpec::new();
    spec.components.push(component);
    let sink = MemorySink::default();

    let result = compile_project(
        &CompileRequest {
            input: PathBuf::from("button.json"),
            output: None,
            target: Some("react".to_string()),
            token_catalog: None,
            viewport: None,
        },
        &MemorySpecs(spec),
        &MemoryCatalog(token_catalog::TokenCatalog::empty()),
        &TestRenderers(TestRenderer),
        &sink,
    );

    assert!(result.unwrap_err().to_string().contains("colors.missing"));
    assert!(sink.0.lock().unwrap().is_empty());
}
