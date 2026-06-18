//! Token naming system — configurable patterns for token names.
//!
//! Design systems often have naming conventions that vary by organization.
//! This module provides a template system for generating token names.
//!
//! # Placeholders
//!
//! | Placeholder  | Description                        | Example        |
//! |--------------|------------------------------------|----------------|
//! | `{prefix}`   | Global namespace / brand prefix    | `ds`           |
//! | `{subject}`  | Token domain                       | `type`         |
//! | `{group}`    | Semantic group within the domain   | `heading`      |
//! | `{name}`     | Individual token name              | `body-copy`    |
//! | `{property}` | CSS property being generated       | `font-size`    |
//! | `{viewport}` | Responsive breakpoint suffix       | `vps`          |
//!
//! # Patterns
//!
//! - **Static**: Viewport-suffixed tokens (e.g., `ds-type-body-font-size-vps`)
//! - **Working**: Responsive tokens that switch via media queries (e.g., `ds-type-body-font-size`)

const DEFAULT_STATIC: &str = "{prefix}-{subject}-{name}-{property}-{viewport}";
const DEFAULT_WORKING: &str = "{prefix}-{subject}-{name}-{property}";

/// Token naming configuration with static and working patterns.
#[derive(Debug, Clone)]
pub struct TokenNaming {
    /// Pattern for viewport-specific static tokens.
    pub static_pattern: String,

    /// Pattern for responsive working tokens.
    pub working_pattern: String,
}

/// Context values for placeholder resolution.
#[derive(Debug, Clone)]
pub struct NamingContext<'a> {
    pub prefix: &'a str,
    pub subject: &'a str,
    pub group: &'a str,
    pub name: &'a str,
    pub property: &'a str,
    pub viewport: &'a str,
}

impl TokenNaming {
    /// Creates a new naming configuration with optional pattern overrides.
    ///
    /// Falls back to defaults for any `None` value.
    pub fn new(static_pattern: Option<&str>, working_pattern: Option<&str>) -> Self {
        Self {
            static_pattern: static_pattern.unwrap_or(DEFAULT_STATIC).to_string(),
            working_pattern: working_pattern.unwrap_or(DEFAULT_WORKING).to_string(),
        }
    }

    /// Formats a static (viewport-suffixed) token name.
    pub fn format_static(&self, ctx: &NamingContext) -> String {
        resolve(&self.static_pattern, ctx)
    }

    /// Formats a working (responsive) token name.
    pub fn format_working(&self, ctx: &NamingContext) -> String {
        resolve(&self.working_pattern, ctx)
    }
}

impl Default for TokenNaming {
    fn default() -> Self {
        Self {
            static_pattern: DEFAULT_STATIC.to_string(),
            working_pattern: DEFAULT_WORKING.to_string(),
        }
    }
}

/// Replaces all placeholders in a pattern string with context values.
fn resolve(pattern: &str, ctx: &NamingContext) -> String {
    pattern
        .replace("{prefix}", ctx.prefix)
        .replace("{subject}", ctx.subject)
        .replace("{group}", ctx.group)
        .replace("{name}", ctx.name)
        .replace("{property}", ctx.property)
        .replace("{viewport}", ctx.viewport)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_static_pattern() {
        let naming = TokenNaming::default();
        let ctx = NamingContext {
            prefix: "ds",
            subject: "type",
            group: "heading",
            name: "trafalgar",
            property: "font-size",
            viewport: "vps",
        };
        assert_eq!(
            naming.format_static(&ctx),
            "ds-type-trafalgar-font-size-vps"
        );
    }

    #[test]
    fn default_working_pattern() {
        let naming = TokenNaming::default();
        let ctx = NamingContext {
            prefix: "ds",
            subject: "type",
            group: "body",
            name: "body-copy",
            property: "line-height",
            viewport: "vpm",
        };
        assert_eq!(naming.format_working(&ctx), "ds-type-body-copy-line-height");
    }

    #[test]
    fn custom_pattern_with_group() {
        let naming = TokenNaming::new(
            Some("{prefix}-{subject}-{group}-{name}-{property}-{viewport}"),
            Some("{prefix}-{subject}-{group}-{name}-{property}"),
        );
        let ctx = NamingContext {
            prefix: "ds",
            subject: "type",
            group: "heading",
            name: "trafalgar",
            property: "font-size",
            viewport: "vpl",
        };
        assert_eq!(
            naming.format_static(&ctx),
            "ds-type-heading-trafalgar-font-size-vpl"
        );
        assert_eq!(
            naming.format_working(&ctx),
            "ds-type-heading-trafalgar-font-size"
        );
    }

    #[test]
    fn custom_separator() {
        let naming = TokenNaming::new(
            Some("{prefix}__{subject}--{name}--{property}--{viewport}"),
            None,
        );
        let ctx = NamingContext {
            prefix: "ds",
            subject: "type",
            group: "body",
            name: "pica",
            property: "font-size",
            viewport: "vpxl",
        };
        assert_eq!(
            naming.format_static(&ctx),
            "ds__type--pica--font-size--vpxl"
        );
    }

    #[test]
    fn no_subject_pattern() {
        let naming = TokenNaming::new(
            Some("{prefix}-{name}-{property}-{viewport}"),
            Some("{prefix}-{name}-{property}"),
        );
        let ctx = NamingContext {
            prefix: "acme",
            subject: "type",
            group: "display",
            name: "canon",
            property: "font-size",
            viewport: "vps",
        };
        assert_eq!(naming.format_static(&ctx), "acme-canon-font-size-vps");
        assert_eq!(naming.format_working(&ctx), "acme-canon-font-size");
    }
}
