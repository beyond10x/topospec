//! Adversarial cases for story `github-inventory`: `topospec discover --adapter github` against
//! the exit codes and promises of its own documentation (`cmd/discover.rs`,
//! `docs/observations.md`). No network request: replays, and a port on the loopback interface
//! that refuses connections.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn scratch_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("observe_adversary")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create the scratch directory");
    dir
}

fn topospec(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_topospec"))
        .args(args)
        .current_dir(root())
        .output()
        .expect("run topospec")
}

/// `cmd/discover.rs`: "Exit codes (design § 12.2): 0 written; 2 invalid arguments, spec or
/// recording". A recording whose `recorded_at` is not a time is an invalid recording; the run
/// exits 4 and blames the API ("unexpected response from https://api.github.com"), because
/// `Replay::open` takes `recorded_at` unchecked and only the observation set refuses it.
#[test]
fn a_recording_with_a_malformed_recorded_at_exits_2() {
    let dir = scratch_dir("bad-recorded-at");
    let case = root().join("fixtures/adapters/github/paginated");
    for entry in std::fs::read_dir(&case).expect("read the paginated recording") {
        let path = entry.expect("a directory entry").path();
        let name = path.file_name().expect("a file name").to_owned();
        std::fs::copy(&path, dir.join(name)).expect("copy the recording");
    }
    let index = dir.join("responses.json");
    let text = std::fs::read_to_string(&index).expect("read responses.json");
    let bad = text.replace(
        "\"recorded_at\": \"2026-11-30T12:00:00Z\"",
        "\"recorded_at\": \"yesterday\"",
    );
    assert_ne!(bad, text, "the recording names its recorded_at");
    std::fs::write(&index, bad).expect("write responses.json");

    let output_path = dir.join("out.json");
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
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "stderr: {stderr}");
    assert!(!output_path.exists(), "an output was written");
}

/// docs/observations.md: requests are "sent without a credential", and a recording "keeps
/// nothing of the request" (`http.rs`: "so no credential can reach it"). `--api` accepts a base
/// URL with a user and password in it; that URL is then printed on stderr in every adapter
/// error, and a `--record` run writes it into each `url` of `responses.json`, the file the
/// documented workflow commits to this public repository. Port 1 on the loopback interface
/// refuses the connection, so the run ends at once.
#[test]
fn an_api_url_carrying_a_credential_is_refused() {
    let dir = scratch_dir("api-credential");
    let output_path = dir.join("out.json");
    let output = topospec(&[
        "discover",
        "--adapter",
        "github",
        "--spec",
        "fixtures/adapters/github/rate-limited/ecosystem.yaml",
        "--api",
        "https://user:not-a-real-secret@127.0.0.1:1",
        "--timeout",
        "2",
        "--output",
        output_path.to_str().expect("a UTF-8 path"),
    ]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "stderr: {stderr}");
}
