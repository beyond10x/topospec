//! Command-line tests of what `topospec_core::observe` does: `topospec discover --adapter github`
//! replaying recorded responses (`--replay`), which makes no network request, and a live run
//! against a stalled server on the loopback interface, which leaves the machine neither.

use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, Instant};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("observe");
    std::fs::create_dir_all(&dir).expect("create the scratch directory");
    let path = dir.join(name);
    let _ = std::fs::remove_file(&path);
    path
}

fn topospec(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_topospec"))
        .args(args)
        .current_dir(root())
        .output()
        .expect("run topospec")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// A server on the loopback interface that accepts every connection and never answers: a
/// stalled API. Returns its `https://` base URL; the connections stay open for the test's life.
fn stalled_server() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind on the loopback interface");
    let port = listener.local_addr().expect("a local address").port();
    std::thread::spawn(move || {
        let mut held: Vec<TcpStream> = Vec::new();
        for stream in listener.incoming().flatten() {
            held.push(stream);
        }
    });
    format!("https://127.0.0.1:{port}")
}

/// A live run against an API that never answers ends with exit 4, naming the adapter and the
/// request, within its request timeout; nothing is written.
#[test]
fn a_stalled_api_exits_4_within_the_request_timeout() {
    let api = stalled_server();
    let output_path = scratch("stalled.json");
    let started = Instant::now();
    let output = topospec(&[
        "discover",
        "--adapter",
        "github",
        "--spec",
        "fixtures/adapters/github/rate-limited/ecosystem.yaml",
        "--api",
        &api,
        "--timeout",
        "2",
        "--output",
        output_path.to_str().expect("a UTF-8 path"),
    ]);
    let elapsed = started.elapsed();
    let stderr = stderr(&output);
    assert_eq!(output.status.code(), Some(4), "stderr: {stderr}");
    assert!(
        stderr.contains(&format!(
            "topospec discover: github: no response from {api}/users/example-org/repos?per_page=100"
        )),
        "stderr: {stderr}"
    );
    assert!(stderr.contains("timeout"), "stderr: {stderr}");
    assert!(elapsed < Duration::from_secs(15), "took {elapsed:?}");
    assert!(!output_path.exists(), "an output was written");
}

/// The committed b10x observations are what the adapter makes of the recorded responses of the
/// run that wrote them, byte for byte.
#[test]
fn discover_replays_the_b10x_recording_to_the_committed_observations() {
    let output_path = scratch("b10x-github.json");
    let output = topospec(&[
        "discover",
        "--adapter",
        "github",
        "--spec",
        "fixtures/b10x/ecosystem.yaml",
        "--replay",
        "fixtures/adapters/github/b10x",
        "--output",
        output_path.to_str().expect("a UTF-8 path"),
    ]);
    assert_eq!(output.status.code(), Some(0), "stderr: {}", stderr(&output));
    let written = std::fs::read_to_string(&output_path).expect("the output is written");
    let committed = std::fs::read_to_string(root().join("fixtures/b10x/observations/github.json"))
        .expect("read fixtures/b10x/observations/github.json");
    assert_eq!(written, committed);
}

#[test]
fn a_rate_limit_exits_4_naming_the_adapter_and_writes_nothing() {
    let output_path = scratch("rate-limited.json");
    let output = topospec(&[
        "discover",
        "--adapter",
        "github",
        "--spec",
        "fixtures/adapters/github/rate-limited/ecosystem.yaml",
        "--replay",
        "fixtures/adapters/github/rate-limited",
        "--output",
        output_path.to_str().expect("a UTF-8 path"),
    ]);
    let stderr = stderr(&output);
    assert_eq!(output.status.code(), Some(4), "stderr: {stderr}");
    assert!(
        stderr.contains("topospec discover: github: ") && stderr.contains("rate limit"),
        "stderr: {stderr}"
    );
    assert!(!output_path.exists(), "an output was written");
}

#[test]
fn a_skipped_binding_is_named_on_stderr_and_the_rest_is_written() {
    let output_path = scratch("paginated.json");
    let output = topospec(&[
        "discover",
        "--adapter",
        "github",
        "--spec",
        "fixtures/adapters/github/paginated/ecosystem.yaml",
        "--replay",
        "fixtures/adapters/github/paginated",
        "--output",
        output_path.to_str().expect("a UTF-8 path"),
    ]);
    let stderr = stderr(&output);
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    assert!(stderr.contains("demo:delta/repository"), "stderr: {stderr}");
    let written = std::fs::read_to_string(&output_path).expect("the output is written");
    assert!(
        written.contains("\"observed_at\": \"2026-11-30T12:00:00Z\""),
        "{written}"
    );
    assert_eq!(
        written.matches("\"type\": \"repository\"").count(),
        2,
        "{written}"
    );
}

#[test]
fn bad_arguments_and_a_bad_spec_exit_2() {
    let out = scratch("unused.json");
    let out = out.to_str().expect("a UTF-8 path");
    let spec = "fixtures/adapters/github/rate-limited/ecosystem.yaml";
    let replay = "fixtures/adapters/github/rate-limited";
    for args in [
        vec!["discover"],
        vec![
            "discover",
            "--adapter",
            "cargo",
            "--spec",
            spec,
            "--output",
            out,
        ],
        vec!["discover", "--spec", spec, "--output", out],
        vec!["discover", "--adapter", "github", "--output", out],
        vec!["discover", "--adapter", "github", "--spec", spec],
        vec![
            "discover",
            "--adapter",
            "github",
            "--spec",
            spec,
            "--output",
            out,
            "--replay",
            replay,
            "--record",
            replay,
        ],
        vec![
            "discover",
            "--adapter",
            "github",
            "--spec",
            spec,
            "--output",
            out,
            "--colour",
        ],
        vec![
            "discover",
            "--adapter",
            "github",
            "--spec",
            spec,
            "--output",
            out,
            "--api",
            "http://127.0.0.1:1",
        ],
        vec![
            "discover",
            "--adapter",
            "github",
            "--spec",
            spec,
            "--output",
            out,
            "--api",
            "https://api.example/?q=1",
        ],
        vec![
            "discover",
            "--adapter",
            "github",
            "--spec",
            spec,
            "--output",
            out,
            "--timeout",
            "0",
        ],
        vec![
            "discover",
            "--adapter",
            "github",
            "--spec",
            spec,
            "--output",
            out,
            "--timeout",
            "301",
        ],
        vec![
            "discover",
            "--adapter",
            "github",
            "--spec",
            spec,
            "--output",
            out,
            "--timeout",
            "2s",
        ],
        vec![
            "discover",
            "--adapter",
            "github",
            "--spec",
            "fixtures/validate/fail-TS001.yaml",
            "--output",
            out,
            "--replay",
            replay,
        ],
    ] {
        let output = topospec(&args);
        assert_eq!(
            output.status.code(),
            Some(2),
            "{args:?}: stderr: {}",
            stderr(&output)
        );
        assert!(!Path::new(out).exists(), "{args:?} wrote an output");
    }
}

#[test]
fn a_replay_directory_without_a_recording_exits_2() {
    let output_path = scratch("no-recording.json");
    let output = topospec(&[
        "discover",
        "--adapter",
        "github",
        "--spec",
        "fixtures/adapters/github/rate-limited/ecosystem.yaml",
        "--replay",
        "fixtures/adapters/github/no-such-recording",
        "--output",
        output_path.to_str().expect("a UTF-8 path"),
    ]);
    assert_eq!(output.status.code(), Some(2), "stderr: {}", stderr(&output));
}
