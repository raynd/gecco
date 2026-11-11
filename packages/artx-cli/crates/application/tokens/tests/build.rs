use anyhow::{bail, Result};
use artx_application_tokens::build::{
    build_project, BuildDomain, BuildOptions, BuildProject, BuildSettings,
};
use artx_application_tokens::clean::{clean_project, CleanEvent};
use artx_application_tokens::convert::{convert_tokens, ConvertOptions};
use artx_application_tokens::generate::{generate_tokens, GenerateOptions};
use artx_application_tokens::output::ArtifactOutput;
use artx_application_tokens::output::OutputPlan;
use artx_application_tokens::ports::{
    ArtifactRemover, DocumentFormat, RemovalKind, TokenSerializer, ValidationSource,
};
use artx_application_tokens::ports::{BreakpointLoader, RendererRegistry, TokenGenerator};
use artx_application_tokens::report::{BuildEvent, BuildReporter};
use artx_application_tokens::validate::{
    validate_project, ValidationDomain, ValidationEvent, ValidationProject,
};
use artx_application_tokens::viewport::{Viewport, ViewportScale};
use artx_application_tokens::TokenLoader;
use artx_domain_tokens::ast::{DimensionValue, ResolvedToken, TokenType, TokenValue};
use artx_domain_tokens::handlers::DomainHandler;
use artx_domain_tokens::{ProcessedTokens, TokenNaming, TokenRegistry};
use artx_port_outbound::{FileSink, RenderContext, TokenRenderer};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
struct Trace(Arc<Mutex<Vec<String>>>);

fn path_label(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

impl Trace {
    fn push(&self, event: impl Into<String>) {
        self.0.lock().unwrap().push(event.into());
    }

    fn events(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }
}

impl BuildReporter for Trace {
    fn report(&mut self, event: BuildEvent<'_>) {
        match event {
            BuildEvent::Started(count) => self.push(format!("start:{count}")),
            BuildEvent::DomainStarted(name) => self.push(format!("domain:{name}")),
            BuildEvent::ProjectWarning(message) => self.push(format!("project-warning:{message}")),
            BuildEvent::DomainWarning(message) => self.push(format!("domain-warning:{message}")),
            BuildEvent::SourceLoaded {
                description,
                contract,
            } => self.push(format!("connected:{description}:{contract}")),
            BuildEvent::Preview {
                format,
                content,
                multiple_formats,
            } => self.push(format!("preview:{format}:{multiple_formats}:{content}")),
            BuildEvent::Written(path) => self.push(format!("written:{}", path_label(path))),
        }
    }
}

struct Source {
    name: &'static str,
    trace: Trace,
    registry: TokenRegistry,
    fail: bool,
}

impl TokenLoader for Source {
    fn load(&self, order: &[String]) -> Result<TokenRegistry> {
        self.trace
            .push(format!("load:{}:{}", self.name, order.join(",")));
        if self.fail {
            bail!("source unavailable");
        }
        Ok(self.registry.clone())
    }

    fn name(&self) -> &'static str {
        self.name
    }
}

struct Generator {
    name: &'static str,
    trace: Trace,
    fail: bool,
}

impl TokenGenerator for Generator {
    fn generate(&self) -> Result<HashMap<String, String>> {
        self.trace.push(format!("generate:{}", self.name));
        if self.fail {
            bail!("generation rejected");
        }
        Ok([("generated".into(), self.name.into())].into())
    }
}

struct Breakpoints {
    trace: Trace,
    name: &'static str,
    registry: Option<TokenRegistry>,
}

impl BreakpointLoader for Breakpoints {
    fn load(&self) -> Result<Option<TokenRegistry>> {
        self.trace.push(format!("breakpoints:{}", self.name));
        Ok(self.registry.clone())
    }

    fn label(&self) -> String {
        self.name.into()
    }
}

struct Renderer {
    format: &'static str,
    trace: Trace,
    fail: bool,
    contexts: Mutex<Vec<RenderContext>>,
    metadata: Mutex<Vec<HashMap<String, String>>>,
}

impl TokenRenderer for Renderer {
    fn render(
        &self,
        tokens: &ProcessedTokens,
        _: &TokenNaming,
        context: &RenderContext,
    ) -> Result<String> {
        self.trace
            .push(format!("render:{}:{}", tokens.domain, self.format));
        self.contexts.lock().unwrap().push(context.clone());
        self.metadata.lock().unwrap().push(tokens.metadata.clone());
        if self.fail {
            bail!("render rejected");
        }
        Ok(format!("{}-{}", tokens.domain, self.format))
    }

    fn extension(&self) -> &str {
        self.format
    }
    fn output_subdir(&self) -> &str {
        ""
    }
    fn auxiliary_files(&self) -> Vec<(&'static str, &'static str)> {
        vec![("schema.json", "schema")]
    }
}

struct Renderers(BTreeMap<&'static str, Renderer>);

impl Renderers {
    fn new(trace: &Trace) -> Self {
        Self(
            ["css", "js"]
                .into_iter()
                .map(|format| {
                    (
                        format,
                        Renderer {
                            format,
                            trace: trace.clone(),
                            fail: false,
                            contexts: Mutex::new(Vec::new()),
                            metadata: Mutex::new(Vec::new()),
                        },
                    )
                })
                .collect(),
        )
    }
}

impl RendererRegistry for Renderers {
    fn renderer(&self, format: &str) -> Option<&dyn TokenRenderer> {
        self.0
            .get(format)
            .map(|renderer| renderer as &dyn TokenRenderer)
    }
}

#[derive(Default)]
struct Sink {
    trace: Trace,
    files: Mutex<BTreeMap<PathBuf, String>>,
    fail: Option<PathBuf>,
}

impl FileSink for Sink {
    fn write(&self, path: &Path, content: &str) -> Result<()> {
        self.trace.push(format!("write:{}", path_label(path)));
        if self.fail.as_deref() == Some(path) {
            bail!("sink rejected");
        }
        self.files
            .lock()
            .unwrap()
            .insert(path.into(), content.into());
        Ok(())
    }

    fn ensure_dir(&self, path: &Path) -> Result<()> {
        self.trace.push(format!("ensure:{}", path_label(path)));
        Ok(())
    }

    fn name(&self) -> &'static str {
        "memory"
    }
}

fn registry(path: &str, value: f64) -> TokenRegistry {
    let mut registry = TokenRegistry::new();
    registry.tokens.push(ResolvedToken {
        path: path.into(),
        name: path.rsplit('.').next().unwrap().into(),
        token_type: TokenType::Dimension,
        value: TokenValue::Dimension(DimensionValue {
            value,
            unit: "px".into(),
        }),
        scope: None,
        description: None,
    });
    registry
}

fn source(name: &'static str, trace: &Trace, fail: bool) -> Box<dyn TokenLoader> {
    Box::new(Source {
        name,
        trace: trace.clone(),
        fail,
        registry: registry(
            if name == "breakpoints" {
                "breakpoint.md"
            } else {
                "value"
            },
            768.0,
        ),
    })
}

struct Serializer {
    trace: Trace,
    fail: bool,
    seen: Mutex<Vec<TokenRegistry>>,
}

impl TokenSerializer for Serializer {
    fn serialize(&self, tokens: &TokenRegistry, format: DocumentFormat) -> Result<String> {
        let format = match format {
            DocumentFormat::Json => "json",
            DocumentFormat::Yaml => "yaml",
        };
        self.trace.push(format!("serialize:{format}"));
        self.seen.lock().unwrap().push(tokens.clone());
        if self.fail {
            bail!("serializer rejected");
        }
        Ok(format!("{format}-document"))
    }
}

#[test]
fn conversion_resolves_before_serialization_and_stops_at_failed_ports() {
    for (source_fails, serializer_fails, preview, expected) in [
        (true, false, false, vec!["load:input:"]),
        (false, true, false, vec!["load:input:", "serialize:json"]),
        (false, false, true, vec!["load:input:", "serialize:json"]),
        (
            false,
            false,
            false,
            vec!["load:input:", "serialize:json", "write:result.json"],
        ),
    ] {
        let trace = Trace::default();
        let mut tokens = registry("value", 2.0);
        let mut expression = tokens.tokens[0].clone();
        expression.path = "computed".into();
        expression.name = "computed".into();
        expression.value = TokenValue::String("{value} * 3".into());
        tokens.tokens.push(expression);
        let source = Source {
            name: "input",
            trace: trace.clone(),
            registry: tokens,
            fail: source_fails,
        };
        let serializer = Serializer {
            trace: trace.clone(),
            fail: serializer_fails,
            seen: Mutex::default(),
        };
        let sink = Sink {
            trace: trace.clone(),
            ..Sink::default()
        };
        let result = convert_tokens(
            &ConvertOptions {
                input: "input.yaml".into(),
                output: Some("result.json".into()),
                format: None,
                stdout: preview,
            },
            &source,
            &serializer,
            &sink,
        );
        assert_eq!(trace.events(), expected);
        if source_fails || serializer_fails {
            assert!(result.is_err());
            assert!(sink.files.lock().unwrap().is_empty());
        } else if preview {
            assert!(
                matches!(result.unwrap(), ArtifactOutput::Preview(content) if content == "json-document")
            );
            assert!(sink.files.lock().unwrap().is_empty());
        } else {
            assert!(
                matches!(result.unwrap(), ArtifactOutput::Written(path) if path == Path::new("result.json"))
            );
        }
        if !source_fails {
            assert!(
                matches!(&serializer.seen.lock().unwrap()[0].tokens[1].value,
                TokenValue::Dimension(value) if value.value == 6.0 && value.unit == "px")
            );
        }
    }
}

#[test]
fn standalone_generation_gates_unsupported_domains_before_loading_and_never_ensures_parents() {
    let trace = Trace::default();
    let source = source("demo", &trace, false);
    let serializer = Serializer {
        trace: trace.clone(),
        fail: false,
        seen: Mutex::default(),
    };
    let sink = Sink {
        trace: trace.clone(),
        ..Sink::default()
    };
    let mut options = GenerateOptions {
        domain: "colors".into(),
        format: None,
        stdout: false,
    };
    assert!(generate_tokens(&options, source.as_ref(), &serializer, &sink).is_err());
    assert!(trace.events().is_empty());
    options.domain = "typography".into();
    generate_tokens(&options, source.as_ref(), &serializer, &sink).unwrap();
    assert_eq!(
        trace.events(),
        [
            "load:demo:",
            "serialize:yaml",
            "write:tokens/typography.tokens.yaml"
        ]
    );
}

struct ValidationInput {
    source: Source,
    preflight_fails: bool,
}

impl ValidationSource for ValidationInput {
    fn preflight(&self) -> Result<()> {
        self.source
            .trace
            .push(format!("preflight:{}", self.source.name));
        if self.preflight_fails {
            bail!("preflight rejected");
        }
        Ok(())
    }

    fn needs_viewport_order(&self) -> bool {
        true
    }

    fn load(&self, order: &[String]) -> Result<Option<TokenRegistry>> {
        self.source.load(order).map(Some)
    }
}

#[test]
fn validation_orders_checks_and_continues_after_preflight_failure_without_loading_that_source() {
    let trace = Trace::default();
    let mut build = project(&["zeta", "alpha"], &trace);
    build.settings.breakpoints = Some(Box::new(Breakpoints {
        trace: trace.clone(),
        name: "global",
        registry: Some(registry("breakpoint.md", 768.0)),
    }));
    let domains = ["zeta", "alpha"]
        .into_iter()
        .map(|name| {
            let generation_trace = trace.clone();
            let scales_trace = trace.clone();
            (
                name.into(),
                ValidationDomain {
                    generation: Some(Box::new(move || {
                        generation_trace.push(format!("check:{name}"));
                        Ok(())
                    })),
                    source: Box::new(ValidationInput {
                        source: Source {
                            name,
                            trace: trace.clone(),
                            registry: registry("value", 2.0),
                            fail: false,
                        },
                        preflight_fails: name == "alpha",
                    }),
                    breakpoints: Some(source("auxiliary", &trace, false)),
                    scales: Some(Box::new(move || {
                        scales_trace.push(format!("scales:{name}"));
                        Ok(())
                    })),
                    source_description: None,
                },
            )
        })
        .collect();
    let result =
        validate_project(
            &ValidationProject { build, domains },
            None,
            &mut |event| match event {
                ValidationEvent::Failed { domain, error } => {
                    trace.push(format!("failed:{domain}:{error}"))
                }
                ValidationEvent::Validated { domain, .. } => trace.push(format!("valid:{domain}")),
                ValidationEvent::Build(_) => panic!("unexpected build event"),
            },
        );
    assert_eq!(
        result.unwrap_err().to_string(),
        "One or more domains failed validation"
    );
    assert_eq!(
        trace.events(),
        [
            "check:alpha",
            "preflight:alpha",
            "failed:alpha:preflight rejected",
            "check:zeta",
            "preflight:zeta",
            "breakpoints:global",
            "load:zeta:base,md",
            "load:auxiliary:",
            "scales:zeta",
            "valid:zeta",
        ]
    );
}

#[test]
fn validation_generation_and_resolution_failures_stop_before_later_checks() {
    for generation_fails in [true, false] {
        let trace = Trace::default();
        let mut tokens = registry("value", 2.0);
        tokens.tokens[0].value = TokenValue::String("{missing}".into());
        let check_trace = trace.clone();
        let input = ValidationInput {
            source: Source {
                name: "alpha",
                trace: trace.clone(),
                registry: tokens,
                fail: false,
            },
            preflight_fails: false,
        };
        let project = ValidationProject {
            build: project(&["alpha"], &trace),
            domains: [(
                "alpha".into(),
                ValidationDomain {
                    generation: Some(Box::new(move || {
                        check_trace.push("check");
                        if generation_fails {
                            bail!("invalid generation");
                        }
                        Ok(())
                    })),
                    source: Box::new(input),
                    breakpoints: Some(source("must-not-load", &trace, false)),
                    scales: Some(Box::new(|| bail!("must not check scales"))),
                    source_description: None,
                },
            )]
            .into(),
        };
        assert!(validate_project(&project, None, &mut |event| {
            if let ValidationEvent::Failed { error, .. } = event {
                trace.push(format!("failed:{error}"));
            }
        })
        .is_err());
        let expected = if generation_fails {
            vec!["check", "failed:invalid generation"]
        } else {
            vec![
                "check",
                "preflight:alpha",
                "load:alpha:base,md",
                "failed:Failed to resolve token references",
            ]
        };
        assert_eq!(trace.events(), expected);
    }
}

struct Remover(Trace);

impl ArtifactRemover for Remover {
    fn remove(&self, path: &Path, kind: RemovalKind) -> Result<Option<PathBuf>> {
        let kind = match kind {
            RemovalKind::Directory => "directory",
            RemovalKind::File => "file",
        };
        self.0.push(format!("remove:{kind}:{}", path_label(path)));
        Ok(Some(path.into()))
    }
}

#[test]
fn cleanup_uses_renderer_metadata_without_rendering_and_preserves_partial_failure_order() {
    let trace = Trace::default();
    let renderers = Renderers::new(&trace);
    let mut domains: BTreeMap<_, _> = project(&["zeta", "alpha"], &trace)
        .domains
        .into_iter()
        .map(|(name, domain)| (name, domain.output))
        .collect();
    let alpha = domains.get_mut("alpha").unwrap();
    alpha.paths.insert("css".into(), "custom.css".into());
    alpha.formats.push("unsupported".into());
    let result = clean_project(
        &domains,
        None,
        &renderers,
        &Remover(trace.clone()),
        &mut |event| match event {
            CleanEvent::Started(count) => trace.push(format!("start:{count}")),
            _ => panic!("must not report completion after partial failure"),
        },
    );
    assert!(result.is_err());
    assert_eq!(trace.events(), ["start:2", "remove:file:custom.css"]);
    domains.get_mut("alpha").unwrap().formats.pop();
    domains.get_mut("zeta").unwrap().formats = vec!["unsupported".into()];
    clean_project(
        &domains,
        None,
        &renderers,
        &Remover(trace.clone()),
        &mut |event| {
            if let CleanEvent::Cleaned { domain, .. } = event {
                trace.push(format!("cleaned:{domain}"));
            }
        },
    )
    .unwrap();
    assert_eq!(
        trace.events(),
        [
            "start:2",
            "remove:file:custom.css",
            "remove:file:custom.css",
            "cleaned:alpha",
            "remove:directory:out",
            "cleaned:zeta",
        ]
    );
}

fn generator(name: &'static str, trace: &Trace, fail: bool) -> Box<dyn TokenGenerator> {
    Box::new(Generator {
        name,
        trace: trace.clone(),
        fail,
    })
}

fn project(names: &[&'static str], trace: &Trace) -> BuildProject<'static> {
    BuildProject {
        settings: BuildSettings {
            prefix: "ds".into(),
            viewports: ViewportScale::new(vec![
                Viewport {
                    names: vec!["base".into()],
                    min_width: None,
                },
                Viewport {
                    names: vec!["md".into(), "medium".into()],
                    min_width: Some("640px".into()),
                },
            ])
            .unwrap(),
            viewport_aliases: [("md".into(), "tablet".into())].into(),
            breakpoints: None,
        },
        domains: names
            .iter()
            .map(|&name| {
                (
                    name.into(),
                    BuildDomain {
                        source: source(name, trace, false),
                        generator: None,
                        handler: None,
                        breakpoints: None,
                        generated_breakpoints: None,
                        naming: TokenNaming::new(None, None),
                        subject: "value".into(),
                        output: OutputPlan {
                            directory: "out".into(),
                            filename: name.into(),
                            formats: vec!["css".into()],
                            paths: HashMap::new(),
                        },
                        source_description: None,
                        contract_unavailable: None,
                    },
                )
            })
            .collect(),
    }
}

#[test]
fn builds_in_order_and_reuses_contract_ingestion_but_preserves_generation() {
    let mut trace = Trace::default();
    let mut project = project(&["zeta", "breakpoints", "alpha"], &trace);
    for name in ["breakpoints", "alpha"] {
        project.domains.get_mut(name).unwrap().generator = Some(generator(name, &trace, false));
    }
    project.settings.breakpoints = Some(Box::new(Breakpoints {
        name: "must-not-load",
        trace: trace.clone(),
        registry: None,
    }));
    let renderers = Renderers::new(&trace);
    let sink = Sink {
        trace: trace.clone(),
        ..Sink::default()
    };
    let count = build_project(
        &project,
        &BuildOptions::default(),
        &renderers,
        &sink,
        &mut trace,
    )
    .unwrap();
    assert_eq!(count, 3, "count primary artifacts, not sidecars");
    let events = trace.events();
    let stages: Vec<_> = events
        .iter()
        .filter(|event| {
            event.starts_with("generate:")
                || event.starts_with("load:")
                || event.starts_with("render:")
        })
        .map(String::as_str)
        .collect();
    assert_eq!(
        stages,
        [
            "generate:breakpoints",
            "load:breakpoints:base,md",
            "generate:alpha",
            "load:alpha:base,md",
            "render:alpha:css",
            "generate:breakpoints",
            "render:breakpoints:css",
            "load:zeta:base,md",
            "render:zeta:css",
        ]
    );
    assert!(!events.iter().any(|event| event.starts_with("breakpoints:")));
    assert!(events.windows(4).any(|events| events
        == [
            "write:out/alpha.css",
            "write:out/schema.json",
            "written:out/schema.json",
            "written:out/alpha.css",
        ]));
    let contexts = renderers.0["css"].contexts.lock().unwrap();
    assert!(contexts
        .iter()
        .all(|context| context.breakpoints["md"] == "768px"));
    assert!(contexts
        .iter()
        .all(|context| context.viewport_aliases["md"] == "tablet"));
    assert_eq!(
        renderers.0["css"].metadata.lock().unwrap()[0]["generated"],
        "alpha"
    );
}

#[test]
fn preview_still_generates_and_loads_but_never_delivers_final_artifacts() {
    let mut trace = Trace::default();
    let mut project = project(&["alpha", "unused"], &trace);
    let domain = project.domains.get_mut("alpha").unwrap();
    domain.generator = Some(generator("alpha", &trace, false));
    domain.output.formats = vec!["css".into(), "javascript".into()];
    let sink = Sink {
        trace: trace.clone(),
        ..Sink::default()
    };
    let count = build_project(
        &project,
        &BuildOptions {
            domain: Some("alpha".into()),
            dry_run: true,
            ..BuildOptions::default()
        },
        &Renderers::new(&trace),
        &sink,
        &mut trace,
    )
    .unwrap();
    assert_eq!(count, 0);
    assert!(sink.files.lock().unwrap().is_empty());
    let events = trace.events();
    assert!(events.contains(&"generate:alpha".into()));
    assert!(events.contains(&"load:alpha:base,md".into()));
    assert!(events.contains(&"preview:css:true:alpha-css".into()));
    assert!(events.contains(&"preview:javascript:true:alpha-js".into()));
    assert!(!events.iter().any(|event| event.starts_with("ensure:")
        || event.starts_with("write:")
        || event.contains("unused")));
}

#[test]
fn generation_and_source_failures_stop_before_rendering_or_later_domains() {
    for fail_generation in [true, false] {
        let mut trace = Trace::default();
        let mut project = project(&["alpha", "zeta"], &trace);
        let domain = project.domains.get_mut("alpha").unwrap();
        domain.generator = Some(generator("alpha", &trace, fail_generation));
        domain.source = source("alpha", &trace, true);
        domain.breakpoints = Some(Box::new(Breakpoints {
            name: "pinned",
            trace: trace.clone(),
            registry: Some(registry("breakpoint.md", 800.0)),
        }));
        let sink = Sink::default();
        let error = build_project(
            &project,
            &BuildOptions::default(),
            &Renderers::new(&trace),
            &sink,
            &mut trace,
        )
        .unwrap_err();
        assert_eq!(
            error.to_string(),
            if fail_generation {
                "generation rejected"
            } else {
                "source unavailable"
            }
        );
        let events = trace.events();
        assert!(!events
            .iter()
            .any(|event| event.starts_with("render:") || event.contains("zeta")));
        assert!(sink.files.lock().unwrap().is_empty());
        assert_eq!(
            events.iter().any(|event| event == "breakpoints:pinned"),
            !fail_generation
        );
        if !fail_generation {
            assert!(events
                .windows(3)
                .any(|events| events
                    == ["generate:alpha", "breakpoints:pinned", "load:alpha:base,md",]));
        }
    }
}

#[test]
fn late_format_and_renderer_failures_preserve_earlier_outputs() {
    for format in ["unsupported", "js", "json"] {
        let mut trace = Trace::default();
        let mut project = project(&["alpha", "zeta"], &trace);
        project.domains.get_mut("alpha").unwrap().output.formats =
            vec!["css".into(), format.into()];
        let mut renderers = Renderers::new(&trace);
        renderers.0.get_mut("js").unwrap().fail = true;
        let sink = Sink::default();
        let error = build_project(
            &project,
            &BuildOptions::default(),
            &renderers,
            &sink,
            &mut trace,
        )
        .unwrap_err();
        assert!(error.to_string().contains(match format {
            "unsupported" => "Unknown format",
            "js" => "render rejected",
            _ => "No renderer registered",
        }));
        assert_eq!(
            sink.files.lock().unwrap()[Path::new("out/alpha.css")],
            "alpha-css"
        );
        assert!(!trace.events().iter().any(|event| event.contains("zeta")));
    }
}

#[test]
fn auxiliary_failure_retains_primary_and_does_not_report_success_or_render_next_format() {
    let mut trace = Trace::default();
    let mut project = project(&["alpha"], &trace);
    project
        .domains
        .get_mut("alpha")
        .unwrap()
        .output
        .formats
        .push("js".into());
    let sink = Sink {
        trace: trace.clone(),
        fail: Some("out/schema.json".into()),
        ..Sink::default()
    };
    let error = build_project(
        &project,
        &BuildOptions::default(),
        &Renderers::new(&trace),
        &sink,
        &mut trace,
    )
    .unwrap_err();
    assert_eq!(
        format!("{error:#}"),
        format!(
            "Failed to write auxiliary file: {}: sink rejected",
            Path::new("out").join("schema.json").display()
        )
    );
    assert_eq!(
        sink.files.lock().unwrap()[Path::new("out/alpha.css")],
        "alpha-css"
    );
    assert!(!trace
        .events()
        .iter()
        .any(|event| event.starts_with("written:") || event == "render:alpha:js"));
}

#[test]
fn empty_checks_and_threshold_diagnostics_use_the_pre_handler_registry() {
    struct ClearingHandler;
    impl DomainHandler for ClearingHandler {
        fn name(&self) -> &'static str {
            "alpha"
        }
        fn process(&self, _: TokenRegistry, _: &TokenNaming) -> Result<ProcessedTokens> {
            Ok(ProcessedTokens::new("alpha", TokenRegistry::new()))
        }
        fn validate(&self, _: &ProcessedTokens) -> Result<()> {
            bail!("handler diagnostic")
        }
    }

    for empty_input in [true, false] {
        let mut trace = Trace::default();
        let mut project = project(&["alpha"], &trace);
        project.settings.viewports = ViewportScale::new(vec![
            Viewport {
                names: vec!["base".into()],
                min_width: None,
            },
            Viewport {
                names: vec!["md".into()],
                min_width: None,
            },
        ])
        .unwrap();
        let domain = project.domains.get_mut("alpha").unwrap();
        domain.handler = Some(&ClearingHandler);
        let mut tokens = registry("value", 768.0);
        tokens.tokens[0].scope = Some("md".into());
        if empty_input {
            tokens.tokens.clear();
            domain.output.formats = vec!["unsupported".into()];
        }
        domain.source = Box::new(Source {
            name: "alpha",
            trace: trace.clone(),
            registry: tokens,
            fail: false,
        });
        let count = build_project(
            &project,
            &BuildOptions::default(),
            &Renderers::new(&trace),
            &Sink::default(),
            &mut trace,
        )
        .unwrap();
        assert_eq!(count, usize::from(!empty_input));
        let events = trace.events();
        assert!(events.contains(&"domain-warning:validation warning: handler diagnostic".into()));
        assert_eq!(
            events
                .iter()
                .any(|event| event.contains("no breakpoint threshold")),
            !empty_input
        );
    }
}

#[test]
fn unavailable_contract_warns_and_missing_project_source_does_not_use_pinned_fallback() {
    for preflight in [true, false] {
        let mut trace = Trace::default();
        let mut project = project(&["breakpoints", "alpha"], &trace);
        let contract = project.domains.get_mut("breakpoints").unwrap();
        contract.source = source("breakpoints", &trace, true);
        contract.generator = Some(generator("breakpoints", &trace, false));
        contract.contract_unavailable = preflight.then(|| "credential unavailable".into());
        project.settings.breakpoints = Some(Box::new(Breakpoints {
            name: "missing-project",
            trace: trace.clone(),
            registry: None,
        }));
        project.domains.get_mut("alpha").unwrap().breakpoints = Some(Box::new(Breakpoints {
            name: "must-not-load",
            trace: trace.clone(),
            registry: Some(registry("breakpoint.md", 900.0)),
        }));
        let renderers = Renderers::new(&trace);
        build_project(
            &project,
            &BuildOptions {
                domain: Some("alpha".into()),
                ..BuildOptions::default()
            },
            &renderers,
            &Sink::default(),
            &mut trace,
        )
        .unwrap();
        let events = trace.events();
        assert_eq!(
            events
                .iter()
                .filter(|event| event.starts_with("project-warning:"))
                .count(),
            2
        );
        assert_eq!(
            events.iter().any(|event| event == "generate:breakpoints"),
            !preflight
        );
        assert_eq!(
            events
                .iter()
                .any(|event| event == "load:breakpoints:base,md"),
            !preflight
        );
        assert!(!events
            .iter()
            .any(|event| event == "breakpoints:must-not-load"));
        assert_eq!(
            renderers.0["css"].contexts.lock().unwrap()[0].breakpoints["md"],
            "640px"
        );
    }
}
