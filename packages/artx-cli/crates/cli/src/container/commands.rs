//! Composition for non-build token use cases.

use super::{figma_loader, Container};
use crate::config::{Config, DomainConfig, SourceType};
use artx_adapter_sink_fs::FileSystemSink;
use artx_adapter_tokens_figma::validation::{FigmaValidationInput, FigmaValidationSource};
use artx_adapter_tokens_file::document::{
    DocumentTokenLoader, NestedTokenSerializer, RegistrySerializer,
};
use artx_adapter_tokens_file::validation::{FileValidationSource, RequiredFileCheck};
use artx_adapter_tokens_file::FileTokenLoader;
use artx_adapter_tokens_scale::demo::DemoTypographyLoader;
use artx_adapter_tokens_scale::preset::validate_generate_config;
use artx_application_tokens::ports::{
    ArtifactRemover, TokenSerializer, ValidationCheck, ValidationSource,
};
use artx_application_tokens::validate::{ValidationDomain, ValidationProject};
use artx_application_tokens::TokenLoader;
use std::path::Path;
use std::sync::Arc;

impl Container {
    pub fn conversion_source(&self, path: &Path) -> Box<dyn TokenLoader> {
        Box::new(DocumentTokenLoader {
            parser: self.get_tokens_file_source(),
            path: path.into(),
            context: None,
        })
    }

    pub fn registry_serializer(&self) -> Box<dyn TokenSerializer> {
        Box::new(RegistrySerializer)
    }
    pub fn nested_serializer(&self) -> Box<dyn TokenSerializer> {
        Box::new(NestedTokenSerializer)
    }
    pub fn demo_source(&self) -> Box<dyn TokenLoader> {
        Box::new(DemoTypographyLoader)
    }
    pub fn artifact_remover(&self) -> Box<dyn ArtifactRemover> {
        Box::new(FileSystemSink)
    }

    pub fn validation_project<'a>(&'a self, config: &'a Config) -> ValidationProject<'a> {
        ValidationProject {
            build: self.build_project(config),
            domains: config
                .domains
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
                    parser: self.get_tokens_file_source(),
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
            breakpoints: domain
                .source
                .breakpoints
                .as_ref()
                .filter(|_| plain_file)
                .map(|path| {
                    Box::new(DocumentTokenLoader {
                        parser: self.get_tokens_file_source(),
                        path: path.clone(),
                        context: Some(format!("Failed to parse {}", path.display())),
                    }) as Box<dyn TokenLoader>
                }),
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
