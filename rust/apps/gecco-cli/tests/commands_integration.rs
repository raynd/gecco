//! Offline command contracts, using only newly created test-owned directories.

use domain_tokens::{ast::TokenValue, TokenRegistry};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "commands-{}-{time}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn write(&self, path: &str, content: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_gecco"))
            .args(args)
            .current_dir(&self.0)
            .output()
            .unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            eprintln!("Failed to clean test fixture {}: {error}", self.0.display());
        }
    }
}

const TOKENS: &str = r#"
base: {$type: number, $value: 2}
alias: {$type: number, $value: "{base}"}
"#;

#[test]
fn init_configuration_name_is_protected_from_overwrite() {
    let fixture = Fixture::new();
    let args = ["init", "--template", "minimal", "--quiet"];
    let initialized = fixture.run(&args);
    assert!(initialized.status.success(), "{initialized:?}");
    assert!(fixture.0.join("gecco.config.yaml").is_file());

    let repeated = fixture.run(&args);
    assert!(!repeated.status.success());
    assert!(String::from_utf8_lossy(&repeated.stderr).contains("gecco.config.yaml already exists"));
}

fn domain(name: &str, source: &str, output: &str) -> String {
    format!("  {name}:\n    source:\n      type: file\n{source}    output:\n      directory: ./out/{name}\n      filename: tokens\n{output}")
}

#[test]
fn scaffold_viewport_contracts_build_and_validate() {
    for (extension, tokens) in [
        (
            "yaml",
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../nodejs/packages/gecco-create/templates/default/tokens/viewports.yaml"
            )),
        ),
        (
            "json",
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../nodejs/packages/gecco-create/templates/default-json/tokens/viewports.json"
            )),
        ),
    ] {
        let fixture = Fixture::new();
        fixture.write(&format!("tokens/viewports.{extension}"), tokens);
        fixture.write(
            "gecco.config.yaml",
            &format!(
                "domains:\n{}",
                domain(
                    "viewports",
                    &format!("      config: ./tokens/viewports.{extension}\n"),
                    "      formats: [css, manifest]\n"
                )
            ),
        );
        for command in ["build", "validate"] {
            let result = fixture.run(&[command, "viewports", "--quiet"]);
            assert!(result.status.success(), "{extension} {command}: {result:?}");
        }
    }
}

#[test]
fn nested_static_colors_build_and_validate_without_a_viewport_contract() {
    let fixture = Fixture::new();
    fixture.write(
        "tokens/colors.json",
        r##"{"colors":{"neutral":{"gray":{"100":{"$type":"color","$value":"#f5f5f5"}}}}}"##,
    );
    fixture.write(
        "gecco.config.yaml",
        &format!(
            "domains:\n{}",
            domain(
                "colors",
                "      config: ./tokens/colors.json\n",
                "      formats: [css, manifest]\n"
            )
        ),
    );
    for command in ["build", "validate"] {
        let result = fixture.run(&[command, "--quiet"]);
        assert!(result.status.success(), "{command}: {result:?}");
    }
}

#[test]
fn conversion_resolves_values_preserves_registry_shape_and_matches_written_bytes() {
    let fixture = Fixture::new();
    fixture.write("input.yaml", TOKENS);
    for (format, filename) in [("json", "result.JSON"), ("yaml", "result.YML")] {
        let preview = fixture.run(&["convert", "input.yaml", filename, "--stdout", "--quiet"]);
        assert!(preview.status.success(), "{preview:?}");
        assert!(!fixture.0.join(filename).exists());
        let tokens: TokenRegistry = if format == "json" {
            let shape: serde_json::Value = serde_json::from_slice(&preview.stdout).unwrap();
            assert!(shape.get("tokens").is_some() && shape.get("metadata").is_some());
            serde_json::from_slice(&preview.stdout).unwrap()
        } else {
            serde_yaml::from_slice(&preview.stdout).unwrap()
        };
        assert_eq!(tokens.tokens.len(), 2);
        for token in tokens.tokens {
            assert!(
                matches!(token.value, TokenValue::Number(value) if value == 2.0),
                "{token:?}"
            );
        }
        let write = fixture.run(&["convert", "input.yaml", filename, "--quiet"]);
        assert!(write.status.success(), "{write:?}");
        assert!(write.stdout.is_empty() && write.stderr.is_empty());
        assert_eq!(
            preview.stdout,
            [fs::read(fixture.0.join(filename)).unwrap(), b"\n".to_vec()].concat()
        );
    }
    assert_eq!(
        fs::read_to_string(fixture.0.join("input.yaml")).unwrap(),
        TOKENS
    );
}

#[test]
fn conversion_failure_precedence_and_no_parent_creation_are_preserved() {
    let fixture = Fixture::new();
    fixture.write("input.yaml", "bad: {$type: number, $value: '{missing}'}");
    fixture.write("result.txt", "keep");
    let invalid = fixture.run(&["convert", "input.yaml", "result.txt", "--quiet"]);
    assert!(!invalid.status.success());
    assert!(
        String::from_utf8_lossy(&invalid.stderr).contains("Failed to resolve references"),
        "{invalid:?}"
    );
    assert_eq!(
        fs::read_to_string(fixture.0.join("result.txt")).unwrap(),
        "keep"
    );
    fixture.write("input.yaml", TOKENS);
    let extension = fixture.run(&["convert", "input.yaml", "result.txt", "--quiet"]);
    assert!(!extension.status.success());
    assert!(
        String::from_utf8_lossy(&extension.stderr).contains("Unsupported file extension: txt"),
        "{extension:?}"
    );
    let missing_parent = fixture.run(&["convert", "input.yaml", "missing/result.json", "--quiet"]);
    assert!(!missing_parent.status.success());
    assert!(
        String::from_utf8_lossy(&missing_parent.stderr).contains("Failed to write output file"),
        "{missing_parent:?}"
    );
    assert!(!fixture.0.join("missing").exists());
    let overridden = fixture.run(&[
        "convert",
        "input.yaml",
        "result.txt",
        "--format",
        "yaml",
        "--stdout",
    ]);
    assert!(overridden.status.success(), "{overridden:?}");
    assert_eq!(
        fs::read_to_string(fixture.0.join("result.txt")).unwrap(),
        "keep"
    );
}

#[test]
fn standalone_generation_retains_demo_shapes_and_requires_an_existing_parent() {
    let fixture = Fixture::new();
    for format in ["json", "yaml"] {
        let preview = fixture.run(&[
            "generate",
            "typography",
            "--format",
            format,
            "--stdout",
            "--quiet",
        ]);
        assert!(preview.status.success(), "{preview:?}");
        let value: serde_json::Value = if format == "json" {
            serde_json::from_slice(&preview.stdout).unwrap()
        } else {
            serde_yaml::from_slice(&preview.stdout).unwrap()
        };
        assert_eq!(
            value.as_object().unwrap().len(),
            4,
            "four-step demo, not the build's eight-step minimum"
        );
        assert_eq!(
            value["body"]["body"]["md"]["font-size"]["$value"],
            serde_json::json!({"value": 1.067, "unit": "rem"})
        );
        assert_eq!(value["body"]["body"]["sm"]["line-height"]["$value"], 1.6);
        if format == "json" {
            assert!(!fixture.0.join("tokens").exists());
            let missing_parent =
                fixture.run(&["generate", "typography", "--format", format, "--quiet"]);
            assert!(!missing_parent.status.success());
            assert!(String::from_utf8_lossy(&missing_parent.stderr)
                .contains("Failed to write token file"));
            assert!(!fixture.0.join("tokens").exists());
            fixture.write("tokens/.keep", "");
        }
        let write = fixture.run(&["generate", "typography", "--format", format, "--quiet"]);
        assert!(write.status.success(), "{write:?}");
        assert!(write.stdout.is_empty());
        assert_eq!(
            preview.stdout,
            [
                fs::read(fixture.0.join(format!("tokens/typography.tokens.{format}"))).unwrap(),
                b"\n".to_vec()
            ]
            .concat()
        );
    }
    let unsupported = fixture.run(&["generate", "colors", "--quiet"]);
    assert!(!unsupported.status.success());
    assert!(
        String::from_utf8_lossy(&unsupported.stderr).contains("Domain not yet supported: colors")
    );
}

#[test]
fn validation_aggregates_failures_and_resolver_preflight_precedes_breakpoint_reads() {
    let fixture = Fixture::new();
    fixture.write("valid.yaml", TOKENS);
    fixture.write("bad.yaml", "bad: {$type: number, $value: '{missing}'}");
    fixture.write(
        "gecco.config.yaml",
        &format!(
            "domains:\n{}{}",
            domain(
                "zeta",
                "      config: ./valid.yaml\n",
                "      formats: [css]\n"
            ),
            domain(
                "alpha",
                "      config: ./bad.yaml\n",
                "      formats: [css]\n"
            )
        ),
    );
    let output = fixture.run(&["validate"]);
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("zeta is valid"),
        "{output:?}"
    );
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(
        errors.contains("alpha validation failed: Failed to resolve token references"),
        "{errors}"
    );
    assert!(errors.contains("One or more domains failed validation"));
    let quiet = fixture.run(&["validate", "--quiet"]);
    assert!(!quiet.status.success() && quiet.stdout.is_empty());
    assert!(String::from_utf8_lossy(&quiet.stderr).contains("alpha validation failed"));
    fixture.write(
        "gecco.config.yaml",
        &format!(
            "domains:\n{}",
            domain(
                "alpha",
                "      resolver: ./missing.resolver.json\n",
                "      formats: [css]\n"
            )
        ),
    );
    let resolver = fixture.run(&["validate", "--quiet"]);
    let errors = String::from_utf8_lossy(&resolver.stderr);
    assert!(
        errors.contains("Resolver document not found for 'alpha'"),
        "{errors}"
    );
    assert!(!errors.contains("Failed to resolve breakpoint"), "{errors}");
}

#[test]
fn validation_keeps_optional_generated_sources_and_typography_root_guard() {
    let fixture = Fixture::new();
    fixture.write(
        "gecco.config.yaml",
        r#"
domains:
  typography:
    generate:
      strategy: scale
      scale: major-third
      base: {value: 1, unit: rem}
      steps: {a: 0, b: 1, c: 2, d: 3, e: 4, f: 5, g: 6, h: 7}
    source:
      type: file
      config: ./not-generated.yaml
    output:
      directory: ./out
      filename: tokens
      formats: [css]
"#,
    );
    let optional = fixture.run(&["validate", "--quiet"]);
    assert!(optional.status.success(), "{optional:?}");
    assert!(!fixture.0.join("not-generated.yaml").exists() && !fixture.0.join("out").exists());
    fixture.write(
        "not-generated.yaml",
        "$type: typography\nfont:\n  body: {$type: dimension, $value: 1rem}",
    );
    let invalid = fixture.run(&["validate", "--quiet"]);
    assert!(!invalid.status.success());
    assert!(
        String::from_utf8_lossy(&invalid.stderr).contains("Invalid root '$type: typography'"),
        "{invalid:?}"
    );
}

#[test]
fn clean_preserves_sidecars_for_path_overrides_and_partial_failure_order() {
    let fixture = Fixture::new();
    let configuration = format!(
        "domains:\n{}{}",
        domain(
            "zeta",
            "      config: ./unused.yaml\n",
            "      formats: [unsupported]\n"
        ),
        domain(
            "alpha",
            "      config: ./unused.yaml\n",
            "      formats: [css, manifest]\n      paths:\n        css: ./custom.css\n"
        )
    );
    fixture.write("gecco.config.yaml", &configuration);
    fixture.write("custom.css", "css");
    fixture.write("out/alpha/manifest/tokens.manifest.json", "{}");
    fixture.write("out/alpha/manifest/manifest.schema.json", "schema");
    fixture.write("out/zeta/unrelated", "whole configured directory");
    let explicit = fixture.run(&["clean", "alpha", "--quiet"]);
    assert!(explicit.status.success(), "{explicit:?}");
    assert!(explicit.stdout.is_empty() && explicit.stderr.is_empty());
    assert!(!fixture.0.join("custom.css").exists());
    assert!(!fixture
        .0
        .join("out/alpha/manifest/tokens.manifest.json")
        .exists());
    assert!(fixture
        .0
        .join("out/alpha/manifest/manifest.schema.json")
        .exists());
    fixture.write("custom.css", "css");
    fixture.write(
        "gecco.config.yaml",
        &configuration.replace("[css, manifest]", "[css, unsupported]"),
    );
    let partial = fixture.run(&["clean"]);
    assert!(!partial.status.success(), "{partial:?}");
    assert!(!fixture.0.join("custom.css").exists());
    assert!(
        fixture.0.join("out/zeta/unrelated").exists(),
        "later domain must not be cleaned"
    );
    assert!(!String::from_utf8_lossy(&partial.stdout).contains("Clean complete"));
    let directory = fixture.run(&["clean", "zeta"]);
    assert!(directory.status.success(), "{directory:?}");
    assert!(
        !fixture.0.join("out/zeta").exists(),
        "directory mode does not validate formats"
    );
    let absent = fixture.run(&["clean", "zeta"]);
    assert!(absent.status.success());
    assert!(String::from_utf8_lossy(&absent.stdout).contains("nothing to clean"));
}

#[test]
fn component_compiler_consumes_catalog_emitted_by_token_build() {
    let fixture = Fixture::new();
    fixture.write(
        "tokens/colors.json",
        r##"{"colors":{"primary":{"$type":"color","$value":"#007bff"}}}"##,
    );
    fixture.write(
        "gecco.config.yaml",
        r#"
domains:
  colors:
    source:
      type: file
      config: ./tokens/colors.json
    output:
      directory: ./out/colors
      filename: colors
      formats: [catalog]
"#,
    );
    fixture.write(
        "component.json",
        r##"{
  "$schema": "gecco/component-spec/1",
  "components": [{
    "id": "sample",
    "name": "Sample",
    "version": "1.0.0",
    "styling": {
      "scope": "sample",
      "base": { "color": { "$token": "colors.primary" } }
    }
  }]
}"##,
    );

    let build = fixture.run(&["build", "--format", "catalog", "--quiet"]);
    assert!(build.status.success(), "{build:?}");
    let component = fixture.run(&[
        "component",
        "component.json",
        "--token-catalog",
        "out/colors/catalog",
        "--target",
        "native-html",
        "--output",
        "generated",
        "--quiet",
    ]);
    assert!(component.status.success(), "{component:?}");

    let css = fs::read_to_string(fixture.0.join("generated/sample.css")).unwrap();
    assert!(css.contains("color: #007bff;"), "{css}");
    assert!(fixture.0.join("generated/sample.html").is_file());
}

#[test]
fn component_authoring_fixture_builds_a_catalog_and_styles_the_reference_button() {
    let fixture = Fixture::new();
    fixture.write(
        "button.tokens.json",
        include_str!(
            "../../../engines/design-token-engine/examples/component-tokens/button.tokens.json"
        ),
    );
    fixture.write(
        "gecco.config.yaml",
        include_str!(
            "../../../engines/design-token-engine/examples/component-tokens/gecco.config.yaml"
        ),
    );
    fixture.write(
        "button.json",
        include_str!("../../../engines/ui-component-generator/examples/button/button.json"),
    );

    let build = fixture.run(&["build", "components", "--format", "catalog", "--quiet"]);
    assert!(build.status.success(), "{build:?}");
    let path = "build/catalog/components.token-catalog.json";
    let catalog: serde_json::Value =
        serde_json::from_slice(&fs::read(fixture.0.join(path)).unwrap()).unwrap();
    assert_eq!(catalog["schema"], "gecco/token-catalog/1");
    assert_eq!(catalog["version"], 1);
    assert_eq!(catalog["domain"], "components");
    assert_eq!(catalog["viewports"], serde_json::json!([]));
    for (name, ty, value) in [
        ("colors.button.primary.bg", "color", "#0069d9"),
        ("colors.input.focus-border", "color", "#0069d9"),
        (
            "typography.fontFamily.sans",
            "font-family",
            "Inter, sans-serif",
        ),
        ("typography.input.font-weight", "font-weight", "400"),
        ("typography.input.line-height", "number", "1.50"),
        ("spacing.button-md.padding-y", "dimension", "0.5rem"),
        ("spacing.input.padding-y", "dimension", "0.5rem"),
        ("dimensions.button.border-width", "dimension", "1px"),
        ("dimensions.input.min-height", "dimension", "2.5rem"),
        ("radius.button.md", "dimension", "0.375rem"),
        ("radius.input", "dimension", "0.375rem"),
        ("motion.button", "transition", "120ms ease-out"),
    ] {
        assert_eq!(
            catalog["tokens"][name],
            serde_json::json!({"tokenType": ty, "values": {"static": value}}),
            "{name}"
        );
    }

    let component = fixture.run(&[
        "component",
        "button.json",
        "--token-catalog",
        path,
        "--target",
        "react",
        "--output",
        "generated",
        "--quiet",
    ]);
    assert!(component.status.success(), "{component:?}");
    let tsx = fs::read_to_string(fixture.0.join("generated/button.tsx")).unwrap();
    assert!(tsx.contains(r#"data-gecco="button""#), "{tsx}");
    let css = fs::read_to_string(fixture.0.join("generated/button.css")).unwrap();
    for (selector, declarations) in [
        (
            r#"[data-gecco="button"]"#,
            &["border-width: 1px;", "font-family: Inter, sans-serif;"][..],
        ),
        (
            r#":where([data-variant="primary"])"#,
            &["background-color: #0069d9;"][..],
        ),
        (
            r#":where([data-size="md"])"#,
            &[
                "padding-block: 0.5rem;",
                "border-radius: 0.375rem;",
                "font-size: 0.875rem;",
            ][..],
        ),
    ] {
        let (_, after_selector) = css.split_once(selector).expect(selector);
        let (rule, _) = after_selector.split_once('}').unwrap();
        for declaration in declarations {
            assert!(
                rule.contains(declaration),
                "{selector} missing {declaration}: {rule}"
            );
        }
    }
}
