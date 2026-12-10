//! Component application use cases.
//!
//! Application-layer orchestration for the component compiler over its own
//! driven ports and domain types. It has no token-engine, CLI, adapter or
//! filesystem dependency.
//!
//! This is the component counterpart of `application-tokens`. Its one
//! cross-contract responsibility: compiling a validated component into the
//! canonical IR by resolving the component's design-token *references*
//! (declared in the component domain) against the token *context* supplied
//! through the [`TokenResolver`] port — the explicit boundary between the two
//! bounded contexts.

use anyhow::{anyhow, Context, Result};
use domain_components::{
    CompiledComponent, Component, Property, PropertyType, PropertyValue, ResolvedStyle,
    StyleBinding, TargetCapability, TargetGap, IR_VERSION, SCHEMA_VERSION,
};
use domain_components::{Diagnostic, Severity, TargetProfile};
use port_artifacts::FileSink;
use std::path::{Path, PathBuf};

pub mod ports;
pub use ports::{
    ComponentRenderer, ComponentRendererRegistry, ComponentSpecLoader, RenderedArtifact,
    ResolvedTokenValue, TokenCatalogSource, TokenResolver,
};
use std::collections::BTreeMap;

/// The result of a compilation run: the canonical IR plus soft diagnostics.
///
/// Token paths that do not resolve against the provided context are reported
/// here instead of aborting the run: the IR remains structurally complete
/// (unresolved rules are simply absent) and the caller decides whether to
/// surface or fail on them.
pub struct CompilationResult {
    /// The compiled component IR (consumed by target renderers).
    pub compiled: CompiledComponent,

    /// Design-token paths the component references that did not resolve
    /// against the provided token context (deterministic, deduplicated).
    pub unresolved_tokens: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct CompileRequest {
    pub input: PathBuf,
    pub output: Option<PathBuf>,
    pub target: Option<String>,
    pub token_catalog: Option<PathBuf>,
    pub viewport: Option<String>,
}

#[derive(Debug, Default)]
pub struct CompileReport {
    pub component_count: usize,
    pub loaded_token_count: usize,
    pub diagnostics: Vec<Diagnostic>,
    pub generated_files: Vec<PathBuf>,
    pub capability_gaps: Vec<String>,
}

/// Load, validate, compile and deliver a component specification.
///
/// The token artifact is an explicit versioned contract. This use case never
/// loads token source files or imports token-engine types.
pub fn compile_project(
    request: &CompileRequest,
    specs: &dyn ComponentSpecLoader,
    catalogs: &dyn TokenCatalogSource,
    renderers: &dyn ComponentRendererRegistry,
    sink: &dyn FileSink,
) -> Result<CompileReport> {
    let spec = specs
        .load(&request.input)
        .with_context(|| format!("failed to load component spec {}", request.input.display()))?;
    let diagnostics = spec.validate();
    let errors = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.severity == Severity::Error)
        .count();
    if errors > 0 {
        anyhow::bail!(
            "component spec {} has {errors} validation error(s): {}",
            request.input.display(),
            diagnostics
                .iter()
                .filter(|diagnostic| diagnostic.severity == Severity::Error)
                .map(|diagnostic| format!("[{}] {}", diagnostic.code, diagnostic.message))
                .collect::<Vec<_>>()
                .join("; ")
        );
    }

    let mut report = CompileReport {
        component_count: spec.components.len(),
        diagnostics,
        ..CompileReport::default()
    };
    let Some(target_name) = request.target.as_deref() else {
        return Ok(report);
    };
    let target = TargetProfile::builtin(target_name)
        .ok_or_else(|| anyhow!("unknown component target '{target_name}'"))?;
    let renderer = renderers
        .renderer(target_name)
        .ok_or_else(|| anyhow!("no renderer is registered for target '{target_name}'"))?;

    let catalog = match &request.token_catalog {
        Some(path) => {
            let catalog = catalogs
                .load(path)
                .with_context(|| format!("failed to load token catalog {}", path.display()))?;
            catalog
                .validate()
                .map_err(|error| anyhow!("invalid token catalog {}: {error}", path.display()))?;
            if let Some(viewport) = &request.viewport {
                if !catalog.viewports.contains(viewport) {
                    anyhow::bail!(
                        "viewport '{viewport}' is not declared by token catalog {}",
                        path.display()
                    );
                }
            }
            catalog
        }
        None => token_catalog::TokenCatalog::empty(),
    };
    let resolver = CatalogResolver {
        catalog: &catalog,
        viewport: request.viewport.as_deref(),
    };
    report.loaded_token_count = catalog.tokens.len();

    let output_dir = request
        .output
        .as_deref()
        .unwrap_or_else(|| Path::new("dist/components"));
    for component in &spec.components {
        let compiled = compile_component(component, &resolver);
        if !compiled.is_complete() {
            anyhow::bail!(
                "component {} references unresolved token path(s): {}",
                component.id,
                compiled.unresolved_tokens.join(", ")
            );
        }
        let artifact = renderer
            .render_component(&compiled.compiled, &target)
            .with_context(|| format!("failed to render component {}", component.id))?;
        let primary = output_dir.join(format!("{}.{}", component.id, renderer.extension()));
        write_artifact(sink, &primary, &artifact.code)?;
        report.generated_files.push(primary);

        if let Some(css) = artifact.css {
            let path = output_dir.join(format!("{}.css", component.id));
            write_artifact(sink, &path, &css)?;
            report.generated_files.push(path);
        }
        for (name, content) in artifact.auxiliary_files {
            let path = output_dir.join(name);
            write_artifact(sink, &path, &content)?;
            report.generated_files.push(path);
        }
        report.capability_gaps.extend(
            compiled
                .compiled
                .gaps_for(&target.name)
                .into_iter()
                .map(|gap| gap.describe()),
        );
    }

    Ok(report)
}

fn write_artifact(sink: &dyn FileSink, path: &Path, content: &str) -> Result<()> {
    sink.ensure_dir(path)?;
    sink.write(path, content)
        .with_context(|| format!("failed to write component artifact {}", path.display()))
}

struct CatalogResolver<'a> {
    catalog: &'a token_catalog::TokenCatalog,
    viewport: Option<&'a str>,
}

impl TokenResolver for CatalogResolver<'_> {
    fn resolve(&self, path: &str) -> Option<ResolvedTokenValue> {
        let (value, token_type) = self.catalog.resolve(path, self.viewport)?;
        Some(ResolvedTokenValue {
            path: path.to_string(),
            value: value.to_string(),
            token_type: Some(token_type.to_string()),
        })
    }

    fn name(&self) -> &'static str {
        "token-catalog"
    }
}

impl CompilationResult {
    /// Whether compilation is complete: every referenced token resolved.
    pub fn is_complete(&self) -> bool {
        self.unresolved_tokens.is_empty()
    }
}

/// Compile a validated component into the canonical IR.
///
/// Resolves every styling binding against the injected [`TokenResolver`]:
///
/// - `Literal` bindings become rules directly (no token context needed).
/// - Static token bindings resolve to one rule per css property.
/// - `Dispatch` bindings (`$prop` + a single `{value}` template) expand into
///   one rule per declared enum value of the driving property — whether the
///   dispatch is declared in a `variants` map (whose key is the value) or in
///   the `base` map (whose values come from the driving property's enum).
///
/// A base-context dispatch on a property whose type is not `Enum` cannot be
/// expanded and is reported as an unresolved token path (the caller decides
/// whether that fails the run); it is never silently dropped.
///
/// Also annotates per-target capability gaps (JS-driven states on targets that
/// cannot support them, with their documented fallbacks).
///
/// Output is deterministic: styles are deduplicated by
/// (context, css-property, dispatch value) keeping the first occurrence (so an
/// explicit `variants` entry wins over a base-context dispatch expansion that
/// targets the same value and property; state rules expanded per enum value
/// stay distinct by their value), then sorted by (context, property).
///
/// A state binding that dispatches on an enum property expands per declared
/// value within the state context, recording the expanded value on the rule
/// so the backend can group rules by `:where([data-<prop>="<value>"])`
/// inside the state selector.
pub fn compile_component(component: &Component, resolver: &dyn TokenResolver) -> CompilationResult {
    let mut styles = Vec::new();
    let mut unresolved = BTreeMap::new();

    if let Some(styling) = &component.styling {
        // Variant dispatch — one context per declared property value.
        for (prop_name, values) in &styling.variants {
            for (value, bindings) in values {
                let context = format!("variant:{prop_name}:{value}");
                for (css_property, binding) in bindings {
                    resolve_binding(
                        &mut styles,
                        &context,
                        css_property,
                        binding,
                        Some(value.as_str()),
                        Some(prop_name.as_str()),
                        Some(value.as_str()),
                        resolver,
                        &mut unresolved,
                    );
                }
            }
        }

        // Base bindings. A dispatch on an enum property expands into one rule
        // per declared enum value, in the `variant:<prop>:<value>` context
        // (the runtime selector for that value). A dispatch on any other
        // property type cannot be expanded — report it, never guess.
        for (css_property, binding) in &styling.base {
            if let Some((prop, template)) = binding.dispatch_pair() {
                if template.contains("{value}") {
                    let Some(values) = component.properties.get(prop).and_then(enum_values) else {
                        unresolved.insert(template.to_string(), ());
                        continue;
                    };
                    for value in values {
                        resolve_binding(
                            &mut styles,
                            &format!("variant:{prop}:{value}"),
                            css_property,
                            binding,
                            Some(value.as_str()),
                            Some(prop),
                            Some(value.as_str()),
                            resolver,
                            &mut unresolved,
                        );
                    }
                    continue;
                }
            }
            resolve_binding(
                &mut styles,
                "base",
                css_property,
                binding,
                None,
                None,
                None,
                resolver,
                &mut unresolved,
            );
        }

        // Interaction-state dispatch — one context per declared state. A
        // state binding that dispatches on an enum property (e.g. the hover
        // fill depends on `variant`) expands per declared enum value, staying
        // in the state context; the expansion's dispatch value is recorded so
        // the selector can combine state + variant.
        for (state_name, bindings) in &styling.states {
            let context = format!("state:{state_name}");
            for (css_property, binding) in bindings {
                if let Some((prop, template)) = binding.dispatch_pair() {
                    if template.contains("{value}") {
                        let Some(values) = component.properties.get(prop).and_then(enum_values)
                        else {
                            unresolved.insert(template.to_string(), ());
                            continue;
                        };
                        for value in values {
                            resolve_binding(
                                &mut styles,
                                &context,
                                css_property,
                                binding,
                                Some(value.as_str()),
                                Some(prop),
                                Some(value.as_str()),
                                resolver,
                                &mut unresolved,
                            );
                        }
                        continue;
                    }
                }
                resolve_binding(
                    &mut styles,
                    &context,
                    css_property,
                    binding,
                    None,
                    None,
                    None,
                    resolver,
                    &mut unresolved,
                );
            }
        }

        // Determinism: an explicit `variants` entry (processed first) wins
        // over a base-context dispatch expansion for the same value and css
        // property. Then sort by (context, property) for stable output.
        styles = dedupe_and_sort(styles);
    }

    // Per-target capability gaps: any JS-driven interaction state a target
    // cannot support, with its documented fallback. Sorted for determinism.
    let mut target_gaps = Vec::new();
    if let Some(interaction) = &component.interaction {
        for state in &interaction.states {
            if let domain_components::StateSource::Js = state.source {
                for declaration in &component.targets {
                    if !declaration
                        .capabilities
                        .contains(&TargetCapability::JsStates)
                    {
                        if let Some(fallback) = declaration
                            .fallbacks
                            .iter()
                            .find(|f| f.capability == TargetCapability::JsStates)
                        {
                            target_gaps.push(TargetGap::new(
                                declaration.name.clone(),
                                TargetCapability::JsStates,
                                fallback.clone(),
                            ));
                        }
                    }
                }
            }
        }
    }
    target_gaps.sort_by(|a, b| {
        a.target
            .cmp(&b.target)
            .then_with(|| a.fallback.strategy.cmp(&b.fallback.strategy))
    });

    CompilationResult {
        compiled: CompiledComponent {
            ir_version: IR_VERSION.to_string(),
            spec_schema: format!("gecco/component-spec/{SCHEMA_VERSION}"),
            component: component.clone(),
            styles,
            compositions: component
                .compositions
                .iter()
                .map(|c| domain_components::CompiledComposition {
                    id: c.id.clone(),
                    component_id: component.id.clone(),
                    composition: c.clone(),
                    styles: Vec::new(),
                    target_gaps: Vec::new(),
                    diagnostics: Vec::new(),
                })
                .collect(),
            target_gaps,
            diagnostics: Vec::new(),
        },
        unresolved_tokens: unresolved.into_keys().collect(),
    }
}

/// The declared string values of an `Enum` property, in declaration order
/// (`None` for non-enum properties or an enum without a declared value set).
fn enum_values(property: &Property) -> Option<Vec<String>> {
    (property.r#type == PropertyType::Enum)
        .then(|| {
            property
                .values
                .as_ref()
                .map(|values| {
                    values
                        .iter()
                        .filter_map(PropertyValue::as_str)
                        .map(ToOwned::to_owned)
                        .collect()
                })
                .filter(|v: &Vec<String>| !v.is_empty())
        })
        .flatten()
}

/// Deterministic output order: keep the first occurrence of each
/// (context, css-property, dispatch-value) triple, then sort by
/// (context, property, dispatch value).
fn dedupe_and_sort(mut styles: Vec<ResolvedStyle>) -> Vec<ResolvedStyle> {
    let mut seen = std::collections::BTreeSet::new();
    styles.retain(|style| {
        seen.insert((
            style.context.clone(),
            style.property.clone(),
            style.dispatch_value.clone(),
        ))
    });
    styles.sort_by(|a, b| {
        a.context
            .cmp(&b.context)
            .then_with(|| a.property.cmp(&b.property))
            .then_with(|| a.dispatch_value.cmp(&b.dispatch_value))
    });
    styles
}

/// Resolve one binding into a style rule.
///
/// `value` is the dispatch value used to expand a `{value}` template (the
/// variant/enum value being rendered); `None` for base and state contexts.
/// `dispatch` is the property the rule dispatches on, and `dispatch_value`
/// the concrete value it was expanded for; both are recorded on the rule so
/// backends can emit the matching `[data-<prop>="<value>"]` selector group
/// and `data-<prop>` attribute.
///
/// Literals become rules directly. Token paths that do not resolve — or
/// dispatch templates that cannot be expanded (a `{value}` placeholder with
/// no driving value) — are recorded as `unresolved` and skipped: never
/// silently mapped to a wrong value.
fn resolve_binding(
    styles: &mut Vec<ResolvedStyle>,
    context: &str,
    css_property: &str,
    binding: &StyleBinding,
    value: Option<&str>,
    dispatch: Option<&str>,
    dispatch_value: Option<&str>,
    resolver: &dyn TokenResolver,
    unresolved: &mut BTreeMap<String, ()>,
) {
    if let Some(literal) = binding.literal_value() {
        let rule = ResolvedStyle::new(context, css_property, literal);
        styles.push(apply_dispatch(rule, dispatch, dispatch_value));
        return;
    }

    let Some(template) = binding.token_template() else {
        return;
    };

    let concrete = if template.contains("{value}") {
        match value {
            Some(value) => template.replace("{value}", value),
            None => {
                // A dispatch cannot be expanded outside a per-value context.
                unresolved.insert(template.to_string(), ());
                return;
            }
        }
    } else {
        template.to_string()
    };

    match resolver.resolve(&concrete) {
        Some(resolved) => {
            let rule =
                ResolvedStyle::new(context, css_property, resolved.value).with_token_path(concrete);
            styles.push(apply_dispatch(rule, dispatch, dispatch_value));
        }
        None => {
            unresolved.insert(concrete, ());
        }
    }
}

/// Apply the dispatch (property, value) pair to a rule.
fn apply_dispatch(
    mut rule: ResolvedStyle,
    dispatch: Option<&str>,
    dispatch_value: Option<&str>,
) -> ResolvedStyle {
    if let Some(prop) = dispatch {
        rule = rule.with_dispatch(prop);
    }
    if let Some(value) = dispatch_value {
        rule = rule.with_dispatch_value(value);
    }
    rule
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain_components::{Element, ElementNode, Interaction, Property, SlotRef, Structure};
    use std::collections::HashMap;
    use std::sync::Mutex;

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
}
