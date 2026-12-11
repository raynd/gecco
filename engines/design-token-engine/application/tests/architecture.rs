//! Check declared production dependencies, including optional and target edges.

use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Layer {
    Domain,
    Application,
    Port,
    Adapter,
    Composition,
    Cli,
    Contract,
}

fn layer(name: &str, manifest: &Path, root: &Path) -> Layer {
    let (directory, layer) = match name {
        "gecco-cli" => ("apps/gecco-cli".into(), Layer::Cli),
        "adapter-sink-fs" => ("infrastructure/filesystem-artifacts".into(), Layer::Adapter),
        "port-artifacts" => ("contracts/artifact-ports".into(), Layer::Port),
        "token-catalog" => ("contracts/token-catalog".into(), Layer::Contract),
        _ => {
            let engine = if matches!(
                name,
                "domain-components" | "application-components" | "composition-components"
            ) || is_component_adapter(name)
            {
                "engines/ui-component-generator"
            } else {
                "engines/design-token-engine"
            };
            let (path, layer) = match name {
                "composition-components" | "composition-tokens" => {
                    ("composition".into(), Layer::Composition)
                }
                "domain-components" | "domain-tokens" => ("domain".into(), Layer::Domain),
                "application-components" | "application-tokens" => {
                    ("application".into(), Layer::Application)
                }
                "port-token-parser" => ("ports/outbound/token-parser".into(), Layer::Port),
                "port-outbound" => ("ports/outbound/token-output".into(), Layer::Port),
                _ => (
                    format!(
                        "adapters/outbound/{}",
                        name.strip_prefix("adapter-").expect("unclassified crate")
                    ),
                    Layer::Adapter,
                ),
            };
            (format!("{engine}/{path}"), layer)
        }
    };
    assert_eq!(
        manifest,
        root.join(directory).join("Cargo.toml"),
        "{name} must live with its architectural owner"
    );
    layer
}

fn permitted(
    from_name: &str,
    from: Layer,
    to_name: &str,
    to: Option<Layer>,
    kind: Option<&str>,
) -> bool {
    if kind == Some("dev") {
        return true;
    }
    if let Some(to) = to {
        match from {
            Layer::Domain => false,
            Layer::Application => match from_name {
                "application-tokens" => matches!(
                    (to, to_name),
                    (Layer::Domain, "domain-tokens")
                        | (Layer::Port, "port-outbound" | "port-artifacts")
                ),
                "application-components" => matches!(
                    (to, to_name),
                    (Layer::Domain, "domain-components")
                        | (Layer::Port, "port-artifacts")
                        | (Layer::Contract, "token-catalog")
                ),
                _ => false,
            },
            Layer::Port => matches!(
                (from_name, to, to_name),
                (
                    "port-token-parser" | "port-outbound",
                    Layer::Domain,
                    "domain-tokens"
                ) | ("port-outbound", Layer::Port, "port-artifacts")
            ),
            Layer::Contract => false,
            Layer::Adapter => adapter_dependency_permitted(from_name, to_name, to),
            Layer::Composition => match from_name {
                "composition-components" => {
                    is_component_adapter(to_name) || to_name == "application-components"
                }
                "composition-tokens" => {
                    matches!(
                        to_name,
                        "domain-tokens" | "port-token-parser" | "port-outbound"
                    ) || (to == Layer::Adapter
                        && !is_component_adapter(to_name)
                        && to_name != "adapter-sink-fs")
                }
                _ => false,
            },
            Layer::Cli => true,
        }
    } else {
        matches!(from, Layer::Adapter | Layer::Cli)
            || (from == Layer::Contract && to_name == "serde")
            // The component domain derives its published JSON Schema from
            // the canonical model; schemars is metadata generation, not I/O.
            || (from == Layer::Domain
                && from_name == "domain-components"
                && to_name == "schemars")
            || matches!(
                to_name,
                "anyhow" | "serde" | "serde_json" | "nom" | "thiserror"
            )
    }
}

fn is_component_adapter(name: &str) -> bool {
    name == "adapter-components-json"
        || name == "adapter-token-catalog-source"
        || name == "adapter-render-component-css"
        || name.starts_with("adapter-render-react")
        || name.starts_with("adapter-render-hbs")
        || name.starts_with("adapter-render-native-html")
}

fn adapter_dependency_permitted(from_name: &str, to_name: &str, to: Layer) -> bool {
    match (from_name, to, to_name) {
        ("adapter-components-json", Layer::Domain, "domain-components")
        | ("adapter-components-json", Layer::Application, "application-components")
        | ("adapter-token-catalog-source", Layer::Application, "application-components")
        | ("adapter-token-catalog-source", Layer::Contract, "token-catalog")
        | ("adapter-render-component-css", Layer::Domain, "domain-components")
        | (
            "adapter-render-react" | "adapter-render-hbs" | "adapter-render-native-html",
            Layer::Domain,
            "domain-components",
        )
        | (
            "adapter-render-react" | "adapter-render-hbs" | "adapter-render-native-html",
            Layer::Application,
            "application-components",
        )
        | (
            "adapter-render-react" | "adapter-render-hbs" | "adapter-render-native-html",
            Layer::Adapter,
            "adapter-render-component-css",
        ) => true,
        _ if is_component_adapter(from_name) => false,
        _ => token_adapter_dependency_permitted(from_name, to_name, to),
    }
}

fn token_adapter_dependency_permitted(from_name: &str, to_name: &str, to: Layer) -> bool {
    match (from_name, to, to_name) {
        (
            "adapter-tokens-file"
            | "adapter-tokens-figma"
            | "adapter-tokens-preset"
            | "adapter-tokens-scale"
            | "adapter-render-colors"
            | "adapter-render-css"
            | "adapter-render-dtcg"
            | "adapter-render-js"
            | "adapter-render-json"
            | "adapter-render-layout-stage"
            | "adapter-render-manifest"
            | "adapter-render-scss"
            | "adapter-render-spacing"
            | "adapter-render-storybook"
            | "adapter-render-token-catalog"
            | "adapter-render-typography",
            Layer::Domain,
            "domain-tokens",
        )
        | (
            "adapter-tokens-file" | "adapter-tokens-figma" | "adapter-tokens-scale",
            Layer::Application,
            "application-tokens",
        )
        | (
            "adapter-tokens-file"
            | "adapter-tokens-figma"
            | "adapter-tokens-scale"
            | "adapter-tokens-preset",
            Layer::Port,
            "port-token-parser",
        )
        | (
            "adapter-tokens-file"
            | "adapter-tokens-scale"
            | "adapter-render-css"
            | "adapter-render-scss"
            | "adapter-render-js"
            | "adapter-render-json"
            | "adapter-render-manifest"
            | "adapter-render-storybook"
            | "adapter-render-dtcg"
            | "adapter-render-token-catalog"
            | "adapter-render-colors"
            | "adapter-render-typography"
            | "adapter-render-spacing"
            | "adapter-render-layout-stage",
            Layer::Port,
            "port-outbound",
        )
        | ("adapter-sink-fs", Layer::Port, "port-artifacts")
        | ("adapter-render-token-catalog", Layer::Contract, "token-catalog") => true,
        (
            "adapter-render-colors"
            | "adapter-render-typography"
            | "adapter-render-spacing"
            | "adapter-render-layout-stage",
            Layer::Adapter,
            "adapter-render-css" | "adapter-render-scss" | "adapter-render-js",
        ) => true,
        _ => false,
    }
}

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .unwrap()
        .to_path_buf()
}

#[test]
fn production_cargo_dependencies_point_inward() {
    let root = workspace();
    let output = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--offline",
            "--locked",
            "--format-version",
            "1",
            "--no-deps",
        ])
        .arg("--manifest-path")
        .arg(root.join("Cargo.toml"))
        .output()
        .expect("run cargo metadata");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: Value = serde_json::from_slice(&output.stdout).expect("Cargo metadata JSON");
    let packages = metadata["packages"].as_array().expect("workspace packages");
    let layers: HashMap<_, _> = packages
        .iter()
        .map(|package| {
            let name = package["name"].as_str().unwrap();
            let manifest = Path::new(package["manifest_path"].as_str().unwrap());
            (name, layer(name, manifest, &root))
        })
        .collect();
    let mut violations = Vec::new();
    for package in packages {
        let from = package["name"].as_str().unwrap();
        for dependency in package["dependencies"].as_array().unwrap() {
            let to = dependency["name"].as_str().unwrap();
            let kind = dependency["kind"].as_str();
            if !permitted(from, layers[from], to, layers.get(to).copied(), kind) {
                violations.push(format!(
                    "{from} -> {to} ({}, target: {})",
                    kind.unwrap_or("normal"),
                    dependency["target"]
                ));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "Architecture violations:\n{}",
        violations.join("\n")
    );
}

#[test]
fn policy_rejects_outward_edges_without_blocking_dev_contract_tests() {
    for kind in [None, Some("build")] {
        assert!(!permitted(
            "app",
            Layer::Application,
            "adapter",
            Some(Layer::Adapter),
            kind
        ));
        assert!(!permitted(
            "domain",
            Layer::Domain,
            "port",
            Some(Layer::Port),
            kind
        ));
        assert!(!permitted(
            "port",
            Layer::Port,
            "app",
            Some(Layer::Application),
            kind
        ));
        assert!(!permitted(
            "adapter",
            Layer::Adapter,
            "cli",
            Some(Layer::Cli),
            kind
        ));
        assert!(!permitted("app", Layer::Application, "reqwest", None, kind));
        assert!(!permitted(
            "application-components",
            Layer::Application,
            "domain-tokens",
            Some(Layer::Domain),
            kind
        ));
        assert!(!permitted(
            "application-components",
            Layer::Application,
            "application-tokens",
            Some(Layer::Application),
            kind
        ));
        assert!(!permitted(
            "application-tokens",
            Layer::Application,
            "application-components",
            Some(Layer::Application),
            kind
        ));
        assert!(!permitted(
            "application-tokens",
            Layer::Application,
            "domain-components",
            Some(Layer::Domain),
            kind
        ));
        assert!(!permitted(
            "adapter-token-catalog-source",
            Layer::Adapter,
            "domain-tokens",
            Some(Layer::Domain),
            kind
        ));
        assert!(!permitted(
            "adapter-tokens-file",
            Layer::Adapter,
            "application-components",
            Some(Layer::Application),
            kind
        ));
        assert!(!permitted(
            "adapter-tokens-file",
            Layer::Adapter,
            "adapter-render-css",
            Some(Layer::Adapter),
            kind
        ));
    }
    assert!(permitted(
        "adapter-render-colors",
        Layer::Adapter,
        "adapter-render-css",
        Some(Layer::Adapter),
        None
    ));
    assert!(permitted(
        "adapter-render-dtcg",
        Layer::Adapter,
        "adapter-tokens-file",
        Some(Layer::Adapter),
        Some("dev")
    ));
    assert!(permitted(
        "application-components",
        Layer::Application,
        "token-catalog",
        Some(Layer::Contract),
        None
    ));
    assert!(permitted(
        "adapter-token-catalog-source",
        Layer::Adapter,
        "application-components",
        Some(Layer::Application),
        None
    ));
    assert!(permitted(
        "domain-components",
        Layer::Domain,
        "schemars",
        None,
        None
    ));
    assert!(!permitted(
        "domain-tokens",
        Layer::Domain,
        "schemars",
        None,
        None
    ));
}

fn check_command_module(path: &Path) {
    if path.is_dir() {
        for entry in std::fs::read_dir(path).expect("read command directory") {
            check_command_module(&entry.unwrap().path());
        }
    } else if path.extension().is_some_and(|extension| extension == "rs") {
        let source = std::fs::read_to_string(path).unwrap();
        for forbidden in [
            "adapter_",
            "std::fs",
            "std::net",
            "std::env",
            "serde_json::",
            "serde_yaml::",
        ] {
            assert!(
                !source.contains(forbidden),
                "{} must delegate infrastructure to adapters, not reference {forbidden}",
                path.display(),
            );
        }
    }
}

#[test]
fn token_driving_adapters_have_no_concrete_infrastructure_references() {
    let root = workspace().join("apps/gecco-cli/src/adapters/inbound");
    for path in [
        "build.rs",
        "validate.rs",
        "generate.rs",
        "convert.rs",
        "clean.rs",
    ] {
        check_command_module(&root.join(path));
    }
    check_command_module(&root.join("component.rs"));
}

#[test]
fn component_application_is_independent_of_token_engine_and_infrastructure() {
    let app = workspace().join("engines/ui-component-generator/application/src");
    for path in std::fs::read_dir(app).expect("read component application") {
        let path = path.expect("component application entry").path();
        if path.extension().is_some_and(|extension| extension == "rs") {
            let source = std::fs::read_to_string(&path).unwrap();
            for forbidden in [
                "domain_tokens",
                "application_tokens",
                "adapter_",
                "std::fs",
                "std::net",
                "std::env",
            ] {
                assert!(
                    !source.contains(forbidden),
                    "{} must not reference {forbidden}",
                    path.display()
                );
            }
        }
    }
}
