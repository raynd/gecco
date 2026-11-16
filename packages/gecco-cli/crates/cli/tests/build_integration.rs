//! Offline build regression baseline for architecture refactoring.
//!
//! CLI fixtures cover exact CSS, dry-run/file equivalence, overrides, responsive
//! behavior and failure boundaries. The in-process Figma fixture covers the
//! transformer/materializer seam without fetching from the API.
//!
//! Source fixtures are test-owned and do not depend on any `examples/` directory.

use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(test)]
mod build_integration_tests {
    use super::*;
    use application_tokens::TokenLoader;
    use domain_tokens::TokenRegistry;

    struct FixtureLoader(TokenRegistry);

    impl TokenLoader for FixtureLoader {
        fn load(&self, _viewport_order: &[String]) -> anyhow::Result<TokenRegistry> {
            Ok(self.0.clone())
        }

        fn name(&self) -> &'static str {
            "fixture"
        }
    }

    struct Workdir(PathBuf);

    impl std::ops::Deref for Workdir {
        type Target = Path;

        fn deref(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Workdir {
        fn drop(&mut self) {
            if let Err(error) = std::fs::remove_dir_all(&self.0) {
                eprintln!(
                    "failed to remove test directory {}: {error}",
                    self.0.display()
                );
            }
        }
    }

    fn workdir() -> Workdir {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("build-it-{}-{timestamp}-{id}", std::process::id()));
        std::fs::create_dir(&path).expect("create a new, test-owned directory");
        Workdir(path)
    }

    /// Runs `gecco build <domain> --format <fmt> --dry-run` in `workdir` and
    /// returns stdout without trimming.
    fn build_dry_run(workdir: &Path, domain: &str, format: &str) -> Result<String, String> {
        let cli_binary = cli_binary_path();
        let mut cmd = Command::new(&cli_binary);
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

    /// Runs `gecco build <domain>` (writes files) in `workdir` and returns the
    /// contents of the generated output file.
    fn build_and_read(workdir: &Path, domain: &str, out_file: &Path) -> Result<String, String> {
        let cli_binary = cli_binary_path();
        let mut cmd = Command::new(&cli_binary);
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

    /// Use Cargo's binary for this test invocation, including custom target dirs.
    fn cli_binary_path() -> PathBuf {
        PathBuf::from(env!("CARGO_BIN_EXE_gecco"))
    }

    /// Creates a temp working dir with a minimal `gecco.config.yaml` + a colors
    /// token file, and returns the dir path.
    fn setup_workdir() -> Workdir {
        let dir = workdir();
        std::fs::create_dir_all(dir.join("tokens")).unwrap();

        std::fs::write(
            dir.join("gecco.config.yaml"),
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

        assert_eq!(
            out,
            concat!(
                "/**\n * Do not edit directly, this file was auto-generated.\n */\n\n",
                ":root {\n",
                "  --ds-color-ink-900: #101c44;\n",
                "  --ds-color-gold-500: #c9a227;\n",
                "}\n"
            )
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
        assert!(parsed
            .get("generatorVersion")
            .and_then(|v| v.as_str())
            .is_some_and(|version| !version.is_empty()));
    }

    #[test]
    fn manifest_sink_preserves_rendered_data_and_writes_local_schema() {
        let dir = setup_workdir();
        let stdout = build_dry_run(&dir, "colors", "manifest").unwrap();
        let path = dir.join("build/colors/manifest/colors.manifest.json");
        let file = build_and_read(&dir, "colors", &path).unwrap();
        let mut printed: serde_json::Value = serde_json::from_str(&stdout).unwrap();
        let mut written: serde_json::Value = serde_json::from_str(&file).unwrap();
        // The manifest intentionally includes a fresh generation timestamp.
        for manifest in [&mut printed, &mut written] {
            let timestamp = manifest
                .as_object_mut()
                .unwrap()
                .remove("generatedAt")
                .unwrap();
            assert!(timestamp.as_str().is_some_and(|value| !value.is_empty()));
        }
        assert_eq!(printed, written);
        assert_eq!(written["$schema"], "./manifest.schema.json");
        let schema = std::fs::read(path.with_file_name("manifest.schema.json")).unwrap();
        assert_eq!(
            schema,
            include_bytes!("../../../../../schemas/manifest.schema.json")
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

    #[test]
    fn file_override_is_applied_before_alias_resolution() {
        let dir = setup_workdir();
        let config_path = dir.join("gecco.config.yaml");
        let config = std::fs::read_to_string(&config_path).unwrap();
        std::fs::write(
            config_path,
            config.replace(
                "      config: ./tokens/colors.yaml",
                "      config: ./tokens/colors.yaml\n      overrides: [./tokens/override.yaml]",
            ),
        )
        .unwrap();
        std::fs::write(
            dir.join("tokens/colors.yaml"),
            r##"colors:
  base:
    $type: color
    $value: "#101c44"
  brand:
    $type: color
    $value: "{colors.base}"
"##,
        )
        .unwrap();
        std::fs::write(
            dir.join("tokens/override.yaml"),
            "colors:\n  base:\n    $type: color\n    $value: \"#c9a227\"\n",
        )
        .unwrap();

        let css = build_dry_run(&dir, "colors", "css").unwrap();
        assert!(css.contains("--ds-color-base-value: #c9a227;"), "{css}");
        assert!(css.contains("--ds-color-brand-value: #c9a227;"), "{css}");
        assert!(!css.contains("#101c44"), "{css}");
    }

    #[test]
    fn selected_format_writes_identical_bytes_and_no_other_formats() {
        let dir = setup_workdir();
        for (format, extension) in [
            ("css", "css"),
            ("scss", "scss"),
            ("js", "mjs"),
            ("json", "json"),
        ] {
            let output_root = dir.join("build");
            let expected = build_dry_run(&dir, "colors", format).unwrap();
            assert!(!output_root.exists(), "{format} dry-run wrote artifacts");
            let output = Command::new(cli_binary_path())
                .args(["build", "colors", "--format", format, "--quiet"])
                .current_dir(&*dir)
                .output()
                .unwrap();
            assert!(output.status.success(), "{output:?}");
            assert!(output.stdout.is_empty(), "{output:?}");
            assert!(output.stderr.is_empty(), "{output:?}");
            let path = output_root.join("colors").join(format);
            let actual = std::fs::read(path.join(format!("colors.{extension}"))).unwrap();
            // dry-run uses println!, adding one newline to the rendered artifact.
            assert_eq!(expected.as_bytes(), [actual, b"\n".to_vec()].concat());
            assert_eq!(
                std::fs::read_dir(output_root.join("colors"))
                    .unwrap()
                    .count(),
                1
            );
            assert_eq!(std::fs::read_dir(path).unwrap().count(), 1);
            assert_eq!(expected, build_dry_run(&dir, "colors", format).unwrap());
            std::fs::remove_dir_all(output_root).unwrap();
        }
    }

    #[test]
    fn multiple_format_preview_preserves_configured_order_and_separators() {
        let dir = setup_workdir();
        let config_path = dir.join("gecco.config.yaml");
        let config = std::fs::read_to_string(&config_path).unwrap();
        std::fs::write(
            config_path,
            config.replace("[css, manifest]", "[css, javascript]"),
        )
        .unwrap();
        let css = build_dry_run(&dir, "colors", "css").unwrap();
        let js = build_dry_run(&dir, "colors", "js").unwrap();
        let output = Command::new(cli_binary_path())
            .args(["build", "colors", "--dry-run", "--quiet"])
            .current_dir(&*dir)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        assert_eq!(
            String::from_utf8(output.stdout).unwrap(),
            format!("// === CSS ===\n\n{css}// === JAVASCRIPT ===\n\n{js}")
        );
        assert!(!dir.join("build").exists());
    }

    #[test]
    fn later_invalid_format_keeps_earlier_output() {
        let dir = setup_workdir();
        let config_path = dir.join("gecco.config.yaml");
        let config = std::fs::read_to_string(&config_path).unwrap();
        std::fs::write(
            config_path,
            config.replace("[css, manifest]", "[css, unsupported]"),
        )
        .unwrap();
        let expected = build_dry_run(&dir, "colors", "css").unwrap();
        let output = Command::new(cli_binary_path())
            .args(["build", "colors", "--quiet"])
            .current_dir(&*dir)
            .output()
            .unwrap();
        assert!(!output.status.success(), "{output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("Unknown format 'unsupported'"),
            "{output:?}"
        );
        assert_eq!(
            std::fs::read_to_string(dir.join("build/colors/css/colors.css")).unwrap(),
            expected.strip_suffix('\n').unwrap()
        );
        assert!(!dir.join("build/colors/manifest").exists());
    }

    #[test]
    fn declared_viewport_source_failure_is_fatal_even_for_selected_static_domain() {
        let dir = setup_workdir();
        let config_path = dir.join("gecco.config.yaml");
        let config = std::fs::read_to_string(&config_path).unwrap();
        std::fs::write(
            &config_path,
            config.replace(
                "domains:",
                "domains:\n  viewports:\n    source:\n      type: file\n      config: ./missing-viewports.json\n    output:\n      directory: viewports",
            ),
        )
        .unwrap();
        let run = || {
            Command::new(cli_binary_path())
                .args(["build", "colors", "--format", "css", "--dry-run", "--quiet"])
                .current_dir(&*dir)
                .output()
                .unwrap()
        };
        let output = run();
        assert!(!output.status.success(), "{output:?}");
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(
            error.contains("domains.viewports") && error.contains("missing-viewports.json"),
            "{error}"
        );
        assert!(output.stdout.is_empty());
    }

    fn generation_workdir() -> Workdir {
        let dir = workdir();
        std::fs::write(
            dir.join("gecco.config.yaml"),
            r#"
settings:
  output: ./build
domains:
  typography:
    generate:
      strategy: scale
      scale: major-third
      base: {value: 1, unit: rem}
      steps:
        body: 0
        caption: -2
        code: -1
        display: 5
        heading1: 4
        heading2: 3
        heading3: 2
        small: 1
    source:
      type: file
      config: ./generated/typography.yaml
    output:
      directory: typography
      filename: type
      formats: [css, manifest]
    subject: type
"#,
        )
        .unwrap();
        dir
    }

    #[test]
    fn generation_materializes_even_in_dry_run_and_keeps_scale_metadata() {
        let dir = generation_workdir();
        let manifest = build_dry_run(&dir, "typography", "manifest").unwrap();
        let manifest: serde_json::Value = serde_json::from_str(&manifest).unwrap();
        assert_eq!(
            manifest["scale"],
            serde_json::json!({
                "name": "major-third", "ratio": 1.25, "base": "1rem", "baseUnit": "rem",
            })
        );
        let path = dir.join("generated/typography.yaml");
        let generated = std::fs::read(&path).unwrap();
        let tokens: serde_yaml::Value = serde_yaml::from_slice(&generated).unwrap();
        assert_eq!(
            tokens["body"]["body"]["font-size"]["$value"].as_str(),
            Some("1rem")
        );
        assert_eq!(
            tokens["heading"]["heading1"]["font-size"]["$value"].as_str(),
            Some("2.441rem")
        );
        assert!(
            !dir.join("build").exists(),
            "dry-run only writes generated sources"
        );
        let expected = build_dry_run(&dir, "typography", "css").unwrap();
        let actual = build_and_read(
            &dir,
            "typography",
            &dir.join("build/typography/css/type.css"),
        )
        .unwrap();
        assert_eq!(expected, format!("{actual}\n"));
        assert_eq!(std::fs::read(path).unwrap(), generated);
    }

    #[test]
    fn generation_guards_fail_before_overwriting_sources_or_emitting_artifacts() {
        for (from, to, diagnostic) in [
            (
                "strategy: scale",
                "strategy: unsupported",
                "Unsupported generation strategy",
            ),
            (
                "scale: major-third",
                "scale: unknown-scale",
                "Invalid typography scale",
            ),
            ("        small: 1", "", "requires at least 8 steps"),
        ] {
            let dir = generation_workdir();
            let config_path = dir.join("gecco.config.yaml");
            let config = std::fs::read_to_string(&config_path).unwrap();
            std::fs::write(config_path, config.replace(from, to)).unwrap();
            std::fs::create_dir(dir.join("generated")).unwrap();
            let source = dir.join("generated/typography.yaml");
            std::fs::write(&source, "existing source").unwrap();
            let output = Command::new(cli_binary_path())
                .args(["build", "typography", "--quiet"])
                .current_dir(&*dir)
                .output()
                .unwrap();
            assert!(!output.status.success(), "{output:?}");
            assert!(
                String::from_utf8_lossy(&output.stderr).contains(diagnostic),
                "{output:?}"
            );
            assert!(output.stdout.is_empty());
            assert_eq!(std::fs::read_to_string(source).unwrap(), "existing source");
            assert!(!dir.join("build").exists());
        }
    }

    #[test]
    fn source_failures_preserve_existing_outputs() {
        for (source, diagnostic) in [
            ("colors: [", "Failed to parse"),
            (
                "colors:\n  brand:\n    $type: color\n    $value: \"{colors.missing}\"\n",
                "Failed to resolve token references",
            ),
        ] {
            let dir = setup_workdir();
            std::fs::write(dir.join("tokens/colors.yaml"), source).unwrap();
            let path = dir.join("build/colors/css/colors.css");
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, "/* existing output */\r\n").unwrap();
            let output = Command::new(cli_binary_path())
                .args(["build", "colors", "--quiet"])
                .current_dir(&*dir)
                .output()
                .unwrap();
            assert!(!output.status.success(), "{output:?}");
            assert!(
                String::from_utf8_lossy(&output.stderr).contains(diagnostic),
                "{output:?}"
            );
            assert!(output.stdout.is_empty(), "{output:?}");
            assert_eq!(std::fs::read(path).unwrap(), b"/* existing output */\r\n");
            assert!(!dir.join("build/colors/manifest").exists());
        }
    }

    #[test]
    fn legacy_handler_warning_is_reported_by_cli_unless_quiet() {
        let dir = setup_workdir();
        let config_path = dir.join("gecco.config.yaml");
        let config = std::fs::read_to_string(&config_path).unwrap();
        std::fs::write(config_path, config.replace("colors", "spacing")).unwrap();
        std::fs::write(
            dir.join("tokens/spacing.yaml"),
            "space:\n  negative:\n    $type: dimension\n    $value: \"-1px\"\n",
        )
        .unwrap();

        let run = |quiet| {
            let mut command = Command::new(cli_binary_path());
            command.args(["build", "spacing", "--format", "css", "--dry-run"]);
            if quiet {
                command.arg("--quiet");
            }
            command.current_dir(&*dir).output().unwrap()
        };
        let normal = run(false);
        assert!(normal.status.success(), "{normal:?}");
        let warning = String::from_utf8_lossy(&normal.stderr);
        assert!(warning.contains("validation warning:"), "{warning}");
        assert!(warning.contains("must be non-negative"), "{warning}");
        assert!(String::from_utf8_lossy(&normal.stdout).contains("-1px"));

        let quiet = run(true);
        assert!(quiet.status.success(), "{quiet:?}");
        assert!(quiet.stderr.is_empty(), "{quiet:?}");
        assert_eq!(quiet.stdout, normal.stdout);
    }

    #[test]
    fn sink_failure_is_an_error_not_a_successful_build() {
        let dir = setup_workdir();
        std::fs::write(dir.join("build"), "not a directory").unwrap();
        let output = Command::new(cli_binary_path())
            .args(["build", "colors", "--quiet"])
            .current_dir(&*dir)
            .output()
            .unwrap();
        assert!(!output.status.success(), "{output:?}");
        assert!(output.stdout.is_empty(), "{output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("Failed to ensure directory"),
            "{output:?}"
        );
        assert_eq!(
            std::fs::read(dir.join("build")).unwrap(),
            b"not a directory"
        );
    }

    #[test]
    fn materialized_loader_round_trips_responsive_tokens_in_contract_order() {
        use adapter_render_dtcg::DtcgFileWriter;
        use adapter_tokens_file::{DtcgAdapter, FileTokenLoader, MaterializedTokenLoader};
        use domain_tokens::ast::{DimensionValue, ResolvedToken, TokenType, TokenValue};
        use std::sync::Arc;

        let registry = TokenRegistry {
            tokens: [("vpm", 1.0), ("vps", 0.85)]
                .into_iter()
                .map(|(scope, value)| ResolvedToken {
                    path: "type.body.fontSize".into(),
                    name: "fontSize".into(),
                    token_type: TokenType::Dimension,
                    value: TokenValue::Dimension(DimensionValue {
                        value,
                        unit: "rem".into(),
                    }),
                    scope: Some(scope.into()),
                    description: None,
                })
                .collect(),
            metadata: Default::default(),
        };
        let dir = workdir();
        let tokens_dir = dir.join("tokens/typography");
        let loader = MaterializedTokenLoader {
            input: Box::new(FixtureLoader(registry)),
            parser: Arc::new(DtcgAdapter),
            writer: &DtcgFileWriter,
            directory: tokens_dir.clone(),
            filename: "typography".into(),
            viewport_modifier: "viewport".into(),
        };
        let loaded = loader.load(&["vps".into(), "vpm".into()]).unwrap();
        assert_eq!(loaded.tokens.len(), 2);
        for (scope, value) in [("vps", 0.85), ("vpm", 1.0)] {
            let token = loaded
                .tokens
                .iter()
                .find(|token| {
                    token.path == "type.body.fontSize" && token.scope.as_deref() == Some(scope)
                })
                .expect("responsive token retained after re-ingestion");
            assert!(matches!(
                &token.value,
                TokenValue::Dimension(d) if d.value == value && d.unit == "rem"
            ));
            assert!(tokens_dir
                .join(format!("typography.{scope}.json"))
                .is_file());
        }
        let resolver: serde_json::Value = serde_json::from_slice(
            &std::fs::read(tokens_dir.join("typography.resolver.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(
            resolver["sets"]["base"]["sources"][0]["$ref"], "typography.vps.json",
            "contract order, not source appearance order, must choose the base"
        );
        let file_loader = FileTokenLoader {
            parser: Arc::new(DtcgAdapter),
            config: Some(dir.join("unused-missing-config.yaml")),
            resolver: Some(tokens_dir.join("typography.resolver.json")),
            overrides: vec![dir.join("unused-missing-override.yaml")],
            viewport_modifier: "viewport".into(),
        };
        let file_loaded = file_loader.load(&["vps".into(), "vpm".into()]).unwrap();
        assert_eq!(
            serde_json::to_value(file_loaded).unwrap(),
            serde_json::to_value(loaded).unwrap(),
            "a resolver must take precedence over a plain config and its overrides"
        );
    }

    /// Exercise the CLI's adapter boundary offline, including the on-disk seam
    /// that makes Figma colors indistinguishable from file-sourced colors.
    #[test]
    fn figma_color_primitives_roundtrip_to_css_and_manifest() {
        use adapter_render_css::CssRenderer;
        use adapter_render_dtcg::DtcgFileWriter;
        use adapter_render_manifest::ManifestRenderer;
        use adapter_tokens_figma::{transform::FigmaTransformer, types::FigmaVariablesResponse};
        use adapter_tokens_file::{parse_file_with_source, DtcgAdapter};
        use domain_tokens::ast::{project_registry_tokens, RenderScope, TokenType};
        use domain_tokens::{ProcessedTokens, TokenNaming};
        use port_outbound::{DtcgWriter, RenderContext, TokenRenderer};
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
        let figma =
            FigmaTransformer::with_options(&response, &["Color Primitives".to_string()], &[])
                .transform_responsive()
                .expect("transform only Color Primitives");

        let dir = workdir();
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
            viewport_widths: HashMap::new(),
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

    fn setup_responsive_workdir(swapped: bool) -> Workdir {
        let dir = workdir();
        std::fs::create_dir_all(dir.join("tokens")).unwrap();

        let viewports = if swapped {
            r###"
viewport:
  base:
    $type: dimension
    $value: "0px"
  sm:
    $type: dimension
    $value: "768px"
  md:
    $type: dimension
    $value: "576px"
"###
        } else {
            r###"
viewport:
  base:
    $type: dimension
    $value: "0px"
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
        std::fs::write(dir.join("tokens/viewports.yaml"), viewports).unwrap();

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

        std::fs::write(
            dir.join("gecco.config.yaml"),
            r###"
settings:
  prefix: "ds"
  output: ./build
domains:
  viewports:
    source:
      type: file
      config: ./tokens/viewports.yaml
    output:
      directory: viewports
  typography:
    source:
      type: file
      config: ./tokens/typography.yaml
    output:
      directory: typography
      filename: typography
      formats: [css]
    naming:
      static: "{prefix}-type-{name}-{property}-{viewport}"
      working: "{prefix}-type-{name}-{property}"
    subject: type
"###,
        )
        .unwrap();

        dir
    }

    #[test]
    fn viewport_thresholds_define_order_and_names_are_not_translated() {
        let dir = setup_responsive_workdir(true);
        let out = build_dry_run(&dir, "typography", "css").expect("build responsive css");

        let pos_vps = out
            .find("(min-width: 768px)")
            .unwrap_or_else(|| panic!("missing 768px media query:\n{out}"));
        let pos_vpm = out
            .find("(min-width: 576px)")
            .unwrap_or_else(|| panic!("missing 576px media query:\n{out}"));
        assert!(
            pos_vpm < pos_vps,
            "viewport order must follow thresholds:\n{out}"
        );

        assert!(
            out.contains("--ds-type-h1-font-size-sm: 2rem;"),
            "source name 'sm' must be preserved:\n{out}"
        );
        assert!(
            out.contains("--ds-type-h1-font-size-md: 3rem;"),
            "source name 'md' must be preserved:\n{out}"
        );
        assert!(!out.contains("(min-width: 0px)"));
    }

    #[test]
    fn viewport_contract_is_shared_with_manifest_in_selected_domain_build() {
        let dir = setup_responsive_workdir(false);
        let output = build_dry_run(&dir, "typography", "manifest").unwrap();
        let manifest: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(manifest["viewports"][0]["name"], "base");
        assert_eq!(manifest["viewports"][0]["minWidth"], "0px");
        assert_eq!(manifest["viewports"][1]["name"], "sm");
        assert_eq!(manifest["viewports"][1]["minWidth"], "576px");
    }

    #[test]
    fn unclaimed_scope_fails_the_build() {
        let dir = setup_responsive_workdir(true);
        let cli_binary = cli_binary_path();
        let mut cmd = Command::new(&cli_binary);
        cmd.arg("build")
            .arg("typography")
            .arg("--format")
            .arg("css")
            .arg("--dry-run")
            .current_dir(&*dir);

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
            stderr.contains("domains.viewports"),
            "error points at the fix: {stderr}"
        );
    }
}
