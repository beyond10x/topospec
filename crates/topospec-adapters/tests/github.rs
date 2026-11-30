//! Tests of `topospec_adapters::github`: recorded responses under `fixtures/adapters/github/`
//! (two pages, a rate limit, a renamed repository) and canned ones built here.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use topospec_adapters::github::{COLLECTOR, Error, READ_FIELDS, discover, trim_for_recording};
use topospec_adapters::http::{Replay, Response, Transport};
use topospec_core::load::load_and_resolve_file;
use topospec_core::model::Topology;
use topospec_core::observe::{Assertion, RepositoryAssertion, Visibility};

const OBSERVED_AT: &str = "2026-11-30T12:00:00Z";

fn case(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/adapters/github")
        .join(name)
}

fn topology(name: &str) -> Topology {
    load_and_resolve_file(&case(name).join("ecosystem.yaml"))
        .expect("the case's ecosystem loads")
        .topology
}

fn replay(name: &str) -> Replay {
    Replay::open(&case(name)).expect("open the recording")
}

fn repository(assertion: &Assertion) -> &RepositoryAssertion {
    let Assertion::Repository(repository) = assertion else {
        panic!("not a repository assertion: {assertion:?}");
    };
    repository
}

#[test]
fn a_listing_on_two_pages_is_read_to_its_end() {
    let discovery = discover(
        &topology("paginated"),
        &mut replay("paginated"),
        OBSERVED_AT,
    )
    .expect("discovery succeeds");
    let observations = discovery.observations.observations();
    assert_eq!(observations.len(), 2, "{observations:#?}");

    let alpha = &observations[0];
    assert_eq!(alpha.id, "github:demo:alpha/repository");
    assert_eq!(alpha.subject.id, "demo:alpha");
    assert_eq!(alpha.revision, "1111111111111111111111111111111111111111");
    assert_eq!(alpha.source, "https://github.com/example-org/alpha");
    assert_eq!(alpha.collector, COLLECTOR);
    assert_eq!(alpha.observed_at, OBSERVED_AT);
    assert_eq!(
        repository(&alpha.assertion),
        &RepositoryAssertion {
            binding: "demo:alpha/repository".to_string(),
            locator: "https://github.com/example-org/alpha".to_string(),
            repository: "example-org/alpha".to_string(),
            visibility: Visibility::Public,
            archived: false,
            default_branch: "main".to_string(),
        }
    );

    // beta is on the second page only, archived, on branch trunk; its locator spells the owner
    // in another case and ends in .git.
    let beta = &observations[1];
    assert_eq!(beta.id, "github:demo:beta/repository");
    assert_eq!(beta.revision, "2222222222222222222222222222222222222222");
    let beta = repository(&beta.assertion);
    assert_eq!(beta.locator, "https://github.com/Example-Org/beta.git");
    assert_eq!(beta.repository, "example-org/beta");
    assert!(beta.archived);
    assert_eq!(beta.default_branch, "trunk");
}

#[test]
fn a_binding_not_on_github_is_skipped_and_named() {
    let discovery = discover(
        &topology("paginated"),
        &mut replay("paginated"),
        OBSERVED_AT,
    )
    .expect("discovery succeeds");
    assert_eq!(discovery.skipped.len(), 1, "{:?}", discovery.skipped);
    assert!(
        discovery.skipped[0].contains("demo:delta/repository")
            && discovery.skipped[0].contains("https://example.org/demo/delta"),
        "{:?}",
        discovery.skipped
    );
}

#[test]
fn a_rate_limit_response_is_an_adapter_failure_naming_the_reset() {
    let error = discover(
        &topology("rate-limited"),
        &mut replay("rate-limited"),
        OBSERVED_AT,
    )
    .expect_err("rate limited");
    assert_eq!(
        error,
        Error::RateLimited {
            url: "https://api.github.com/users/example-org/repos?per_page=100".to_string(),
            reset: Some("2026-11-30T12:00:00Z".to_string()),
        }
    );
    let message = error.to_string();
    assert!(message.starts_with("github: "), "{message}");
    assert!(message.contains("rate limit"), "{message}");
    assert!(message.contains("2026-11-30T12:00:00Z"), "{message}");
}

#[test]
fn a_renamed_repository_is_observed_under_its_new_name() {
    let discovery = discover(&topology("renamed"), &mut replay("renamed"), OBSERVED_AT)
        .expect("discovery succeeds");
    let observations = discovery.observations.observations();
    assert_eq!(observations.len(), 1);
    let gamma = &observations[0];
    assert_eq!(gamma.revision, "3333333333333333333333333333333333333333");
    assert_eq!(gamma.source, "https://github.com/example-org/gamma");
    let gamma = repository(&gamma.assertion);
    assert_eq!(gamma.locator, "https://github.com/example-org/old-gamma");
    assert_eq!(gamma.repository, "example-org/gamma");
    assert_eq!(gamma.default_branch, "trunk");
}

/// Answers from a map; a URL outside it is a transport error. Counts the requests.
#[derive(Default)]
struct Canned {
    responses: BTreeMap<String, Response>,
    requests: usize,
}

impl Canned {
    fn with(mut self, url: &str, status: u16, headers: &[(&str, &str)], body: &str) -> Self {
        let headers = headers
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        self.responses.insert(
            url.to_string(),
            Response {
                status,
                headers,
                body: body.as_bytes().to_vec(),
            },
        );
        self
    }
}

impl Transport for Canned {
    fn get(&mut self, url: &str, _accept: &str) -> Result<Response, String> {
        self.requests += 1;
        self.responses
            .get(url)
            .cloned()
            .ok_or_else(|| format!("no response for {url}"))
    }
}

const LISTING: &str = "https://api.github.com/users/example-org/repos?per_page=100";
const ALPHA: &str = r#"{"full_name": "example-org/alpha", "html_url": "https://github.com/example-org/alpha",
  "archived": false, "visibility": "public", "default_branch": "main"}"#;

#[test]
fn a_429_with_retry_after_is_a_rate_limit() {
    let mut canned = Canned::default().with(LISTING, 429, &[("retry-after", "60")], "{}");
    let error = discover(&topology("rate-limited"), &mut canned, OBSERVED_AT).expect_err("429");
    assert!(
        matches!(error, Error::RateLimited { reset: None, .. }),
        "{error:?}"
    );
}

#[test]
fn a_server_error_is_an_adapter_failure_naming_the_url_and_status() {
    let mut canned = Canned::default().with(LISTING, 502, &[], "bad gateway");
    let error = discover(&topology("rate-limited"), &mut canned, OBSERVED_AT).expect_err("502");
    let message = error.to_string();
    assert!(message.starts_with("github: "), "{message}");
    assert!(
        message.contains("502") && message.contains(LISTING),
        "{message}"
    );
}

#[test]
fn an_unrecorded_request_is_an_adapter_failure() {
    let error = discover(
        &topology("rate-limited"),
        &mut Canned::default(),
        OBSERVED_AT,
    )
    .expect_err("nothing recorded");
    assert!(matches!(error, Error::Transport { .. }), "{error:?}");
    assert!(error.to_string().contains(LISTING), "{error}");
}

#[test]
fn a_repository_the_api_does_not_show_is_not_found() {
    let mut canned = Canned::default().with(LISTING, 200, &[], "[]").with(
        "https://api.github.com/repos/example-org/alpha",
        404,
        &[],
        r#"{"message": "Not Found"}"#,
    );
    let error = discover(&topology("rate-limited"), &mut canned, OBSERVED_AT).expect_err("404");
    assert_eq!(
        error,
        Error::NotFound {
            binding: "demo:alpha/repository".to_string(),
            url: "https://api.github.com/repos/example-org/alpha".to_string(),
        }
    );
}

#[test]
fn a_head_that_is_not_a_commit_is_refused() {
    let mut canned = Canned::default()
        .with(LISTING, 200, &[], &format!("[{ALPHA}]"))
        .with(
            "https://api.github.com/repos/example-org/alpha/commits/main",
            200,
            &[],
            "not-a-commit",
        );
    let error = discover(&topology("rate-limited"), &mut canned, OBSERVED_AT).expect_err("bad sha");
    assert!(matches!(error, Error::Response { .. }), "{error:?}");
}

#[test]
fn a_link_or_redirect_off_the_api_is_refused() {
    let mut canned = Canned::default().with(
        LISTING,
        200,
        &[(
            "link",
            "<https://elsewhere.example/repos?page=2>; rel=\"next\"",
        )],
        "[]",
    );
    let error = discover(&topology("rate-limited"), &mut canned, OBSERVED_AT).expect_err("link");
    assert!(matches!(error, Error::Response { .. }), "{error:?}");

    let mut canned = Canned::default().with(LISTING, 200, &[], "[]").with(
        "https://api.github.com/repos/example-org/alpha",
        301,
        &[("location", "https://elsewhere.example/repositories/1")],
        "{}",
    );
    let error =
        discover(&topology("rate-limited"), &mut canned, OBSERVED_AT).expect_err("redirect");
    assert!(matches!(error, Error::Response { .. }), "{error:?}");
}

#[test]
fn a_redirect_loop_and_an_endless_listing_are_bounded() {
    let repo = "https://api.github.com/repos/example-org/alpha";
    let mut canned = Canned::default().with(LISTING, 200, &[], "[]").with(
        repo,
        301,
        &[("location", repo)],
        "{}",
    );
    let error = discover(&topology("rate-limited"), &mut canned, OBSERVED_AT).expect_err("loop");
    assert!(matches!(error, Error::Response { .. }), "{error:?}");
    assert!(canned.requests <= 10, "{} requests", canned.requests);

    let mut canned = Canned::default().with(
        LISTING,
        200,
        &[("link", &format!("<{LISTING}>; rel=\"next\""))],
        "[]",
    );
    let error = discover(&topology("rate-limited"), &mut canned, OBSERVED_AT).expect_err("endless");
    assert!(matches!(error, Error::Response { .. }), "{error:?}");
    assert!(canned.requests <= 1_000, "{} requests", canned.requests);
}

#[test]
fn a_recorded_body_keeps_only_the_fields_the_adapter_reads() {
    let repo = r#"{"id": 1, "name": "alpha", "full_name": "example-org/alpha",
      "html_url": "https://github.com/example-org/alpha", "archived": false,
      "visibility": "public", "default_branch": "main", "owner": {"login": "example-org"},
      "description": "words", "stargazers_count": 3}"#;
    let trimmed = |body: &str| -> serde_json::Value {
        serde_json::from_slice(&trim_for_recording(body.as_bytes())).expect("JSON stays JSON")
    };
    let expected: serde_json::Value = serde_json::from_str(ALPHA).expect("ALPHA is JSON");

    assert_eq!(trimmed(repo), expected);
    assert_eq!(
        trimmed(&format!("[{repo}, {repo}]")),
        serde_json::json!([expected, expected])
    );
    // A body that is not a repository or a listing of them is kept as it is.
    for kept in [
        "3333333333333333333333333333333333333333",
        r#"{"message": "Moved Permanently"}"#,
    ] {
        assert_eq!(trim_for_recording(kept.as_bytes()), kept.as_bytes());
    }
}

/// The fixtures stay small: no body over 16 KiB, and the recording of a live run holds only the
/// fields the adapter reads of each repository.
#[test]
fn the_recorded_fixtures_are_small_and_the_live_one_is_trimmed() {
    const MAX_FIXTURE_BODY: u64 = 16 * 1024;
    let root = case("");
    let mut bodies = 0;
    for dir in std::fs::read_dir(&root).expect("read fixtures/adapters/github") {
        let dir = dir.expect("a directory entry").path();
        for file in std::fs::read_dir(&dir).expect("read a recording") {
            let file = file.expect("a directory entry").path();
            let name = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name == "responses.json" || name == "ecosystem.yaml" {
                continue;
            }
            bodies += 1;
            let size = std::fs::metadata(&file).expect("stat a body").len();
            assert!(size <= MAX_FIXTURE_BODY, "{}: {size} bytes", file.display());
            if dir.ends_with("b10x") && name.ends_with(".json") {
                let body: serde_json::Value =
                    serde_json::from_slice(&std::fs::read(&file).expect("read a body"))
                        .expect("a JSON body");
                let repos = match body {
                    serde_json::Value::Array(repos) => repos,
                    repo => vec![repo],
                };
                for repo in repos {
                    let keys: Vec<&str> = repo
                        .as_object()
                        .expect("a repository object")
                        .keys()
                        .map(String::as_str)
                        .collect();
                    assert!(
                        keys.iter().all(|key| READ_FIELDS.contains(key)),
                        "{}: {keys:?}",
                        file.display()
                    );
                }
            }
        }
    }
    assert!(
        bodies >= 10,
        "{bodies} bodies found under {}",
        root.display()
    );
}
