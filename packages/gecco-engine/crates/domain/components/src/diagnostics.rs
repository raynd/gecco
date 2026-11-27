//! Diagnostics: typed, deterministic validation output.

use serde::{Deserialize, Serialize};

/// A single diagnostic produced by validation or compilation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostic {
    /// Severity level.
    pub severity: Severity,

    /// Stable machine-readable code (e.g. `"unknown-prop-reference"`).
    pub code: String,

    /// Human/agent-readable message.
    pub message: String,

    /// JSON-pointer-style path into the specification (e.g. `"/components/0/styling/base/color"`).
    #[serde(default)]
    pub path: Option<String>,
}

impl Diagnostic {
    /// Create a diagnostic at the document root.
    pub fn new(severity: Severity, code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            severity,
            code: code.into(),
            message: message.into(),
            path: None,
        }
    }

    /// Builder: set the spec path.
    pub fn at_path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    /// An error-level diagnostic.
    pub fn error(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(Severity::Error, code, message)
    }

    /// A warning-level diagnostic.
    pub fn warning(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(Severity::Warning, code, message)
    }

    /// An informational diagnostic.
    pub fn info(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(Severity::Info, code, message)
    }

    /// Whether this diagnostic is a hard error (fails validation).
    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }
}

/// Diagnostic severity levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Severity {
    /// Fails validation; the specification is rejected.
    Error,
    /// Does not fail validation; indicates a likely problem.
    Warning,
    /// Informational only.
    Info,
}

/// The result of a validation run: all diagnostics, in deterministic order.
#[derive(Debug, Clone, Default)]
pub struct ValidationReport {
    /// All diagnostics, sorted by (severity rank, path, code) for determinism.
    pub diagnostics: Vec<Diagnostic>,
}

impl ValidationReport {
    /// Create a report from unsorted diagnostics, sorting for determinism.
    pub fn new(diagnostics: Vec<Diagnostic>) -> Self {
        let mut diagnostics = diagnostics;
        diagnostics.sort_by(|a, b| {
            a.severity
                .rank()
                .cmp(&b.severity.rank())
                .then_with(|| a.path.cmp(&b.path))
                .then_with(|| a.code.cmp(&b.code))
        });
        Self { diagnostics }
    }

    /// Whether the report contains any hard errors.
    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(|d| d.is_error())
    }

    /// Only the error-level diagnostics.
    pub fn errors(&self) -> Vec<&Diagnostic> {
        self.diagnostics.iter().filter(|d| d.is_error()).collect()
    }

    /// Only the warning-level diagnostics.
    pub fn warnings(&self) -> Vec<&Diagnostic> {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Warning)
            .collect()
    }

    /// Whether the report is empty (fully valid, no diagnostics at all).
    pub fn is_clean(&self) -> bool {
        self.diagnostics.is_empty()
    }
}

impl std::fmt::Display for Severity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "info",
        };
        f.write_str(name)
    }
}

impl Severity {
    /// Sort rank (errors first).
    pub fn rank(self) -> u8 {
        match self {
            Severity::Error => 0,
            Severity::Warning => 1,
            Severity::Info => 2,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_sorts_errors_first() {
        let report = ValidationReport::new(vec![
            Diagnostic::info("i", "later"),
            Diagnostic::error("e", "first"),
            Diagnostic::warning("w", "middle"),
        ]);
        assert!(report.has_errors());
        let codes: Vec<&str> = report.diagnostics.iter().map(|d| d.code.as_str()).collect();
        assert_eq!(codes, vec!["e", "w", "i"]);
    }

    #[test]
    fn clean_report() {
        let report = ValidationReport::new(Vec::new());
        assert!(report.is_clean());
        assert!(!report.has_errors());
    }

    #[test]
    fn path_and_code_tiebreak() {
        let report = ValidationReport::new(vec![
            Diagnostic::error("x", "m").at_path("/b"),
            Diagnostic::error("x", "m").at_path("/a"),
        ]);
        assert_eq!(report.diagnostics[0].path.as_deref(), Some("/a"));
    }
}
