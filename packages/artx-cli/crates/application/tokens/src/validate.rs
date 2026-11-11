//! Project validation: aggregate domain failures without materializing selected sources.

use crate::build::{load_contract, select_domain_names, BuildProject};
use crate::ports::{ValidationCheck, ValidationSource};
use crate::report::BuildEvent;
use crate::{viewport, TokenLoader};
use anyhow::{bail, Context, Result};
use std::collections::{BTreeMap, HashMap};

pub struct ValidationDomain {
    pub generation: Option<Box<dyn ValidationCheck>>,
    pub source: Box<dyn ValidationSource>,
    pub breakpoints: Option<Box<dyn TokenLoader>>,
    pub scales: Option<Box<dyn ValidationCheck>>,
    pub source_description: Option<String>,
}

pub struct ValidationProject<'a> {
    pub build: BuildProject<'a>,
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
    project: &ValidationProject<'_>,
    filter: Option<&str>,
    report: &mut dyn FnMut(ValidationEvent<'_>),
) -> Result<()> {
    let names = select_domain_names(project.domains.keys(), filter)?;
    if names.is_empty() {
        bail!("No domains configured in artx.config.yaml");
    }
    let contract = load_contract(&project.build, &mut |event: BuildEvent<'_>| {
        report(ValidationEvent::Build(event));
    });
    let mut valid = true;
    for name in names {
        let domain = &project.domains[name];
        match validate_domain(
            project,
            name,
            domain,
            contract.as_ref().map(|contract| &contract.map),
            report,
        ) {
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

fn validate_domain(
    project: &ValidationProject<'_>,
    name: &str,
    domain: &ValidationDomain,
    contract: Option<&HashMap<String, String>>,
    report: &mut dyn FnMut(ValidationEvent<'_>),
) -> Result<()> {
    if let Some(check) = &domain.generation {
        check.check()?;
    }
    domain.source.preflight()?;
    let mut order = Vec::new();
    if domain.source.needs_viewport_order() {
        let build_domain = project
            .build
            .domains
            .get(name)
            .with_context(|| format!("Missing build plan for validation domain '{name}'"))?;
        let settings = &project.build.settings;
        let breakpoints = viewport::load_breakpoints(
            settings,
            build_domain,
            contract,
            &mut |event: BuildEvent<'_>| report(ValidationEvent::Build(event)),
        )?;
        order = if settings.viewports.is_empty() {
            viewport::project_viewport_order(&breakpoints)
        } else {
            settings.viewports.labels()
        };
    }
    if let Some(mut tokens) = domain.source.load(&order)? {
        tokens
            .resolve_aliases()
            .context("Failed to resolve token references")?;
        tokens
            .evaluate_expressions()
            .context("Failed to evaluate token expressions")?;
    }
    if let Some(source) = &domain.breakpoints {
        let mut tokens = source.load(&[])?;
        tokens
            .resolve_aliases()
            .context("Failed to resolve breakpoint references")?;
        tokens
            .evaluate_expressions()
            .context("Failed to evaluate breakpoint expressions")?;
    }
    if let Some(check) = &domain.scales {
        check.check()?;
    }
    Ok(())
}
