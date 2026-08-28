//! DTCG schema-file writer — outbound adapter.
//!
//! Implements the `DtcgWriter` port: it materializes a normalized
//! [`TokenRegistry`] into on-disk DTCG 2025.10 schema files — a resolver
//! document plus per-viewport override files (and a single base file when the
//! registry is static). This is the seam that lets a Figma-sourced domain flow
//! through the *same* `file`/resolver ingest path as a hand-authored token set,
//! so both resolve breakpoints identically.
//!
//! The emitted files mirror `examples/storybook-dtcg/src/tokens`:
//!
//! ```text
//! <dir>/
//!   <name>.resolver.json        # DTCG 2025.10 resolver (version + sets + modifiers)
//!   <name>.vp-0-base.json       # mobile-first base: static tokens + first viewport values
//!   <name>.vp-N-<viewport>.json # one override file per additional viewport (N ≥ 1)
//! ```
//!
//! The base file is the complete mobile-first state: every static
//! (`scope = None`) token plus the first (smallest) viewport's values, with
//! the viewport value winning on a path conflict. Each additional viewport
//! carries only its own (scope-tagged) tokens, so responsive registries that
//! are per-viewport sparse emit sparse override files — the same shape a
//! hand-authored set such as `examples/storybook-dtcg` uses.
//!
//! Round-trip contract: re-parsing the emitted files through
//! `artx-adapter-tokens-file::resolver::resolve_responsive` reproduces the
//! input registry's token values and per-viewport structure.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use artx_domain_tokens::ast::{ColorValue, TokenRegistry, TokenType, TokenValue};
use artx_port_outbound::DtcgWriter;

use std::fs;

/// DTCG schema version emitted by this writer.
const DTCG_VERSION: &str = "2025.10";

/// Base file name: the mobile-first state (static tokens + first viewport).
pub fn base_file_name(name: &str) -> String {
    format!("{name}.vp-0-base.json")
}

/// Override file name for the viewport at `index` (mobile-first; ≥ 1, since
/// index 0's values live in the base file). The label is the canonical
/// viewport name.
pub fn override_file_name(name: &str, index: usize, viewport: &str) -> String {
    format!("{name}.vp-{index}-{viewport}.json")
}

/// Resolver document file name.
pub fn resolver_file_name(name: &str) -> String {
    format!("{name}.resolver.json")
}

/// Writes a `TokenRegistry` to DTCG 2025.10 schema files on disk.
pub struct DtcgFileWriter;

impl DtcgFileWriter {
    /// Convenience: materialize and return the number of files written.
    pub fn write(
        &self,
        dir: &Path,
        name: &str,
        registry: &TokenRegistry,
        viewports: &[String],
    ) -> Result<usize> {
        let written = DtcgWriter::write_responsive(self, dir, name, registry, viewports)?;
        Ok(written.len())
    }
}

impl Default for DtcgFileWriter {
    fn default() -> Self {
        Self
    }
}

impl DtcgWriter for DtcgFileWriter {
    fn name(&self) -> &'static str {
        "dtcg-file"
    }

    fn write_responsive(
        &self,
        dir: &Path,
        name: &str,
        registry: &TokenRegistry,
        viewports: &[String],
    ) -> Result<Vec<PathBuf>> {
        fs::create_dir_all(dir)
            .with_context(|| format!("Failed to create DTCG output dir {}", dir.display()))?;

        let mut written = Vec::new();

        // The base file is always the complete mobile-first state: every
        // static token plus (for responsive registries) the first viewport's
        // values, with the viewport value winning on a path conflict. For a
        // static-only registry this is a single file and no resolver.
        let mut base_nodes = collect_value_nodes(registry, None);
        if let Some(first) = viewports.first() {
            for (parent, leaves) in collect_value_nodes(registry, Some(first)) {
                let entry = base_nodes.entry(parent).or_default();
                for (leaf, node) in leaves {
                    // Viewport wins on a path conflict: the smallest
                    // viewport's value is what mobile users see.
                    entry.insert(leaf, node);
                }
            }
        }

        let base_path = dir.join(base_file_name(name));
        let base_content = build_file(&base_nodes, None)?;
        write_file(&base_path, &base_content)?;
        written.push(base_path);

        // Static-only registry: a single base file, no resolver document.
        if viewports.is_empty() {
            return Ok(written);
        }

        // One override file per *additional* viewport (mobile-first, N ≥ 1).
        // The first viewport's values already live in the base file.
        for (index, viewport) in viewports.iter().enumerate() {
            if index == 0 {
                continue;
            }
            let path = dir.join(override_file_name(name, index, viewport));
            let content = build_file(
                &collect_value_nodes(registry, Some(viewport)),
                Some(viewport),
            )?;
            write_file(&path, &content)?;
            written.push(path);
        }

        // The resolver document composing the per-viewport override files.
        let resolver = build_resolver(name, viewports);
        let resolver_path = dir.join(resolver_file_name(name));
        write_file(&resolver_path, &resolver)?;
        written.push(resolver_path);

        Ok(written)
    }
}

/// Collects the DTCG value nodes for `registry` at a given viewport context.
///
/// - `viewport = None` → the static (`scope = None`) tokens.
/// - `viewport = Some(v)` → the tokens whose `scope == Some(v)`.
///
/// Tokens are keyed by their path's parent so nested groups are preserved,
/// matching the hand-authored DTCG files (`group.name.property: {$type,$value}`).
fn collect_value_nodes(
    registry: &TokenRegistry,
    viewport: Option<&str>,
) -> BTreeMap<String, BTreeMap<String, ValueNode>> {
    let mut by_parent: BTreeMap<String, BTreeMap<String, ValueNode>> = BTreeMap::new();

    for token in &registry.tokens {
        let in_context = match viewport {
            None => token.scope.is_none(),
            Some(v) => token.scope.as_deref() == Some(v),
        };
        if !in_context {
            continue;
        }

        let segments: Vec<&str> = token.path.split('.').collect();
        let (parent, leaf) = split_parent_leaf(&segments);

        let node = ValueNode {
            token_type: token.token_type,
            value: to_json(&token.value),
            description: token.description.clone(),
        };

        by_parent
            .entry(parent)
            .or_default()
            .insert(leaf.to_string(), node);
    }

    by_parent
}

/// Splits a path into `(parent, leaf)`. A single-segment path has an empty
/// parent; deeper paths nest under their parent segments.
fn split_parent_leaf<'a>(segments: &'a [&'a str]) -> (String, &'a str) {
    match segments {
        [only] => (String::new(), *only),
        many => {
            let leaf = *many.last().unwrap();
            let parent = many[..many.len() - 1].join(".");
            (parent, leaf)
        }
    }
}
struct ValueNode {
    token_type: TokenType,
    value: serde_json::Value,
    description: Option<String>,
}

/// Builds the JSON object for a single DTCG schema file (base or override).
fn build_file(
    by_parent: &BTreeMap<String, BTreeMap<String, ValueNode>>,
    viewport: Option<&str>,
) -> Result<String> {
    let mut root = serde_json::Map::new();
    root.insert(
        "$schema".to_string(),
        serde_json::json!("https://www.designtokens.org/dtcg/schema.json"),
    );
    root.insert(
        "$description".to_string(),
        serde_json::json!(match viewport {
            Some(v) =>
                format!("Auto-generated DTCG schema — responsive override for viewport '{v}'."),
            None => "Auto-generated DTCG schema — base tokens.".to_string(),
        }),
    );

    // Nested parents must be emitted outer-first. BTreeMap keys are already
    // sorted lexicographically, which places "a.b" before "a.b.c".
    for (parent, leaves) in by_parent {
        let group = build_leaf_group(leaves);
        if parent.is_empty() {
            root = root.into_iter().chain(group.into_iter()).collect();
        } else {
            let parent_obj: serde_json::Value = group.into();
            insert_nested(&mut root, parent, parent_obj)?;
        }
    }

    let json = serde_json::Value::Object(root);
    serde_json::to_string_pretty(&json).context("Failed to serialize DTCG schema file")
}

/// Builds a `{ leaf: {$type,$value,$description?}, … }` group object.
fn build_leaf_group(
    leaves: &BTreeMap<String, ValueNode>,
) -> serde_json::Map<String, serde_json::Value> {
    let mut group = serde_json::Map::new();
    for (leaf, node) in leaves {
        let mut obj = serde_json::Map::new();
        obj.insert(
            "$type".to_string(),
            serde_json::json!(type_to_json(&node.token_type)),
        );
        obj.insert("$value".to_string(), node.value.clone());
        if let Some(desc) = &node.description {
            obj.insert("$description".to_string(), serde_json::json!(desc));
        }
        group.insert(leaf.clone(), serde_json::Value::Object(obj));
    }
    group
}

/// Inserts `value` at the dotted `path` inside `root`, creating intermediate
/// object nodes as needed.
fn insert_nested(
    root: &mut serde_json::Map<String, serde_json::Value>,
    path: &str,
    value: serde_json::Value,
) -> Result<()> {
    let segments: Vec<&str> = path.split('.').collect();
    let mut cursor = root;
    for segment in &segments[..segments.len() - 1] {
        let next = cursor
            .entry((*segment).to_string())
            .or_insert_with(|| serde_json::Value::Object(serde_json::Map::new()));
        let obj = next
            .as_object_mut()
            .context("Nested DTCG path hit a non-object node")?;
        cursor = obj;
    }

    let leaf = segments[segments.len() - 1];
    cursor.insert(leaf.to_string(), value);
    Ok(())
}

/// Builds the resolver document that composes the per-viewport override files.
///
/// The first viewport is the resolver's `default` with an **empty** context
/// list — its values are carried by the base file, so there is nothing to
/// layer for it. Each additional viewport contributes exactly one `$ref`.
fn build_resolver(name: &str, viewports: &[String]) -> String {
    let mut contexts = serde_json::Map::new();
    for (index, viewport) in viewports.iter().enumerate() {
        let refs: Vec<serde_json::Value> = if index == 0 {
            Vec::new()
        } else {
            vec![serde_json::json!({ "$ref": override_file_name(name, index, viewport) })]
        };
        contexts.insert(viewport.clone(), serde_json::Value::Array(refs));
    }

    let resolver = serde_json::json!({
       "$schema": "https://www.designtokens.org/schemas/2025.10/resolver.json",
       "version": DTCG_VERSION,
       "$description": format!("Auto-generated DTCG 2025.10 resolver — per-viewport responsive composition for '{name}'."),
       "sets": {
         "base": {
           "sources": [{ "$ref": base_file_name(name) }]
         }
       },
       "modifiers": {
         "viewport": {
           "default": viewports.first().cloned().unwrap_or_default(),
           "contexts": contexts
         }
       },
       "resolutionOrder": [
         { "$ref": "#/sets/base" },
         { "$ref": "#/modifiers/viewport" }
       ]
    });

    serde_json::to_string_pretty(&resolver).expect("resolver object always serializes")
}

/// Writes `content` to `path`, returning the path.
fn write_file(path: &Path, content: &str) -> Result<PathBuf> {
    fs::write(path, content)
        .with_context(|| format!("Failed to write DTCG file {}", path.display()))?;
    Ok(path.to_path_buf())
}

/// Converts a `TokenType` to its DTCG `$type` string.
fn type_to_json(token_type: &TokenType) -> String {
    match token_type {
        TokenType::Color => "color",
        TokenType::Dimension => "dimension",
        TokenType::FontFamily => "fontFamily",
        TokenType::FontWeight => "fontWeight",
        TokenType::Duration => "duration",
        TokenType::CubicBezier => "cubicBezier",
        TokenType::Number => "number",
        TokenType::Typography => "typography",
        TokenType::Shadow => "shadow",
        TokenType::Border => "border",
        TokenType::Transition => "transition",
        TokenType::Gradient => "gradient",
        TokenType::StrokeStyle => "strokeStyle",
    }
    .to_string()
}

/// Converts a `TokenValue` to its DTCG JSON `$value` representation.
fn to_json(value: &TokenValue) -> serde_json::Value {
    match value {
        TokenValue::String(s) => serde_json::Value::String(s.clone()),
        TokenValue::Number(n) => serde_json::to_value(*n).unwrap(),
        TokenValue::Dimension(d) => serde_json::json!(format!("{}{}", d.value, d.unit)),
        TokenValue::Color(c) => match c {
            ColorValue::Hex(hex) => serde_json::Value::String(hex.clone()),
            ColorValue::Object { hex, .. } => {
                // Prefer the precomputed hex; fall back to an srgb object.
                serde_json::Value::String(hex.clone().unwrap_or_default())
            }
        },
        TokenValue::FontFamily(f) => match f {
            artx_domain_tokens::ast::FontFamilyValue::Single(s) => {
                serde_json::Value::String(s.clone())
            }
            artx_domain_tokens::ast::FontFamilyValue::Multiple(items) => {
                serde_json::json!(items.clone())
            }
        },
        TokenValue::FontWeight(w) => match w {
            artx_domain_tokens::ast::FontWeightValue::Number(n) => {
                serde_json::to_value(*n).unwrap()
            }
            artx_domain_tokens::ast::FontWeightValue::Named(s) => {
                serde_json::Value::String(s.clone())
            }
        },
        TokenValue::Duration(d) => serde_json::json!(format!("{}{}", d.value, d.unit)),
        TokenValue::CubicBezier(c) => {
            serde_json::json!(format!(
                "cubic-bezier({},{},{},{})",
                c.0[0], c.0[1], c.0[2], c.0[3]
            ))
        }
        // Composite types are not part of the Figma-normalized surface; serialize
        // them as their structural JSON so no data is lost on round-trip.
        TokenValue::Typography(v) => serde_json::to_value(v).unwrap_or(serde_json::Value::Null),
        TokenValue::Shadow(v) => serde_json::to_value(v).unwrap_or(serde_json::Value::Null),
        TokenValue::Border(v) => serde_json::to_value(v).unwrap_or(serde_json::Value::Null),
        TokenValue::Transition(v) => serde_json::to_value(v).unwrap_or(serde_json::Value::Null),
        TokenValue::Gradient(v) => serde_json::to_value(v).unwrap_or(serde_json::Value::Null),
        TokenValue::StrokeStyle(v) => serde_json::to_value(v).unwrap_or(serde_json::Value::Null),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use artx_domain_tokens::ast::{DimensionValue, ResolvedToken, TokenRegistry};
    use std::collections::HashMap;

    fn dim(value: f64) -> TokenValue {
        TokenValue::Dimension(DimensionValue {
            value,
            unit: "rem".to_string(),
        })
    }

    fn token(path: &str, scope: Option<&str>, value: TokenValue) -> ResolvedToken {
        let name = path.rsplit('.').next().unwrap_or(path).to_string();
        let token_type = match &value {
            TokenValue::Number(_) => TokenType::Number,
            TokenValue::Dimension(_) => TokenType::Dimension,
            TokenValue::Color(_) => TokenType::Color,
            _ => TokenType::Number,
        };
        ResolvedToken {
            path: path.to_string(),
            name,
            token_type,
            value,
            scope: scope.map(|s| s.to_string()),
            description: None,
        }
    }

    #[test]
    fn static_registry_writes_single_base_file() {
        let dir = std::env::temp_dir().join(format!("artx-dtcg-static-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);

        let registry = TokenRegistry {
            tokens: vec![
                token("colors.ink.500", None, TokenValue::Number(42.0)),
                token("colors.ink.700", None, TokenValue::Number(70.0)),
            ],
            metadata: HashMap::new(),
        };

        let writer = DtcgFileWriter;
        let written = writer
            .write_responsive(&dir, "tokens", &registry, &[])
            .unwrap();
        assert_eq!(written.len(), 1);
        assert_eq!(written[0].file_name().unwrap(), "tokens.vp-0-base.json");

        let content = fs::read_to_string(written[0].as_path()).unwrap();
        assert!(content.contains("\"$type\": \"number\""));
        assert!(content.contains("\"colors\""));
        assert!(!content.contains("resolver.json"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn responsive_registry_writes_resolver_and_overrides() {
        let dir = std::env::temp_dir().join(format!("artx-dtcg-responsive-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);

        let registry = TokenRegistry {
            tokens: vec![
                token("type.body.fontSize", Some("vps"), dim(0.85)),
                token("type.body.fontSize", Some("vpm"), dim(1.0)),
            ],
            metadata: HashMap::new(),
        };

        let writer = DtcgFileWriter;
        let written = writer
            .write_responsive(
                &dir,
                "tokens",
                &registry,
                &["vps".to_string(), "vpm".to_string()],
            )
            .unwrap();

        // The first viewport merges into the base file; only additional
        // viewports get override files. N counts from the base (vp-0).
        let names: Vec<_> = written
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert!(names.contains(&"tokens.vp-0-base.json".to_string()));
        assert!(names.contains(&"tokens.vp-1-vpm.json".to_string()));
        assert!(names.contains(&"tokens.resolver.json".to_string()));

        let base = fs::read_to_string(dir.join("tokens.vp-0-base.json")).unwrap();
        // The base carries the first viewport's value even though no static
        // token exists at that path.
        assert!(base.contains("0.85rem"));

        let resolver = fs::read_to_string(dir.join("tokens.resolver.json")).unwrap();
        assert!(resolver.contains("\"version\": \"2025.10\""));
        assert!(resolver.contains("\"vps\""));
        assert!(resolver.contains("\"vpm\""));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn round_trip_through_resolver_reproduces_values() {
        // The emitted files must parse back to the same per-viewport values
        // through the DTCG resolver — the round-trip contract that makes the
        // Figma and file ingest paths equivalent.
        let dir = std::env::temp_dir().join(format!("artx-dtcg-roundtrip-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);

        let registry = TokenRegistry {
            tokens: vec![
                token("type.body.fontSize", Some("vps"), dim(0.85)),
                token("type.body.fontSize", Some("vpm"), dim(1.0)),
            ],
            metadata: HashMap::new(),
        };

        let writer = DtcgFileWriter;
        writer
            .write_responsive(
                &dir,
                "tokens",
                &registry,
                &["vps".to_string(), "vpm".to_string()],
            )
            .unwrap();

        let reparsed = artx_adapter_tokens_file::resolver::resolve_responsive(
            &dir.join("tokens.resolver.json"),
            "viewport",
            // No ordering contract in this unit test (legacy independent contexts).
            &[],
        )
        .expect("emitted resolver must parse");

        let vps = reparsed
            .tokens
            .iter()
            .find(|t| t.path == "type.body.fontSize" && t.scope.as_deref() == Some("vps"))
            .unwrap();
        let vpm = reparsed
            .tokens
            .iter()
            .find(|t| t.path == "type.body.fontSize" && t.scope.as_deref() == Some("vpm"))
            .unwrap();

        let assert_dim = |t: &ResolvedToken, expected: f64| match &t.value {
            TokenValue::Dimension(d) => assert!((d.value - expected).abs() < f64::EPSILON),
            other => panic!("expected Dimension, got {:?}", other),
        };
        assert_dim(vps, 0.85);
        assert_dim(vpm, 1.0);

        let _ = fs::remove_dir_all(&dir);
    }
}
