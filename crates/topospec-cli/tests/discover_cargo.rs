//! Command-line tests of `topospec discover --adapter cargo`, replaying recorded responses
//! (`--replay`), which makes no network request, and of the committed Cargo evidence of the
//! b10x fixture, `fixtures/b10x/observations/cargo.json`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;
use serde_yaml_ng::Value as Yaml;
use topospec_core::load::load_and_resolve_file;
use topospec_core::model::{BindingKind, EdgeType, EndpointKind};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("discover-cargo");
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

fn committed() -> Value {
    serde_json::from_str(
        &std::fs::read_to_string(root().join("fixtures/b10x/observations/cargo.json"))
            .expect("read fixtures/b10x/observations/cargo.json"),
    )
    .expect("the committed Cargo evidence is JSON")
}

/// The committed Cargo evidence is what the adapter makes of the recorded responses of the run
/// that wrote it, byte for byte.
#[test]
fn discover_replays_the_b10x_recording_to_the_committed_cargo_evidence() {
    let output_path = scratch("b10x-cargo.json");
    let output = topospec(&[
        "discover",
        "--adapter",
        "cargo",
        "--spec",
        "fixtures/b10x/ecosystem.yaml",
        "--observations",
        "fixtures/b10x/observations/github.json",
        "--replay",
        "fixtures/adapters/cargo/b10x",
        "--output",
        output_path.to_str().expect("a UTF-8 path"),
    ]);
    assert_eq!(output.status.code(), Some(0), "stderr: {}", stderr(&output));
    let written = std::fs::read_to_string(&output_path).expect("the output is written");
    let committed = std::fs::read_to_string(root().join("fixtures/b10x/observations/cargo.json"))
        .expect("read fixtures/b10x/observations/cargo.json");
    assert_eq!(written, committed);
}

/// The story's acceptance: the coverage section lists every Cargo package binding of
/// `fixtures/b10x/` as `found` at its pinned commit, the commit its locator names.
#[test]
fn every_b10x_package_binding_is_found_at_its_pinned_commit() {
    let topology = load_and_resolve_file(&root().join("fixtures/b10x/ecosystem.yaml"))
        .expect("the b10x fixture loads")
        .topology;
    let declared: BTreeMap<String, String> = topology
        .systems
        .iter()
        .flat_map(|s| &s.bindings)
        .filter(|b| b.kind == BindingKind::Package)
        .map(|b| (b.id.clone(), b.locator.clone()))
        .collect();
    assert_eq!(declared.len(), 31, "the README counts 31 package bindings");

    let evidence = committed();
    let listed: BTreeMap<String, &Value> = evidence["coverage"]["bindings"]
        .as_array()
        .expect("coverage.bindings")
        .iter()
        .map(|b| (b["binding"].as_str().expect("a binding ID").to_string(), b))
        .collect();
    assert_eq!(
        listed.keys().collect::<Vec<_>>(),
        declared.keys().collect::<Vec<_>>()
    );
    for (binding, locator) in &declared {
        let entry = listed[binding];
        assert_eq!(entry["status"], "found", "{binding}: {entry}");
        assert_eq!(entry["locator"], locator.as_str(), "{binding}");
        let commit = locator
            .split("/blob/")
            .nth(1)
            .and_then(|rest| rest.split('/').next())
            .expect("a pinned commit in the locator");
        assert_eq!(entry["revision"], commit, "{binding}");
    }
}

/// Every system of the fixture is covered, observed or not, and each declared build or test
/// relationship is listed with the observations that bear on it.
#[test]
fn the_b10x_coverage_names_every_system_and_build_relationship() {
    let topology = load_and_resolve_file(&root().join("fixtures/b10x/ecosystem.yaml"))
        .expect("the b10x fixture loads")
        .topology;
    let evidence = committed();
    let coverage = &evidence["coverage"];
    let systems: Vec<&str> = coverage["systems"]
        .as_array()
        .expect("coverage.systems")
        .iter()
        .map(|s| s["system"].as_str().expect("a system ID"))
        .collect();
    let mut declared: Vec<&str> = topology.systems.iter().map(|s| s.id.as_str()).collect();
    declared.sort();
    assert_eq!(systems, declared);
    for system in coverage["systems"].as_array().expect("coverage.systems") {
        let status = system["status"].as_str().expect("a status");
        assert!(
            status == "observed" || (status == "not-observed" && system["reason"].is_string()),
            "{system}"
        );
    }

    let relationships: Vec<&str> = coverage["relationships"]
        .as_array()
        .expect("coverage.relationships")
        .iter()
        .map(|r| r["relationship"].as_str().expect("a relationship ID"))
        .collect();
    let built: Vec<&str> = topology
        .relationships
        .iter()
        .filter(|r| {
            matches!(
                r.edge_type,
                EdgeType::BuildDependsOn | EdgeType::TestDependsOn
            )
        })
        .filter(|r| r.source.kind == EndpointKind::System && r.target.kind == EndpointKind::System)
        .map(|r| r.id.as_str())
        .collect();
    assert_eq!(relationships, built);
    assert!(coverage["unresolved"].is_array() && coverage["ambiguous"].is_array());
}

/// Every field the ESS `Observation` requires (`spec/5-evidence/observation.yaml`, every field
/// that is not `Optional`) is in each committed Cargo observation.
#[test]
fn every_required_field_of_the_ess_observation_is_in_the_cargo_observations() {
    let spec: Yaml = serde_yaml_ng::from_str(
        &std::fs::read_to_string(root().join("spec/5-evidence/observation.yaml"))
            .expect("read spec/5-evidence/observation.yaml"),
    )
    .expect("the model parses");
    let entity = spec["entities"]
        .as_sequence()
        .expect("entities")
        .iter()
        .find(|e| e["name"].as_str() == Some("topospec.observation.Observation"))
        .expect("the Observation entity");
    let required: Vec<&str> = entity["fields"]
        .as_sequence()
        .expect("fields")
        .iter()
        .filter(|f| {
            !f["type"]
                .as_str()
                .is_some_and(|t| t.starts_with("Optional<"))
        })
        .map(|f| f["name"].as_str().expect("a field name"))
        .collect();
    assert!(required.contains(&"assertion"), "{required:?}");

    let evidence = committed();
    let observations = evidence["observations"].as_array().expect("observations");
    assert!(!observations.is_empty());
    for observation in observations {
        let missing: Vec<&str> = required
            .iter()
            .copied()
            .filter(|field| observation.get(*field).is_none())
            .collect();
        assert!(
            missing.is_empty(),
            "{} lacks {missing:?}",
            observation["id"]
        );
        assert_eq!(
            observation["confidence"], "exact-manifest",
            "{}",
            observation["id"]
        );
        assert_eq!(observation["attribution"], "exact", "{}", observation["id"]);
    }
}

/// Each committed Cargo observation carries `artifact_digest`, `git-blob:` and the blob hash the
/// recorded tree of its repository lists for its manifest; registry dependencies are counted per
/// manifest in `coverage.registry`, not listed one by one.
#[test]
fn every_b10x_observation_carries_the_blob_hash_its_recorded_tree_lists() {
    let dir = root().join("fixtures/adapters/cargo/b10x");
    let responses: Value = serde_json::from_str(
        &std::fs::read_to_string(dir.join("responses.json")).expect("read responses.json"),
    )
    .expect("responses.json is JSON");
    let mut blobs: BTreeMap<(String, String), String> = BTreeMap::new();
    for response in responses["responses"].as_array().expect("responses") {
        let url = response["url"].as_str().expect("a URL");
        let Some(rest) = url.strip_prefix("https://api.github.com/repos/") else {
            continue;
        };
        let repository = rest.split("/git/trees/").next().expect("a repository");
        let body = response["body"].as_str().expect("a body file");
        let tree: Value =
            serde_json::from_str(&std::fs::read_to_string(dir.join(body)).expect("read the tree"))
                .expect("the tree is JSON");
        for entry in tree["tree"].as_array().expect("tree entries") {
            blobs.insert(
                (
                    repository.to_ascii_lowercase(),
                    entry["path"].as_str().expect("a path").to_string(),
                ),
                entry["sha"].as_str().expect("a sha").to_string(),
            );
        }
    }

    let evidence = committed();
    let observations = evidence["observations"].as_array().expect("observations");
    assert!(!observations.is_empty());
    for observation in observations {
        let repository = observation["source"]
            .as_str()
            .and_then(|s| s.strip_prefix("https://github.com/"))
            .expect("a GitHub source")
            .to_ascii_lowercase();
        let path = observation["assertion"]["path"].as_str().expect("a path");
        let sha = &blobs[&(repository, path.to_string())];
        assert_eq!(
            observation["artifact_digest"],
            format!("git-blob:{sha}"),
            "{}",
            observation["id"]
        );
    }

    let coverage = &evidence["coverage"];
    assert!(
        !coverage["registry"]
            .as_array()
            .expect("coverage.registry")
            .is_empty()
    );
    for listed in coverage["unexamined"]
        .as_array()
        .expect("coverage.unexamined")
    {
        assert_eq!(listed["reason"], "condition", "{listed}");
    }
}

/// The Cargo adapter needs the GitHub observations that pin each repository's commit.
#[test]
fn the_cargo_adapter_without_github_observations_exits_2() {
    let out = scratch("unused.json");
    let out = out.to_str().expect("a UTF-8 path");
    let spec = "fixtures/adapters/cargo/demo/ecosystem.yaml";
    let observations = "fixtures/adapters/cargo/demo/github.json";
    let replay = "fixtures/adapters/cargo/demo";
    for args in [
        vec![
            "discover",
            "--adapter",
            "cargo",
            "--spec",
            spec,
            "--output",
            out,
            "--replay",
            replay,
        ],
        vec![
            "discover",
            "--adapter",
            "cargo",
            "--spec",
            spec,
            "--observations",
            "fixtures/b10x/ecosystem.yaml",
            "--output",
            out,
            "--replay",
            replay,
        ],
        vec![
            "discover",
            "--adapter",
            "cargo",
            "--spec",
            spec,
            "--observations",
            observations,
            "--output",
            out,
            "--replay",
            replay,
            "--record",
            replay,
        ],
    ] {
        let output = topospec(&args);
        assert_eq!(
            output.status.code(),
            Some(2),
            "{args:?}: {}",
            stderr(&output)
        );
        assert!(!Path::new(out).exists(), "{args:?} wrote an output");
    }

    let output = topospec(&[
        "discover",
        "--adapter",
        "cargo",
        "--spec",
        spec,
        "--observations",
        observations,
        "--output",
        out,
        "--replay",
        replay,
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let written: Value =
        serde_json::from_str(&std::fs::read_to_string(out).expect("written")).expect("JSON");
    assert_eq!(written["schema"], "topospec-cargo-evidence/0.1");
}
