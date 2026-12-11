use crate::TokenResolver;
use domain_components::{
    CompiledComponent, Component, Property, PropertyType, PropertyValue, ResolvedStyle,
    StyleBinding, TargetCapability, TargetGap, IR_VERSION, SCHEMA_VERSION,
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
