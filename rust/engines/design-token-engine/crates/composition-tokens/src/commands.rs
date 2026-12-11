//! Composition for non-build token use cases.

use super::{figma_loader, TokenEngine};
use crate::config::{DomainConfig, SourceType};
use adapter_sink_fs::FileSystemSink;
use adapter_tokens_figma::validation::{FigmaValidationInput, FigmaValidationSource};
use adapter_tokens_file::document::{
    DocumentTokenLoader, NestedTokenSerializer, RegistrySerializer,
};
use adapter_tokens_file::validation::{FileValidationSource, RequiredFileCheck};
use adapter_tokens_file::FileTokenLoader;
use adapter_tokens_scale::demo::DemoTypographyLoader;
use application_tokens::ports::{ValidationCheck, ValidationSource};
use application_tokens::validate::{ValidationDomain, ValidationProject};
use domain_tokens::scale::preset::validate_generate_config;
use std::sync::Arc;

impl TokenEngine {
    fn validation_project(
        &self,
        domains: &std::collections::HashMap<String, DomainConfig>,
    ) -> ValidationProject {
        ValidationProject {
            domains: domains
                .iter()
                .map(|(name, domain)| (name.clone(), self.validation_domain(name, domain)))
                .collect(),
        }
    }

    fn validation_domain(&self, name: &str, domain: &DomainConfig) -> ValidationDomain {
        let source: Box<dyn ValidationSource> = match domain.source.source_type {
            SourceType::File => Box::new(FileValidationSource {
                domain: name.into(),
                input: FileTokenLoader {
                    parser: self.file_parser(),
                    config: domain.source.config.clone(),
                    resolver: domain.source.resolver.clone(),
                    overrides: domain.source.overrides.clone(),
                    viewport_modifier: domain.source.viewport_modifier.clone(),
                },
                allow_missing: domain.generate.is_some(),
                check_typography_root: name == "typography",
            }),
            SourceType::Figma => Box::new(FigmaValidationSource {
                domain: name.into(),
                input: domain
                    .source
                    .figma
                    .as_ref()
                    .map(|figma| FigmaValidationInput {
                        source: figma_loader(figma),
                        directory: figma.tokens_dir.clone(),
                    }),
                probe: Arc::new(FileSystemSink),
            }),
        };
        let plain_file = matches!(domain.source.source_type, SourceType::File)
            && domain.source.resolver.is_none();
        ValidationDomain {
            generation: domain.generate.clone().map(|config| {
                let name = name.to_string();
                Box::new(move || validate_generate_config(&name, &config))
                    as Box<dyn ValidationCheck>
            }),
            source,
            scales: domain
                .source
                .scales
                .as_ref()
                .filter(|_| plain_file)
                .map(|path| {
                    Box::new(RequiredFileCheck {
                        path: path.clone(),
                        diagnostic: format!(
                            "Scales file not found for '{}': {}",
                            name,
                            path.display()
                        ),
                    }) as Box<dyn ValidationCheck>
                }),
            source_description: domain
                .source
                .figma
                .as_ref()
                .map(|figma| format!("Figma file '{}'", figma.file_key)),
        }
    }
}

impl TokenEngine {
    pub fn validate(
        &self,
        domains: &std::collections::HashMap<String, DomainConfig>,
        filter: Option<&str>,
        report: &mut dyn FnMut(crate::ValidationEvent<'_>),
    ) -> anyhow::Result<()> {
        application_tokens::validate::validate_project(
            &self.validation_project(domains),
            filter,
            report,
        )
    }
    pub fn convert(
        &self,
        request: &crate::ConvertOptions,
    ) -> anyhow::Result<crate::ArtifactOutput> {
        let source = DocumentTokenLoader {
            parser: self.file_parser(),
            path: request.input.clone(),
            context: None,
        };
        application_tokens::convert::convert_tokens(
            request,
            &source,
            &RegistrySerializer,
            &FileSystemSink,
        )
    }
    pub fn generate(
        &self,
        request: &crate::GenerateOptions,
    ) -> anyhow::Result<crate::ArtifactOutput> {
        application_tokens::generate::generate_tokens(
            request,
            &DemoTypographyLoader,
            &NestedTokenSerializer,
            &FileSystemSink,
        )
    }
    pub fn clean(
        &self,
        domains: &std::collections::HashMap<String, DomainConfig>,
        filter: Option<&str>,
        report: &mut dyn FnMut(crate::CleanEvent<'_>),
    ) -> anyhow::Result<()> {
        let outputs = domains
            .iter()
            .map(|(name, domain)| (name.clone(), domain.output.clone()))
            .collect();
        application_tokens::clean::clean_project(&outputs, filter, self, &FileSystemSink, report)
    }
}
