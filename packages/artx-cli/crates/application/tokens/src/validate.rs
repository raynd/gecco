//! Project validation: aggregate domain failures without materializing selected sources.

use crate::build::select_domain_names;
use crate::ports::{ValidationCheck, ValidationSource};
use crate::report::BuildEvent;
use anyhow::{bail, Context, Result};
use artx_domain_tokens::viewports::ViewportContract;
use std::collections::BTreeMap;

pub struct ValidationDomain {
    pub generation: Option<Box<dyn ValidationCheck>>,
    pub source: Box<dyn ValidationSource>,
    pub scales: Option<Box<dyn ValidationCheck>>,
    pub source_description: Option<String>,
}

pub struct ValidationProject {
    pub domains: BTreeMap<String, ValidationDomain>,
}

pub enum ValidationEvent<'a> {
    Build(BuildEvent<'a>),
    Validated {
        domain: &'a str,
        source_description: Option<&'a str>,
    },
    Failed {
        domain: &'a str,
        error: &'a anyhow::Error,
    },
}

pub fn validate_project(
    project: &ValidationProject,
    filter: Option<&str>,
    report: &mut dyn FnMut(ValidationEvent<'_>),
) -> Result<()> {
    let names = select_domain_names(project.domains.keys(), filter)?;
    if names.is_empty() {
        bail!("No domains configured in artx.config.yaml");
    }
    let contract = if let Some(domain) = project.domains.get("viewports") {
        if let Some(check) = &domain.generation {
            check.check()?;
        }
        domain
            .source
            .preflight()
            .context("Failed to preflight domains.viewports")?;
        let mut tokens = domain
            .source
            .load(&[])
            .context("Failed to load domains.viewports")?
            .context("domains.viewports requires existing viewport tokens")?;
        tokens
            .resolve_aliases()
            .context("Failed to resolve viewport aliases")?;
        tokens
            .evaluate_expressions()
            .context("Failed to evaluate viewport expressions")?;
        ViewportContract::from_registry(&tokens).context("Invalid domains.viewports contract")?
    } else {
        ViewportContract::default()
    };
    let mut valid = true;
    for name in names {
        let domain = &project.domains[name];
        let result = if name == "viewports" {
            Ok(())
        } else {
            validate_domain(domain, &contract)
        };
        match result {
            Ok(()) => report(ValidationEvent::Validated {
                domain: name,
                source_description: domain.source_description.as_deref(),
            }),
            Err(error) => {
                report(ValidationEvent::Failed {
                    domain: name,
                    error: &error,
                });
                valid = false;
            }
        }
    }
    if !valid {
        bail!("One or more domains failed validation");
    }
    Ok(())
}

fn validate_domain(domain: &ValidationDomain, contract: &ViewportContract) -> Result<()> {
    if let Some(check) = &domain.generation {
        check.check()?;
    }
    domain.source.preflight()?;
    if let Some(mut tokens) = domain.source.load(contract.names())? {
        contract.validate_tokens(&tokens)?;
        tokens
            .resolve_aliases()
            .context("Failed to resolve token references")?;
        tokens
            .evaluate_expressions()
            .context("Failed to evaluate token expressions")?;
    }
    if let Some(check) = &domain.scales {
        check.check()?;
    }
    Ok(())
}
