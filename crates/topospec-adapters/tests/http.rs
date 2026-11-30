//! Tests of `topospec_adapters::http`: the replay of a recording, and the timeouts of the live
//! transport against a stalled server on the loopback interface.

use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use topospec_adapters::http::{CONNECT_TIMEOUT, Live, REQUEST_TIMEOUT, Replay, Transport};

#[test]
fn a_live_request_to_a_stalled_server_ends_within_its_timeout() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind on the loopback interface");
    let port = listener.local_addr().expect("a local address").port();
    std::thread::spawn(move || {
        let mut held: Vec<TcpStream> = Vec::new();
        for stream in listener.incoming().flatten() {
            held.push(stream);
        }
    });
    let mut live = Live::with_timeout(Duration::from_secs(1));
    let started = Instant::now();
    let error = live
        .get(
            &format!("https://127.0.0.1:{port}/stalled"),
            "application/json",
        )
        .expect_err("a server that never answers");
    let elapsed = started.elapsed();
    assert!(error.contains("timeout"), "{error}");
    assert!(elapsed < Duration::from_secs(10), "took {elapsed:?}");
}

#[test]
fn the_live_transport_bounds_the_connection_and_the_request() {
    assert_eq!(CONNECT_TIMEOUT, Duration::from_secs(10));
    assert_eq!(REQUEST_TIMEOUT, Duration::from_secs(30));
    assert!(CONNECT_TIMEOUT <= REQUEST_TIMEOUT);
}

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
