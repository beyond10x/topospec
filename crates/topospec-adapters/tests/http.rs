//! Tests of `topospec_adapters::http`: the replay of a recording.

use std::path::{Path, PathBuf};

use topospec_adapters::http::{Replay, Transport};

fn case(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/adapters/github")
        .join(name)
}

#[test]
fn a_replay_answers_a_recorded_url_with_its_status_headers_and_body() {
    let mut replay = Replay::open(&case("renamed")).expect("open the recording");
    assert_eq!(replay.recorded_at(), "2026-11-30T12:00:00Z");
    let response = replay
        .get(
            "https://api.github.com/repos/example-org/old-gamma",
            "application/vnd.github+json",
        )
        .expect("a recorded URL");
    assert_eq!(response.status, 301);
    assert_eq!(
        response.header("location"),
        Some("https://api.github.com/repositories/90003")
    );
    assert!(
        String::from_utf8_lossy(&response.body).contains("Moved Permanently"),
        "{:?}",
        response.body
    );
}

#[test]
fn a_replay_refuses_a_url_it_has_no_recording_for() {
    let mut replay = Replay::open(&case("renamed")).expect("open the recording");
    let error = replay
        .get("https://api.github.com/repos/example-org/elsewhere", "*/*")
        .expect_err("not recorded");
    assert!(error.contains("example-org/elsewhere"), "{error}");
}

#[test]
fn a_directory_without_a_recording_is_refused() {
    let error = match Replay::open(&case("no-such-recording")) {
        Ok(_) => panic!("opened a recording that does not exist"),
        Err(error) => error,
    };
    assert!(error.contains("responses.json"), "{error}");
}
