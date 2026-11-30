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

/// A copy of the recording `case` in a fresh directory `name`, its `responses.json` with `from`
/// replaced by `to` once.
fn edited_recording(name: &str, case: &str, from: &str, to: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("observe-recordings")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create the recording directory");
    for entry in std::fs::read_dir(root().join("fixtures/adapters/github").join(case))
        .expect("read the recording")
    {
        let path = entry.expect("a directory entry").path();
        std::fs::copy(&path, dir.join(path.file_name().expect("a file name")))
            .expect("copy the recording");
    }
    let index = dir.join("responses.json");
    let text = std::fs::read_to_string(&index).expect("read responses.json");
    let edited = text.replacen(from, to, 1);
    assert_ne!(edited, text, "{from:?} is not in the recording");
    std::fs::write(&index, edited).expect("write responses.json");
    dir
}

/// docs/observations.md: an invalid recording exits 2, and the message names the recording's
/// index and the JSON path of what is wrong in it, not the API.
#[test]
fn an_invalid_recording_exits_2_naming_the_file_and_the_json_path() {
    for (name, from, to, path) in [
        (
            "recorded-at",
            "\"recorded_at\": \"2026-11-30T12:00:00Z\"",
            "\"recorded_at\": \"yesterday\"",
            "$.recorded_at",
        ),
        ("missing-status", "\"status\": 200,", "", "$.responses[0]"),
        (
            "status-text",
            "\"status\": 200,",
            "\"status\": \"ok\",",
            "$.responses[0]",
        ),
        (
            "missing-recorded-at",
            "\"recorded_at\": \"2026-11-30T12:00:00Z\",",
            "",
            "$.recorded_at",
        ),
        (
            "unknown-key",
            "\"status\": 200,",
            "\"status\": 200, \"cookie\": \"x\",",
            "$.responses[0]",
        ),
    ] {
        let dir = edited_recording(name, "paginated", from, to);
        let output_path = scratch(&format!("invalid-recording-{name}.json"));
        let output = topospec(&[
            "discover",
            "--adapter",
            "github",
            "--spec",
            "fixtures/adapters/github/paginated/ecosystem.yaml",
            "--replay",
            dir.to_str().expect("a UTF-8 path"),
            "--output",
            output_path.to_str().expect("a UTF-8 path"),
        ]);
        let stderr = stderr(&output);
        assert_eq!(output.status.code(), Some(2), "{name}: stderr: {stderr}");
        assert!(
            stderr.contains(&format!("{}: {path}", dir.join("responses.json").display())),
            "{name}: stderr: {stderr}"
        );
        assert!(
            !stderr.contains("api.github.com"),
            "{name}: stderr: {stderr}"
        );
        assert!(!output_path.exists(), "{name}: an output was written");
    }
}

/// `--api` with a user or password in it is refused before any request, and no message echoes
/// the credential: an adapter error prints its URL, and a recording keeps every URL.
#[test]
fn an_api_url_with_user_information_exits_2_without_echoing_it() {
    let out = scratch("api-credential.json");
    let out = out.to_str().expect("a UTF-8 path");
    for api in [
        "https://user:hunter2-secret@127.0.0.1:1",
        "https://hunter2-secret@127.0.0.1:1",
        "https://user:hunter2-secret@api.example/?q=1",
        "http://user:hunter2-secret@127.0.0.1:1",
        "user:hunter2-secret@127.0.0.1:1",
    ] {
        let output = topospec(&[
            "discover",
            "--adapter",
            "github",
            "--spec",
            "fixtures/adapters/github/rate-limited/ecosystem.yaml",
            "--api",
            api,
            "--timeout",
            "2",
            "--output",
            out,
        ]);
        let stderr = stderr(&output);
        assert_eq!(output.status.code(), Some(2), "{api}: stderr: {stderr}");
        assert!(!stderr.contains("hunter2"), "{api}: stderr: {stderr}");
        assert!(!Path::new(out).exists(), "{api}: an output was written");
    }
}

/// The output is written beside its final name and renamed into place: a run that cannot
/// write leaves the previous file as it was, and a run that can leaves nothing else behind.
#[cfg(unix)]
#[test]
fn a_failed_write_leaves_the_previous_output_and_a_written_one_leaves_no_temporary_file() {
    use std::os::unix::fs::PermissionsExt;

    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("observe-atomic");
    if dir.exists() {
        let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755));
        std::fs::remove_dir_all(&dir).expect("clear the directory");
    }
    std::fs::create_dir_all(&dir).expect("create the directory");
    let output_path = dir.join("github.json");
    let run = || {
        topospec(&[
            "discover",
            "--adapter",
            "github",
            "--spec",
            "fixtures/adapters/github/paginated/ecosystem.yaml",
            "--replay",
            "fixtures/adapters/github/paginated",
            "--output",
            output_path.to_str().expect("a UTF-8 path"),
        ])
    };

    std::fs::write(&output_path, "previous\n").expect("write the previous output");
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555))
        .expect("make the directory read-only");
    let failed = run();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755))
        .expect("make the directory writable");
    assert_eq!(failed.status.code(), Some(4), "stderr: {}", stderr(&failed));
    assert_eq!(
        std::fs::read_to_string(&output_path).expect("read the output"),
        "previous\n"
    );

    let written = run();
    assert_eq!(
        written.status.code(),
        Some(0),
        "stderr: {}",
        stderr(&written)
    );
    let names: Vec<String> = std::fs::read_dir(&dir)
        .expect("read the directory")
        .map(|entry| {
            entry
                .expect("a directory entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(names, ["github.json"]);
    assert!(
        std::fs::read_to_string(&output_path)
            .expect("read the output")
            .contains("\"schema\": \"topospec-observations/0.1\"")
    );
}
