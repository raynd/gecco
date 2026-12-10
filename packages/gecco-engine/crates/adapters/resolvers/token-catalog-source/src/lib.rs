//! File adapter for the token compiler's versioned catalog artifact.

use anyhow::{bail, Context, Result};
use application_components::TokenCatalogSource;
use std::fs;
use std::path::{Path, PathBuf};
use token_catalog::{CatalogToken, TokenCatalog};

#[derive(Default)]
pub struct JsonTokenCatalogSource;

impl TokenCatalogSource for JsonTokenCatalogSource {
    fn load(&self, path: &Path) -> Result<TokenCatalog> {
        if path.is_file() {
            let content = fs::read_to_string(path)
                .with_context(|| format!("failed to read token catalog {}", path.display()))?;
            return serde_json::from_str(&content)
                .with_context(|| format!("invalid token catalog JSON in {}", path.display()));
        }

        if !path.is_dir() {
            bail!("token catalog path does not exist: {}", path.display());
        }
        let mut paths = Vec::new();
        collect_catalogs(path, &mut paths)?;
        paths.sort();
        if paths.is_empty() {
            bail!(
                "no *.token-catalog.json files found under {}",
                path.display()
            );
        }

        let mut combined = TokenCatalog::empty();
        combined.domain = "project".to_string();
        for catalog_path in paths {
            let content = fs::read_to_string(&catalog_path).with_context(|| {
                format!("failed to read token catalog {}", catalog_path.display())
            })?;
            let catalog: TokenCatalog = serde_json::from_str(&content).with_context(|| {
                format!("invalid token catalog JSON in {}", catalog_path.display())
            })?;
            catalog.validate().map_err(|error| {
                anyhow::anyhow!("invalid token catalog {}: {error}", catalog_path.display())
            })?;
            if combined.viewports.is_empty() {
                combined.viewports.clone_from(&catalog.viewports);
            } else if !catalog.viewports.is_empty() && combined.viewports != catalog.viewports {
                bail!(
                    "token catalogs use different viewport contracts: {}",
                    catalog_path.display()
                );
            }
            merge_tokens(&mut combined.tokens, catalog.tokens, &catalog_path)?;
        }
        Ok(combined)
    }
}

fn collect_catalogs(directory: &Path, paths: &mut Vec<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(directory).with_context(|| {
        format!(
            "failed to read token catalog directory {}",
            directory.display()
        )
    })? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_catalogs(&path, paths)?;
        } else if path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.ends_with(".token-catalog.json"))
        {
            paths.push(path);
        }
    }
    Ok(())
}

fn merge_tokens(
    target: &mut std::collections::BTreeMap<String, CatalogToken>,
    incoming: std::collections::BTreeMap<String, CatalogToken>,
    source: &Path,
) -> Result<()> {
    for (path, token) in incoming {
        match target.get_mut(&path) {
            Some(existing) if existing.token_type != token.token_type => {
                bail!(
                    "token {path:?} has conflicting types in {}",
                    source.display()
                );
            }
            Some(existing) => {
                for (scope, value) in token.values {
                    if existing
                        .values
                        .get(&scope)
                        .is_some_and(|current| current != &value)
                    {
                        bail!(
                            "token {path:?} has conflicting values for scope {scope:?} in {}",
                            source.display()
                        );
                    }
                    existing.values.insert(scope, value);
                }
            }
            None => {
                target.insert(path, token);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};
    use token_catalog::{CatalogToken, SCHEMA, STATIC_SCOPE, VERSION};

    fn temp_dir() -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "gecco-token-catalog-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn loads_and_merges_domain_catalogs_without_token_engine_types() {
        let root = temp_dir();
        let colors = root.join("colors/catalog/colors.token-catalog.json");
        let spacing = root.join("spacing/catalog/spacing.token-catalog.json");
        fs::create_dir_all(colors.parent().unwrap()).unwrap();
        fs::create_dir_all(spacing.parent().unwrap()).unwrap();
        for (path, domain, token_path, value) in [
            (&colors, "colors", "colors.action.primary", "#007bff"),
            (&spacing, "spacing", "spacing.inline.small", "4px"),
        ] {
            let mut tokens = std::collections::BTreeMap::new();
            tokens.insert(
                token_path.to_string(),
                CatalogToken {
                    token_type: if domain == "colors" {
                        "color".to_string()
                    } else {
                        "dimension".to_string()
                    },
                    values: [(STATIC_SCOPE.to_string(), value.to_string())]
                        .into_iter()
                        .collect(),
                },
            );
            let catalog = TokenCatalog {
                schema: SCHEMA.to_string(),
                version: VERSION,
                domain: domain.to_string(),
                viewports: vec![],
                tokens,
            };
            fs::write(path, serde_json::to_string(&catalog).unwrap()).unwrap();
        }

        let catalog = JsonTokenCatalogSource.load(&root).unwrap();
        assert_eq!(catalog.tokens.len(), 2);
        assert_eq!(
            catalog.tokens["spacing.inline.small"].values[STATIC_SCOPE],
            "4px"
        );
        fs::remove_dir_all(root).unwrap();
    }
}
