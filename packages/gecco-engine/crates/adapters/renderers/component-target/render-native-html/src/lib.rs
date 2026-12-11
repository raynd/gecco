//! Native HTML renderer for the [`ComponentRenderer`] port.
//!
//! Consumes the canonical [`CompiledComponent`] IR and emits a plain HTML
//! fragment with data attributes for dispatch, state, slots and events. The
//! companion CSS is target-independent and identical to the one emitted by
//! other targets. This renderer produces framework-agnostic markup suitable
//! for direct inclusion in any HTML page or template engine.

use anyhow::{anyhow, Result};
use application_components::{ComponentRenderer, RenderedArtifact};
use domain_components::{CompiledComponent, TargetProfile};

/// Native HTML component renderer.
#[derive(Default)]
pub struct NativeHtmlRenderer {
    config: NativeHtmlConfig,
}

impl NativeHtmlRenderer {
    pub fn new(config: NativeHtmlConfig) -> Self {
        Self { config }
    }
}

/// Configuration options for native HTML rendering.
#[derive(Debug, Clone)]
pub struct NativeHtmlConfig {
    /// Whether to emit a companion CSS file with the component.
    pub emit_css: bool,

    /// Whether to include a consumer-side event-wiring comment.
    pub emit_event_note: bool,
}

impl Default for NativeHtmlConfig {
    fn default() -> Self {
        Self {
            emit_css: true,
            emit_event_note: true,
        }
    }
}

impl ComponentRenderer for NativeHtmlRenderer {
    fn render_component(
        &self,
        compiled: &CompiledComponent,
        _target: &TargetProfile,
    ) -> Result<RenderedArtifact> {
        compiled
            .component
            .validate_or_err()
            .map_err(|error| anyhow!("invalid component for native HTML rendering: {error}"))?;
        let mut artifact = RenderedArtifact::new(render_html(compiled));

        if self.config.emit_css {
            artifact.css = Some(render_component_css(compiled)?);
        }

        if self.config.emit_event_note {
            artifact
                .auxiliary_files
                .push(("README.md".to_string(), render_event_wiring_note(compiled)));
        }

        Ok(artifact)
    }

    fn target_name(&self) -> &str {
        "native-html"
    }

    fn extension(&self) -> &str {
        "html"
    }

    fn output_subdir(&self) -> &str {
        "components"
    }
}

/// Render the component as a plain HTML fragment.
fn render_html(compiled: &CompiledComponent) -> String {
    let component = &compiled.component;

    // The root element from the L2 structure (native-first).
    let root_tag = component
        .structure
        .as_ref()
        .map(|s| s.root.clone())
        .and_then(|node| match node {
            domain_components::ElementNode::Element(element) => Some(element.element),
            _ => None,
        })
        .unwrap_or_else(|| "div".to_string());

    // The scope marker must use the same identifier as the companion-CSS
    // selector (styling scope, with the component id as fallback) — the same
    // rule every other target uses.
    let scope = compiled.scope().unwrap_or(&component.id);

    // Collect all attributes for the root element.
    let mut attrs: Vec<String> = vec![format!("data-gecco=\"{}\"", escape_html_attribute(scope))];

    // Collect slots and nested elements to render inside the root element.
    let mut inner_html = String::new();

    // Property-bound and literal attributes from the structure root,
    // plus slots and nested elements.
    if let Some(structure) = &component.structure {
        if let domain_components::ElementNode::Element(root_element) = &structure.root {
            for (attr_name, value) in &root_element.attributes {
                if let Some(prop) = value.bound_prop() {
                    // Property-bound attributes: use a placeholder that the
                    // consumer replaces with the actual value. The companion
                    // CSS selects on concrete `[data-<prop>=\"<value>\"]`, so
                    // the consumer must set these attributes at runtime.
                    attrs.push(format!("{attr_name}=\"{{{{{prop}}}}}\""));
                } else if let Some(literal) = value.as_literal() {
                    attrs.push(format!(
                        "{attr_name}=\"{}\"",
                        escape_html_attribute(literal)
                    ));
                }
            }

            // Slots: named content regions, in document order. Each slot
            // becomes a `data-part` region with placeholder text.
            for slot in root_element.slots() {
                if slot.required {
                    inner_html.push_str(&format!(
                        "  <span data-part=\"{name}\">{placeholder}</span>\n",
                        name = escape_html_attribute(&slot.name),
                        placeholder = if slot.name == "content" {
                            "Content goes here".to_string()
                        } else {
                            format!("{} content", slot.name)
                        }
                    ));
                } else {
                    inner_html.push_str(&format!(
                        "  <!-- Optional slot: {name} -->\n",
                        name = escape_html_attribute(&slot.name)
                    ));
                }
            }

            // Nested elements from the structure.
            for child in &root_element.children {
                if let domain_components::ElementNode::Element(nested) = child {
                    // Skip slots that were already rendered above.
                    if root_element
                        .slots()
                        .iter()
                        .any(|s| s.name == nested.element)
                    {
                        continue;
                    }

                    let mut nested_attrs: Vec<String> = Vec::new();
                    for (attr_name, value) in &nested.attributes {
                        if let Some(prop) = value.bound_prop() {
                            nested_attrs.push(format!("{attr_name}=\"{{{{{prop}}}}}\""));
                        } else if let Some(literal) = value.as_literal() {
                            nested_attrs.push(format!(
                                "{attr_name}=\"{}\"",
                                escape_html_attribute(literal)
                            ));
                        }
                    }
                    let attrs_str = if nested_attrs.is_empty() {
                        String::new()
                    } else {
                        format!(" {}", nested_attrs.join(" "))
                    };

                    // Check for slots inside this nested element.
                    let mut body = String::new();
                    for grandchild in &nested.children {
                        if let domain_components::ElementNode::Slot(slot) = grandchild {
                            body.push_str(&format!(
                                "<span data-part=\"{name}\">{placeholder}</span>",
                                name = escape_html_attribute(&slot.name),
                                placeholder = if slot.name == "content" {
                                    "Content goes here".to_string()
                                } else {
                                    format!("{} content", slot.name)
                                }
                            ));
                        }
                    }

                    if body.is_empty() {
                        inner_html.push_str(&format!(
                            "  <{element}{attrs_str}></{element}>\n",
                            element = nested.element,
                        ));
                    } else {
                        inner_html.push_str(&format!(
                            "  <{element}{attrs_str}>{body}</{element}>\n",
                            element = nested.element,
                        ));
                    }
                }
            }
        }
    }

    // Styling dispatch attributes from the IR: the companion CSS selects
    // variant rules with `[data-<prop>=\"<value>\"]`, so the current value of
    // every dispatching property must be on the element. Use a placeholder
    // that the consumer replaces at runtime.
    let mut dispatch_props: Vec<String> = compiled
        .styles
        .iter()
        .filter_map(|s| s.dispatch.clone())
        .collect();
    dispatch_props.sort();
    dispatch_props.dedup();
    for prop in &dispatch_props {
        if !component.properties.contains_key(prop) {
            continue;
        }
        attrs.push(format!("data-{prop}=\"{{{{{prop}}}}}\""));
    }

    // State attributes from the L1 contract: emitted when the driving prop is
    // true, absent otherwise — so the companion CSS `[data-<attr>]` rules apply.
    // Use a placeholder that the consumer replaces at runtime.
    if let Some(interaction) = &component.interaction {
        for state in &interaction.states {
            if let Some(prop) = &state.prop {
                let attr = state
                    .effective_attribute()
                    .unwrap_or_else(|| format!("data-{}", state.name));
                attrs.push(format!("{attr}=\"{{{{{prop}}}}}\""));
            }
        }
    }

    // Event attributes from the L1 contract: marked with `data-on-*` so a
    // consumer-side script can wire them up. The README.md auxiliary file
    // explains the wiring pattern.
    if let Some(interaction) = &component.interaction {
        for event in &interaction.events {
            let handler_name = format!("on{}", pascal_case(&event.name));
            attrs.push(format!(
                "data-on-{name}=\"{{{{{handler}}}}}\"",
                name = event.name,
                handler = handler_name
            ));
        }
    }

    // Build the output: comment header, opening tag + attributes,
    // inner content (slots/nested elements), closing tag.
    let mut out = String::new();
    out.push_str("<!-- Generated by GECCO — do not edit. -->\n");
    out.push_str("<!-- Generated component markup. -->\n");
    out.push_str(&format!("<{root_tag}\n"));
    for attr in &attrs {
        out.push_str(&format!("  {attr}\n"));
    }

    // If there is inner content (slots/nested elements), render it.
    if !inner_html.is_empty() {
        out.push_str(&inner_html);
    }

    // Close the element.
    out.push_str(&format!("</{root_tag}>\n"));

    out
}

/// Render a consumer-side event-wiring note for the native HTML target.
fn render_event_wiring_note(compiled: &CompiledComponent) -> String {
    let component = &compiled.component;

    let mut out = String::new();
    out.push_str("# Event Wiring for ");
    out.push_str(&escape_markdown_text(&component.name));
    out.push('\n');
    out.push_str("\nThis component is framework-agnostic HTML. Events are marked with `data-on-*` attributes containing placeholder values that the consumer must replace with actual handler references.\n");

    if let Some(interaction) = &component.interaction {
        for event in &interaction.events {
            let handler_name = pascal_case(&event.name);
            out.push_str("## `");
            out.push_str(&event.name);
            out.push_str("` event\n\n");

            // Show the attribute pattern.
            out.push_str("Attribute: `data-on-");
            out.push_str(&event.name);
            out.push_str("=\"{{on");
            out.push_str(&handler_name);
            out.push_str("}}\"`\n\n");

            // Show a wiring example.
            out.push_str("Example (vanilla JS):\n\n");
            out.push_str("```javascript\n");
            let selector = format!("[data-gecco=\"{}\"]", component.id);
            out.push_str(&format!(
                "const el = document.querySelector({});\n",
                js_string_literal(&selector)
            ));
            out.push_str(&format!(
                "el.addEventListener({}, (e) => {{\n",
                js_string_literal(&native_event_name(&event.name))
            ));
            out.push_str("  // Handle the event\n");
            out.push_str(&format!("  console.log('{handler_name} triggered', e);\n"));
            out.push_str("});\n");
            out.push_str("```\n\n");

            // Show guard conditions if present.
            if let Some(condition) = &event.condition {
                if !condition.not_states.is_empty() {
                    out.push_str(
                        "Guard: this event is disabled when any of these states are active:\n",
                    );
                    for state in &condition.not_states {
                        out.push_str("  - `");
                        out.push_str(state);
                        out.push_str("`\n");
                    }
                    out.push_str("\n");
                }
            }
        }
    }

    // Dispatch attribute note.
    let dispatch_props: Vec<String> = compiled
        .styles
        .iter()
        .filter_map(|s| s.dispatch.clone())
        .collect();
    if !dispatch_props.is_empty() {
        out.push_str("## Dispatch Attributes\n");
        out.push_str("\n");
        out.push_str(
            "This component uses `data-*` attributes for variant dispatch. The \
             companion CSS selects on concrete values (e.g. `[data-variant=\"primary\"]`).\n",
        );
        out.push_str("\n");
        out.push_str("Example:\n");
        out.push_str("\n");
        out.push_str("```javascript\n");
        for prop in &dispatch_props {
            if let Some(property) = component.properties.get(prop) {
                if let Some(values) = &property.values {
                    for value in values.iter().filter_map(|v| v.as_str()) {
                        out.push_str(&format!(
                            "el.setAttribute({}, {});\n",
                            js_string_literal(&format!("data-{prop}")),
                            js_string_literal(value)
                        ));
                    }
                }
            }
        }
        out.push_str("```\n");
    }

    // State attribute note.
    if let Some(interaction) = &component.interaction {
        for state in &interaction.states {
            if let Some(prop) = &state.prop {
                out.push_str("## State: `");
                out.push_str(&state.name);
                out.push_str("`\n\n");
                let attr = state
                    .effective_attribute()
                    .unwrap_or_else(|| format!("data-{}", state.name));
                out.push_str(&format!("Attribute: `{attr}=\"{{{{{prop}}}}}\"`\n\n"));
                out.push_str(
                    "The consumer must set this attribute when the driving property is true:\n",
                );
                out.push_str("\n");
                out.push_str("```javascript\n");
                out.push_str(&format!(
                    "el.setAttribute({}, props.{prop} ? '' : null);\n",
                    js_string_literal(&attr)
                ));
                out.push_str("```\n");
            }
        }
    }

    // Slot note.
    if let Some(structure) = &component.structure {
        if let domain_components::ElementNode::Element(root_element) = &structure.root {
            let slots: Vec<String> = root_element
                .slots()
                .iter()
                .map(|s| s.name.clone())
                .collect();
            if !slots.is_empty() {
                out.push_str("## Slots\n\n");
                for slot in &slots {
                    let required = root_element
                        .slots()
                        .iter()
                        .any(|s| s.name == *slot && s.required);
                    out.push_str(&format!(
                        "- `{slot}`: {}\n",
                        if required { "required" } else { "optional" }
                    ));
                }
                out.push_str("\n");
            }
        }
    }

    out
}

/// Convert an event name to a native DOM event name (e.g. "press" → "click").
fn native_event_name(event: &str) -> String {
    match event {
        "press" => "click".to_string(),
        "hover" => "mouseenter".to_string(),
        "focus" => "focus".to_string(),
        "blur" => "blur".to_string(),
        _ => event.to_string(),
    }
}

/// The target-independent companion CSS for this component (shared with every
/// other component target — see `adapter-render-component-css`).
fn render_component_css(compiled: &CompiledComponent) -> Result<String> {
    adapter_render_component_css::render_css(compiled)
}

/// Convert a name to PascalCase (e.g. `"press"` → `"Press"`).
fn pascal_case(name: &str) -> String {
    name.split(|c: char| !c.is_alphanumeric())
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

fn escape_html_attribute(value: &str) -> String {
    let mut escaped = String::new();
    for character in value.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '{' => escaped.push_str("&#123;"),
            '}' => escaped.push_str("&#125;"),
            '\n' => escaped.push_str("&#10;"),
            '\r' => escaped.push_str("&#13;"),
            character if character.is_control() => {
                escaped.push_str(&format!("&#{};", character as u32))
            }
            character => escaped.push(character),
        }
    }
    escaped
}

fn escape_markdown_text(value: &str) -> String {
    value
        .replace(['\r', '\n', '\u{2028}', '\u{2029}'], " ")
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('`', "\\`")
}

fn js_string_literal(value: &str) -> String {
    let mut escaped = String::from("'");
    for character in value.chars() {
        match character {
            '\'' => escaped.push_str("\\'"),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\u{2028}' => escaped.push_str("\\u2028"),
            '\u{2029}' => escaped.push_str("\\u2029"),
            character if character.is_control() => {
                escaped.push_str(&format!("\\u{:04x}", character as u32))
            }
            character => escaped.push(character),
        }
    }
    escaped.push('\'');
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain_components::{
        Element, ElementNode, InteractionState, Property, ResolvedStyle, SlotRef, Structure,
        IR_VERSION, SCHEMA_VERSION,
    };

    fn sample_compiled() -> CompiledComponent {
        let mut component = domain_components::Component {
            id: "button".to_string(),
            name: "Button".to_string(),
            version: "1.0.0".to_string(),
            description: Some("Triggers an action.".into()),
            category: None,
            deprecated: None,
            structure: Some(Structure {
                root: ElementNode::Element(
                    Element::new("button")
                        .with_attribute("type", "button")
                        .with_child(ElementNode::Slot(SlotRef::new("content").required())),
                ),
            }),
            properties: std::collections::BTreeMap::new(),
            interaction: Some(
                domain_components::Interaction::native()
                    .with_state(InteractionState::css_native("hover"))
                    .with_state(InteractionState::from_prop("disabled", "disabled"))
                    .with_event(domain_components::Event::new("press")),
            ),
            accessibility: None,
            styling: Some(domain_components::Styling::new("button")),
            compositions: Vec::new(),
            targets: Vec::new(),
            agent: None,
        };

        component.properties.insert(
            "label".to_string(),
            Property::string()
                .required()
                .with_description("Visible text label."),
        );
        component.properties.insert(
            "variant".to_string(),
            Property::enum_(["primary", "secondary"]).with_default("primary"),
        );
        component.properties.insert(
            "disabled".to_string(),
            Property::boolean().with_default(false),
        );

        CompiledComponent {
            ir_version: IR_VERSION.to_string(),
            spec_schema: format!("gecco/component-spec/{SCHEMA_VERSION}"),
            component,
            styles: vec![
                ResolvedStyle::new("state:hover", "opacity", "0.9"),
                ResolvedStyle::new("variant:variant:primary", "background-color", "#0069d9")
                    .with_dispatch("variant"),
            ],
            compositions: Vec::new(),
            target_gaps: Vec::new(),
            diagnostics: Vec::new(),
        }
    }

    #[test]
    fn renders_html_with_native_root() {
        let renderer = NativeHtmlRenderer::new(NativeHtmlConfig::default());
        let target = TargetProfile::native_html();
        let artifact = renderer
            .render_component(&sample_compiled(), &target)
            .unwrap();

        assert!(artifact.code.contains("<button"));
        assert!(artifact.code.contains("data-gecco=\"button\""));
        assert!(artifact.code.contains(r#"type="button""#));
        assert!(artifact.code.contains("data-part=\"content\""));
    }

    #[test]
    fn escapes_literal_attribute_values_and_uses_escaped_placeholders() {
        let mut compiled = sample_compiled();
        if let Some(domain_components::ElementNode::Element(root)) = compiled
            .component
            .structure
            .as_mut()
            .map(|structure| &mut structure.root)
        {
            root.attributes.insert(
                "title".into(),
                domain_components::AttributeValue::Literal(
                    r#"" onmouseover="alert(1)"<script>{{danger}}"#.into(),
                ),
            );
        }

        let artifact = NativeHtmlRenderer::default()
            .render_component(&compiled, &TargetProfile::native_html())
            .unwrap();
        assert!(artifact.code.contains(
            r#"title="&quot; onmouseover=&quot;alert(1)&quot;&lt;script&gt;&#123;&#123;danger&#125;&#125;""#
        ));
        assert!(!artifact.code.contains("{{danger}}"));
        assert!(artifact.code.contains(r#"data-variant="{{variant}}""#));
        assert!(!artifact.code.contains("{{{"));
    }

    #[test]
    fn dispatch_attributes_use_placeholder_syntax() {
        let renderer = NativeHtmlRenderer::new(NativeHtmlConfig::default());
        let target = TargetProfile::native_html();
        let artifact = renderer
            .render_component(&sample_compiled(), &target)
            .unwrap();

        // Double-brace placeholders use HTML escaping in template engines.
        assert!(artifact.code.contains(r#"data-variant="{{variant}}"#));
    }

    #[test]
    fn state_attributes_use_placeholder_syntax() {
        let renderer = NativeHtmlRenderer::new(NativeHtmlConfig::default());
        let target = TargetProfile::native_html();
        let artifact = renderer
            .render_component(&sample_compiled(), &target)
            .unwrap();

        // State attributes use placeholder (consumer sets at runtime).
        assert!(artifact.code.contains(r#"data-disabled="{{disabled}}"#));
    }

    #[test]
    fn event_attributes_are_marked() {
        let renderer = NativeHtmlRenderer::new(NativeHtmlConfig::default());
        let target = TargetProfile::native_html();
        let artifact = renderer
            .render_component(&sample_compiled(), &target)
            .unwrap();

        // Events are marked with data-on-* attributes.
        assert!(artifact.code.contains(r#"data-on-press="{{onPress}}"#));
    }

    #[test]
    fn emits_companion_css() {
        let renderer = NativeHtmlRenderer::new(NativeHtmlConfig::default());
        let target = TargetProfile::native_html();
        let artifact = renderer
            .render_component(&sample_compiled(), &target)
            .unwrap();

        let css = artifact.css.unwrap();
        assert!(css.contains("@layer tokens, components;"));
        assert!(css.contains("[data-gecco=\"button\"]:hover"));
    }

    #[test]
    fn emits_event_wiring_note() {
        let renderer = NativeHtmlRenderer::new(NativeHtmlConfig::default());
        let target = TargetProfile::native_html();
        let artifact = renderer
            .render_component(&sample_compiled(), &target)
            .unwrap();

        // Auxiliary README.md contains event wiring instructions.
        let readme = artifact
            .auxiliary_files
            .iter()
            .find(|(name, _)| name == "README.md");
        assert!(readme.is_some(), "Expected README.md auxiliary file");

        if let Some((_, content)) = readme {
            assert!(content.contains("Event Wiring"));
            assert!(content.contains("press"));
            assert!(content.contains("data-on-press"));
        }
    }

    #[test]
    fn scope_marker_matches_companion_css_selector() {
        let mut compiled = sample_compiled();
        if let Some(styling) = &mut compiled.component.styling {
            styling.scope = "btn".to_string();
        }

        let renderer = NativeHtmlRenderer::new(NativeHtmlConfig::default());
        let target = TargetProfile::native_html();
        let artifact = renderer.render_component(&compiled, &target).unwrap();

        // The data-gecco marker and the companion CSS must share one scope.
        assert!(artifact.code.contains("data-gecco=\"btn\""));
        assert!(artifact.css.unwrap().contains("[data-gecco=\"btn\"]"));
    }

    #[test]
    fn target_name_and_extension() {
        let renderer = NativeHtmlRenderer::new(NativeHtmlConfig::default());
        assert_eq!(renderer.target_name(), "native-html");
        assert_eq!(renderer.extension(), "html");
    }

    #[test]
    fn css_matches_react_target_shape() {
        // Cross-target consistency: the companion CSS is target-independent.
        let renderer = NativeHtmlRenderer::new(NativeHtmlConfig::default());
        let target = TargetProfile::native_html();
        let artifact = renderer
            .render_component(&sample_compiled(), &target)
            .unwrap();

        assert!(artifact.css.unwrap().contains("opacity: 0.9"));
    }

    #[test]
    fn pascal_case_conversion() {
        assert_eq!(pascal_case("press"), "Press");
        assert_eq!(pascal_case("on-click"), "OnClick");
        assert_eq!(pascal_case("hover-state"), "HoverState");
    }

    #[test]
    fn native_event_name_mapping() {
        assert_eq!(native_event_name("press"), "click");
        assert_eq!(native_event_name("hover"), "mouseenter");
        assert_eq!(native_event_name("focus"), "focus");
        assert_eq!(native_event_name("blur"), "blur");
        assert_eq!(native_event_name("custom"), "custom");
    }

    #[test]
    fn renders_nested_elements() {
        let mut component = sample_compiled();
        // Add a nested icon element.
        if let Some(ref mut structure) = component.component.structure {
            if let ElementNode::Element(ref mut root) = structure.root {
                root.children.push(ElementNode::Element(
                    Element::new("span").with_attribute("class", "icon"),
                ));
            }
        }

        let renderer = NativeHtmlRenderer::new(NativeHtmlConfig::default());
        let target = TargetProfile::native_html();
        let artifact = renderer.render_component(&component, &target).unwrap();

        assert!(artifact.code.contains("<span class=\"icon\"></span>"));
    }

    #[test]
    fn optional_slots_are_commented() {
        let mut component = sample_compiled();
        // Add an optional slot.
        if let Some(ref mut structure) = component.component.structure {
            if let ElementNode::Element(ref mut root) = structure.root {
                root.children.push(ElementNode::Slot(SlotRef::new("icon")));
            }
        }

        let renderer = NativeHtmlRenderer::new(NativeHtmlConfig::default());
        let target = TargetProfile::native_html();
        let artifact = renderer.render_component(&component, &target).unwrap();

        assert!(artifact.code.contains("<!-- Optional slot: icon -->"));
    }
}
