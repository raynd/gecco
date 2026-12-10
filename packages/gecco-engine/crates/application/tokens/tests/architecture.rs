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
    Cli,
    Contract,
}

fn layer(manifest: &Path, root: &Path) -> Layer {
    let relative = manifest
        .strip_prefix(root.join("crates"))
        .expect("workspace crate location");
    match relative
        .components()
        .next()
        .unwrap()
        .as_os_str()
        .to_str()
        .unwrap()
    {
        "domain" => Layer::Domain,
        "application" => Layer::Application,
        "ports" => Layer::Port,
        "contracts" => Layer::Contract,
        "adapters" => Layer::Adapter,
        "cli" => Layer::Cli,
        other => panic!("Unclassified architecture layer: {other}"),
    }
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
            Layer::Application if from_name == "application-components" => matches!(
                (to, to_name),
                (Layer::Domain, "domain-components")
                    | (Layer::Port, "port-artifacts")
                    | (Layer::Contract, "token-catalog")
            ),
            Layer::Application => matches!(
                to,
                Layer::Domain | Layer::Port | Layer::Application | Layer::Contract
            ),
            Layer::Port => matches!(to, Layer::Domain | Layer::Port),
            Layer::Contract => false,
            Layer::Adapter if is_component_adapter(from_name) => {
                matches!(
                    (to, to_name),
                    (Layer::Domain, "domain-components")
                        | (Layer::Application, "application-components")
                        | (Layer::Port, "port-artifacts")
                        | (Layer::Contract, "token-catalog")
                        | (Layer::Adapter, "adapter-render-component-css")
                )
            }
            Layer::Adapter => {
                matches!(
                    to,
                    Layer::Domain | Layer::Application | Layer::Port | Layer::Contract
                )
                    || (matches!(
                        from_name,
                        "adapter-render-colors"
                            | "adapter-render-typography"
                            | "adapter-render-spacing"
                            | "adapter-render-layout-stage"
                    ) && matches!(
                        to_name,
                        "adapter-render-css" | "adapter-render-scss" | "adapter-render-js"
                    ))
                    // Component targets share the target-independent companion
                    // CSS adapter (one implementation, every framework).
                    || (matches!(
                        from_name,
                        "adapter-render-react"
                            | "adapter-render-hbs"
                            | "adapter-render-native-html"
                    ) && matches!(to_name, "adapter-render-component-css"))
            }
            Layer::Cli => true,
        }
    } else {
        matches!(from, Layer::Adapter | Layer::Cli)
            || (from == Layer::Contract && to_name == "serde")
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
            (name, layer(manifest, &root))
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
            "adapter-token-catalog-source",
            Layer::Adapter,
            "domain-tokens",
            Some(Layer::Domain),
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
    let root = workspace().join("crates/cli/src/commands");
    for path in [
        "build",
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
    let app = workspace().join("crates/application/components/src");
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
