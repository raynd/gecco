//! File-name contract shared by DTCG materialization and re-ingestion.

/// File name for a registry with no responsive viewports.
pub fn static_file_name(name: &str) -> String {
    format!("{name}.base.json")
}

/// File name for a responsive viewport. The first viewport's file is the
/// mobile-first base; every later viewport file is an override.
pub fn viewport_file_name(name: &str, viewport: &str) -> String {
    format!("{name}.{viewport}.json")
}

/// Resolver document file name.
pub fn resolver_file_name(name: &str) -> String {
    format!("{name}.resolver.json")
}
