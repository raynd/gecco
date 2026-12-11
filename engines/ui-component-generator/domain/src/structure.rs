//! L2 — Universal Templates: semantic component structure.
//!
//! Defines the element tree independently of any rendering framework.
//! Must not own design tokens, must not contain business logic, and must
//! preserve semantic meaning across targets.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The semantic element tree of a component (Layer 2).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct Structure {
    /// The root element of the component.
    pub root: ElementNode,
}

/// A node in the semantic element tree.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum ElementNode {
    /// A concrete semantic element.
    Element(Element),
    /// A named content region where consumer/agent-provided content is injected.
    Slot(SlotRef),
}

impl ElementNode {
    /// All distinct slot names in this subtree, sorted.
    pub fn slot_names(&self) -> Vec<String> {
        match self {
            ElementNode::Element(element) => element.slot_names(),
            ElementNode::Slot(slot) => vec![slot.name.clone()],
        }
    }
}

/// A semantic HTML element in the structure tree.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct Element {
    /// The semantic HTML tag (e.g. `"button"`, `"span"`). Native-first:
    /// prefer the platform element that already provides the behavior.
    pub element: String,

    /// Static or property-bound attributes.
    #[serde(default)]
    pub attributes: BTreeMap<String, AttributeValue>,

    /// Ordered child nodes (elements and slots).
    #[serde(default)]
    pub children: Vec<ElementNode>,

    /// Explicit accessibility relationships (e.g. `aria-labelledby` bindings).
    #[serde(default)]
    pub aria: BTreeMap<String, AttributeValue>,
}

impl Element {
    /// A simple element with no attributes or children.
    pub fn new(element: impl Into<String>) -> Self {
        Self {
            element: element.into(),
            attributes: BTreeMap::new(),
            children: Vec::new(),
            aria: BTreeMap::new(),
        }
    }

    /// Builder: add a static attribute.
    pub fn with_attribute(
        mut self,
        name: impl Into<String>,
        value: impl Into<AttributeValue>,
    ) -> Self {
        self.attributes.insert(name.into(), value.into());
        self
    }

    /// Builder: add a child node.
    pub fn with_child(mut self, child: ElementNode) -> Self {
        self.children.push(child);
        self
    }

    /// Builder: add an ARIA attribute.
    pub fn with_aria(mut self, name: impl Into<String>, value: AttributeValue) -> Self {
        self.aria.insert(name.into(), value);
        self
    }

    /// All slot references in this subtree, in document order.
    pub fn slots(&self) -> Vec<&SlotRef> {
        let mut out = Vec::new();
        self.collect_slots(&mut out);
        out
    }

    fn collect_slots<'a>(&'a self, out: &mut Vec<&'a SlotRef>) {
        for child in &self.children {
            match child {
                ElementNode::Slot(slot) => out.push(slot),
                ElementNode::Element(element) => element.collect_slots(out),
            }
        }
    }

    /// All distinct slot names in this subtree, sorted.
    pub fn slot_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.slots().iter().map(|s| s.name.clone()).collect();
        names.sort();
        names.dedup();
        names
    }
}

/// An attribute value: either a static literal or bound to a property.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
#[schemars(deny_unknown_fields)]
pub enum AttributeValue {
    /// A static literal value.
    Literal(String),
    /// Bound to a declared property (resolved at runtime).
    Prop {
        /// The property name this attribute tracks.
        #[serde(rename = "$prop")]
        prop: String,
    },
}

impl From<&str> for AttributeValue {
    fn from(value: &str) -> Self {
        AttributeValue::Literal(value.to_string())
    }
}

impl From<String> for AttributeValue {
    fn from(value: String) -> Self {
        AttributeValue::Literal(value)
    }
}

impl AttributeValue {
    /// The property name if this attribute is prop-bound, else `None`.
    pub fn bound_prop(&self) -> Option<&str> {
        match self {
            AttributeValue::Prop { prop } => Some(prop),
            AttributeValue::Literal(_) => None,
        }
    }

    /// The literal value if static, else `None`.
    pub fn as_literal(&self) -> Option<&str> {
        match self {
            AttributeValue::Literal(value) => Some(value),
            AttributeValue::Prop { .. } => None,
        }
    }
}

/// A reference to a named content region (slot) in the structure tree.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct SlotRef {
    /// The slot name (must match a declared composition slot or be implicit).
    #[serde(rename = "slot")]
    pub name: String,

    /// Whether content in this slot is required for the composition to be valid.
    #[serde(default)]
    pub required: bool,

    /// Position hint for layout (e.g. `"start"`, `"end"`).
    #[serde(default)]
    pub position: Option<String>,

    /// The declared property whose value feeds this slot (e.g. the `label`
    /// property fills a `content` region). Target renderers that bind slot
    /// content to a prop use this binding when present, falling back to a
    /// property with the slot's own name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prop: Option<String>,
}

impl SlotRef {
    /// A non-required slot reference.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            required: false,
            position: None,
            prop: None,
        }
    }

    /// Builder: mark required.
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Builder: set position hint.
    pub fn with_position(mut self, position: impl Into<String>) -> Self {
        self.position = Some(position.into());
        self
    }

    /// Builder: bind the slot to a declared property that feeds its content.
    pub fn with_prop(mut self, prop: impl Into<String>) -> Self {
        self.prop = Some(prop.into());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_structure_with_slots() {
        let root = Element::new("button")
            .with_attribute("type", "button")
            .with_child(ElementNode::Slot(
                SlotRef::new("icon").with_position("start"),
            ))
            .with_child(ElementNode::Slot(SlotRef::new("content").required()));

        let names = root.slot_names();
        assert_eq!(names, vec!["content".to_string(), "icon".to_string()]);
    }

    #[test]
    fn prop_bound_attribute() {
        let element = Element::new("button").with_attribute(
            "disabled",
            AttributeValue::Prop {
                prop: "disabled".to_string(),
            },
        );
        assert_eq!(
            element.attributes["disabled"].bound_prop(),
            Some("disabled")
        );
    }

    #[test]
    fn structure_serializes_with_slot_tag() {
        let node = ElementNode::Slot(SlotRef::new("content"));
        let json = serde_json::to_value(&node).unwrap();
        assert_eq!(json["slot"], "content");
    }
}
