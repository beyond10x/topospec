//! Tests of `topospec_adapters::cargo`: recorded responses under `fixtures/adapters/cargo/` (a
//! hand-written `demo` with every kind of dependency, a `build-script` repository and the live
//! `b10x` recording) and canned ones built here.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use topospec_adapters::cargo::{
    BindingStatus, COLLECTOR, CONFIDENCE, Error, Evidence, Listed, READ_KEYS, RelationshipStatus,
    SystemStatus, discover, trim_for_recording,
};
use topospec_adapters::http::{Replay, Response, Transport};
use topospec_core::load::load_and_resolve_file;
use topospec_core::model::{EndpointKind, Topology};
use topospec_core::observe::{
    Assertion, Attribution, DependencyAssertion, DependencySource, Observation, ObservationSet,
};

const OBSERVED_AT: &str = "2026-11-30T12:00:00Z";
const LIB_COMMIT: &str = "4444444444444444444444444444444444444444";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn case(name: &str) -> PathBuf {
    root().join("fixtures/adapters/cargo").join(name)
}

fn topology(path: &Path) -> Topology {
    load_and_resolve_file(path)
        .expect("the ecosystem loads")
        .topology
}

fn repositories(path: &Path) -> ObservationSet {
    ObservationSet::from_json(&std::fs::read_to_string(path).expect("read the observations"))
        .expect("the GitHub observations are valid")
}

fn run(name: &str) -> Evidence {
    discover(
        &topology(&case(name).join("ecosystem.yaml")),
        &repositories(&case(name).join("github.json")),
        &mut Replay::open(&case(name)).expect("open the recording"),
        OBSERVED_AT,
    )
    .expect("discovery succeeds")
}

fn dependency(observation: &Observation) -> (&'static str, &DependencyAssertion) {
    match &observation.assertion {
        Assertion::BuildDependsOn(d) => ("build_depends_on", d),
        Assertion::TestDependsOn(d) => ("test_depends_on", d),
        other => panic!("{}: not a dependency: {other:?}", observation.id),
    }
}

fn find<'a>(listed: &'a [Listed], locator: &str) -> &'a Listed {
    listed
        .iter()
        .find(|l| l.locator == locator)
        .unwrap_or_else(|| panic!("{locator} is not listed in {listed:#?}"))
}

/// Each git or path dependency that maps to one other system is one observation for the system
/// whose manifest declares it, with the manifest's path, the key path in it, its source and its
/// conditions; a dev-dependency is `test_depends_on`.
#[test]
fn a_dependency_on_one_other_system_is_observed_with_path_and_locator() {
    let evidence = run("demo");
    let observations = evidence.observations.observations();
    let ids: Vec<&str> = observations.iter().map(|o| o.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "cargo:demo:app/crates/app-core/Cargo.toml/dependencies.lib-core",
            "cargo:demo:app/crates/app-core/Cargo.toml/dependencies.shared",
            "cargo:demo:app/crates/app-core/Cargo.toml/dev-dependencies.lib-test",
            "cargo:demo:app/crates/app-core/Cargo.toml/target.-cfg-unix-.dependencies.lib-sys",
        ],
        "{observations:#?}"
    );
    for observation in observations {
        assert_eq!(observation.subject.kind, EndpointKind::System);
        assert_eq!(observation.subject.id, "demo:app");
        assert_eq!(observation.source, "https://github.com/example-org/app");
        assert_eq!(
            observation.revision,
            "1111111111111111111111111111111111111111"
        );
        assert_eq!(observation.collector, COLLECTOR);
        assert_eq!(observation.observed_at, OBSERVED_AT);
    }

    // Through the package binding demo:lib/package/lib-core.
    let (kind, lib_core) = dependency(&observations[0]);
    assert_eq!(kind, "build_depends_on");
    assert_eq!(
        lib_core,
        &DependencyAssertion {
            target: "demo:lib".to_string(),
            path: "crates/app-core/Cargo.toml".to_string(),
            locator: "dependencies.lib-core".to_string(),
            package: "app-core".to_string(),
            dependency: "lib-core".to_string(),
            source: DependencySource {
                git: Some("https://github.com/example-org/lib".to_string()),
                rev: Some(LIB_COMMIT.to_string()),
                ..DependencySource::default()
            },
            conditions: vec![],
            patch: None,
        }
    );

    // Inherited from [workspace.dependencies], renamed with `package`, through the repository
    // binding: no package binding names lib-shared.
    let (kind, shared) = dependency(&observations[1]);
    assert_eq!(kind, "build_depends_on");
    assert_eq!(shared.target, "demo:lib");
    assert_eq!(shared.dependency, "lib-shared");
    assert_eq!(
        shared.source,
        DependencySource {
            git: Some("https://github.com/example-org/lib".to_string()),
            tag: Some("v1".to_string()),
            ..DependencySource::default()
        }
    );

    // A dev-dependency; the URL ends in .git.
    let (kind, lib_test) = dependency(&observations[2]);
    assert_eq!(kind, "test_depends_on");
    assert_eq!(lib_test.target, "demo:lib");
    assert_eq!(lib_test.source.branch.as_deref(), Some("main"));

    // Behind a target condition: observed with the condition, and counted unexamined.
    let (kind, lib_sys) = dependency(&observations[3]);
    assert_eq!(kind, "build_depends_on");
    assert_eq!(lib_sys.locator, "target.'cfg(unix)'.dependencies.lib-sys");
    assert_eq!(lib_sys.conditions, ["target cfg(unix)"]);
    let unexamined = find(
        &evidence.coverage.unexamined,
        "target.'cfg(unix)'.dependencies.lib-sys",
    );
    assert_eq!(unexamined.conditions, ["target cfg(unix)"]);
    assert_eq!(
        unexamined.observation.as_deref(),
        Some(observations[3].id.as_str())
    );
}

/// A dependency that maps to no system is listed `unresolved`, one that maps to several is listed
/// `ambiguous` (design § 6.6); neither is observed.
#[test]
fn unresolved_and_ambiguous_dependencies_are_listed_not_observed() {
    let coverage = run("demo").coverage;

    let other = find(&coverage.unresolved, "dependencies.other");
    assert_eq!(other.systems, ["demo:app"]);
    assert_eq!(
        other.source.git.as_deref(),
        Some("https://github.com/example-org/unknown")
    );
    let generated = find(&coverage.unresolved, "dependencies.gen");
    assert!(
        generated.reason.contains("target/generated/gen"),
        "{generated:?}"
    );
    let outside = find(&coverage.unresolved, "dependencies.outside");
    assert!(
        outside.reason.contains("leaves the repository"),
        "{outside:?}"
    );
    assert_eq!(coverage.unresolved.len(), 3, "{:#?}", coverage.unresolved);

    // The dependency names a repository bound to two systems.
    let pair = find(&coverage.ambiguous, "dependencies.pair");
    assert_eq!(pair.systems, ["demo:app"]);
    assert_eq!(pair.targets, ["demo:pair-a", "demo:pair-b"]);
    // The manifest is in a repository bound to two systems: its dependency's subject is ambiguous.
    let from_pair = coverage
        .ambiguous
        .iter()
        .find(|l| l.path == "Cargo.toml" && l.locator == "dependencies.lib-core")
        .expect("pair's dependency on lib is ambiguous");
    assert_eq!(from_pair.systems, ["demo:pair-a", "demo:pair-b"]);
    assert_eq!(from_pair.targets, ["demo:lib"]);
    assert_eq!(coverage.ambiguous.len(), 2, "{:#?}", coverage.ambiguous);
}

/// Registry dependencies are counted per manifest and per section (`dependencies`,
/// `dev-dependencies`, `build-dependencies`, a `[target.<cfg>]` table's in its section), not listed
/// by name: a registry name is not mapped to a system. Dependencies behind a feature or target
/// condition are listed unexamined with their conditions; a path dependency within its own system
/// is no edge. A system's `unexamined` count is its registry count plus its listed entries.
#[test]
fn registry_dependencies_are_counted_and_conditional_ones_listed_unexamined() {
    let coverage = run("demo").coverage;
    let counts: Vec<(&str, &str, usize, usize, usize)> = coverage
        .registry
        .iter()
        .map(|r| {
            (
                r.repository.as_str(),
                r.path.as_str(),
                r.dependencies,
                r.dev_dependencies,
                r.build_dependencies,
            )
        })
        .collect();
    assert_eq!(
        counts,
        [("example-org/app", "crates/app-core/Cargo.toml", 1, 0, 1)]
    );
    assert_eq!(coverage.registry[0].systems, ["demo:app"]);

    assert!(
        coverage.unexamined.iter().all(|l| l.reason == "condition"),
        "{:#?}",
        coverage.unexamined
    );
    let opt = find(&coverage.unexamined, "dependencies.opt");
    assert_eq!(opt.conditions, ["feature extra"]);
    assert_eq!(opt.dependency, "app-opt");
    assert_eq!(opt.observation, None);
    assert_eq!(coverage.unexamined.len(), 2, "{:#?}", coverage.unexamined);

    let app = coverage
        .systems
        .iter()
        .find(|s| s.system == "demo:app")
        .expect("demo:app is covered");
    assert_eq!(app.internal, 1, "{app:#?}");
    assert_eq!(app.unexamined, 4, "{app:#?}");
    for system in &coverage.systems {
        let Some(repository) = &system.repository else {
            continue;
        };
        let registry: usize = coverage
            .registry
            .iter()
            .filter(|r| &r.repository == repository && r.systems.contains(&system.system))
            .map(|r| r.dependencies + r.dev_dependencies + r.build_dependencies)
            .sum();
        let listed = coverage
            .unexamined
            .iter()
            .filter(|l| &l.repository == repository && l.systems.contains(&system.system))
            .count();
        assert_eq!(system.unexamined, registry + listed, "{system:#?}");
    }
}

/// Each observation carries `artifact_digest`, the Git blob hash of the manifest it was read
/// from, as the repository's tree lists it (design § 10.2 "artifact hashes").
#[test]
fn each_observation_carries_the_git_blob_hash_of_its_manifest() {
    let evidence = run("demo");
    let tree: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(case("demo").join("01.json")).expect("read the tree"),
    )
    .expect("the tree is JSON");
    let blobs: BTreeMap<&str, &str> = tree["tree"]
        .as_array()
        .expect("a tree")
        .iter()
        .map(|e| {
            (
                e["path"].as_str().expect("a path"),
                e["sha"].as_str().expect("a sha"),
            )
        })
        .collect();
    let observations = evidence.observations.observations();
    assert!(!observations.is_empty());
    for observation in observations {
        let (_, assertion) = dependency(observation);
        assert_eq!(
            observation.artifact_digest,
            Some(format!("git-blob:{}", blobs[assertion.path.as_str()])),
            "{}",
            observation.id
        );
    }
}

/// A manifest under a `repository_subpath` binding (design § 6.6) is attributed to that binding's
/// system exactly, as a path dependency into the subpath is; a manifest no subpath claims falls
/// back to the repository bindings, ambiguous when several systems bind the repository. Each
/// subpath binding has its own coverage entry; a locator of another form is not observed.
#[test]
fn a_manifest_under_a_subpath_binding_is_attributed_to_that_system_exactly() {
    let evidence = run("subpath");
    let observed: Vec<(&str, &str, &str, Attribution)> = evidence
        .observations
        .observations()
        .iter()
        .map(|o| {
            let (_, d) = dependency(o);
            (
                o.subject.id.as_str(),
                d.path.as_str(),
                d.target.as_str(),
                o.attribution,
            )
        })
        .collect();
    assert_eq!(
        observed,
        [
            (
                "sub:a",
                "crates/a/Cargo.toml",
                "sub:lib",
                Attribution::Exact
            ),
            ("sub:b", "crates/b/Cargo.toml", "sub:a", Attribution::Exact),
            (
                "sub:c",
                "crates/c/Cargo.toml",
                "sub:lib",
                Attribution::Exact
            ),
        ]
    );

    let coverage = &evidence.coverage;
    let x = coverage
        .ambiguous
        .iter()
        .find(|l| l.path == "tools/x/Cargo.toml")
        .expect("tools/x is claimed by no subpath");
    assert_eq!(x.systems, ["sub:a", "sub:b"]);
    assert_eq!(x.targets, ["sub:lib"]);
    assert_eq!(coverage.ambiguous.len(), 1, "{:#?}", coverage.ambiguous);

    let entries: Vec<(&str, Option<&str>, SystemStatus)> = coverage
        .systems
        .iter()
        .map(|s| (s.system.as_str(), s.binding.as_deref(), s.status))
        .collect();
    assert_eq!(
        entries,
        [
            ("sub:a", Some("sub:a/repository"), SystemStatus::Observed),
            ("sub:a", Some("sub:a/subpath"), SystemStatus::Observed),
            ("sub:b", Some("sub:b/repository"), SystemStatus::Observed),
            ("sub:b", Some("sub:b/subpath"), SystemStatus::Observed),
            ("sub:c", Some("sub:c/subpath"), SystemStatus::Observed),
            (
                "sub:lib",
                Some("sub:lib/repository"),
                SystemStatus::NotObserved
            ),
            (
                "sub:odd",
                Some("sub:odd/subpath"),
                SystemStatus::NotObserved
            ),
        ]
    );
    let c = &coverage.systems[4];
    assert_eq!(c.manifests, ["crates/c/Cargo.toml"]);
    assert_eq!(c.observations, 1);
    assert_eq!(c.repository.as_deref(), Some("example-org/mono"));
    let odd = &coverage.systems[6];
    assert!(
        odd.reason
            .as_deref()
            .is_some_and(|r| r.contains("/tree/<ref>/<path>")),
        "{odd:#?}"
    );
}

const APP_TREE: &str = "https://api.github.com/repos/example-org/app/git/trees/1111111111111111111111111111111111111111?recursive=1";
const APP_RAW: &str =
    "https://raw.githubusercontent.com/example-org/app/1111111111111111111111111111111111111111";
const LIB: &str = "https://github.com/example-org/lib";

/// The demo run with the app repository's tree holding exactly `files` (path, manifest text).
fn app_with(files: &[(&str, &str)]) -> Evidence {
    let tree: Vec<serde_json::Value> = files
        .iter()
        .map(|(path, _)| serde_json::json!({"path": path, "type": "blob"}))
        .collect();
    let mut overrides = BTreeMap::from([(
        APP_TREE.to_string(),
        response(
            200,
            &[],
            &serde_json::json!({"tree": tree, "truncated": false}).to_string(),
        ),
    )]);
    for (path, text) in files {
        overrides.insert(format!("{APP_RAW}/{path}"), response(200, &[], text));
    }
    let mut transport = Overlay {
        overrides,
        replay: Replay::open(&case("demo")).expect("open the recording"),
    };
    discover(
        &topology(&case("demo").join("ecosystem.yaml")),
        &repositories(&case("demo").join("github.json")),
        &mut transport,
        OBSERVED_AT,
    )
    .expect("discovery succeeds")
}

/// `(path, locator)` of each observation of `demo:app` on `demo:lib`.
fn app_on_lib(evidence: &Evidence) -> Vec<(String, String)> {
    evidence
        .observations
        .observations()
        .iter()
        .filter(|o| o.subject.id == "demo:app")
        .filter_map(|o| {
            let (_, d) = dependency(o);
            (d.target == "demo:lib").then(|| (d.path.clone(), d.locator.clone()))
        })
        .collect()
}

/// Cargo builds every path dependency with its own dependencies, from every dependency table
/// (`dependencies`, `dev-dependencies`, a `[target.<cfg>]` table, a workspace entry), transitively
/// and into excluded directories; a glob member under an `exclude` entry stays excluded (only a
/// member named in the list wins over `exclude`), and a manifest nothing reaches stays unread.
#[test]
fn every_path_dependency_is_read_with_its_dependencies_from_every_table() {
    let git = |name: &str| {
        format!(
            "[package]\nname = \"{name}\"\n\n[dependencies]\n{name}-lib = {{ git = \"{LIB}\" }}\n"
        )
    };
    let evidence = app_with(&[
        (
            "Cargo.toml",
            "[package]\nname = \"app\"\n\n[dependencies]\nmodel = { path = \"generated/model\" }\n\n\
             [dev-dependencies]\nfixture = { path = \"tests/fixture\" }\n\n\
             [target.'cfg(unix)'.dependencies]\nsys = { path = \"platform/sys\" }\n\n\
             [workspace]\nmembers = [\"crates/*\"]\nexclude = [\"generated\", \"crates/skip\"]\n\n\
             [workspace.dependencies]\nshared = { path = \"shared\" }\n",
        ),
        (
            "crates/app-core/Cargo.toml",
            "[package]\nname = \"app-core\"\n\n[dependencies]\nshared.workspace = true\n",
        ),
        ("crates/skip/Cargo.toml", &git("skip")),
        (
            "generated/model/Cargo.toml",
            "[package]\nname = \"model\"\n\n[dependencies]\ninner = { path = \"../inner\" }\n",
        ),
        ("generated/inner/Cargo.toml", &git("inner")),
        ("tests/fixture/Cargo.toml", &git("fixture")),
        ("platform/sys/Cargo.toml", &git("sys")),
        ("shared/Cargo.toml", &git("shared")),
        ("unrelated/Cargo.toml", &git("unrelated")),
    ]);
    let app = evidence
        .coverage
        .systems
        .iter()
        .find(|s| s.system == "demo:app")
        .expect("demo:app is covered");
    assert_eq!(
        app.manifests,
        [
            "Cargo.toml",
            "crates/app-core/Cargo.toml",
            "generated/inner/Cargo.toml",
            "generated/model/Cargo.toml",
            "platform/sys/Cargo.toml",
            "shared/Cargo.toml",
            "tests/fixture/Cargo.toml",
        ]
    );
    let unread: Vec<(&str, &str)> = app
        .unread
        .iter()
        .map(|u| (u.path.as_str(), u.reason.as_str()))
        .collect();
    assert_eq!(
        unread,
        [
            ("crates/skip/Cargo.toml", "excluded from the workspace"),
            ("unrelated/Cargo.toml", "not a workspace member"),
        ]
    );
    let paths: Vec<String> = app_on_lib(&evidence).into_iter().map(|(p, _)| p).collect();
    assert_eq!(
        paths,
        [
            "generated/inner/Cargo.toml",
            "platform/sys/Cargo.toml",
            "shared/Cargo.toml",
            "tests/fixture/Cargo.toml",
        ]
    );
}

/// `[patch.<source>]` of the workspace root is read and recorded: a patched dependency carries
/// the patch's source and the key path of the patch entry, a patch into another system's
/// repository is attributed as a git dependency is, a path patch is read with its dependencies,
/// and an unpatched registry dependency stays counted.
#[test]
fn a_patch_replaces_the_source_and_is_recorded() {
    let evidence = app_with(&[
        (
            "Cargo.toml",
            &format!(
                "[workspace]\nmembers = [\"crates/app-core\"]\n\n\
                 [patch.crates-io]\nlib-core = {{ git = \"{LIB}\", branch = \"next\" }}\n\n\
                 [patch.'https://github.com/Example-Org/unknown.git']\nother = {{ path = \"vendor/other\" }}\n"
            ),
        ),
        (
            "crates/app-core/Cargo.toml",
            "[package]\nname = \"app-core\"\n\n[dependencies]\nlib-core = \"1\"\nserde = \"1\"\n\
             other = { git = \"https://github.com/example-org/unknown\" }\n",
        ),
        (
            "vendor/other/Cargo.toml",
            &format!(
                "[package]\nname = \"other\"\n\n[dependencies]\nlib-shared = {{ git = \"{LIB}\" }}\n"
            ),
        ),
    ]);
    let lib_core = evidence
        .observations
        .observations()
        .iter()
        .map(dependency)
        .find(|(_, d)| d.locator == "dependencies.lib-core")
        .expect("lib-core is observed")
        .1;
    assert_eq!(lib_core.target, "demo:lib");
    assert_eq!(
        lib_core.source,
        DependencySource {
            git: Some(LIB.to_string()),
            branch: Some("next".to_string()),
            ..DependencySource::default()
        }
    );
    assert_eq!(lib_core.patch.as_deref(), Some("patch.crates-io.lib-core"));
    assert_eq!(
        app_on_lib(&evidence),
        [
            (
                "crates/app-core/Cargo.toml".to_string(),
                "dependencies.lib-core".to_string()
            ),
            (
                "vendor/other/Cargo.toml".to_string(),
                "dependencies.lib-shared".to_string()
            ),
        ]
    );
    // `other` is patched to a path in the app's own repository: internal, not unresolved.
    assert!(
        evidence.coverage.unresolved.is_empty(),
        "{:#?}",
        evidence.coverage.unresolved
    );
    let app = evidence
        .coverage
        .systems
        .iter()
        .find(|s| s.system == "demo:app")
        .expect("demo:app is covered");
    assert_eq!(app.internal, 1, "{app:#?}");
    assert_eq!(
        app.patches,
        [
            "patch.'https://github.com/Example-Org/unknown.git'.other",
            "patch.crates-io.lib-core",
        ]
    );
    let counts: Vec<(&str, usize)> = evidence
        .coverage
        .registry
        .iter()
        .map(|r| (r.path.as_str(), r.dependencies))
        .collect();
    assert_eq!(counts, [("crates/app-core/Cargo.toml", 1)]);
}

/// The coverage section names every system, observed or not and why, every manifest read and
/// every manifest of the tree left unread with the reason.
#[test]
fn coverage_names_each_system_and_why_it_was_not_observed() {
    let coverage = run("demo").coverage;
    let systems: BTreeMap<&str, _> = coverage
        .systems
        .iter()
        .map(|s| (s.system.as_str(), s))
        .collect();
    assert_eq!(
        systems.keys().copied().collect::<Vec<_>>(),
        [
            "demo:app",
            "demo:elsewhere",
            "demo:lib",
            "demo:pair-a",
            "demo:pair-b"
        ]
    );

    let app = systems["demo:app"];
    assert_eq!(app.status, SystemStatus::Observed);
    assert_eq!(
        app.manifests,
        [
            "Cargo.toml",
            "crates/app-core/Cargo.toml",
            "crates/app-opt/Cargo.toml"
        ]
    );
    let unread: Vec<(&str, &str)> = app
        .unread
        .iter()
        .map(|u| (u.path.as_str(), u.reason.as_str()))
        .collect();
    assert_eq!(
        unread,
        [
            ("crates/skip/Cargo.toml", "excluded from the workspace"),
            ("tests/fixture/Cargo.toml", "not a workspace member"),
        ]
    );
    assert_eq!(app.observations, 4);

    let lib = systems["demo:lib"];
    assert_eq!(lib.status, SystemStatus::NotObserved);
    assert_eq!(
        lib.reason.as_deref(),
        Some("no Cargo.toml at the repository root")
    );
    let elsewhere = systems["demo:elsewhere"];
    assert_eq!(elsewhere.status, SystemStatus::NotObserved);
    assert!(
        elsewhere
            .reason
            .as_deref()
            .is_some_and(|r| r.contains("no GitHub observation")),
        "{elsewhere:?}"
    );
    assert_eq!(systems["demo:pair-a"].status, SystemStatus::Observed);
    assert_eq!(systems["demo:pair-a"].ambiguous, 1);
}

/// Each Cargo package binding is read at the commit its locator pins: found when that manifest
/// names the package, `binding-not-found` with the reason otherwise.
#[test]
fn each_package_binding_is_found_or_not_at_its_pinned_commit() {
    let coverage = run("demo").coverage;
    let bindings: Vec<(&str, BindingStatus, Option<&str>)> = coverage
        .bindings
        .iter()
        .map(|b| (b.binding.as_str(), b.status, b.revision.as_deref()))
        .collect();
    assert_eq!(
        bindings,
        [
            (
                "demo:lib/package/lib-core",
                BindingStatus::Found,
                Some(LIB_COMMIT)
            ),
            (
                "demo:lib/package/lib-gone",
                BindingStatus::BindingNotFound,
                Some(LIB_COMMIT)
            ),
            (
                "demo:lib/package/lib-misnamed",
                BindingStatus::BindingNotFound,
                Some(LIB_COMMIT)
            ),
        ]
    );
    assert!(
        coverage.bindings[2]
            .reason
            .as_deref()
            .is_some_and(|r| r.contains("lib-core")),
        "{:?}",
        coverage.bindings[2]
    );
}

/// Each declared build or test relationship is listed with the observations that support it,
/// or as not observed.
#[test]
fn each_declared_build_or_test_relationship_is_observed_or_not() {
    let coverage = run("demo").coverage;
    let relationships: Vec<(&str, RelationshipStatus, usize)> = coverage
        .relationships
        .iter()
        .map(|r| (r.relationship.as_str(), r.status, r.observations.len()))
        .collect();
    assert_eq!(
        relationships,
        [
            (
                "demo:app-build-depends-on-lib",
                RelationshipStatus::Observed,
                3
            ),
            (
                "demo:app-test-depends-on-pair-a",
                RelationshipStatus::NotObserved,
                0
            ),
        ]
    );
}

/// Discovery reads manifests and never runs a build script: the fixture's build.rs writes a
/// marker beside itself when it runs.
#[test]
fn discovery_never_runs_a_build_script() {
    let marker = case("build-script").join("marker");
    assert!(!marker.exists(), "a marker is left from an earlier run");
    let evidence = run("build-script");
    assert!(!marker.exists(), "discovery ran build.rs");
    let tool = &evidence.coverage.systems[0];
    assert_eq!(tool.status, SystemStatus::Observed);
    assert_eq!(tool.manifests, ["Cargo.toml"]);
}

/// The JSON form round-trips; the observations in it are valid observations of the core.
#[test]
fn the_evidence_round_trips_through_its_json_form() {
    let evidence = run("demo");
    let json = evidence.to_json();
    assert!(json.ends_with("}\n"));
    let read = Evidence::from_json(&json).expect("the JSON form reads back");
    assert_eq!(read, evidence);
    assert_eq!(read.to_json(), json);
    for observation in read.observations.observations() {
        assert_eq!(observation.confidence, CONFIDENCE);
        assert_eq!(observation.attribution, Attribution::Exact);
        let _ = dependency(observation);
    }
}

/// Answers each URL from a map; any other URL is an error.
struct Canned(BTreeMap<String, Response>);

impl Transport for Canned {
    fn get(&mut self, url: &str, _accept: &str) -> Result<Response, String> {
        self.0
            .get(url)
            .cloned()
            .ok_or_else(|| format!("no canned response for {url}"))
    }
}

fn response(status: u16, headers: &[(&str, &str)], body: &str) -> Response {
    Response {
        status,
        headers: headers
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
        body: body.as_bytes().to_vec(),
    }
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

/// A manifest path holds characters outside the ID alphabet: the observation's ID replaces them
/// as it does in the locator, and the manifest's URL encodes them.
#[test]
fn a_manifest_path_outside_the_id_alphabet_gives_a_valid_id() {
    let app = "example-org/app/1111111111111111111111111111111111111111";
    let overrides = BTreeMap::from([
        (
            "https://api.github.com/repos/example-org/app/git/trees/1111111111111111111111111111111111111111?recursive=1".to_string(),
            response(
                200,
                &[],
                r#"{"tree": [{"path": "Cargo.toml", "type": "blob"},
                    {"path": "odd dir/Cargo.toml", "type": "blob"}], "truncated": false}"#,
            ),
        ),
        (
            format!("https://raw.githubusercontent.com/{app}/Cargo.toml"),
            response(200, &[], "[workspace]\nmembers = [\"odd dir\"]\n"),
        ),
        (
            format!("https://raw.githubusercontent.com/{app}/odd%20dir/Cargo.toml"),
            response(
                200,
                &[],
                "[package]\nname = \"odd\"\n\n[dependencies]\n\
                 lib-core = { git = \"https://github.com/example-org/lib\" }\n",
            ),
        ),
    ]);
    let mut transport = Overlay {
        overrides,
        replay: Replay::open(&case("demo")).expect("open the recording"),
    };
    let evidence = discover(
        &topology(&case("demo").join("ecosystem.yaml")),
        &repositories(&case("demo").join("github.json")),
        &mut transport,
        OBSERVED_AT,
    )
    .expect("discovery succeeds");
    let ids: Vec<&str> = evidence
        .observations
        .observations()
        .iter()
        .map(|o| o.id.as_str())
        .collect();
    assert_eq!(
        ids,
        ["cargo:demo:app/odd-dir/Cargo.toml/dependencies.lib-core"]
    );
    let (_, assertion) = dependency(&evidence.observations.observations()[0]);
    assert_eq!(assertion.path, "odd dir/Cargo.toml");
}

const TOOL_TREE: &str = "https://api.github.com/repos/example-org/tool/git/trees/5555555555555555555555555555555555555555?recursive=1";

fn canned(tree: Response) -> Result<Evidence, Error> {
    let name = "build-script";
    let mut transport = Canned(BTreeMap::from([(TOOL_TREE.to_string(), tree)]));
    discover(
        &topology(&case(name).join("ecosystem.yaml")),
        &repositories(&case(name).join("github.json")),
        &mut transport,
        OBSERVED_AT,
    )
}

/// A rate-limit response ends the run with an error that names the adapter; nothing is returned.
#[test]
fn a_rate_limit_ends_the_run() {
    let error = canned(response(
        403,
        &[
            ("x-ratelimit-remaining", "0"),
            ("x-ratelimit-reset", "1796022446"),
        ],
        "{}",
    ))
    .expect_err("a rate limit is an error");
    assert!(matches!(error, Error::RateLimited { .. }), "{error:?}");
    let message = error.to_string();
    assert!(
        message.starts_with("cargo: rate limit reached at "),
        "{message}"
    );
}

/// A tree the API cut short cannot show every workspace member: the run fails.
#[test]
fn a_truncated_tree_ends_the_run() {
    let error = canned(response(
        200,
        &[],
        r#"{"tree": [{"path": "Cargo.toml", "type": "blob"}], "truncated": true}"#,
    ))
    .expect_err("a truncated tree is an error");
    assert!(error.to_string().contains("truncated"), "{error}");
}

/// A recording keeps of a manifest only the keys the adapter reads, and of a tree only its
/// manifests.
#[test]
fn a_recording_keeps_only_what_the_adapter_reads() {
    let manifest = r#"
[package]
name = "x"
version = "1.2.3"
description = "dropped"

[lib]
path = "src/lib.rs"

[dependencies]
a = { git = "https://github.com/example-org/a", rev = "abc" }

[target.'cfg(unix)'.dependencies]
b = "1"

[target.'cfg(unix)'.lints]
dropped = true

[profile.dev]
debug = false

[patch.crates-io]
c = { git = "https://github.com/example-org/c" }
"#;
    let trimmed = String::from_utf8(trim_for_recording(manifest.as_bytes())).expect("UTF-8");
    assert!(trimmed.starts_with('#'), "{trimmed}");
    let table: toml::Table = toml::from_str(&trimmed).expect("the trim is TOML");
    let keys: Vec<&str> = table.keys().map(String::as_str).collect();
    assert_eq!(keys, ["dependencies", "package", "patch", "target"]);
    assert!(table["patch"]["crates-io"].get("c").is_some(), "{trimmed}");
    assert_eq!(table["package"].as_table().expect("a table").len(), 1);
    assert!(table["target"]["cfg(unix)"].get("lints").is_none());
    for key in table.keys() {
        assert!(READ_KEYS.contains(&key.as_str()), "{key}");
    }

    let tree = r#"{"sha": "x", "url": "u", "tree": [
        {"path": "Cargo.toml", "type": "blob", "sha": "1", "size": 3},
        {"path": "src/lib.rs", "type": "blob", "sha": "2", "size": 3},
        {"path": "crates", "type": "tree", "sha": "3"},
        {"path": "crates/a/Cargo.toml", "type": "blob", "sha": "4", "size": 3}
    ], "truncated": false}"#;
    let trimmed: serde_json::Value =
        serde_json::from_slice(&trim_for_recording(tree.as_bytes())).expect("JSON");
    assert_eq!(
        trimmed,
        serde_json::json!({
            "tree": [
                {"path": "Cargo.toml", "type": "blob", "sha": "1"},
                {"path": "crates/a/Cargo.toml", "type": "blob", "sha": "4"}
            ],
            "truncated": false
        })
    );
}

/// The live recording is small and trimmed: no body over 16 KiB, and each body, tree or
/// manifest, is what the trim keeps of it, so it holds only what the adapter reads.
#[test]
fn the_b10x_recording_is_small_and_trimmed() {
    let dir = case("b10x");
    let mut manifests = 0;
    for entry in std::fs::read_dir(&dir).expect("read the recording") {
        let path = entry.expect("an entry").path();
        if path
            .file_name()
            .is_some_and(|name| name == "responses.json")
        {
            continue;
        }
        let size = std::fs::metadata(&path).expect("metadata").len();
        assert!(size <= 16 * 1024, "{} is {size} bytes", path.display());
        let body = std::fs::read(&path).expect("read the body");
        assert_eq!(
            trim_for_recording(&body),
            body,
            "{} is not trimmed",
            path.display()
        );
        if body.starts_with(b"#") {
            manifests += 1;
        }
    }
    assert!(manifests > 0, "no manifest in the recording");
}
