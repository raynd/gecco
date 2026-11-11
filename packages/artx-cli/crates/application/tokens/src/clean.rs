//! Cleanup selection and sequencing, independent of filesystem implementation.

use crate::build::select_domain_names;
use crate::output::{OutputFormat, OutputPlan};
use crate::ports::{ArtifactRemover, RemovalKind, RendererRegistry};
use anyhow::{bail, Result};
use std::collections::BTreeMap;
use std::path::Path;

pub enum CleanEvent<'a> {
    Started(usize),
    Cleaned {
        domain: &'a str,
        directory: Option<&'a Path>,
    },
    Skipped(&'a str),
}

pub fn clean_project(
    domains: &BTreeMap<String, OutputPlan>,
    filter: Option<&str>,
    renderers: &dyn RendererRegistry,
    remover: &dyn ArtifactRemover,
    report: &mut dyn FnMut(CleanEvent<'_>),
) -> Result<()> {
    let names = select_domain_names(domains.keys(), filter)?;
    if names.is_empty() {
        bail!("No domains configured in artx.config.yaml");
    }
    report(CleanEvent::Started(names.len()));
    for name in names {
        let output = &domains[name];
        if output.paths.is_empty() {
            match remover.remove(&output.directory, RemovalKind::Directory)? {
                Some(path) => report(CleanEvent::Cleaned {
                    domain: name,
                    directory: Some(&path),
                }),
                None => report(CleanEvent::Skipped(name)),
            }
            continue;
        }
        let mut cleaned = false;
        for format in &output.formats {
            let format = OutputFormat::from_str(format)?;
            let renderer = renderers.renderer(format.as_str()).ok_or_else(|| {
                anyhow::anyhow!("No renderer registered for format '{}'", format.as_str())
            })?;
            let path = output.output_path_for(
                format.as_str(),
                renderer.output_subdir(),
                renderer.extension(),
            );
            cleaned |= remover.remove(&path, RemovalKind::File)?.is_some();
        }
        if cleaned {
            report(CleanEvent::Cleaned {
                domain: name,
                directory: None,
            });
        } else {
            report(CleanEvent::Skipped(name));
        }
    }
    Ok(())
}
