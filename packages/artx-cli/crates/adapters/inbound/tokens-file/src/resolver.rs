//! DTCG Design Token Resolver (2025.10) ingestion.
//!
//! Implements the responsive/mode composition model recommended by the
//! Design Tokens Community Group instead of embedding conditional values
//! inside a single token. A resolver document declares reusable token
//! [`sets`](https://www.designtokens.org/tr/2025.10/resolver/#sets) and
//! conditional [`modifiers`](https://www.designtokens.org/tr/2025.10/resolver/#modifiers),
//! then a `resolutionOrder` that merges them (last occurrence wins).
//!
//! Artx consumes such a document by treating one modifier as the *viewport
//! axis*. For every context of that modifier we walk the `resolutionOrder`,
//! merge the referenced sources (base set + this viewport's override files),
//! and tag the resulting tokens with `scope = <context>`. Concatenating all
//! contexts yields a single responsive [`TokenRegistry`] that flows through
//! the normal render pipeline (per-viewport CSS custom properties + media
//! queries) with no special-casing downstream.
//!
//! Supported reference objects:
//! - Local file `{ "$ref": "tokens/base.json" }` (relative to the resolver).
//! - Same-document set `{ "$ref": "#/sets/<name>" }`.
//! - Same-document modifier (in `resolutionOrder` only) `{ "$ref": "#/modifiers/<name>" }`.
//! - Inline DTCG token objects.

use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};
use serde_json::Value;

use artx_domain_tokens::resolve::overrides::merge_all;
use artx_domain_tokens::ast::TokenRegistry;

use crate::parse_string;

const SUPPORTED_VERSION: &str = "2025.10";

/// A parsed resolver document plus the directory it was loaded from.
struct ResolverDoc {
    root: Value,
    base_dir: PathBuf,
}

impl ResolverDoc {
    fn load(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read resolver: {}", path.display()))?;

        let root: Value = match path.extension().and_then(|e| e.to_str()) {
            Some("yaml") | Some("yml") => serde_yaml::from_str(&content)
                .with_context(|| format!("Invalid YAML resolver: {}", path.display()))?,
            _ => serde_json::from_str(&content)
                .with_context(|| format!("Invalid JSON resolver: {}", path.display()))?,
        };

        let base_dir = path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));

        Ok(Self { root, base_dir })
    }

    fn require_version(&self) -> Result<()> {
        match self.root.get("version").and_then(Value::as_str) {
            Some(SUPPORTED_VERSION) => Ok(()),
            Some(other) => bail!(
                "Unsupported resolver version '{other}'; expected '{SUPPORTED_VERSION}'"
            ),
            None => bail!("Resolver document is missing required 'version' ({SUPPORTED_VERSION})"),
        }
    }

    fn set(&self, name: &str) -> Result<&Value> {
        self.root
            .get("sets")
            .and_then(|s| s.get(name))
            .ok_or_else(|| anyhow!("Resolver references unknown set '#/sets/{name}'"))
    }

    fn modifier(&self, name: &str) -> Result<&Value> {
        self.root
            .get("modifiers")
            .and_then(|m| m.get(name))
            .ok_or_else(|| anyhow!("Resolver references unknown modifier '#/modifiers/{name}'"))
    }

    fn resolution_order(&self) -> Result<&Vec<Value>> {
        self.root
            .get("resolutionOrder")
            .and_then(Value::as_array)
            .ok_or_else(|| anyhow!("Resolver document is missing required 'resolutionOrder' array"))
    }
}

/// Resolve a DTCG resolver document into a viewport-scoped token registry.
///
/// `viewport_modifier` names the modifier whose contexts are enumerated to
/// produce per-viewport values. Every other modifier contributes its
/// `default` context (a single, static selection).
pub fn resolve_responsive(resolver_path: &Path, viewport_modifier: &str) -> Result<TokenRegistry> {
    let doc = ResolverDoc::load(resolver_path)?;
    doc.require_version()?;

    let order = doc.resolution_order()?;
    let modifier = doc.modifier(viewport_modifier)?;
    let contexts = modifier
        .get("contexts")
        .and_then(Value::as_object)
        .ok_or_else(|| {
            anyhow!("Modifier '{viewport_modifier}' must declare a non-empty 'contexts' map")
        })?;

    if contexts.is_empty() {
        bail!("Modifier '{viewport_modifier}' has zero contexts");
    }

    let mut tokens = Vec::new();

    for context_name in contexts.keys() {
        let registry = resolve_context(&doc, order, viewport_modifier, context_name)?;
        for mut token in registry.tokens {
            token.scope = Some(context_name.clone());
            tokens.push(token);
        }
    }

    Ok(TokenRegistry {
        tokens,
        metadata: Default::default(),
    })
}

/// Build the merged registry for a single viewport context by walking the
/// `resolutionOrder` (last source wins on conflict).
fn resolve_context(
    doc: &ResolverDoc,
    order: &[Value],
    viewport_modifier: &str,
    context_name: &str,
) -> Result<TokenRegistry> {
    let mut sources: Vec<Value> = Vec::new();

    for item in order {
        let reference = item
            .get("$ref")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow!("resolutionOrder items must be reference objects with '$ref'"))?;

        if let Some(set_name) = reference.strip_prefix("#/sets/") {
            collect_set_sources(doc, set_name, &mut sources)?;
        } else if let Some(mod_name) = reference.strip_prefix("#/modifiers/") {
            let selected = if mod_name == viewport_modifier {
                context_name.to_string()
            } else {
                default_context(doc, mod_name)?
            };
            collect_modifier_sources(doc, mod_name, &selected, &mut sources)?;
        } else if reference.starts_with('#') {
            bail!(
                "resolutionOrder '$ref' must target '#/sets/…' or '#/modifiers/…', found '{reference}'"
            );
        } else {
            // Direct token source (local file or inline) declared in-line.
            sources.push(item.clone());
        }
    }

    let mut registry = merge_sources(doc, &sources)?;
    // Resolve aliases/expressions within this context so per-viewport values
    // reference the correct context. Downstream tokens are then concatenated
    // across contexts (distinct scopes, shared paths) with nothing left to
    // resolve by path alone.
    registry
        .resolve_aliases()
        .context("Failed to resolve token references within resolver context")?;
    registry
        .evaluate_expressions()
        .context("Failed to evaluate token expressions within resolver context")?;
    Ok(registry)
}

fn collect_set_sources(doc: &ResolverDoc, name: &str, out: &mut Vec<Value>) -> Result<()> {
    let set = doc.set(name)?;
    let list = set
        .get("sources")
        .and_then(Value::as_array)
        .ok_or_else(|| anyhow!("Set '#/sets/{name}' must declare a 'sources' array"))?;
    out.extend(list.iter().cloned());
    Ok(())
}

fn collect_modifier_sources(
    doc: &ResolverDoc,
    name: &str,
    context: &str,
    out: &mut Vec<Value>,
) -> Result<()> {
    let modifier = doc.modifier(name)?;
    let list = modifier
        .get("contexts")
        .and_then(|c| c.get(context))
        .and_then(Value::as_array)
        .ok_or_else(|| anyhow!("Modifier '#/modifiers/{name}' has no context '{context}'"))?;
    out.extend(list.iter().cloned());
    Ok(())
}

fn default_context(doc: &ResolverDoc, name: &str) -> Result<String> {
    doc.modifier(name)?
        .get("default")
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| {
            anyhow!("Non-viewport modifier '#/modifiers/{name}' must declare a 'default' context")
        })
}

/// Merge an ordered list of source references into one registry.
fn merge_sources(doc: &ResolverDoc, sources: &[Value]) -> Result<TokenRegistry> {
    let mut registries = Vec::new();
    for source in sources {
        registries.push(load_source(doc, source)?);
    }

    let mut iter = registries.into_iter();
    let base = iter.next().unwrap_or_else(TokenRegistry::new);
    Ok(merge_all(base, iter))
}

/// Load a single source: a local-file reference, a same-document set
/// reference, or inline DTCG tokens.
fn load_source(doc: &ResolverDoc, source: &Value) -> Result<TokenRegistry> {
    if let Some(reference) = source.get("$ref").and_then(Value::as_str) {
        if let Some(set_name) = reference.strip_prefix("#/sets/") {
            let mut sources = Vec::new();
            collect_set_sources(doc, set_name, &mut sources)?;
            return merge_sources(doc, &sources);
        }

        if reference.starts_with('#') {
            bail!("Unsupported same-document reference '{reference}' inside a source list");
        }

        let path = doc.base_dir.join(reference);
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("Failed to read referenced tokens: {}", path.display()))?;
        let format = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("json");
        return parse_string(&content, format)
            .with_context(|| format!("Failed to parse referenced tokens: {}", path.display()));
    }

    // Inline DTCG token object.
    let content = serde_json::to_string(source).context("Failed to serialize inline tokens")?;
    parse_string(&content, "json").context("Failed to parse inline tokens")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn write(dir: &Path, name: &str, body: &str) {
        fs::write(dir.join(name), body).unwrap();
    }

    #[test]
    fn resolves_viewport_contexts_with_base_and_overrides() {
        let dir = std::env::temp_dir().join(format!("artx-resolver-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        write(
            &dir,
            "base.json",
            r#"{ "type": { "body": { "size": { "$type": "dimension", "$value": "1rem" } } } }"#,
        );
        write(
            &dir,
            "desktop.json",
            r#"{ "type": { "body": { "size": { "$type": "dimension", "$value": "1.25rem" } } } }"#,
        );
        write(
            &dir,
            "resolver.json",
            r##"{
              "version": "2025.10",
              "sets": { "base": { "sources": [{ "$ref": "base.json" }] } },
              "modifiers": {
                "viewport": {
                  "default": "mobile",
                  "contexts": {
                    "mobile": [],
                    "desktop": [{ "$ref": "desktop.json" }]
                  }
                }
              },
              "resolutionOrder": [
                { "$ref": "#/sets/base" },
                { "$ref": "#/modifiers/viewport" }
              ]
            }"##,
        );

        let registry = resolve_responsive(&dir.join("resolver.json"), "viewport").unwrap();

        // One token per context.
        assert_eq!(registry.tokens.len(), 2);

        let mobile = registry
            .tokens
            .iter()
            .find(|t| t.scope.as_deref() == Some("mobile"))
            .unwrap();
        let desktop = registry
            .tokens
            .iter()
            .find(|t| t.scope.as_deref() == Some("desktop"))
            .unwrap();

        assert_eq!(mobile.path, "type.body.size");
        assert!(matches!(&mobile.value, artx_domain_tokens::ast::TokenValue::Dimension(d) if d.value == 1.0));
        assert!(matches!(&desktop.value, artx_domain_tokens::ast::TokenValue::Dimension(d) if d.value == 1.25));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolves_aliases_per_context_not_globally() {
        let dir = std::env::temp_dir().join(format!("artx-resolver-alias-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        // `space.gap` aliases `space.base`; the base differs per viewport, so the
        // alias must resolve to each context's own base (not collapse globally).
        write(
            &dir,
            "base.json",
            r#"{ "space": {
                "base": { "$type": "dimension", "$value": "1rem" },
                "gap": { "$type": "dimension", "$value": "{space.base}" }
            } }"#,
        );
        write(
            &dir,
            "desktop.json",
            r#"{ "space": { "base": { "$type": "dimension", "$value": "2rem" } } }"#,
        );
        write(
            &dir,
            "resolver.json",
            r##"{
              "version": "2025.10",
              "sets": { "base": { "sources": [{ "$ref": "base.json" }] } },
              "modifiers": {
                "viewport": {
                  "default": "mobile",
                  "contexts": {
                    "mobile": [],
                    "desktop": [{ "$ref": "desktop.json" }]
                  }
                }
              },
              "resolutionOrder": [
                { "$ref": "#/sets/base" },
                { "$ref": "#/modifiers/viewport" }
              ]
            }"##,
        );

        let registry = resolve_responsive(&dir.join("resolver.json"), "viewport").unwrap();

        let gap = |scope: &str| {
            registry
                .tokens
                .iter()
                .find(|t| t.path == "space.gap" && t.scope.as_deref() == Some(scope))
                .and_then(|t| match &t.value {
                    artx_domain_tokens::ast::TokenValue::Dimension(d) => Some(d.value),
                    _ => None,
                })
        };

        assert_eq!(gap("mobile"), Some(1.0));
        assert_eq!(gap("desktop"), Some(2.0));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_wrong_version() {
        let dir = std::env::temp_dir().join(format!("artx-resolver-ver-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        write(
            &dir,
            "resolver.json",
            r#"{ "version": "1", "resolutionOrder": [] }"#,
        );

        let err = resolve_responsive(&dir.join("resolver.json"), "viewport").unwrap_err();
        assert!(err.to_string().contains("Unsupported resolver version"));

        let _ = fs::remove_dir_all(&dir);
    }
}
