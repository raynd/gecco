//! Build integration tests for the CLI refactor.
//!
//! These exercise the full `build` pipeline (ingest → resolve → render → sink)
//! through the compiled binary against fixtures written into a temp dir. They are
//! the byte-stability guard for the `build` module split: if a stage extraction
//! changes any output, these fail.
//!
//! Unlike `output_parity.rs`, these are self-contained — they create their own
//! fixtures and do not depend on any `examples/` directory existing.

use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(test)]
mod build_integration_tests {
    use super::*;

    /// Runs `artx build <domain> --format <fmt> --dry-run` in `workdir` and
    /// returns the trimmed stdout.
    fn build_dry_run(workdir: &Path, domain: &str, format: &str) -> Result<String, String> {
        let artx_binary = artx_binary_path();
        let mut cmd = Command::new(&artx_binary);
        cmd.arg("build")
            .arg(domain)
            .arg("--format")
            .arg(format)
            .arg("--dry-run")
            .current_dir(workdir);

        let output = cmd
            .output()
            .map_err(|e| format!("failed to run build command: {e}"))?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        } else {
            Err(format!(
                "build failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ))
        }
    }

    /// Runs `artx build <domain>` (writes files) in `workdir` and returns the
    /// contents of the generated output file.
    fn build_and_read(workdir: &Path, domain: &str, out_file: &Path) -> Result<String, String> {
        let artx_binary = artx_binary_path();
        let mut cmd = Command::new(&artx_binary);
        cmd.arg("build").arg(domain).current_dir(workdir);

        let output = cmd
            .output()
            .map_err(|e| format!("failed to run build command: {e}"))?;

        if !output.status.success() {
            return Err(format!(
                "build failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }

        std::fs::read_to_string(out_file).map_err(|e| format!("failed to read {out_file:?}: {e}"))
    }

    /// Resolves the `artx` binary path, building it if necessary.
    fn artx_binary_path() -> PathBuf {
        let manifest_dir = env!("CARGO_MANIFEST_DIR");
        Path::new(manifest_dir)
            .parent()
            .and_then(|p| p.parent())
            .map(|p| p.join("target").join("debug").join("artx"))
            .expect("failed to locate artx binary")
    }

    /// Creates a temp working dir with a minimal `artx.config.yaml` + a colors
    /// token file, and returns the dir path.
    fn setup_workdir() -> PathBuf {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("artx-build-it-{}-{}", std::process::id(), id));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("tokens")).unwrap();

        std::fs::write(
            dir.join("artx.config.yaml"),
            r###"
settings:
  prefix: "ds"
  output: ./build

domains:
  colors:
    source:
      type: file
      config: ./tokens/colors.yaml
    output:
      directory: colors
      filename: colors
      formats: [css, manifest]
    naming:
      static: "{prefix}-color-{name}"
    subject: color
"###,
        )
        .unwrap();

        std::fs::write(
            dir.join("tokens/colors.yaml"),
            r###"
colors:
  ink:
    "900":
         $type: color
         $value: "#101c44"
  gold:
    "500":
         $type: color
         $value: "#c9a227"
"###,
        )
        .unwrap();

        dir
    }

    #[test]
    fn build_colors_css_matches_expected() {
        let dir = setup_workdir();
        let out = build_dry_run(&dir, "colors", "css").expect("build colors css");

        assert!(out.contains(":root {"), "missing :root block:\n{out}");
        assert!(
            out.contains("--ds-color-gold-500: #c9a227"),
            "missing gold token:\n{out}"
        );
        assert!(
            out.contains("--ds-color-ink-900: #101c44"),
            "missing ink token:\n{out}"
        );
    }

    #[test]
    fn build_colors_manifest_is_valid_json() {
        let dir = setup_workdir();
        let out = build_dry_run(&dir, "colors", "manifest").expect("build colors manifest");

        let parsed: serde_json::Value =
            serde_json::from_str(&out).expect("manifest is not valid JSON: {out}");
        assert!(parsed.is_object(), "manifest must be an object");
        assert_eq!(
            parsed.get("domain").and_then(|v| v.as_str()),
            Some("colors")
        );
    }

    #[test]
    fn build_writes_file_through_sink() {
        let dir = setup_workdir();
        let out_file = dir
            .join("build")
            .join("colors")
            .join("css")
            .join("colors.css");
        let contents = build_and_read(&dir, "colors", &out_file).expect("build + read file");

        assert!(
            contents.contains("--ds-color-gold-500: #c9a227"),
            "file missing token:\n{contents}"
        );
    }

    #[test]
    fn dry_run_does_not_write_file() {
        let dir = setup_workdir();
        let out_file = dir
            .join("build")
            .join("colors")
            .join("css")
            .join("colors.css");

        build_dry_run(&dir, "colors", "css").expect("build colors css dry-run");
        assert!(
            !out_file.exists(),
            "dry-run must not write output files, but found {out_file:?}"
        );
    }

    /// Exercise the CLI's adapter boundary offline, including the on-disk seam
    /// that makes Figma colors indistinguishable from file-sourced colors.
    #[test]
    fn figma_color_primitives_roundtrip_to_css_and_manifest() {
        use artx_adapter_render_css::CssRenderer;
        use artx_adapter_render_dtcg::DtcgFileWriter;
        use artx_adapter_render_manifest::ManifestRenderer;
        use artx_adapter_tokens_figma::{
            transform::FigmaTransformer, types::FigmaVariablesResponse,
        };
        use artx_adapter_tokens_file::{parse_file_with_source, DtcgAdapter};
        use artx_domain_tokens::ast::{project_registry_tokens, RenderScope, TokenType};
        use artx_domain_tokens::{ProcessedTokens, TokenNaming};
        use artx_port_outbound::{DtcgWriter, RenderContext, TokenRenderer};
        use serde_json::{json, Value};
        use std::collections::{BTreeMap, BTreeSet, HashMap};

        let variables = [
            (
                "p-cyan-100",
                "cyan/100",
                "primitives",
                json!({"r": 0.8, "g": 1.0, "b": 1.0, "a": 1.0}),
            ),
            (
                "p-cyan-500",
                "cyan/500",
                "primitives",
                json!({"r": 0.0, "g": 0.8, "b": 1.0, "a": 1.0}),
            ),
            (
                "p-danger-100",
                "danger/100",
                "primitives",
                json!({"r": 1.0, "g": 0.8, "b": 0.8, "a": 1.0}),
            ),
            (
                "p-black",
                "black",
                "primitives",
                json!({"r": 0.0, "g": 0.0, "b": 0.0, "a": 1.0}),
            ),
            (
                "p-white",
                "white",
                "primitives",
                json!({"r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0}),
            ),
            (
                "s-background",
                "color/background",
                "semantic",
                json!({"type": "VARIABLE_ALIAS", "id": "p-cyan-100"}),
            ),
            (
                "c-background",
                "button/background",
                "components",
                json!({"type": "VARIABLE_ALIAS", "id": "s-background"}),
            ),
            // Same path, different collection and value: membership, not names,
            // must decide which variables reach the materialized file.
            (
                "c-cyan-100",
                "cyan/100",
                "components",
                json!({"r": 1.0, "g": 0.0, "b": 1.0, "a": 1.0}),
            ),
        ];
        let collections = [
            ("primitives", "Color Primitives"),
            ("semantic", "Color Semantic"),
            ("components", "Components"),
        ]
        .into_iter()
        .map(|(id, name)| {
            (
                id.to_string(),
                json!({
                    "id": id,
                    "name": name,
                    "defaultModeId": id,
                    "modes": [{"modeId": id, "name": "Mode 1"}],
                    "variableIds": variables.iter()
                        .filter(|(_, _, collection, _)| *collection == id)
                        .map(|(variable_id, _, _, _)| *variable_id)
                        .collect::<Vec<_>>()
                }),
            )
        })
        .collect::<BTreeMap<_, _>>();
        let variables = variables
            .into_iter()
            .map(|(id, name, collection, value)| {
                (
                    id.to_string(),
                    json!({
                        "id": id,
                        "name": name,
                        "variableCollectionId": collection,
                        "resolvedType": "COLOR",
                        "scopes": ["ALL_SCOPES"],
                        "valuesByMode": {(collection): value}
                    }),
                )
            })
            .collect::<BTreeMap<_, _>>();
        let response: FigmaVariablesResponse = serde_json::from_value(json!({
            "status": 200,
            "error": false,
            "meta": {"variableCollections": collections, "variables": variables}
        }))
        .expect("deserialize offline Figma fixture");
        let figma = FigmaTransformer::with_options(
            &response,
            &HashMap::new(),
            &["Color Primitives".to_string()],
            &[],
        )
        .transform_responsive()
        .expect("transform only Color Primitives");

        let dir = std::env::temp_dir().join(format!("artx-figma-colors-it-{}", std::process::id()));
        let written = DtcgFileWriter
            .write_responsive(&dir, "colors", &figma, &[])
            .expect("materialize selected Figma colors");
        let base_path = dir.join("colors.base.json");
        assert_eq!(written, vec![base_path.clone()]);
        let dtcg: Value = serde_json::from_str(
            &std::fs::read_to_string(&base_path).expect("read materialized DTCG file"),
        )
        .expect("parse materialized DTCG JSON");
        let file = parse_file_with_source(&DtcgAdapter, &base_path)
            .expect("reingest materialized colors through the file adapter");
        std::fs::remove_dir_all(&dir).expect("clean up materialized fixture");

        let expected = [
            ("black", "black", "value", "#000000"),
            ("cyan.100", "cyan", "100", "#ccffff"),
            ("cyan.500", "cyan", "500", "#00ccff"),
            ("danger.100", "danger", "100", "#ffcccc"),
            ("white", "white", "value", "#ffffff"),
        ];
        for (path, _, _, value) in &expected {
            let pointer = format!("/{}", path.replace('.', "/"));
            let node = dtcg.pointer(&pointer).expect("selected DTCG token");
            assert_eq!(node["$type"], "color", "DTCG type at {path}");
            assert_eq!(node["$value"], *value, "DTCG value at {path}");
        }
        assert!(dtcg.get("color").is_none(), "semantic alias leaked: {dtcg}");
        assert!(
            dtcg.get("button").is_none(),
            "component alias leaked: {dtcg}"
        );

        for (stage, registry) in [("Figma", &figma), ("file", &file)] {
            assert_eq!(registry.tokens.len(), expected.len(), "{stage} token count");
            assert_eq!(
                registry
                    .tokens
                    .iter()
                    .map(|token| token.path.as_str())
                    .collect::<BTreeSet<_>>(),
                expected
                    .iter()
                    .map(|(path, _, _, _)| *path)
                    .collect::<BTreeSet<_>>(),
                "{stage} must contain exactly the selected collection's paths"
            );
            for token in &registry.tokens {
                assert_eq!(
                    token.token_type,
                    TokenType::Color,
                    "{stage}: {}",
                    token.path
                );
                assert!(
                    token.scope.is_none(),
                    "single-mode color must be static: {token:?}"
                );
            }
            let projected = project_registry_tokens(registry);
            assert!(projected
                .iter()
                .all(|token| token.scope == RenderScope::Static));
            assert_eq!(
                projected
                    .iter()
                    .map(|token| (
                        token.group.as_str(),
                        token.name.as_str(),
                        token.property.as_str(),
                        token.value.as_str()
                    ))
                    .collect::<BTreeSet<_>>(),
                expected
                    .iter()
                    .map(|(_, name, property, value)| ("", *name, *property, *value))
                    .collect::<BTreeSet<_>>(),
                "{stage} projection must retain palette names, shades, and roundtrip values"
            );
        }

        let processed = ProcessedTokens::new("colors", file);
        let pattern = "{prefix}-color-{name}-{property}";
        let naming = TokenNaming::new(Some(pattern), Some(pattern));
        let context = RenderContext {
            prefix: "ds".to_string(),
            subject: "color".to_string(),
            viewports: vec![],
            breakpoints: HashMap::new(),
            viewport_aliases: HashMap::new(),
        };
        let css = CssRenderer
            .render(&processed, &naming, &context)
            .expect("render colors CSS");
        assert!(css.contains(":root {"), "missing root declarations: {css}");
        let mut declarations = BTreeMap::new();
        for line in css
            .lines()
            .map(str::trim)
            .filter(|line| line.starts_with("--"))
        {
            let (name, value) = line
                .split_once(':')
                .expect("CSS custom property declaration");
            let value = value
                .trim()
                .strip_suffix(';')
                .expect("CSS declaration terminator");
            assert!(
                declarations
                    .insert(name.to_string(), value.to_string())
                    .is_none(),
                "duplicate CSS custom property {name}: {css}"
            );
        }
        let expected_css = expected
            .iter()
            .map(|(_, name, property, value)| {
                (format!("--ds-color-{name}-{property}"), value.to_string())
            })
            .collect::<BTreeMap<_, _>>();
        assert_eq!(
            declarations, expected_css,
            "CSS must contain only selected colors"
        );

        let manifest_renderer = ManifestRenderer::new("json");
        let manifest: Value = serde_json::from_str(
            &manifest_renderer
                .render(&processed, &naming, &context)
                .expect("render colors manifest"),
        )
        .expect("parse rendered manifest");
        assert_eq!(manifest["domain"], "colors");
        assert_eq!(manifest["viewports"], json!([]));
        let groups = manifest["groups"].as_array().expect("manifest groups");
        assert_eq!(
            groups.len(),
            1,
            "palette colors share the subject group: {manifest}"
        );
        assert_eq!(groups[0]["name"], "color");
        let tokens = groups[0]["tokens"]
            .as_array()
            .expect("manifest color tokens");
        assert_eq!(
            tokens.len(),
            4,
            "cyan shades must share one token: {manifest}"
        );
        let tokens = tokens
            .iter()
            .map(|token| (token["name"].as_str().expect("manifest token name"), token))
            .collect::<BTreeMap<_, _>>();
        assert_eq!(
            tokens.keys().copied().collect::<Vec<_>>(),
            ["black", "cyan", "danger", "white"]
        );
        for (name, token) in &tokens {
            let properties = token["properties"]
                .as_object()
                .expect("manifest properties");
            assert_eq!(
                properties.len(),
                expected
                    .iter()
                    .filter(|(_, expected_name, _, _)| expected_name == name)
                    .count(),
                "unexpected properties for {name}: {token}"
            );
        }
        for (_, name, property, value) in &expected {
            let token = tokens[name];
            let prop = &token["properties"][property];
            assert_eq!(
                prop["values"],
                json!({"static": {"value": value}}),
                "{name}.{property}"
            );
            let css_var = if *property == "value" {
                assert!(
                    prop.get("cssVar").is_none(),
                    "scalar cssVar belongs on the token"
                );
                token["cssVar"]
                    .as_str()
                    .expect("black/white token-level cssVar")
            } else {
                prop["cssVar"]
                    .as_str()
                    .expect("shade property-level cssVar")
            };
            assert_eq!(css_var, format!("--ds-color-{name}-{property}"));
            assert_eq!(
                declarations.get(css_var).map(String::as_str),
                Some(*value),
                "manifest {name}.{property} must reference its CSS declaration"
            );
        }
    }

    /// Responsive fixture: a breakpoints file + path-embedded viewport tokens
    /// (the scale generator's `group.name.viewport.property` shape).
    ///
    /// `swapped` breaks the file's pixel values' monotonicity (sm=768px,
    /// md=576px) so an axis order and a value-sorted order diverge — the axis
    /// must win.
    fn setup_responsive_workdir(with_axis: bool, swapped: bool) -> PathBuf {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("artx-axis-it-{}-{}", std::process::id(), id));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("tokens")).unwrap();

        let breakpoints = if swapped {
            r###"
breakpoint:
  sm:
    $type: dimension
    $value: "768px"
  md:
    $type: dimension
    $value: "576px"
"###
        } else {
            r###"
breakpoint:
  sm:
    $type: dimension
    $value: "576px"
  md:
    $type: dimension
    $value: "768px"
  lg:
    $type: dimension
    $value: "1024px"
"###
        };
        std::fs::write(dir.join("tokens/breakpoints.yaml"), breakpoints).unwrap();

        std::fs::write(
            dir.join("tokens/typography.yaml"),
            r###"
typography:
  h1:
    sm:
      font-size:
        $type: dimension
        $value: "2rem"
    md:
      font-size:
        $type: dimension
        $value: "3rem"
  h2:
    sm:
      font-size:
        $type: dimension
        $value: "1.5rem"
"###,
        )
        .unwrap();

        let viewports = if with_axis {
            if swapped {
                "  viewports:\n    - names: [vpxs]\n    - names: [vps, sm]\n    - names: [vpm, md]\n"
            } else {
                "  viewports:\n    - names: [sm]\n    - names: [md]\n    - names: [lg]\n"
            }
        } else {
            ""
        };
        std::fs::write(
            dir.join("artx.config.yaml"),
            format!(
                r###"
settings:
  prefix: "ds"
  output: ./build
{viewports}  breakpoints: ./tokens/breakpoints.yaml

domains:
  typography:
    source:
      type: file
      config: ./tokens/typography.yaml
    output:
      directory: typography
      filename: typography
      formats: [css]
    naming:
      static: "{{prefix}}-type-{{name}}-{{property}}-{{viewport}}"
      working: "{{prefix}}-type-{{name}}-{{property}}"
    subject: type
"###
            ),
        )
        .unwrap();

        dir
    }

    /// The axis's declared order must beat the file's (deliberately swapped)
    /// pixel values, source names must be canonicalized onto the axis's
    /// vocabulary in the emitted output, and the base stop must never emit a
    /// media query.
    #[test]
    fn axis_order_beats_value_order_and_canonicalizes_names() {
        let dir = setup_responsive_workdir(true, true);
        let out = build_dry_run(&dir, "typography", "css").expect("build responsive css");

        // Axis order (vpxs → vps → vpm) wins over the file's px values
        // (576 < 768 would sort vpm first without the axis): the 768px block
        // (vps) precedes the 576px block (vpm).
        let pos_vps = out
            .find("(min-width: 768px)")
            .unwrap_or_else(|| panic!("missing 768px media query:\n{out}"));
        let pos_vpm = out
            .find("(min-width: 576px)")
            .unwrap_or_else(|| panic!("missing 576px media query:\n{out}"));
        assert!(
            pos_vps < pos_vpm,
            "axis order must be declared order, not px-sorted:\n{out}"
        );

        // Source names are emitted via the axis's canonical labels…
        assert!(
            out.contains("--ds-type-h1-font-size-vps: 2rem;"),
            "source name 'sm' must be canonicalized to 'vps':\n{out}"
        );
        assert!(
            out.contains("--ds-type-h1-font-size-vpm: 3rem;"),
            "source name 'md' must be canonicalized to 'vpm':\n{out}"
        );
        // …and the raw source names never leak into the output.
        assert!(
            !out.contains("-sm"),
            "raw source name must not be emitted:\n{out}"
        );
        assert!(
            !out.contains("-md"),
            "raw source name must not be emitted:\n{out}"
        );

        // The base stop (vpxs) is never a media query.
        assert!(
            !out.contains("vpxs"),
            "the base stop must not appear in media queries or suffixes:\n{out}"
        );
    }

    /// Opt-in promise: a project whose axis simply mirrors the legacy
    /// contract (same names, same value order) must render byte-identically
    /// to the same project without an axis.
    #[test]
    fn axis_mirroring_legacy_contract_is_byte_identical() {
        let without = setup_responsive_workdir(false, false);
        let with = setup_responsive_workdir(true, false);

        let legacy = build_dry_run(&without, "typography", "css").expect("no-axis build");
        let axis = build_dry_run(&with, "typography", "css").expect("axis build");

        assert_eq!(
            legacy, axis,
            "an axis mirroring the legacy contract must not change output"
        );
    }

    /// An unclaimed responsive scope fails the build with an actionable
    /// message (the axis is the single authority on token scopes).
    #[test]
    fn unclaimed_scope_fails_the_build() {
        let dir = setup_responsive_workdir(true, true);
        let artx_binary = artx_binary_path();
        let mut cmd = Command::new(&artx_binary);
        cmd.arg("build")
            .arg("typography")
            .arg("--format")
            .arg("css")
            .arg("--dry-run")
            .current_dir(&dir);

        // The fixture's tokens carry scopes `sm`/`md`; add a token whose scope
        // no stop claims.
        let config_path = dir.join("artx.config.yaml");
        let config = std::fs::read_to_string(&config_path).unwrap();
        std::fs::write(
            &config_path,
            config.replace(
                "    - names: [vpxs]",
                "    - names: [vpxs]\n    - names: [vqqq]",
            ),
        )
        .unwrap();
        std::fs::write(
            dir.join("tokens/typography.yaml"),
            r###"
typography:
  h1:
    sm:
      font-size:
        $type: dimension
        $value: "2rem"
  orphan:
    vzzz:
      font-size:
        $type: dimension
        $value: "4rem"
"###,
        )
        .unwrap();

        let output = cmd.output().expect("run build");
        assert!(
            !output.status.success(),
            "build must fail for an unclaimed scope"
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("vzzz"),
            "error names the offending scope: {stderr}"
        );
        assert!(
            stderr.contains("settings.viewports"),
            "error points at the fix: {stderr}"
        );
    }
}
