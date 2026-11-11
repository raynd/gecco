//! Token application use cases, independent of CLI and infrastructure.

pub mod build;
pub mod clean;
pub mod convert;
pub mod generate;
pub mod output;
pub mod ports;
pub mod report;
pub mod validate;
pub mod viewport;
pub use ports::TokenLoader;

use anyhow::{Context, Result};
use artx_domain_tokens::handlers::DomainHandler;
use artx_domain_tokens::{ProcessedTokens, TokenNaming, TokenRegistry};

/// A non-fatal handler failure retained for compatibility with the build CLI.
#[derive(Debug)]
pub enum PreparationWarning {
    Processing(anyhow::Error),
    Validation(anyhow::Error),
}

/// Prepared data and diagnostics. The caller decides how to present warnings.
#[derive(Debug)]
pub struct PreparedTokens {
    /// Pre-handler data used for viewport planning and empty-output detection.
    pub resolved: TokenRegistry,
    /// Handler output, or generic resolved tokens when no handler succeeds.
    pub processed: ProcessedTokens,
    pub warnings: Vec<PreparationWarning>,
}

/// Resolve an ingested, scope-normalized registry and run its domain handler.
///
/// Alias and expression failures are fatal. Handler failures preserve the
/// legacy build policy: processing failure keeps generic tokens; validation
/// failure keeps handler output. Both are returned explicitly as warnings,
/// never printed or suppressed here. See ADR 0002 for the migration boundary.
pub fn prepare_tokens(
    domain: &str,
    mut registry: TokenRegistry,
    naming: &TokenNaming,
    handler: Option<&dyn DomainHandler>,
) -> Result<PreparedTokens> {
    registry
        .resolve_aliases()
        .context("Failed to resolve token references")?;
    registry
        .evaluate_expressions()
        .context("Failed to evaluate token expressions")?;

    let mut processed = ProcessedTokens::new(domain, registry.clone());
    let mut warnings = Vec::new();
    if let Some(handler) = handler {
        match handler.process(registry.clone(), naming) {
            Ok(tokens) => {
                if let Err(error) = handler.validate(&tokens) {
                    warnings.push(PreparationWarning::Validation(error));
                }
                processed = tokens;
            }
            Err(error) => warnings.push(PreparationWarning::Processing(error)),
        }
    }

    Ok(PreparedTokens {
        resolved: registry,
        processed,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use artx_domain_tokens::ast::{ResolvedToken, TokenType, TokenValue};
    use std::sync::Mutex;

    #[derive(Default)]
    struct Handler {
        calls: Mutex<Vec<&'static str>>,
        fail_processing: bool,
        fail_validation: bool,
    }

    impl DomainHandler for Handler {
        fn name(&self) -> &'static str {
            "test"
        }

        fn process(
            &self,
            mut registry: TokenRegistry,
            _naming: &TokenNaming,
        ) -> Result<ProcessedTokens> {
            self.calls.lock().unwrap().push("process");
            if self.fail_processing {
                anyhow::bail!("processing rejected");
            }
            assert_numbers(&registry, &[2.0, 2.0, 6.0]);
            registry.tokens.retain(|token| token.path == "computed");
            Ok(ProcessedTokens::new("test", registry).with_metadata("handled", "yes"))
        }

        fn validate(&self, tokens: &ProcessedTokens) -> Result<()> {
            self.calls.lock().unwrap().push("validate");
            assert_eq!(
                tokens.metadata.get("handled").map(String::as_str),
                Some("yes")
            );
            if self.fail_validation {
                anyhow::bail!("validation rejected");
            }
            Ok(())
        }
    }

    fn token(path: &str, value: TokenValue) -> ResolvedToken {
        ResolvedToken {
            path: path.into(),
            name: path.into(),
            token_type: TokenType::Number,
            value,
            scope: None,
            description: None,
        }
    }

    fn registry() -> TokenRegistry {
        TokenRegistry {
            tokens: vec![
                token("base", TokenValue::Number(2.0)),
                token("alias", TokenValue::String("{base}".into())),
                token("computed", TokenValue::String("{alias} * 3".into())),
            ],
            metadata: Default::default(),
        }
    }

    fn assert_numbers(registry: &TokenRegistry, expected: &[f64]) {
        let values = registry
            .tokens
            .iter()
            .map(|token| match &token.value {
                TokenValue::Number(value) => *value,
                other => panic!("{} was not evaluated: {other:?}", token.path),
            })
            .collect::<Vec<_>>();
        assert_eq!(values, expected);
    }

    #[test]
    fn resolves_before_handling_and_keeps_pre_handler_registry() {
        let handler = Handler::default();
        let prepared = prepare_tokens(
            "test",
            registry(),
            &TokenNaming::new(None, None),
            Some(&handler),
        )
        .unwrap();

        assert_numbers(&prepared.resolved, &[2.0, 2.0, 6.0]);
        assert_numbers(&prepared.processed.registry, &[6.0]);
        assert!(prepared.warnings.is_empty());
        assert_eq!(*handler.calls.lock().unwrap(), ["process", "validate"]);
    }

    #[test]
    fn unregistered_domain_keeps_generic_resolved_tokens() {
        let prepared =
            prepare_tokens("custom", registry(), &TokenNaming::new(None, None), None).unwrap();
        assert_eq!(prepared.processed.domain, "custom");
        assert_numbers(&prepared.processed.registry, &[2.0, 2.0, 6.0]);
        assert!(prepared.warnings.is_empty());
    }

    #[test]
    fn resolution_failures_stop_before_handler_and_keep_error_causes() {
        for (value, context, cause) in [
            ("{missing}", "Failed to resolve token references", "missing"),
            (
                "1 / 0",
                "Failed to evaluate token expressions",
                "Division by zero",
            ),
        ] {
            let handler = Handler::default();
            let registry = TokenRegistry {
                tokens: vec![token("invalid", TokenValue::String(value.into()))],
                metadata: Default::default(),
            };
            let error = prepare_tokens(
                "test",
                registry,
                &TokenNaming::new(None, None),
                Some(&handler),
            )
            .unwrap_err();
            assert_eq!(error.to_string(), context);
            assert!(format!("{error:#}").contains(cause), "{error:#}");
            assert!(handler.calls.lock().unwrap().is_empty());
        }
    }

    #[test]
    fn processing_failure_returns_warning_and_generic_tokens_without_validation() {
        let handler = Handler {
            fail_processing: true,
            ..Default::default()
        };
        let prepared = prepare_tokens(
            "test",
            registry(),
            &TokenNaming::new(None, None),
            Some(&handler),
        )
        .unwrap();

        assert_numbers(&prepared.processed.registry, &[2.0, 2.0, 6.0]);
        assert!(matches!(
            prepared.warnings.as_slice(),
            [PreparationWarning::Processing(error)] if error.to_string() == "processing rejected"
        ));
        assert_eq!(*handler.calls.lock().unwrap(), ["process"]);
    }

    #[test]
    fn validation_failure_returns_warning_and_preserves_handler_output() {
        let handler = Handler {
            fail_validation: true,
            ..Default::default()
        };
        let prepared = prepare_tokens(
            "test",
            registry(),
            &TokenNaming::new(None, None),
            Some(&handler),
        )
        .unwrap();

        assert_numbers(&prepared.processed.registry, &[6.0]);
        assert!(matches!(
            prepared.warnings.as_slice(),
            [PreparationWarning::Validation(error)] if error.to_string() == "validation rejected"
        ));
        assert_eq!(*handler.calls.lock().unwrap(), ["process", "validate"]);
    }
}
