//! Adversarial cases for story `cargo-evidence`: the Cargo adapter against what Cargo builds
//! (design § 10.2 "workspace manifests, dependency kinds"; the story's "one `build_depends_on`
//! observation per git or path dependency"). Each case replays the hand-written `demo` recording
//! with the `example-org/app` repository replaced by canned manifests; no network request.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use topospec_adapters::cargo::{Evidence, discover};
use topospec_adapters::http::{Replay, Response, Transport};
use topospec_core::load::load_and_resolve_file;
use topospec_core::observe::{Assertion, ObservationSet};

const OBSERVED_AT: &str = "2026-11-30T12:00:00Z";
const APP: &str = "example-org/app/1111111111111111111111111111111111111111";
const APP_TREE: &str = "https://api.github.com/repos/example-org/app/git/trees/1111111111111111111111111111111111111111?recursive=1";
const LIB: &str = "https://github.com/example-org/lib";

fn demo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/adapters/cargo/demo")
}

/// Answers a URL from `overrides` first, then from the recording.
struct Overlay {
    overrides: BTreeMap<String, Response>,
    replay: Replay,
}

impl Transport for Overlay {
    fn get(&mut self, url: &str, accept: &str) -> Result<Response, String> {
        match self.overrides.get(url) {
            Some(response) => Ok(response.clone()),
            None => self.replay.get(url, accept),
        }
    }
}

fn ok(body: &str) -> Response {
    Response {
        status: 200,
        headers: BTreeMap::new(),
        body: body.as_bytes().to_vec(),
    }
}

/// The demo run with the app repository's tree holding exactly `files` (path, manifest text).
fn app_with(files: &[(&str, &str)]) -> Evidence {
    let tree: Vec<serde_json::Value> = files
        .iter()
        .map(|(path, _)| serde_json::json!({"path": path, "type": "blob"}))
        .collect();
    let mut overrides = BTreeMap::from([(
        APP_TREE.to_string(),
        ok(&serde_json::json!({"tree": tree, "truncated": false}).to_string()),
    )]);
    for (path, text) in files {
        overrides.insert(
            format!("https://raw.githubusercontent.com/{APP}/{path}"),
            ok(text),
        );
    }
    let topology = load_and_resolve_file(&demo().join("ecosystem.yaml"))
        .expect("the demo ecosystem loads")
        .topology;
    let repositories = ObservationSet::from_json(
        &std::fs::read_to_string(demo().join("github.json")).expect("read the observations"),
    )
    .expect("the demo observations are valid");
    let mut transport = Overlay {
        overrides,
        replay: Replay::open(&demo()).expect("open the demo recording"),
    };
    discover(&topology, &repositories, &mut transport, OBSERVED_AT).expect("discovery succeeds")
}

/// `(path, locator)` of each observation that `demo:app` builds with `demo:lib`.
fn app_builds_with_lib(evidence: &Evidence) -> Vec<(String, String)> {
    evidence
        .observations
        .observations()
        .iter()
        .filter(|o| o.subject.id == "demo:app")
        .filter_map(|o| match &o.assertion {
            Assertion::BuildDependsOn(d) if d.target == "demo:lib" => {
                Some((d.path.clone(), d.locator.clone()))
            }
            _ => None,
        })
        .collect()
}

/// The manifests the coverage says were read of the app repository.
fn app_manifests(evidence: &Evidence) -> Vec<String> {
    evidence
        .coverage
        .systems
        .iter()
        .find(|s| s.system == "demo:app")
        .expect("demo:app is covered")
        .manifests
        .clone()
}

const MEMBER: &str = "[package]\nname = \"app-core\"\n";

/// Cargo makes every path dependency inside the workspace root a member, and builds it with its
/// own dependencies; the adapter reads only the `members` list, so the dependency of
/// `vendor/vendored` on another system's repository is never read.
#[test]
fn a_path_dependency_inside_the_workspace_is_read_as_cargo_builds_it() {
    let evidence = app_with(&[
        (
            "Cargo.toml",
            "[workspace]\nmembers = [\"crates/app-core\"]\n",
        ),
        (
            "crates/app-core/Cargo.toml",
            &format!(
                "{MEMBER}\n[dependencies]\nvendored = {{ path = \"../../vendor/vendored\" }}\n"
            ),
        ),
        (
            "vendor/vendored/Cargo.toml",
            &format!(
                "[package]\nname = \"vendored\"\n\n[dependencies]\nlib-core = {{ git = \"{LIB}\" }}\n"
            ),
        ),
    ]);
    assert!(
        app_manifests(&evidence).contains(&"vendor/vendored/Cargo.toml".to_string()),
        "manifests read: {:?}",
        app_manifests(&evidence)
    );
    assert_eq!(
        app_builds_with_lib(&evidence),
        [(
            "vendor/vendored/Cargo.toml".to_string(),
            "dependencies.lib-core".to_string()
        )]
    );
}

/// A path dependency into an excluded directory is not a member, but Cargo still builds it and
/// its dependencies (cortex's root depends on `generated/cortex-model` and `generated/spec-types`,
/// both excluded); the adapter lists the manifest `excluded from the workspace` and never reads
/// it.
#[test]
fn a_path_dependency_into_an_excluded_directory_is_built_with_its_dependencies() {
    let evidence = app_with(&[
        (
            "Cargo.toml",
            &format!(
                "[package]\nname = \"app\"\n\n[dependencies]\nmodel = {{ path = \"generated/model\" }}\n\n\
                 [workspace]\nmembers = []\nexclude = [\"generated/model\"]\n"
            ),
        ),
        (
            "generated/model/Cargo.toml",
            &format!(
                "[package]\nname = \"model\"\n\n[dependencies]\nlib-core = {{ git = \"{LIB}\" }}\n"
            ),
        ),
    ]);
    assert_eq!(
        app_builds_with_lib(&evidence),
        [(
            "generated/model/Cargo.toml".to_string(),
            "dependencies.lib-core".to_string()
        )]
    );
}

/// Cargo keeps a member listed explicitly in `members` even when it lies under an `exclude`
/// entry (an explicit member wins over an exclusion); the adapter drops it.
#[test]
fn an_explicit_member_under_an_excluded_directory_is_read() {
    let evidence = app_with(&[
        (
            "Cargo.toml",
            "[workspace]\nmembers = [\"crates/app-core\", \"extra/keep\"]\nexclude = [\"extra\"]\n",
        ),
        ("crates/app-core/Cargo.toml", MEMBER),
        (
            "extra/keep/Cargo.toml",
            &format!(
                "[package]\nname = \"keep\"\n\n[dependencies]\nlib-core = {{ git = \"{LIB}\" }}\n"
            ),
        ),
    ]);
    assert!(
        app_manifests(&evidence).contains(&"extra/keep/Cargo.toml".to_string()),
        "manifests read: {:?}",
        app_manifests(&evidence)
    );
    assert_eq!(
        app_builds_with_lib(&evidence),
        [(
            "extra/keep/Cargo.toml".to_string(),
            "dependencies.lib-core".to_string()
        )]
    );
}

/// `[patch.crates-io]` in the workspace root replaces a registry dependency by a git source
/// (substrate's root patches `axum` and `gix-pack` to paths in its tree). The adapter neither
/// reads nor records `[patch]`, so a dependency Cargo builds from another system's repository is
/// listed as a plain registry dependency with an empty source.
#[test]
fn a_patched_registry_dependency_carries_the_patch_source() {
    let evidence = app_with(&[
        (
            "Cargo.toml",
            &format!(
                "[workspace]\nmembers = [\"crates/app-core\"]\n\n[patch.crates-io]\nlib-core = {{ git = \"{LIB}\" }}\n"
            ),
        ),
        (
            "crates/app-core/Cargo.toml",
            &format!("{MEMBER}\n[dependencies]\nlib-core = \"1\"\n"),
        ),
    ]);
    let observed: Vec<Option<String>> = evidence
        .observations
        .observations()
        .iter()
        .filter(|o| o.subject.id == "demo:app")
        .filter_map(|o| match &o.assertion {
            Assertion::BuildDependsOn(d) if d.locator == "dependencies.lib-core" => {
                Some(d.source.git.clone())
            }
            _ => None,
        })
        .collect();
    let listed: Vec<(String, Option<String>)> = [
        &evidence.coverage.unexamined,
        &evidence.coverage.unresolved,
        &evidence.coverage.ambiguous,
    ]
    .into_iter()
    .flatten()
    .filter(|l| l.repository == "example-org/app" && l.locator == "dependencies.lib-core")
    .map(|l| (l.reason.clone(), l.source.git.clone()))
    .collect();
    let lib = Some(LIB.to_string());
    assert!(
        observed.contains(&lib) || listed.iter().any(|(_, git)| *git == lib),
        "lib-core is built from {LIB}; observed sources {observed:?}, listed {listed:?}"
    );
}
