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
//! merge the referenced sources, and tag the resulting tokens with
//! `scope = <context>`. Concatenating all contexts yields a single responsive
//! [`TokenRegistry`] that flows through the normal render pipeline (per-
//! viewport CSS custom properties + media queries) with no special-casing
//! downstream.
//!
//! ## Mobile-first cascade (transitive inheritance)
//!
//! When a non-empty `viewport_order` is provided, contexts are composed in
//! **ascending viewport order** (mobile-first): for context `V` the effective
//! token set is the merge of the base sources plus the sources of **every
//! context `C <= V`** — last definition wins. A token value therefore carries
//! forward: a value set at an earlier viewport persists through all later
//! viewports until redefined, and a token first defined at a larger viewport
//! simply does not exist for smaller ones. This is the same inheritance CSS
//! media queries provide natively, computed once here so every renderer
//! (CSS/SCSS/JS/JSON/manifest) sees it.
//!
//! The order comes from the project-wide breakpoint contract (callers pass
//! `project_viewport_order` output); contexts not listed are appended in a
//! deterministic alphabetical tail. An **empty** `viewport_order` preserves
//! the legacy independent-context semantics: each context merges only base +
//! its own sources.
//!
//! Supported reference objects:
//! - Local file `{ "$ref": "tokens/base.json" }` (relative to the resolver).
//! - Same-document set `{ "$ref": "#/sets/<name>" }`.
//! - Same-document modifier (in `resolutionOrder` only) `{ "$ref": "#/modifiers/<name>" }`.
//! - Inline DTCG token objects.

use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};
use serde_json::Value;

use artx_domain_tokens::ast::TokenRegistry;
use artx_domain_tokens::resolve::overrides::merge_all;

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
            Some(other) => {
                bail!("Unsupported resolver version '{other}'; expected '{SUPPORTED_VERSION}'")
            }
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
///
/// `viewport_order` is the ascending (mobile-first) order of viewport names,
/// derived from the project-wide breakpoint contract.
///
/// - Non-empty: transitive mobile-first cascade (see module docs) — for
///   context `V` every context at or below `V` in this order contributes its
///   sources, so values carry forward.
/// - Empty: legacy semantics — each context merges base + its own sources
///   only, with no cross-context carry.
pub fn resolve_responsive(
    resolver_path: &Path,
    viewport_modifier: &str,
    viewport_order: &[String],
) -> Result<TokenRegistry> {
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

    // Ascending context order: contract-ordered first, the remainder in a
    // deterministic (alphabetical) tail.
    let mut ordered: Vec<&String> = viewport_order
        .iter()
        .filter(|name| contexts.contains_key(*name))
        .collect();
    let mut unordered: Vec<&String> = contexts
        .keys()
        .filter(|name| !viewport_order.contains(*name))
        .collect();
    unordered.sort();
    ordered.extend(unordered);

    let mut tokens = Vec::new();

    for (index, context_name) in ordered.iter().enumerate() {
        // With an ordering contract: fold every context at or below this one
        // (transitive mobile-first inheritance). Without one: independent.
        let chain: Vec<&str> = if viewport_order.is_empty() {
            vec![context_name.as_str()]
        } else {
            ordered[..=index]
                .iter()
                .copied()
                .map(String::as_str)
                .collect()
        };
        let registry = resolve_context(&doc, order, viewport_modifier, &chain)?;
        for mut token in registry.tokens {
            token.scope = Some((*context_name).clone());
            tokens.push(token);
        }
    }

    Ok(TokenRegistry {
        tokens,
        metadata: Default::default(),
    })
}

/// Build the merged registry for a viewport context by walking the
/// `resolutionOrder` (last source wins on conflict).
///
/// For the viewport modifier, `context_chain` is the **ascending chain of
/// every context at or below the target** (mobile-first); each contributes
/// its sources in order, so values carry forward transitively. Other
/// modifiers contribute their `default` context as a single selection.
fn resolve_context(
    doc: &ResolverDoc,
    order: &[Value],
    viewport_modifier: &str,
    context_chain: &[&str],
) -> Result<TokenRegistry> {
    let mut sources: Vec<Value> = Vec::new();

    for item in order {
        let reference = item.get("$ref").and_then(Value::as_str).ok_or_else(|| {
            anyhow!("resolutionOrder items must be reference objects with '$ref'")
        })?;

        if let Some(set_name) = reference.strip_prefix("#/sets/") {
            collect_set_sources(doc, set_name, &mut sources)?;
        } else if let Some(mod_name) = reference.strip_prefix("#/modifiers/") {
            if mod_name == viewport_modifier {
                for context in context_chain {
                    collect_modifier_sources(doc, mod_name, context, &mut sources)?;
                }
            } else {
                let selected = default_context(doc, mod_name)?;
                collect_modifier_sources(doc, mod_name, &selected, &mut sources)?;
            }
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
        let format = path.extension().and_then(|e| e.to_str()).unwrap_or("json");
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

        // No ordering contract (empty): legacy independent-context semantics.
        let registry = resolve_responsive(&dir.join("resolver.json"), "viewport", &[]).unwrap();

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
        assert!(
            matches!(&mobile.value, artx_domain_tokens::ast::TokenValue::Dimension(d) if d.value == 1.0)
        );
        assert!(
            matches!(&desktop.value, artx_domain_tokens::ast::TokenValue::Dimension(d) if d.value == 1.25)
        );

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

        // No ordering contract (empty): legacy independent-context semantics.
        let registry = resolve_responsive(&dir.join("resolver.json"), "viewport", &[]).unwrap();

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

    /// Mobile-first cascade with an ordering contract: a value set at one
    /// context carries forward through later contexts until redefined (the
    /// `vp1=1, vp2=2, vp3 unset → vp4 = 2` case), and a token first defined
    /// at a larger context does not exist for smaller ones.
    #[test]
    fn cascades_values_transitively_in_viewport_order() {
        let dir =
            std::env::temp_dir().join(format!("artx-resolver-cascade-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        write(
            &dir,
            "base.json",
            r#"{ "type": { "x": { "$type": "dimension", "$value": "1rem" }, "y": { "$type": "number", "$value": 0.5 } } }"#,
        );
        // `x` is redefined at small; absent from medium/large (unset).
        write(
            &dir,
            "small.json",
            r#"{ "type": { "x": { "$type": "dimension", "$value": "2rem" } } }"#,
        );
        // `z` is first defined here (never in base) — must not exist at small.
        write(
            &dir,
            "medium.json",
            r#"{ "type": { "z": { "$type": "number", "$value": 3 } } }"#,
        );
        write(&dir, "large.json", r#"{}"#);
        write(
            &dir,
            "resolver.json",
            r##"{
              "version": "2025.10",
              "sets": { "base": { "sources": [{ "$ref": "base.json" }] } },
              "modifiers": {
                "viewport": {
                  "default": "small",
                  "contexts": {
                    "large": [{ "$ref": "large.json" }],
                    "medium": [{ "$ref": "medium.json" }],
                    "small": [{ "$ref": "small.json" }]
                  }
                }
              },
              "resolutionOrder": [
                { "$ref": "#/sets/base" },
                { "$ref": "#/modifiers/viewport" }
              ]
            }"##,
        );

        // Contract-ordered (mobile-first), even though the JSON map is not.
        let registry = resolve_responsive(
            &dir.join("resolver.json"),
            "viewport",
            &["small".into(), "medium".into(), "large".into()],
        )
        .unwrap();

        let dim = |t: &artx_domain_tokens::ast::ResolvedToken| match &t.value {
            artx_domain_tokens::ast::TokenValue::Dimension(d) => d.value,
            _ => panic!("expected dimension, got {:?}", t.value),
        };
        let num = |t: &artx_domain_tokens::ast::ResolvedToken| match &t.value {
            artx_domain_tokens::ast::TokenValue::Number(n) => *n,
            _ => panic!("expected number, got {:?}", t.value),
        };

        // `x`: redefined at small, then *inherited* (unset) at medium + large.
        let x = |scope: &str| {
            registry
                .tokens
                .iter()
                .find(|t| t.path == "type.x" && t.scope.as_deref() == Some(scope))
                .map(dim)
        };
        assert_eq!(x("small"), Some(2.0));
        assert_eq!(
            x("medium"),
            Some(2.0),
            "unset at medium must inherit from small"
        );
        assert_eq!(
            x("large"),
            Some(2.0),
            "unset at large must inherit the carried value"
        );

        // `y`: base-only token stays present (at its base value) in every context.
        for scope in ["small", "medium", "large"] {
            let y = registry
                .tokens
                .iter()
                .find(|t| t.path == "type.y" && t.scope.as_deref() == Some(scope))
                .map(num);
            assert_eq!(y, Some(0.5), "base-only token missing at {scope}");
        }

        // `z`: first defined at medium — absent below, carried above.
        let z = |scope: &str| {
            registry
                .tokens
                .iter()
                .find(|t| t.path == "type.z" && t.scope.as_deref() == Some(scope))
                .map(num)
        };
        assert_eq!(
            z("small"),
            None,
            "token must not exist below its first definition"
        );
        assert_eq!(z("medium"), Some(3.0));
        assert_eq!(
            z("large"),
            Some(3.0),
            "token must carry forward after first definition"
        );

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

        let err = resolve_responsive(&dir.join("resolver.json"), "viewport", &[]).unwrap_err();
        assert!(err.to_string().contains("Unsupported resolver version"));

        let _ = fs::remove_dir_all(&dir);
    }
}
