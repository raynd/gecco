//! The `gecco component` command.
//!
//! Loads a canonical component specification (through the inbound
//! [`ComponentSpecSource`] port), validates it (domain level), resolves its
//! design-token references (through the outbound [`TokenResolver`] port) and
//! compiles it into the canonical IR (application layer —
//! `application_components::compile_component`), then renders it for one or
//! more targets through the outbound [`ComponentRenderer`] port.

use anyhow::{anyhow, Context, Result};
use application_components::compile_component;
use domain_components::{TargetProfile, TokenContext};
use port_outbound::TokenResolver;

/// Options for the component command.
pub struct ComponentOptions {
    /// Path to the component specification file (JSON).
    pub input: String,

    /// Output directory for generated artifacts.
    pub output: Option<String>,

    /// Target to render (react, handlebars, native-html). `None` = validate only.
    pub target: Option<String>,

    /// Path to a DTCG token file (JSON or YAML) for token resolution.
    pub tokens: Option<String>,

    /// Suppress success messages.
    pub quiet: bool,
}

/// Execute the component command.
pub fn execute(container: &crate::container::Container, options: ComponentOptions) -> Result<()> {
    let source = container.component_spec_source();

    // 1. Load the specification through the inbound port.
    let input = std::fs::read_to_string(&options.input)
        .with_context(|| format!("failed to read component spec {}", options.input))?;
    let spec = source
        .parse_spec(&input)
        .with_context(|| format!("failed to parse component spec {}", options.input))?;

    // 2. Validate the specification (domain-level checks).
    let diagnostics = spec.validate();
    for diagnostic in &diagnostics {
        if !options.quiet {
            println!(
                "  {} [{}] {}",
                diagnostic.severity, diagnostic.code, diagnostic.message
            );
        }
    }
    if diagnostics.iter().any(|d| d.is_error()) {
        return Err(anyhow!(
            "component spec {} has {} validation error(s)",
            options.input,
            diagnostics.iter().filter(|d| d.is_error()).count()
        ));
    }

    if !options.quiet {
        println!(
            "✓ Component specification valid ({} component(s))",
            spec.components.len()
        );
    }

    // 3. Render, if a target was requested.
    let Some(target_name) = &options.target else {
        return Ok(());
    };

    let target = TargetProfile::builtin(target_name).ok_or_else(|| {
        anyhow!("unknown target '{target_name}' (supported: react, handlebars, native-html)")
    })?;

    // 4. Resolve design tokens through the outbound port, if a token file was given.
    let mut token_context = TokenContext::default();
    if let Some(tokens_path) = &options.tokens {
        let tokens_input = std::fs::read_to_string(tokens_path)
            .with_context(|| format!("failed to read token file {tokens_path}"))?;
        let registry = container
            .source("file")
            .ok_or_else(|| anyhow!("no file token source registered"))?
            .parse(&tokens_input)
            .with_context(|| format!("failed to parse token file {tokens_path}"))?;

        let resolver = container.token_resolver(registry);
        token_context = resolver.token_context();

        if !options.quiet {
            println!(
                "  Resolved {} token(s) from {}",
                token_context.tokens.len(),
                tokens_path
            );
        }
    }

    // 5. Compile each component (application layer) and render it for the target.
    let renderer = container.component_renderer(target_name);
    let sink = container.get_sink();

    for component in &spec.components {
        let compile_result = compile_component(component, &resolver_ref(&token_context));

        // Explicit, never silent: report unresolved token references.
        if !compile_result.is_complete() {
            if !options.quiet {
                eprintln!(
                    "  warning: {} unresolved token path(s) for {}",
                    compile_result.unresolved_tokens.len(),
                    component.id
                );
                for path in &compile_result.unresolved_tokens {
                    eprintln!(
                        "    unresolved token '{path}' (provide a --tokens file defining it)"
                    );
                }
            }
            return Err(anyhow!(
                "component {} references {} unresolved token path(s)",
                component.id,
                compile_result.unresolved_tokens.len()
            ));
        }

        if !options.quiet {
            println!("  Rendering {} → {}", component.id, target.name);
        }

        let artifact = renderer
            .render_component(&compile_result.compiled, &target)
            .with_context(|| format!("failed to render {}", component.id))?;

        // Emit artifacts through the file sink port.
        let out_dir = options
            .output
            .clone()
            .unwrap_or_else(|| "dist/components".to_string());

        let file_name = format!("{}.{}", component.id, renderer.extension());
        let path = std::path::Path::new(&out_dir).join(file_name);
        sink.ensure_dir(&path)?;
        sink.write(&path, &artifact.code)
            .with_context(|| format!("failed to write {}", path.display()))?;

        if let Some(css) = &artifact.css {
            let css_path = std::path::Path::new(&out_dir).join(format!("{}.css", component.id));
            sink.ensure_dir(&css_path)?;
            sink.write(&css_path, css)
                .with_context(|| format!("failed to write {}", css_path.display()))?;
        }

        for (name, content) in &artifact.auxiliary_files {
            let aux_path = std::path::Path::new(&out_dir).join(name);
            sink.ensure_dir(&aux_path)?;
            sink.write(&aux_path, content)
                .with_context(|| format!("failed to write {}", aux_path.display()))?;
        }

        if !options.quiet {
            println!("  ✓ {}", path.display());
        }

        // Report target capability gaps explicitly (never silent).
        for gap in compile_result.compiled.gaps_for(&target.name) {
            eprintln!("  ⚠ capability gap: {}", gap.describe());
        }
    }

    Ok(())
}

/// A resolver over an already-built token context (the command's token file
/// is parsed once and reused for every component in the document).
struct ContextResolver {
    context: TokenContext,
}

impl ContextResolver {
    fn new(context: &TokenContext) -> Self {
        Self {
            context: context.clone(),
        }
    }
}

fn resolver_ref(context: &TokenContext) -> ContextResolver {
    ContextResolver::new(context)
}

impl TokenResolver for ContextResolver {
    fn resolve(&self, path: &str) -> Option<port_outbound::ResolvedTokenValue> {
        let token = self.context.tokens.get(path)?;
        Some(port_outbound::ResolvedTokenValue {
            path: token.path.clone(),
            value: token.value.clone(),
            token_type: token.token_type.clone(),
        })
    }

    fn name(&self) -> &'static str {
        "component-context"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::Container;
    use domain_components::{
        A11yConstraint, A11yRequirement, Accessibility, Composition, Element, ElementNode,
        Interaction, InteractionState, Property, PropertyType, ResolvedToken, SlotRef, Structure,
    };
    use std::collections::BTreeMap;

    fn full_button() -> domain_components::Component {
        let mut component = domain_components::Component {
            id: "button".to_string(),
            name: "Button".to_string(),
            version: "1.0.0".to_string(),
            description: Some("Triggers an action.".into()),
            category: Some("action".into()),
            deprecated: None,
            structure: Some(Structure {
                root: ElementNode::Element(
                    Element::new("button")
                        .with_attribute("type", "button")
                        .with_child(ElementNode::Slot(
                            SlotRef::new("icon").with_position("start"),
                        ))
                        .with_child(ElementNode::Slot(SlotRef::new("content").required())),
                ),
            }),
            properties: BTreeMap::new(),
            interaction: Some(
                Interaction::native()
                    .with_state(InteractionState::css_native("hover"))
                    .with_state(InteractionState::from_prop("disabled", "disabled"))
                    .with_state(InteractionState::from_prop("loading", "loading"))
                    .with_event(domain_components::Event::new("press").unless_states(["disabled"])),
            ),
            accessibility: Some(
                Accessibility::native()
                    .with_name_sources(["content"])
                    .with_constraint(A11yConstraint {
                        id: "icon-only-requires-name".to_string(),
                        rule: domain_components::A11yRule {
                            when: domain_components::A11yCondition {
                                props: vec!["icon".to_string()],
                                not_props: vec!["label".to_string()],
                                slots: Vec::new(),
                                not_slots: Vec::new(),
                            },
                            require: A11yRequirement::Prop {
                                prop: "label".to_string(),
                            },
                        },
                        message: "Icon-only buttons require an accessible label.".to_string(),
                    }),
            ),
            styling: None,
            compositions: vec![
                Composition::new("button-with-text").with_slot("content", true),
                Composition::new("button-with-icon")
                    .with_slot("icon", true)
                    .with_constraint("icon-only-requires-name"),
                Composition::new("button-with-text-and-icon")
                    .with_slot("content", true)
                    .with_slot("icon", true),
            ],
            targets: vec![],
            agent: None,
        };

        component.properties.insert(
            "label".to_string(),
            Property::string().with_description("Visible text label."),
        );
        component.properties.insert(
            "icon".to_string(),
            Property::token_reference()
                .nullable()
                .with_description("Icon reference (design-token or icon path)."),
        );
        component.properties.insert(
            "disabled".to_string(),
            Property::boolean().with_default(false),
        );
        component.properties.insert(
            "loading".to_string(),
            Property::boolean().with_default(false),
        );
        component
    }

    #[test]
    fn full_button_spec_passes_validation_and_compiles() {
        let component = full_button();
        assert!(
            component.validate().is_empty(),
            "{:?}",
            component.validate()
        );

        let mut context = TokenContext::default();
        let resolver = ContextResolver::new(&context);
        let result = compile_component(&component, &resolver);

        assert!(result.is_complete());
        assert!(result.compiled.structure().is_some());
        // No styling declared: nothing to resolve, nothing missing.
        assert!(result.compiled.styles.is_empty());
        assert_eq!(result.compiled.compositions.len(), 3);
    }

    #[test]
    fn spec_validation_catches_unknown_property_reference() {
        let mut component = full_button();
        // An attribute bound to a property that does not exist.
        component.structure = Some(Structure {
            root: ElementNode::Element(Element::new("button").with_attribute(
                "data-x",
                domain_components::AttributeValue::Prop {
                    prop: "nope".to_string(),
                },
            )),
        });

        let diags = component.validate();
        assert!(diags.iter().any(|d| d.code == "unknown-prop-reference"));
    }

    #[test]
    fn property_type_is_pascal_case_in_json() {
        let property = Property::string();
        let json = serde_json::to_value(&property).unwrap();
        assert_eq!(json["type"], "String");
    }

    #[test]
    fn container_exposes_component_ports() {
        let _container = Container::new();
    }

    #[test]
    fn context_resolver_maps_tokens() {
        let mut context = TokenContext::default();
        context.tokens.insert(
            "colors.action.primary".to_string(),
            ResolvedToken {
                path: "colors.action.primary".to_string(),
                value: "#007bff".to_string(),
                token_type: Some("color".to_string()),
            },
        );

        let resolver = ContextResolver::new(&context);
        let resolved = resolver.resolve("colors.action.primary").unwrap();
        assert_eq!(resolved.value, "#007bff");
        assert!(resolver.resolve("colors.missing").is_none());
    }

    #[test]
    fn property_type_token_reference_accepts_path_like_values() {
        let property = Property::token_reference();
        assert_eq!(property.r#type, PropertyType::TokenReference);
    }

    #[test]
    fn target_profiles_are_built_for_known_targets() {
        let react = TargetProfile::builtin("react");
        let hbs = TargetProfile::builtin("handlebars");
        let native_html = TargetProfile::builtin("native-html");
        assert!(react.is_some());
        assert!(hbs.is_some());
        assert!(native_html.is_some());
        assert!(TargetProfile::builtin("vue").is_none());
    }
}
