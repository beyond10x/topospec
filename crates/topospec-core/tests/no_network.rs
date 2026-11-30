//! `topospec-core` does no network IO: no crate it depends on, directly or through others, is a
//! network crate. Read from `cargo metadata`, normal and build dependencies only.

use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::process::Command;

use serde_json::Value;

/// Crates that open network connections or exist to serve them.
const DENIED: &[&str] = &[
    "reqwest",
    "hyper",
    "ureq",
    "tokio",
    "h2",
    "rustls",
    "native-tls",
    "curl",
    "isahc",
    "surf",
];

/// The names of the crates `root` reaches through normal and build dependencies.
fn reached(metadata: &Value, root: &str) -> BTreeSet<String> {
    let names: HashMap<&str, &str> = metadata["packages"]
        .as_array()
        .expect("cargo metadata lists packages")
        .iter()
        .filter_map(|p| Some((p["id"].as_str()?, p["name"].as_str()?)))
        .collect();
    let nodes: HashMap<&str, &Value> = metadata["resolve"]["nodes"]
        .as_array()
        .expect("cargo metadata has a resolve graph")
        .iter()
        .filter_map(|n| Some((n["id"].as_str()?, n)))
        .collect();
    let root_id = names
        .iter()
        .find_map(|(id, name)| (*name == root).then_some(*id))
        .unwrap_or_else(|| panic!("{root} is not in the cargo metadata"));

    let mut seen = BTreeSet::from([root_id]);
    let mut queue = vec![root_id];
    while let Some(id) = queue.pop() {
        let deps = nodes
            .get(id)
            .and_then(|n| n["deps"].as_array())
            .into_iter()
            .flatten();
        for dep in deps {
            let shipped = dep["dep_kinds"].as_array().is_some_and(|kinds| {
                kinds
                    .iter()
                    .any(|k| k["kind"].is_null() || k["kind"] == "build")
            });
            if let (true, Some(pkg)) = (shipped, dep["pkg"].as_str())
                && seen.insert(pkg)
            {
                queue.push(pkg);
            }
        }
    }

    seen.into_iter()
        .filter(|id| *id != root_id)
        .filter_map(|id| names.get(id).map(|name| name.to_string()))
        .collect()
}

/// The denied crates `root` reaches through normal and build dependencies, sorted.
fn denied_reached(metadata: &Value, root: &str) -> Vec<String> {
    reached(metadata, root)
        .into_iter()
        .filter(|name| DENIED.contains(&name.as_str()))
        .collect()
}

fn metadata_of(packages: &[(&str, &[&str])]) -> Value {
    let ids: HashMap<&str, String> = packages
        .iter()
        .map(|(name, _)| (*name, format!("path+file:///{name}#0.1.0")))
        .collect();
    let packages_json: Vec<Value> = packages
        .iter()
        .map(|(name, _)| serde_json::json!({ "name": name, "id": ids[name] }))
        .collect();
    let nodes: Vec<Value> = packages
        .iter()
        .map(|(name, deps)| {
            let deps: Vec<Value> = deps
                .iter()
                .map(|dep| {
                    let (dep, kind) = match dep.split_once(':') {
                        Some((dep, kind)) => (dep, Value::String(kind.to_string())),
                        None => (*dep, Value::Null),
                    };
                    serde_json::json!({
                        "name": dep,
                        "pkg": ids[dep],
                        "dep_kinds": [{ "kind": kind, "target": null }],
                    })
                })
                .collect();
            serde_json::json!({ "id": ids[name], "deps": deps })
        })
        .collect();
    serde_json::json!({ "packages": packages_json, "resolve": { "nodes": nodes } })
}

#[test]
fn a_denied_crate_reached_through_another_is_found() {
    let metadata = metadata_of(&[
        ("topospec-core", &["serde", "helper"]),
        ("serde", &[]),
        ("helper", &["hyper"]),
        ("hyper", &["tokio"]),
        ("tokio", &[]),
    ]);
    assert_eq!(
        denied_reached(&metadata, "topospec-core"),
        vec!["hyper".to_string(), "tokio".to_string()]
    );
}

#[test]
fn a_build_dependency_counts_and_a_dev_dependency_does_not() {
    let metadata = metadata_of(&[
        ("topospec-core", &["builder:build", "tester:dev"]),
        ("builder", &["curl"]),
        ("curl", &[]),
        ("tester", &["reqwest"]),
        ("reqwest", &[]),
    ]);
    assert_eq!(
        denied_reached(&metadata, "topospec-core"),
        vec!["curl".to_string()]
    );
}

#[test]
fn topospec_core_reaches_no_network_crate() {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.toml");

    let version = Command::new(&cargo)
        .arg("-vV")
        .output()
        .expect("run cargo -vV");
    assert!(version.status.success(), "cargo -vV failed");
    let version = String::from_utf8(version.stdout).expect("cargo -vV prints UTF-8");
    let host = version
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .expect("cargo -vV names the host triple");

    let output = Command::new(&cargo)
        .args(["metadata", "--format-version", "1", "--locked"])
        .args(["--filter-platform", host])
        .arg("--manifest-path")
        .arg(&manifest)
        .output()
        .expect("run cargo metadata");
    assert!(
        output.status.success(),
        "cargo metadata failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: Value = serde_json::from_slice(&output.stdout).expect("cargo metadata is JSON");

    let reached = reached(&metadata, "topospec-core");
    for shipped in ["serde", "serde_json", "serde_yaml_ng", "sha2"] {
        assert!(
            reached.contains(shipped),
            "the walk does not reach {shipped}: {reached:?}"
        );
    }
    assert!(
        !reached.contains("proptest"),
        "the walk follows a dev-dependency: {reached:?}"
    );

    assert_eq!(
        denied_reached(&metadata, "topospec-core"),
        Vec::<String>::new()
    );
}
