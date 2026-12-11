//! Translate resolved CLI configuration into a configured application request.

use super::{compose_token_loader, TokenEngine};
use crate::config::{DomainConfig, SourceType};
use adapter_tokens_scale::preset::PresetTokenGenerator;
use application_tokens::build::{BuildDomain, BuildProject, BuildSettings};
use application_tokens::ports::{RendererRegistry, TokenGenerator};
use application_tokens::TokenLoader;
use domain_tokens::{TokenNaming, TokenRegistry};
use port_outbound::{DtcgWriter, TokenRenderer};
use port_token_parser::TokenSource;
use std::sync::Arc;

impl TokenEngine {
    fn build_project<'a>(
        &'a self,
        prefix: &str,
        domains: &'a std::collections::HashMap<String, DomainConfig>,
    ) -> BuildProject<'a> {
        BuildProject {
            settings: BuildSettings {
                prefix: prefix.to_owned(),
            },
            domains: domains
                .iter()
                .map(|(name, domain)| (name.clone(), self.build_domain(name, domain)))
                .collect(),
        }
    }

    fn build_domain<'a>(&'a self, name: &str, domain: &'a DomainConfig) -> BuildDomain<'a> {
        BuildDomain {
            source: Box::new(PlannedTokenLoader {
                parser: self.file_parser(),
                writer: self.dtcg_writer(),
                domain,
            }),
            generator: domain.generate.as_ref().map(|config| {
                Box::new(PresetTokenGenerator {
                    config: config.clone(),
                    output_path: domain.source.config.clone(),
                    sink: Arc::new(adapter_sink_fs::FileSystemSink),
                    include_metadata: name == "typography",
                }) as Box<dyn TokenGenerator>
            }),
            handler: self.handlers().get(name),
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
        }
    }
}

impl RendererRegistry for TokenEngine {
    fn renderer(&self, format: &str) -> Option<&dyn TokenRenderer> {
        self.renderers.get(format).map(Box::as_ref)
    }
}

// Defer source-configuration errors until ingestion, after generation and
// viewport-contract reads. Unselected domains must not fail the selected build.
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

impl TokenEngine {
    pub fn build(
        &self,
        prefix: &str,
        domains: &std::collections::HashMap<String, DomainConfig>,
        options: &crate::BuildOptions,
        reporter: &mut dyn crate::BuildReporter,
    ) -> anyhow::Result<usize> {
        application_tokens::build::build_project(
            &self.build_project(prefix, domains),
            options,
            self,
            &adapter_sink_fs::FileSystemSink,
            reporter,
        )
    }
}
