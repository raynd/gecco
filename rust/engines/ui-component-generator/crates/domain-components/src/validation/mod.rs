//! Specification validation (domain level).
//!
//! Implements the pure, infrastructure-independent levels of the GECCO
//! validation pipeline (PHASE2-DESIGN §6): type, semantic, composition and
//! accessibility checks. Token-reference resolution (level 5) and target
//! compatibility (level 8) are application-level concerns that need an injected
//! token registry / target profile, and are not checked here.
//!
//! All iteration is over sorted collections so diagnostics are deterministic.

use crate::{accessibility::A11yRequirement, Component, ComponentSpec, Diagnostic, SCHEMA_VERSION};

/// Validate a whole specification document (document-level checks only).
pub fn validate_spec(spec: &ComponentSpec) -> Vec<Diagnostic> {
    let mut diags = Vec::new();

    // Schema version must be the current one.
    let expected = format!("gecco/component-spec/{SCHEMA_VERSION}");
    if spec.schema != expected {
        diags.push(
            Diagnostic::error(
                "schema-version-mismatch",
                format!("expected $schema {expected:?}, found {:?}", spec.schema),
            )
            .at_path("/$schema"),
        );
    }

    // Component ids must be unique within the document.
    let mut seen: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    for (index, component) in spec.components.iter().enumerate() {
        if !seen.insert(component.id.as_str()) {
            diags.push(
                Diagnostic::error(
                    "duplicate-component-id",
                    format!("component id {:?} is declared more than once", component.id),
                )
                .at_path(format!("/components/{index}/id")),
            );
        }
    }

    diags
}

/// Validate a single component across all domain-checkable levels.
pub fn validate_component(component: &Component) -> Vec<Diagnostic> {
    let mut diags = Vec::new();

    validate_identity(component, &mut diags);
    validate_properties(component, &mut diags);
    validate_structure(component, &mut diags);
    validate_interaction(component, &mut diags);
    validate_styling(component, &mut diags);
    validate_compositions(component, &mut diags);
    validate_accessibility(component, &mut diags);
    validate_agent(component, &mut diags);

    diags
}

// ── Identity ────────────────────────────────────────────────────────────────

fn validate_identity(component: &Component, diags: &mut Vec<Diagnostic>) {
    let base = format!("/components/{}", component.id);

    if component.id.is_empty() {
        diags.push(
            Diagnostic::error("empty-id", "component id must not be empty")
                .at_path(format!("{base}/id")),
        );
    } else if !is_kebab_case(&component.id) {
        diags.push(
            Diagnostic::error(
                "invalid-component-id",
                format!("component id {:?} must be kebab-case", component.id),
            )
            .at_path(format!("{base}/id")),
        );
    }

    if component.name.is_empty() {
        diags.push(
            Diagnostic::error("empty-name", "component name must not be empty")
                .at_path(format!("{base}/name")),
        );
    }

    if !is_semver_like(&component.version) {
        diags.push(
            Diagnostic::warning(
                "version-not-semver",
                format!(
                    "component version {:?} is not semver-like (expected MAJOR.MINOR.PATCH)",
                    component.version
                ),
            )
            .at_path(format!("{base}/version")),
        );
    }

    if let Some(deprecation) = &component.deprecated {
        if !is_semver_like(&deprecation.since) {
            diags.push(
                Diagnostic::warning(
                    "deprecated-since-not-semver",
                    format!(
                        "deprecation.since {:?} is not semver-like",
                        deprecation.since
                    ),
                )
                .at_path(format!("{base}/deprecated/since")),
            );
        }
    }
}

// ── Properties (levels 3 & 4) ───────────────────────────────────────────────

fn validate_properties(component: &Component, diags: &mut Vec<Diagnostic>) {
    let base = format!("/components/{}/properties", component.id);

    for (name, property) in &component.properties {
        let path = format!("{base}/{name}");
        if !is_safe_identifier(name) {
            diags.push(
                Diagnostic::error(
                    "invalid-property-name",
                    format!("property name {name:?} must be a safe identifier"),
                )
                .at_path(path.clone()),
            );
        }

        // Level 3: default value must match the declared type.
        if let Some(default) = &property.default {
            if !default.matches_type(&property.r#type) {
                diags.push(
                    Diagnostic::error(
                        "default-type-mismatch",
                        format!(
                            "property {name:?} default {:?} does not match declared type {:?}",
                            default, property.r#type
                        ),
                    )
                    .at_path(format!("{path}/default")),
                );
            }
        }

        // Level 4: enum default must be within the closed `values` set.
        if property.r#type == crate::PropertyType::Enum {
            match &property.values {
                Some(values) => {
                    if values.is_empty() {
                        diags.push(
                            Diagnostic::error(
                                "enum-empty-values",
                                format!("property {name:?} is an enum but declares no values"),
                            )
                            .at_path(format!("{path}/values")),
                        );
                    }
                    if let Some(default) = &property.default {
                        if !values.contains(default) {
                            diags.push(
                                Diagnostic::error(
                                    "enum-default-not-in-values",
                                    format!(
                                    "property {name:?} default {:?} is not in its declared values",
                                    default
                                ),
                                )
                                .at_path(format!("{path}/default")),
                            );
                        }
                    }
                }
                None => {
                    diags.push(
                        Diagnostic::error(
                            "enum-missing-values",
                            format!("property {name:?} is an enum but declares no values"),
                        )
                        .at_path(format!("{path}/values")),
                    );
                }
            }
        }
    }
}

// ── Structure (level 4: $prop references) ───────────────────────────────────

fn validate_structure(component: &Component, diags: &mut Vec<Diagnostic>) {
    let Some(structure) = &component.structure else {
        return;
    };

    let base = format!("/components/{}/structure", component.id);
    check_element_props(
        &component.id,
        &base,
        structure.root.clone(),
        &component.properties,
        diags,
    );
}

fn check_element_props(
    component_id: &str,
    base: &str,
    node: crate::ElementNode,
    properties: &std::collections::BTreeMap<String, crate::Property>,
    diags: &mut Vec<Diagnostic>,
) {
    match node {
        crate::ElementNode::Slot(slot) => {
            if slot.name.is_empty() {
                diags.push(
                    Diagnostic::error("empty-slot-name", "slot name must not be empty")
                        .at_path(format!("{base}/slot")),
                );
            } else if !is_safe_identifier(&slot.name) {
                diags.push(
                    Diagnostic::error(
                        "invalid-slot-name",
                        format!("slot name {:?} must be a safe identifier", slot.name),
                    )
                    .at_path(format!("{base}/slot")),
                );
            }
            // An explicit slot→property binding must reference a declared
            // property (renderers emit `props.<prop>` for it — an undeclared
            // binding would produce untyped code).
            if let Some(prop) = &slot.prop {
                check_prop_reference(component_id, base, prop, properties, diags);
            }
        }
        crate::ElementNode::Element(element) => {
            if !is_safe_element_name(&element.element) {
                diags.push(
                    Diagnostic::error(
                        "invalid-element-name",
                        format!("element tag {:?} is not a safe HTML name", element.element),
                    )
                    .at_path(format!("{base}/element")),
                );
            }

            for (attr_name, value) in &element.attributes {
                validate_attribute_name(attr_name, base, diags);
                if let Some(literal) = value.as_literal() {
                    validate_attribute_value(attr_name, literal, base, diags);
                }
                if let Some(prop) = value.bound_prop() {
                    check_prop_reference(component_id, base, prop, properties, diags);
                }
            }

            for (aria_name, value) in &element.aria {
                validate_attribute_name(aria_name, base, diags);
                if let Some(literal) = value.as_literal() {
                    validate_attribute_value(aria_name, literal, base, diags);
                }
                if let Some(prop) = value.bound_prop() {
                    check_prop_reference(component_id, base, prop, properties, diags);
                }
            }

            for child in &element.children {
                check_element_props(component_id, base, child.clone(), properties, diags);
            }
        }
    }
}

fn check_prop_reference(
    component_id: &str,
    base: &str,
    prop: &str,
    properties: &std::collections::BTreeMap<String, crate::Property>,
    diags: &mut Vec<Diagnostic>,
) {
    if !properties.contains_key(prop) {
        diags.push(
            Diagnostic::error(
                "unknown-prop-reference",
                format!("{component_id}: reference to undeclared property {prop:?}"),
            )
            .at_path(format!("{base}/$prop")),
        );
    }
}

// ── Interaction (level 4: state uniqueness, event conditions) ───────────────

fn validate_interaction(component: &Component, diags: &mut Vec<Diagnostic>) {
    let Some(interaction) = &component.interaction else {
        return;
    };

    let base = format!("/components/{}/interaction", component.id);

    // State names must be unique.
    let mut seen: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    for state in &interaction.states {
        if !is_kebab_case(&state.name) {
            diags.push(
                Diagnostic::error(
                    "invalid-state-name",
                    format!("interaction state {:?} must be kebab-case", state.name),
                )
                .at_path(format!("{base}/states")),
            );
        }
        if !seen.insert(state.name.as_str()) {
            diags.push(
                Diagnostic::error(
                    "duplicate-state",
                    format!(
                        "interaction state {:?} is declared more than once",
                        state.name
                    ),
                )
                .at_path(format!("{base}/states")),
            );
        }

        if let Some(attribute) = state.effective_attribute() {
            validate_attribute_name(&attribute, &format!("{base}/states"), diags);
        }

        // Attribute-sourced states must name a declared property.
        if let crate::StateSource::Attribute = state.source {
            if let Some(prop) = &state.prop {
                if !component.properties.contains_key(prop) {
                    diags.push(
                        Diagnostic::error(
                            "unknown-prop-reference",
                            format!(
                                "state {:?} is driven by undeclared property {prop:?}",
                                state.name
                            ),
                        )
                        .at_path(format!("{base}/states")),
                    );
                }
            } else {
                diags.push(
                    Diagnostic::error(
                        "state-missing-prop",
                        format!(
                            "attribute-sourced state {:?} must name a driving property",
                            state.name
                        ),
                    )
                    .at_path(format!("{base}/states")),
                );
            }
        }
    }

    // Event condition state references must resolve to declared states.
    let state_names: std::collections::BTreeSet<&str> =
        interaction.states.iter().map(|s| s.name.as_str()).collect();
    for event in &interaction.events {
        if !is_kebab_case(&event.name) {
            diags.push(
                Diagnostic::error(
                    "invalid-event-name",
                    format!("event name {:?} must be kebab-case", event.name),
                )
                .at_path(format!("{base}/events")),
            );
        }
        if let Some(condition) = &event.condition {
            for state in &condition.states {
                if !state_names.contains(state.as_str()) {
                    diags.push(
                        Diagnostic::error(
                            "unknown-state-reference",
                            format!(
                                "event {:?} condition references undeclared state {state:?}",
                                event.name
                            ),
                        )
                        .at_path(format!("{base}/events")),
                    );
                }
            }
            for state in &condition.not_states {
                if !state_names.contains(state.as_str()) {
                    diags.push(
                        Diagnostic::error(
                            "unknown-state-reference",
                            format!(
                                "event {:?} condition references undeclared state {state:?}",
                                event.name
                            ),
                        )
                        .at_path(format!("{base}/events")),
                    );
                }
            }

            // Event condition property references must resolve to declared properties.
            for prop in condition.props.keys() {
                if !component.properties.contains_key(prop) {
                    diags.push(
                        Diagnostic::error(
                            "unknown-prop-reference",
                            format!(
                                "event {:?} condition references undeclared property {prop:?}",
                                event.name
                            ),
                        )
                        .at_path(format!("{base}/events")),
                    );
                }
            }
        }

        // Non-native activation must name a declared state.
    }

    if interaction.activation != "native" && !state_names.contains(interaction.activation.as_str())
    {
        diags.push(
            Diagnostic::error(
                "unknown-activation",
                format!(
                    "activation {:?} must be \"native\" or a declared state name",
                    interaction.activation
                ),
            )
            .at_path(format!("{base}/activation")),
        );
    }
}

// ── Styling (levels 3 & 4: binding refs, L1×L3 handshake) ───────────────────

fn validate_styling(component: &Component, diags: &mut Vec<Diagnostic>) {
    let Some(styling) = &component.styling else {
        return;
    };

    let base = format!("/components/{}/styling", component.id);

    if !is_kebab_case(&styling.scope) {
        diags.push(
            Diagnostic::error(
                "invalid-scope",
                format!("styling scope {:?} must be kebab-case", styling.scope),
            )
            .at_path(format!("{base}/scope")),
        );
    }

    // Level 4: dispatch bindings must reference declared properties.
    check_bindings(
        &component.id,
        &base,
        "base",
        &styling.base,
        &component.properties,
        diags,
    );

    for (prop_name, values) in &styling.variants {
        if !component.properties.contains_key(prop_name) {
            diags.push(
                Diagnostic::error(
                    "unknown-variant-property",
                    format!("styling variant dispatches on undeclared property {prop_name:?}"),
                )
                .at_path(format!("{base}/variants/{prop_name}")),
            );
        } else if let Some(property) = component.properties.get(prop_name) {
            // The dispatching property should be an enum (closed set) for the
            // variant map to be exhaustive; warn otherwise.
            if property.r#type != crate::PropertyType::Enum {
                diags.push(
                    Diagnostic::warning(
                        "variant-property-not-enum",
                        format!(
                            "styling variant dispatches on {prop_name:?} which is not an enum; \
                         the value set is open"
                        ),
                    )
                    .at_path(format!("{base}/variants/{prop_name}")),
                );
            }
        }

        for (value, bindings) in values {
            check_bindings(
                &component.id,
                &base,
                &format!("variants/{prop_name}/{value}"),
                bindings,
                &component.properties,
                diags,
            );
        }
    }

    // L1×L3 handshake: styling state names must be declared interaction states.
    let Some(interaction) = &component.interaction else {
        if !styling.states.is_empty() {
            diags.push(
                Diagnostic::error(
                    "styling-state-without-interaction",
                    format!(
                    "styling declares {} state(s) but the component has no interaction contract",
                    styling.states.len()
                ),
                )
                .at_path(format!("{base}/states")),
            );
        }
        return;
    };

    let state_names: std::collections::BTreeSet<&str> =
        interaction.states.iter().map(|s| s.name.as_str()).collect();
    for (state_name, bindings) in &styling.states {
        if !state_names.contains(state_name.as_str()) {
            diags.push(
                Diagnostic::error(
                    "unknown-styling-state",
                    format!("styling state {state_name:?} is not a declared interaction state"),
                )
                .at_path(format!("{base}/states/{state_name}")),
            );
        }
        check_bindings(
            &component.id,
            &base,
            &format!("states/{state_name}"),
            bindings,
            &component.properties,
            diags,
        );
    }
}

fn check_bindings(
    component_id: &str,
    base: &str,
    context: &str,
    bindings: &std::collections::BTreeMap<String, crate::StyleBinding>,
    properties: &std::collections::BTreeMap<String, crate::Property>,
    diags: &mut Vec<Diagnostic>,
) {
    for (css_property, binding) in bindings {
        let path = format!("{base}/{context}/{css_property}");

        // Level 4: dispatch bindings must reference declared properties.
        if let Some(prop) = binding.dispatch_prop() {
            if !properties.contains_key(prop) {
                diags.push(
                    Diagnostic::error("unknown-prop-reference", format!(
                        "{component_id}: binding {css_property:?} dispatches on undeclared property {prop:?}",
                    ))
                    .at_path(path.clone()),
                );
            }
        }

        // Level 3: a dispatch template must contain exactly one {value} placeholder.
        if let Some(template) = binding.token_template() {
            let count = template.matches("{value}").count();
            if binding.dispatch_prop().is_some() && count != 1 {
                diags.push(
                    Diagnostic::error("invalid-dispatch-template", format!(
                        "binding {css_property:?} template {template:?} must contain exactly one {{value}} placeholder"
                    ))
                    .at_path(path.clone()),
                );
            }

            // A static token path must not contain a placeholder.
            if binding.dispatch_prop().is_none() && template.contains("{value}") {
                diags.push(
                    Diagnostic::error("placeholder-in-static-token", format!(
                        "binding {css_property:?} is a static token reference but contains {{value}}"
                    ))
                    .at_path(path.clone()),
                );
            }

            // Token paths must not contain whitespace.
            if template.contains(' ') {
                diags.push(
                    Diagnostic::warning(
                        "token-path-with-space",
                        format!("binding {css_property:?} token path contains whitespace"),
                    )
                    .at_path(path.clone()),
                );
            }
        }

        if css_property.is_empty() {
            diags.push(
                Diagnostic::error("empty-css-property", "css property name must not be empty")
                    .at_path(path),
            );
        }
    }
}

// ── Compositions (level 6: slot refs, no contract escalation) ───────────────

fn validate_compositions(component: &Component, diags: &mut Vec<Diagnostic>) {
    if component.compositions.is_empty() {
        return;
    }

    let base = format!("/components/{}/compositions", component.id);

    // Slot names available in the structure tree.
    let slot_names: std::collections::BTreeSet<String> = component
        .structure
        .as_ref()
        .map(|s| s.root.slot_names().into_iter().collect())
        .unwrap_or_default();

    // Accessibility constraint ids available on the base component.
    let constraint_ids: std::collections::BTreeSet<String> = component
        .accessibility
        .as_ref()
        .map(|a| a.constraint_ids().into_iter().collect())
        .unwrap_or_default();

    // Composition ids must be unique.
    let mut seen: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();

    for (index, composition) in component.compositions.iter().enumerate() {
        let cpath = format!("{base}/{index}");

        if composition.id.is_empty() {
            diags.push(
                Diagnostic::error("empty-composition-id", "composition id must not be empty")
                    .at_path(format!("{cpath}/id")),
            );
        } else if !seen.insert(composition.id.as_str()) {
            diags.push(
                Diagnostic::error(
                    "duplicate-composition-id",
                    format!(
                        "composition id {:?} is declared more than once",
                        composition.id
                    ),
                )
                .at_path(format!("{cpath}/id")),
            );
        }

        // Slot references must exist in the structure tree.
        for slot_name in composition.slot_names() {
            if !slot_names.contains(&slot_name) {
                diags.push(
                    Diagnostic::error(
                        "unknown-slot-reference",
                        format!(
                            "composition {:?} references undeclared slot {slot_name:?}",
                            composition.id
                        ),
                    )
                    .at_path(format!("{cpath}/slots/{slot_name}")),
                );
            }
        }

        // Constraint references must resolve to declared a11y constraints.
        for constraint in &composition.constraints {
            if !constraint_ids.contains(constraint) {
                diags.push(
                    Diagnostic::error("unknown-constraint-reference", format!(
                        "composition {:?} references undeclared accessibility constraint {constraint:?}",
                        composition.id
                    ))
                    .at_path(format!("{cpath}/constraints")),
                );
            }
        }

        // Defaults must reference declared properties and match their type.
        for (prop_name, value) in &composition.defaults {
            let Some(property) = component.properties.get(prop_name) else {
                diags.push(
                    Diagnostic::error(
                        "unknown-prop-reference",
                        format!(
                            "composition {:?} default references undeclared property {prop_name:?}",
                            composition.id
                        ),
                    )
                    .at_path(format!("{cpath}/defaults/{prop_name}")),
                );
                continue;
            };

            let value = crate::PropertyValue::String(value.clone());
            if !value.matches_type(&property.r#type) {
                diags.push(
                    Diagnostic::error("default-type-mismatch", format!(
                        "composition {:?} default for {prop_name:?} does not match its declared type",
                        composition.id
                    ))
                    .at_path(format!("{cpath}/defaults/{prop_name}")),
                );
            }

            // Enum defaults must be within the closed values set.
            if property.r#type == crate::PropertyType::Enum {
                if let Some(values) = &property.values {
                    if !values.contains(&value) {
                        diags.push(
                            Diagnostic::error("enum-default-not-in-values", format!(
                                "composition {:?} default {value:?} for enum {prop_name:?} is not in its declared values",
                                composition.id
                            ))
                            .at_path(format!("{cpath}/defaults/{prop_name}")),
                        );
                    }
                }
            }
        }

        // No contract escalation: a composition may not introduce states, events
        // or accessibility requirements beyond the base contract. The model does
        // not let compositions declare those, so this is structurally enforced;
        // the only escape hatch (defaults) is checked above.
    }
}

// ── Accessibility (level 7) ─────────────────────────────────────────────────

fn validate_accessibility(component: &Component, diags: &mut Vec<Diagnostic>) {
    let Some(accessibility) = &component.accessibility else {
        return;
    };

    let base = format!("/components/{}/accessibility", component.id);

    // Accessible-name sources must be declared properties or the literal "content".
    if let Some(name) = &accessibility.accessible_name {
        for source in &name.sources {
            if source != "content" && !component.properties.contains_key(source) {
                diags.push(
                    Diagnostic::error("unknown-name-source", format!(
                        "accessible name source {source:?} is neither \"content\" nor a declared property"
                    ))
                    .at_path(format!("{base}/accessibleName/sources")),
                );
            }
        }
    }

    // Announcements must reference declared interaction states.
    let state_names: std::collections::BTreeSet<&str> = component
        .interaction
        .as_ref()
        .map(|i| i.states.iter().map(|s| s.name.as_str()).collect())
        .unwrap_or_default();

    for announcement in &accessibility.announcements {
        if !state_names.contains(announcement.state.as_str()) {
            diags.push(
                Diagnostic::error(
                    "unknown-announcement-state",
                    format!(
                        "announcement references undeclared state {:?}",
                        announcement.state
                    ),
                )
                .at_path(format!("{base}/announcements")),
            );
        }

        // Politeness must be one of the WAI-ARIA live-region values.
        if !matches!(
            announcement.politeness.as_str(),
            "polite" | "assertive" | "off"
        ) {
            diags.push(
                Diagnostic::error(
                    "invalid-politeness",
                    format!(
                        "announcement politeness {:?} must be \"polite\", \"assertive\" or \"off\"",
                        announcement.politeness
                    ),
                )
                .at_path(format!("{base}/announcements")),
            );
        }
    }

    // Constraint ids must be unique.
    let mut seen: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    for constraint in &accessibility.constraints {
        if !seen.insert(constraint.id.as_str()) {
            diags.push(
                Diagnostic::error(
                    "duplicate-constraint-id",
                    format!(
                        "accessibility constraint id {:?} is declared more than once",
                        constraint.id
                    ),
                )
                .at_path(format!("{base}/constraints")),
            );
        }

        // Constraint rule references must resolve.
        match &constraint.rule.require {
            A11yRequirement::Prop { prop } => {
                if !component.properties.contains_key(prop) {
                    diags.push(
                        Diagnostic::error(
                            "unknown-prop-reference",
                            format!(
                                "constraint {:?} requires undeclared property {prop:?}",
                                constraint.id
                            ),
                        )
                        .at_path(format!("{base}/constraints")),
                    );
                }
            }
            A11yRequirement::Slot { slot } => {
                let slot_names: std::collections::BTreeSet<String> = component
                    .structure
                    .as_ref()
                    .map(|s| s.root.slot_names().into_iter().collect())
                    .unwrap_or_default();
                if !slot_names.contains(slot) {
                    diags.push(
                        Diagnostic::error(
                            "unknown-slot-reference",
                            format!(
                                "constraint {:?} requires undeclared slot {slot:?}",
                                constraint.id
                            ),
                        )
                        .at_path(format!("{base}/constraints")),
                    );
                }
            }
            A11yRequirement::Attribute { .. } => {}
        }

        // Condition property references must resolve.
        for prop in &constraint.rule.when.props {
            if !component.properties.contains_key(prop) {
                diags.push(
                    Diagnostic::error(
                        "unknown-prop-reference",
                        format!(
                            "constraint {:?} condition references undeclared property {prop:?}",
                            constraint.id
                        ),
                    )
                    .at_path(format!("{base}/constraints")),
                );
            }
        }
        for prop in &constraint.rule.when.not_props {
            if !component.properties.contains_key(prop) {
                diags.push(
                    Diagnostic::error(
                        "unknown-prop-reference",
                        format!(
                            "constraint {:?} condition references undeclared property {prop:?}",
                            constraint.id
                        ),
                    )
                    .at_path(format!("{base}/constraints")),
                );
            }
        }

        // Condition slot references must resolve.
        let slot_names: std::collections::BTreeSet<String> = component
            .structure
            .as_ref()
            .map(|s| s.root.slot_names().into_iter().collect())
            .unwrap_or_default();
        for slot in &constraint.rule.when.slots {
            if !slot_names.contains(slot) {
                diags.push(
                    Diagnostic::error(
                        "unknown-slot-reference",
                        format!(
                            "constraint {:?} condition references undeclared slot {slot:?}",
                            constraint.id
                        ),
                    )
                    .at_path(format!("{base}/constraints")),
                );
            }
        }
        for slot in &constraint.rule.when.not_slots {
            if !slot_names.contains(slot) {
                diags.push(
                    Diagnostic::error(
                        "unknown-slot-reference",
                        format!(
                            "constraint {:?} condition references undeclared slot {slot:?}",
                            constraint.id
                        ),
                    )
                    .at_path(format!("{base}/constraints")),
                );
            }
        }
    }

    // Icon-only ⇒ name source present: if a constraint requires an accessible
    // name (aria-label) but no name sources are declared, the rule can never be
    // satisfied — that is a spec error.
    if let Some(name) = &accessibility.accessible_name {
        for constraint in &accessibility.constraints {
            if let A11yRequirement::Attribute { attr } = &constraint.rule.require {
                if attr == "aria-label" && name.sources.is_empty() {
                    diags.push(
                        Diagnostic::error("missing-name-source", format!(
                            "constraint {:?} requires an accessible name but no name sources are declared",
                            constraint.id
                        ))
                        .at_path(format!("{base}/accessibleName")),
                    );
                }
            }
        }
    }
}

// ── Agent capabilities (level 9, domain-checkable subset) ───────────────────

fn validate_agent(component: &Component, diags: &mut Vec<Diagnostic>) {
    let Some(agent) = &component.agent else {
        return;
    };

    let base = format!("/components/{}/agent", component.id);

    // required_props must reference declared properties.
    for prop in &agent.required_props {
        if !component.properties.contains_key(prop) {
            diags.push(
                Diagnostic::error(
                    "unknown-prop-reference",
                    format!("agent required_props references undeclared property {prop:?}",),
                )
                .at_path(format!("{base}/requiredProps")),
            );
        }
    }

    // allowed_actions must reference declared events or interaction states.
    let event_names: std::collections::BTreeSet<&str> = component
        .interaction
        .as_ref()
        .map(|i| i.events.iter().map(|e| e.name.as_str()).collect())
        .unwrap_or_default();
    let state_names: std::collections::BTreeSet<&str> = component
        .interaction
        .as_ref()
        .map(|i| i.states.iter().map(|s| s.name.as_str()).collect())
        .unwrap_or_default();

    for action in &agent.allowed_actions {
        if !event_names.contains(action.as_str()) && !state_names.contains(action.as_str()) {
            diags.push(
                Diagnostic::error("unknown-action-reference", format!(
                    "agent allowed_actions references {action:?} which is neither a declared event nor state"
                ))
                .at_path(format!("{base}/allowedActions")),
            );
        }
    }

    // AI safety: no executable content in guidance.
    if let Some(guidance) = &agent.guidance {
        if looks_executable(guidance) {
            diags.push(
                Diagnostic::error(
                    "executable-guidance",
                    format!("agent guidance appears to contain executable content: {guidance:?}"),
                )
                .at_path(format!("{base}/guidance")),
            );
        }
    }
}

// ── Helpers ─────────────────────────────────────────────────────────────────

/// Whether a string is kebab-case (lowercase alphanumerics separated by single dashes).
fn is_kebab_case(value: &str) -> bool {
    if value.is_empty() || value.contains("--") || value.starts_with('-') || value.ends_with('-') {
        return false;
    }
    value.split('-').all(|part| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    })
}

fn is_safe_identifier(value: &str) -> bool {
    let mut chars = value.chars();
    matches!(
        chars.next(),
        Some(c) if c.is_ascii_alphabetic() || c == '_'
    ) && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn is_safe_element_name(value: &str) -> bool {
    let mut chars = value.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn is_safe_attribute_name(value: &str) -> bool {
    let mut chars = value.chars();
    let valid_syntax = matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == ':')
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':' | '.'));
    let normalized = value.to_ascii_lowercase();
    valid_syntax
        && !normalized.starts_with("on")
        && normalized != "dangerouslysetinnerhtml"
        && normalized != "srcdoc"
}

fn validate_attribute_name(name: &str, base: &str, diags: &mut Vec<Diagnostic>) {
    if !is_safe_attribute_name(name) {
        diags.push(
            Diagnostic::error(
                "invalid-attribute-name",
                format!("attribute name {name:?} is not safe for generated markup"),
            )
            .at_path(format!("{base}/attributes/{name}")),
        );
    }
}

fn validate_attribute_value(name: &str, value: &str, base: &str, diags: &mut Vec<Diagnostic>) {
    if !matches!(
        name.to_ascii_lowercase().as_str(),
        "href" | "src" | "action" | "formaction" | "xlink:href"
    ) {
        return;
    }

    let normalized: String = value
        .chars()
        .filter(|c| !c.is_ascii_control() && !c.is_ascii_whitespace())
        .flat_map(char::to_lowercase)
        .collect();
    if normalized.starts_with("javascript:") || normalized.starts_with("data:text/html") {
        diags.push(
            Diagnostic::error(
                "unsafe-url-attribute",
                format!("attribute {name:?} contains an executable URL"),
            )
            .at_path(format!("{base}/attributes/{name}")),
        );
    }
}

/// Whether a string looks like `MAJOR.MINOR.PATCH` (pre-release/build suffixes allowed).
fn is_semver_like(value: &str) -> bool {
    let core = value.split(['-', '+']).next().unwrap_or(value);
    let mut parts = core.split('.');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(major), Some(minor), Some(patch)) => {
            !major.is_empty()
                && !minor.is_empty()
                && !patch.is_empty()
                && major.chars().all(|c| c.is_ascii_digit())
                && minor.chars().all(|c| c.is_ascii_digit())
                && patch.chars().all(|c| c.is_ascii_digit())
                && parts.next().is_none()
        }
        _ => false,
    }
}

/// Heuristic: does a guidance string look like it contains executable code?
fn looks_executable(value: &str) -> bool {
    const MARKERS: &[&str] = &[
        "<script",
        "javascript:",
        "vbscript:",
        "eval(",
        "new function",
        "document.",
        "window.",
        "onclick=",
        "onload=",
        "__proto__",
    ];
    let lower = value.to_lowercase();
    MARKERS.iter().any(|marker| lower.contains(marker))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        accessibility::*, agent::AgentCapabilities, composition::Composition, interaction::*,
        property::Property, structure::*, styling::*, ComponentSpec, Severity,
    };

    fn valid_button() -> Component {
        let mut component = Component {
            id: "button".to_string(),
            name: "Button".to_string(),
            version: "1.0.0".to_string(),
            description: Some("Triggers an action.".into()),
            category: Some("action".into()),
            deprecated: None,
            structure: None,
            properties: std::collections::BTreeMap::new(),
            interaction: None,
            accessibility: None,
            styling: None,
            compositions: Vec::new(),
            targets: Vec::new(),
            agent: None,
        };

        component.properties.insert(
            "label".to_string(),
            Property::string()
                .required()
                .with_description("Visible text."),
        );
        component.properties.insert(
            "variant".to_string(),
            Property::enum_(["primary", "secondary"]).with_default("primary"),
        );

        component
    }

    #[test]
    fn valid_button_passes() {
        let diags = validate_component(&valid_button());
        assert!(diags.is_empty(), "{diags:?}");
    }

    #[test]
    fn schema_mismatch_is_error() {
        let mut spec = ComponentSpec::new();
        spec.schema = "gecco/component-spec/9".to_string();
        let diags = validate_spec(&spec);
        assert!(diags.iter().any(|d| d.code == "schema-version-mismatch"));
    }

    #[test]
    fn duplicate_component_id_is_error() {
        let mut spec = ComponentSpec::new();
        spec.components.push(valid_button());
        spec.components.push(valid_button());
        let diags = validate_spec(&spec);
        assert!(diags.iter().any(|d| d.code == "duplicate-component-id"));
    }

    #[test]
    fn enum_default_outside_values_is_error() {
        let mut component = valid_button();
        if let Some(property) = component.properties.get_mut("variant") {
            property.default = Some(crate::PropertyValue::String("tertiary".into()));
        }
        let diags = validate_component(&component);
        assert!(diags.iter().any(|d| d.code == "enum-default-not-in-values"));
    }

    #[test]
    fn enum_without_values_is_error() {
        let mut component = valid_button();
        if let Some(property) = component.properties.get_mut("variant") {
            property.values = None;
        }
        let diags = validate_component(&component);
        assert!(diags.iter().any(|d| d.code == "enum-missing-values"));
    }

    #[test]
    fn unknown_prop_in_structure_is_error() {
        let mut component = valid_button();
        component.structure = Some(Structure {
            root: ElementNode::Element(Element::new("button").with_attribute(
                "disabled",
                AttributeValue::Prop {
                    prop: "nope".into(),
                },
            )),
        });
        let diags = validate_component(&component);
        assert!(diags.iter().any(|d| d.code == "unknown-prop-reference"));
    }

    #[test]
    fn rejects_markup_names_that_could_inject_code() {
        let mut component = valid_button();
        component.structure = Some(Structure {
            root: ElementNode::Element(
                Element::new("button><script")
                    .with_attribute("onerror", "alert(1)")
                    .with_child(ElementNode::Slot(SlotRef::new("content"))),
            ),
        });
        component
            .properties
            .insert("label;alert".into(), Property::string());

        let diags = validate_component(&component);
        assert!(diags.iter().any(|d| d.code == "invalid-element-name"));
        assert!(diags.iter().any(|d| d.code == "invalid-attribute-name"));
        assert!(diags.iter().any(|d| d.code == "invalid-property-name"));
    }

    #[test]
    fn rejects_executable_url_attributes() {
        let mut component = valid_button();
        component.structure = Some(Structure {
            root: ElementNode::Element(
                Element::new("a").with_attribute("href", "java\nscript:alert(1)"),
            ),
        });

        let diags = validate_component(&component);
        assert!(diags.iter().any(|d| d.code == "unsafe-url-attribute"));
    }

    #[test]
    fn rejects_unsafe_styling_scope_names() {
        let mut component = valid_button();
        component.styling = Some(Styling::new("button\"]{color:red}"));

        let diags = validate_component(&component);
        assert!(diags.iter().any(|d| d.code == "invalid-scope"));
    }

    #[test]
    fn unknown_slot_prop_binding_is_error() {
        let mut component = valid_button();
        component.structure = Some(Structure {
            root: ElementNode::Element(
                Element::new("button")
                    .with_child(ElementNode::Slot(SlotRef::new("content").with_prop("nope"))),
            ),
        });
        let diags = validate_component(&component);
        assert!(diags.iter().any(|d| d.code == "unknown-prop-reference"));
    }

    #[test]
    fn slot_prop_binding_to_declared_property_is_valid() {
        let mut component = valid_button();
        component.structure = Some(Structure {
            root: ElementNode::Element(Element::new("button").with_child(ElementNode::Slot(
                SlotRef::new("content").required().with_prop("label"),
            ))),
        });
        let diags = validate_component(&component);
        assert!(diags.is_empty(), "{diags:?}");
    }

    #[test]
    fn duplicate_state_is_error() {
        let mut component = valid_button();
        component.interaction = Some(
            Interaction::native()
                .with_state(InteractionState::css_native("hover"))
                .with_state(InteractionState::css_native("hover")),
        );
        let diags = validate_component(&component);
        assert!(diags.iter().any(|d| d.code == "duplicate-state"));
    }

    #[test]
    fn attribute_state_without_prop_is_error() {
        let mut component = valid_button();
        component.interaction = Some(Interaction::native().with_state(InteractionState {
            name: "loading".into(),
            source: crate::StateSource::Attribute,
            prop: None,
            attribute: None,
            description: None,
        }));
        let diags = validate_component(&component);
        assert!(diags.iter().any(|d| d.code == "state-missing-prop"));
    }

    #[test]
    fn styling_state_not_in_interaction_is_error() {
        let mut component = valid_button();
        component.interaction =
            Some(Interaction::native().with_state(InteractionState::css_native("hover")));
        component.styling = Some(Styling::new("button").with_state(
            "focus",
            std::collections::BTreeMap::from([(
                "outline-color".to_string(),
                crate::StyleBinding::token("colors.focus"),
            )]),
        ));
        let diags = validate_component(&component);
        assert!(diags.iter().any(|d| d.code == "unknown-styling-state"));
    }

    #[test]
    fn styling_variant_on_undeclared_prop_is_error() {
        let mut component = valid_button();
        component.styling = Some(Styling::new("button").with_variant(
            "size",
            "sm",
            std::collections::BTreeMap::from([(
                "padding".to_string(),
                crate::StyleBinding::token("spacing.sm"),
            )]),
        ));
        let diags = validate_component(&component);
        assert!(diags.iter().any(|d| d.code == "unknown-variant-property"));
    }

    #[test]
    fn dispatch_template_needs_single_placeholder() {
        let mut component = valid_button();
        component.properties.insert(
            "size".to_string(),
            Property::enum_(["sm", "lg"]).with_default("sm"),
        );
        component.styling = Some(Styling::new("button").with_base(
            "padding",
            crate::StyleBinding::dispatch("size", "spacing.{value}.{value}"),
        ));
        let diags = validate_component(&component);
        assert!(diags.iter().any(|d| d.code == "invalid-dispatch-template"));
    }

    #[test]
    fn composition_unknown_slot_is_error() {
        let mut component = valid_button();
        component.structure = Some(Structure {
            root: ElementNode::Element(
                Element::new("button").with_child(ElementNode::Slot(SlotRef::new("content"))),
            ),
        });
        component
            .compositions
            .push(Composition::new("button-with-text").with_slot("icon", true));
        let diags = validate_component(&component);
        assert!(diags.iter().any(|d| d.code == "unknown-slot-reference"));
    }

    #[test]
    fn composition_unknown_constraint_is_error() {
        let mut component = valid_button();
        component
            .compositions
            .push(Composition::new("button-with-icon").with_constraint("nope"));
        let diags = validate_component(&component);
        assert!(diags
            .iter()
            .any(|d| d.code == "unknown-constraint-reference"));
    }

    #[test]
    fn composition_default_outside_enum_is_error() {
        let mut component = valid_button();
        let mut composition = Composition::new("button-primary");
        composition
            .defaults
            .insert("variant".to_string(), "tertiary".to_string());
        component.compositions.push(composition);
        let diags = validate_component(&component);
        assert!(diags.iter().any(|d| d.code == "enum-default-not-in-values"));
    }

    #[test]
    fn a11y_unknown_name_source_is_error() {
        let mut component = valid_button();
        component.accessibility =
            Some(Accessibility::native().with_name_sources(["label", "mystery"]));
        let diags = validate_component(&component);
        assert!(diags.iter().any(|d| d.code == "unknown-name-source"));
    }

    #[test]
    fn a11y_invalid_politeness_is_error() {
        let mut component = valid_button();
        component
            .properties
            .insert("loading".to_string(), Property::boolean());
        component.interaction = Some(
            Interaction::native().with_state(InteractionState::from_prop("loading", "loading")),
        );
        component.accessibility = Some(Accessibility::native().with_name_sources(["label"]));
        if let Some(a11y) = component.accessibility.as_mut() {
            a11y.announcements.push(Announcement {
                state: "loading".into(),
                message: "Loading…".into(),
                politeness: "loud".into(),
            });
        }
        let diags = validate_component(&component);
        assert!(diags.iter().any(|d| d.code == "invalid-politeness"));
    }

    #[test]
    fn agent_unknown_action_is_error() {
        let mut component = valid_button();
        component.agent = Some(AgentCapabilities::open().with_actions(["fly"]));
        let diags = validate_component(&component);
        assert!(diags.iter().any(|d| d.code == "unknown-action-reference"));
    }

    #[test]
    fn agent_executable_guidance_is_error() {
        let mut component = valid_button();
        component.agent =
            Some(AgentCapabilities::open().with_guidance("<script>alert(1)</script>"));
        let diags = validate_component(&component);
        assert!(diags.iter().any(|d| d.code == "executable-guidance"));
    }

    #[test]
    fn kebab_case_helper() {
        assert!(is_kebab_case("button"));
        assert!(is_kebab_case("data-table-row"));
        assert!(!is_kebab_case("Button"));
        assert!(!is_kebab_case("data--table"));
        assert!(!is_kebab_case("-leading"));
    }

    #[test]
    fn semver_helper() {
        assert!(is_semver_like("1.0.0"));
        assert!(is_semver_like("2.1.3-beta.1"));
        assert!(!is_semver_like("1.0"));
        assert!(!is_semver_like("latest"));
    }

    #[test]
    fn diagnostics_are_deterministic() {
        let component = valid_button();
        let a = validate_component(&component);
        let b = validate_component(&component);
        assert_eq!(a, b);
    }

    #[test]
    fn severity_rank_orders_errors_first() {
        assert!(Severity::Error.rank() < Severity::Warning.rank());
        assert!(Severity::Warning.rank() < Severity::Info.rank());
    }
}
