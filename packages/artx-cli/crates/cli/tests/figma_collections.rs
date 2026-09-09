//! CLI regressions for a configured Figma collection that was renamed in the API.

use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const RESPONSE: &str = r#"{
  "status": 200, "error": false, "meta": {"variableCollections": {"collection-1": {
    "id": "collection-1", "name": "Color Semantics", "defaultModeId": "mode-1",
    "modes": [{"modeId": "mode-1", "name": "Default"}], "variableIds": []
  }}, "variables": {}}}"#;

const SENTINELS: &[(&str, &[u8])] = &[
    (
        "tokens/colors/colors.base.json",
        b"{\"sentinel\": \"dtcg\"}\n",
    ),
    (
        "build/colors/css/colors.css",
        b"/* keep existing CSS */\r\n",
    ),
    (
        "build/colors/manifest/colors.manifest.json",
        b"{\"sentinel\": \"manifest\"}\n",
    ),
];

struct Workdir(PathBuf);

impl Drop for Workdir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn serve_once(listener: TcpListener) {
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut stream = loop {
        assert!(Instant::now() < deadline, "mock accept timed out");
        match listener.accept() {
            Ok((stream, _)) => break stream,
            Err(error) if error.kind() == ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(10));
            }
            Err(error) => panic!("mock accept failed: {error}"),
        }
    };
    let timeout = Some(Duration::from_secs(2));
    stream.set_read_timeout(timeout).unwrap();
    stream.set_write_timeout(timeout).unwrap();
    let mut request = Vec::new();
    while !request.ends_with(b"\r\n\r\n") {
        assert!(Instant::now() < deadline && request.len() < 8192);
        let mut buffer = [0; 1024];
        let count = stream.read(&mut buffer).expect("read mock request");
        assert_ne!(count, 0, "incomplete mock request");
        request.extend_from_slice(&buffer[..count]);
    }
    let request = String::from_utf8(request).unwrap();
    assert!(request.starts_with("GET /v1/files/test-file/variables/local HTTP/1.1\r\n"));
    assert!(request
        .to_ascii_lowercase()
        .contains("x-figma-token: test-token\r\n"));
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        RESPONSE.len(),
        RESPONSE
    )
    .expect("write mock response");
}

fn run_cli(command: &str, existing_files: bool) -> Option<(Workdir, Output)> {
    // Match the adapter client test's behavior in sandboxes that prohibit local ports.
    let listener = match TcpListener::bind("127.0.0.1:0") {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("skipping {command} collection test: cannot bind a local port: {error}");
            return None;
        }
    };
    listener.set_nonblocking(true).unwrap();
    let address = listener.local_addr().unwrap();
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "artx-figma-collections-{}-{}-{unique}",
        std::process::id(),
        address.port()
    ));
    // Never reuse or remove a directory that predates this test.
    fs::create_dir(&path).unwrap();
    let dir = Workdir(path);
    fs::write(
        dir.0.join("artx.config.yaml"),
        format!(
            r#"settings:
  prefix: ds
  output: ./build
domains:
  colors:
    source:
      type: figma
      figma:
        file_key: test-file
        pat_env: ARTX_TEST_FIGMA_COLLECTIONS_PAT
        base_url: "http://{address}/v1"
        collection: "Color Primitives"
        tokens_dir: ./tokens/colors
    output:
      directory: colors
      filename: colors
      formats: [css, manifest]
    naming:
      static: "{{prefix}}-color-{{name}}"
    subject: color
"#
        ),
    )
    .unwrap();
    if existing_files {
        for (path, bytes) in SENTINELS {
            let path = dir.0.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        }
    }
    let server = thread::spawn(move || serve_once(listener));
    let mut child = Command::new(env!("CARGO_BIN_EXE_artx"))
        .args([command, "colors"])
        .current_dir(&dir.0)
        .env("ARTX_TEST_FIGMA_COLLECTIONS_PAT", "test-token")
        .env("NO_PROXY", "127.0.0.1")
        .env("no_proxy", "127.0.0.1")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn compiled artx CLI");
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut timed_out = false;
    while child.try_wait().unwrap().is_none() {
        if Instant::now() >= deadline {
            child.kill().expect("kill timed-out CLI");
            timed_out = true;
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }
    let output = child.wait_with_output().unwrap();
    server.join().expect("mock server failed");
    assert!(!timed_out, "{command} timed out: {output:?}");
    Some((dir, output))
}

fn assert_missing_collection(output: &Output) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        !output.status.success(),
        "unexpected success:\n{stdout}\n{stderr}"
    );
    for expected in [
        "configured Figma collection(s) [\"Color Primitives\"]",
        "not available in the API response",
        "Available collections: [\"Color Semantics\"]",
        "Update source.figma.collection or source.figma.collections to match the API names exactly.",
    ] {
        assert!(stderr.contains(expected), "missing {expected:?} in stderr:\n{stderr}");
    }
    let messages = format!("{stdout}\n{stderr}").to_ascii_lowercase();
    for misleading in ["connected", "build complete", "colors is valid"] {
        assert!(
            !messages.contains(misleading),
            "misleading success message:\n{stdout}\n{stderr}"
        );
    }
}

#[test]
fn failed_build_preserves_existing_dtcg_css_and_manifest() {
    let Some((dir, output)) = run_cli("build", true) else {
        return;
    };
    assert_missing_collection(&output);
    for (path, bytes) in SENTINELS {
        assert_eq!(
            fs::read(dir.0.join(path)).unwrap(),
            *bytes,
            "changed {path}"
        );
    }
}

#[test]
fn failed_build_creates_no_dtcg_or_output() {
    let Some((dir, output)) = run_cli("build", false) else {
        return;
    };
    assert_missing_collection(&output);
    for path in ["tokens", "build"] {
        assert!(!dir.0.join(path).exists(), "failed build created {path}");
    }
}

#[test]
fn validate_displays_missing_collection_cause() {
    let Some((_dir, output)) = run_cli("validate", false) else {
        return;
    };
    assert_missing_collection(&output);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Failed to fetch tokens from figma file 'test-file'"),
        "missing outer context alongside collection cause:\n{stderr}"
    );
}
