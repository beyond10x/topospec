//! Adversarial cases for story `github-inventory`: the GitHub adapter against the design it
//! cites (§ 6.6, § 10.2) and against its own documentation (`docs/observations.md`). Canned
//! responses only; no network request.

use std::collections::BTreeMap;

use topospec_adapters::github::discover;
use topospec_adapters::http::{Response, Transport};
use topospec_core::load::load_str;
use topospec_core::model::Topology;
use topospec_core::resolve::resolve;

const OBSERVED_AT: &str = "2026-11-30T12:00:00Z";

/// Answers from a map; a URL outside it is a transport error.
#[derive(Default)]
struct Canned {
    responses: BTreeMap<String, Response>,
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
        self.responses
            .get(url)
            .cloned()
            .ok_or_else(|| format!("no response for {url}"))
    }
}

fn topology(text: &str) -> Topology {
    let topology = load_str(text).expect("the ecosystem loads");
    resolve(&topology).expect("the ecosystem resolves");
    topology
}

fn system(id: &str, binding: &str, locator: &str) -> String {
    format!(
        "  - id: {id}
    kind: specification
    domain: systems
    lifecycle: incubating
    owner: demo:maintainers
    purpose: Define the nouns
    bindings:
      - id: {binding}
        kind: repository
        locator: {locator}
"
    )
}

fn ecosystem(systems: &[String]) -> String {
    format!(
        "schema: topospec/0.1\necosystem:\n  id: demo\n  name: Demo\nsystems:\n{}",
        systems.concat()
    )
}

const ALPHA: &str = r#"{"full_name": "example-org/alpha", "html_url": "https://github.com/example-org/alpha",
  "archived": false, "visibility": "public", "default_branch": "main"}"#;

/// Design § 6.6: bindings are many-to-many with systems, and "a repository observation must be
/// attributable to a system or marked ambiguous". The ESS `Observation` carries that as
/// `attribution` (`exact` or `ambiguous`, spec/0-foundation/shared.yaml). Two systems bound to
/// one repository (a monorepo) give two observations that each attribute the repository to one
/// system, with nothing to mark them ambiguous: docs/observations.md drops `attribution` on the
/// ground that "the GitHub adapter's observations are all exact reads of one repository each",
/// which this case shows is not the property § 6.6 asks about.
#[test]
fn a_repository_bound_to_two_systems_is_marked_ambiguous() {
    let topology = topology(&ecosystem(&[
        system(
            "demo:alpha",
            "demo:alpha/repository",
            "https://github.com/example-org/alpha",
        ),
        system(
            "demo:beta",
            "demo:beta/repository",
            "https://github.com/example-org/alpha",
        ),
    ]));
    let mut canned = Canned::default()
        .with(
            "https://api.github.com/users/example-org/repos?per_page=100",
            200,
            &[],
            &format!("[{ALPHA}]"),
        )
        .with(
            "https://api.github.com/repos/example-org/alpha/commits/main",
            200,
            &[],
            "1111111111111111111111111111111111111111",
        );
    let discovery = discover(&topology, &mut canned, OBSERVED_AT).expect("discovery succeeds");
    let json: serde_json::Value =
        serde_json::from_str(&discovery.observations.to_json()).expect("the JSON form parses");
    let observations = json["observations"].as_array().expect("observations");
    assert_eq!(observations.len(), 2, "{json:#}");
    for observation in observations {
        assert_eq!(
            observation.get("attribution").and_then(|a| a.as_str()),
            Some("ambiguous"),
            "a repository bound to two systems is attributed to one of them: {observation:#}"
        );
    }
}

/// docs/observations.md, step 2: "GitHub answers a renamed or transferred repository's old name"
/// with a redirect, and the adapter follows it. When the owner itself was renamed, the old
/// owner's listing (step 1) answers 404 while `/repos/<old owner>/<name>` still redirects to the
/// repository. The adapter ends the whole run on the listing's 404 instead of looking the
/// binding up, so a renamed owner fails every binding of the spec, not only its own.
#[test]
fn a_renamed_owner_is_followed_through_the_repository_lookup() {
    let topology = topology(&ecosystem(&[system(
        "demo:alpha",
        "demo:alpha/repository",
        "https://github.com/old-org/alpha",
    )]));
    let mut canned = Canned::default()
        .with(
            "https://api.github.com/users/old-org/repos?per_page=100",
            404,
            &[],
            r#"{"message": "Not Found"}"#,
        )
        .with(
            "https://api.github.com/repos/old-org/alpha",
            301,
            &[("location", "https://api.github.com/repositories/90001")],
            r#"{"message": "Moved Permanently"}"#,
        )
        .with(
            "https://api.github.com/repositories/90001",
            200,
            &[],
            &ALPHA.replace("example-org", "new-org"),
        )
        .with(
            "https://api.github.com/repos/new-org/alpha/commits/main",
            200,
            &[],
            "1111111111111111111111111111111111111111",
        );
    let discovery = discover(&topology, &mut canned, OBSERVED_AT)
        .unwrap_or_else(|error| panic!("the renamed owner's repository is observed: {error}"));
    let json = discovery.observations.to_json();
    assert!(json.contains("\"repository\": \"new-org/alpha\""), "{json}");
}
