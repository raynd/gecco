//! Translate resolved CLI configuration into a configured application request.

use super::{compose_token_loader, Container};
use crate::config::{Config, DomainConfig, SourceType};
use artx_adapter_tokens_file::breakpoints::BreakpointFileLoader;
use artx_adapter_tokens_scale::preset::PresetTokenGenerator;
use artx_application_tokens::build::{BuildDomain, BuildProject, BuildSettings};
use artx_application_tokens::ports::{BreakpointLoader, RendererRegistry, TokenGenerator};
use artx_application_tokens::TokenLoader;
use artx_domain_tokens::{TokenNaming, TokenRegistry};
use artx_port_inbound::TokenSource;
use artx_port_outbound::{DtcgWriter, TokenRenderer};
use std::path::Path;
use std::sync::Arc;

impl Container {
    pub fn build_project<'a>(&'a self, config: &'a Config) -> BuildProject<'a> {
        BuildProject {
            settings: BuildSettings {
                prefix: config.settings.prefix.clone(),
                viewports: config.settings.viewports.clone(),
                viewport_aliases: config.settings.viewport_aliases.clone(),
                breakpoints: config
                    .settings
                    .breakpoints
                    .as_ref()
                    .map(|path| self.breakpoint_loader(path, true)),
            },
            domains: config
                .domains
                .iter()
                .map(|(name, domain)| (name.clone(), self.build_domain(name, domain)))
                .collect(),
        }
    }

    fn build_domain<'a>(&'a self, name: &str, domain: &'a DomainConfig) -> BuildDomain<'a> {
        BuildDomain {
            source: Box::new(PlannedTokenLoader {
                parser: self.get_tokens_file_source(),
                writer: self.dtcg_writer(),
                domain,
            }),
            generator: domain.generate.as_ref().map(|config| {
                Box::new(PresetTokenGenerator {
                    config: config.clone(),
                    output_path: domain.source.config.clone(),
                    sink: self.get_sink(),
                    include_metadata: name == "typography",
                }) as Box<dyn TokenGenerator>
            }),
            handler: self.handlers().get(name),
            breakpoints: domain
                .source
                .breakpoints
                .as_ref()
                .map(|path| self.breakpoint_loader(path, false)),
            generated_breakpoints: domain
                .generate
                .as_ref()
                .and_then(|config| config.breakpoints.clone()),
            naming: TokenNaming::new(
                domain.naming.static_pattern.as_deref(),
                domain.naming.working_pattern.as_deref(),
            ),
            subject: domain.subject.clone(),
            output: domain.output.clone(),
            source_description: domain
                .source
                .figma
                .as_ref()
                .map(|figma| format!("Figma file '{}'", figma.file_key)),
            contract_unavailable: if name == "breakpoints" {
                domain.source.figma.as_ref()
                    .filter(|figma| std::env::var(&figma.pat_env).is_err())
                    .map(|figma| format!(
                        "environment variable '{}' (the `breakpoints` domain's PAT) is not set — responsive domains fall back to file/generate sources or axis `min_width` literals",
                        figma.pat_env
                    ))
            } else {
                None
            },
        }
    }

    fn breakpoint_loader(&self, path: &Path, optional: bool) -> Box<dyn BreakpointLoader> {
        Box::new(BreakpointFileLoader {
            parser: self.get_tokens_file_source(),
            path: path.to_path_buf(),
            optional,
        })
    }
}

impl RendererRegistry for Container {
    fn renderer(&self, format: &str) -> Option<&dyn TokenRenderer> {
        self.renderer(format).map(|renderer| renderer.as_ref())
    }
}

// Defer source-configuration errors until ingestion, after generation and
// breakpoint reads. Unselected domains must not fail the selected build.
struct PlannedTokenLoader<'a> {
    parser: Arc<dyn TokenSource>,
    writer: &'a dyn DtcgWriter,
    domain: &'a DomainConfig,
}

impl TokenLoader for PlannedTokenLoader<'_> {
    fn load(&self, viewport_order: &[String]) -> anyhow::Result<TokenRegistry> {
        compose_token_loader(self.parser.clone(), self.writer, self.domain)?.load(viewport_order)
    }

    fn name(&self) -> &'static str {
        match self.domain.source.source_type {
            SourceType::File => "file",
            SourceType::Figma => "figma",
        }
    }
}
