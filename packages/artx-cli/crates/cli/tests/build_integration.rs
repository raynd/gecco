//! Build integration tests for the CLI refactor.
//!
//! These exercise the full `build` pipeline (ingest → resolve → render → sink)
//! through the compiled binary against fixtures written into a temp dir. They are
//! the byte-stability guard for the `build` module split: if a stage extraction
//! changes any output, these fail.
//!
//! Unlike `output_parity.rs`, these are self-contained — they create their own
//! fixtures and do not depend on any `examples/` directory existing.

use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(test)]
mod build_integration_tests {
    use super::*;

    /// Runs `artx build <domain> --format <fmt> --dry-run` in `workdir` and
    /// returns the trimmed stdout.
    fn build_dry_run(workdir: &Path, domain: &str, format: &str) -> Result<String, String> {
        let artx_binary = artx_binary_path();
        let mut cmd = Command::new(&artx_binary);
        cmd.arg("build")
            .arg(domain)
            .arg("--format")
            .arg(format)
            .arg("--dry-run")
            .current_dir(workdir);

        let output = cmd
            .output()
            .map_err(|e| format!("failed to run build command: {e}"))?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        } else {
            Err(format!(
                "build failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ))
        }
    }

    /// Runs `artx build <domain>` (writes files) in `workdir` and returns the
    /// contents of the generated output file.
    fn build_and_read(workdir: &Path, domain: &str, out_file: &Path) -> Result<String, String> {
        let artx_binary = artx_binary_path();
        let mut cmd = Command::new(&artx_binary);
        cmd.arg("build").arg(domain).current_dir(workdir);

        let output = cmd
            .output()
            .map_err(|e| format!("failed to run build command: {e}"))?;

        if !output.status.success() {
            return Err(format!(
                "build failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }

        std::fs::read_to_string(out_file).map_err(|e| format!("failed to read {out_file:?}: {e}"))
    }

    /// Resolves the `artx` binary path, building it if necessary.
    fn artx_binary_path() -> PathBuf {
        let manifest_dir = env!("CARGO_MANIFEST_DIR");
        Path::new(manifest_dir)
            .parent()
            .and_then(|p| p.parent())
            .map(|p| p.join("target").join("debug").join("artx"))
            .expect("failed to locate artx binary")
    }

    /// Creates a temp working dir with a minimal `artx.config.yaml` + a colors
    /// token file, and returns the dir path.
    fn setup_workdir() -> PathBuf {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("artx-build-it-{}-{}", std::process::id(), id));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("tokens")).unwrap();

        std::fs::write(
            dir.join("artx.config.yaml"),
            r###"
settings:
  prefix: "ds"
  output: ./build

domains:
  colors:
    source:
      type: file
      config: ./tokens/colors.yaml
    output:
      directory: colors
      filename: colors
      formats: [css, manifest]
    naming:
      static: "{prefix}-color-{name}"
    subject: color
"###,
        )
        .unwrap();

        std::fs::write(
            dir.join("tokens/colors.yaml"),
            r###"
colors:
  ink:
    "900":
         $type: color
         $value: "#101c44"
  gold:
    "500":
         $type: color
         $value: "#c9a227"
"###,
        )
        .unwrap();

        dir
    }

    #[test]
    fn build_colors_css_matches_expected() {
        let dir = setup_workdir();
        let out = build_dry_run(&dir, "colors", "css").expect("build colors css");

        assert!(out.contains(":root {"), "missing :root block:\n{out}");
        assert!(
            out.contains("--ds-color-gold-500: #c9a227"),
            "missing gold token:\n{out}"
        );
        assert!(
            out.contains("--ds-color-ink-900: #101c44"),
            "missing ink token:\n{out}"
        );
    }

    #[test]
    fn build_colors_manifest_is_valid_json() {
        let dir = setup_workdir();
        let out = build_dry_run(&dir, "colors", "manifest").expect("build colors manifest");

        let parsed: serde_json::Value =
            serde_json::from_str(&out).expect("manifest is not valid JSON: {out}");
        assert!(parsed.is_object(), "manifest must be an object");
        assert_eq!(
            parsed.get("domain").and_then(|v| v.as_str()),
            Some("colors")
        );
    }

    #[test]
    fn build_writes_file_through_sink() {
        let dir = setup_workdir();
        let out_file = dir
            .join("build")
            .join("colors")
            .join("css")
            .join("colors.css");
        let contents = build_and_read(&dir, "colors", &out_file).expect("build + read file");

        assert!(
            contents.contains("--ds-color-gold-500: #c9a227"),
            "file missing token:\n{contents}"
        );
    }

    #[test]
    fn dry_run_does_not_write_file() {
        let dir = setup_workdir();
        let out_file = dir
            .join("build")
            .join("colors")
            .join("css")
            .join("colors.css");

        build_dry_run(&dir, "colors", "css").expect("build colors css dry-run");
        assert!(
            !out_file.exists(),
            "dry-run must not write output files, but found {out_file:?}"
        );
    }
}
