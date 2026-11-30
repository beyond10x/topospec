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
    "mio",
    "socket2",
    "hyper-util",
    "async-std",
    "smol",
    "async-net",
    "minreq",
    "attohttpc",
    "tungstenite",
    "hickory-resolver",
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
fn a_socket_crate_is_denied() {
    let metadata = metadata_of(&[
        ("topospec-core", &["mio", "socket2", "hyper-util"]),
        ("mio", &[]),
        ("socket2", &[]),
        ("hyper-util", &[]),
    ]);
    assert_eq!(
        denied_reached(&metadata, "topospec-core"),
        vec![
            "hyper-util".to_string(),
            "mio".to_string(),
            "socket2".to_string()
        ]
    );
}

/// `tests/fixtures/hidden-network`: `probe` reaches `tokio` only on Windows, `socket2` only off
/// Linux and `ureq` only with its feature `net`. All three are local path crates, so the check
/// needs no registry.
#[test]
fn a_network_crate_behind_a_platform_or_a_feature_is_found() {
    let manifest =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/hidden-network/Cargo.toml");
    assert_eq!(
        denied_reached(&cargo_metadata(&manifest), "probe"),
        vec![
            "socket2".to_string(),
            "tokio".to_string(),
            "ureq".to_string()
        ]
    );
}

/// `cargo metadata` of the workspace at `manifest`: every platform, every feature of the
/// workspace members, no network. The packages of other platforms are on disk because
/// `task test` runs `cargo fetch --locked` before the tests.
fn cargo_metadata(manifest: &Path) -> Value {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let output = Command::new(&cargo)
        .args(["metadata", "--format-version", "1", "--locked", "--offline"])
        .arg("--all-features")
        .arg("--manifest-path")
        .arg(manifest)
        .output()
        .expect("run cargo metadata");
    assert!(
        output.status.success(),
        "cargo metadata failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("cargo metadata is JSON")
}

#[test]
fn topospec_core_reaches_no_network_crate() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.toml");
    let metadata = cargo_metadata(&manifest);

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

/// The `std` modules the core must not name: `std::net` opens sockets, `std::process` starts
/// programs. Found in the source text with whitespace removed, also inside a `use std::{…}` group.
/// An alias of `std` (`use std as s;`) is not followed.
fn std_uses(text: &str) -> Vec<&'static str> {
    const FORBIDDEN: [&str; 2] = ["net", "process"];
    // Whitespace goes, except one space between two identifier characters (`use std`).
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    let chars: Vec<char> = text.chars().collect();
    let mut flat = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if !c.is_whitespace() {
            flat.push(c);
            continue;
        }
        let next = chars[i..].iter().find(|c| !c.is_whitespace());
        if flat.chars().next_back().is_some_and(ident)
            && next.is_some_and(|&c| ident(c))
            && !flat.ends_with(' ')
        {
            flat.push(' ');
        }
    }
    let text = flat;
    let mut named = BTreeSet::new();
    let mut rest = text.as_str();
    while let Some(at) = rest.find("std::") {
        let preceded_by_ident = rest[..at]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || c == '_');
        rest = &rest[at + "std::".len()..];
        if preceded_by_ident {
            continue;
        }
        let path = if let Some(group) = rest.strip_prefix('{') {
            let mut depth = 1;
            let end = group
                .char_indices()
                .find_map(|(i, c)| {
                    match c {
                        '{' => depth += 1,
                        '}' => depth -= 1,
                        _ => {}
                    }
                    (depth == 0).then_some(i)
                })
                .unwrap_or(group.len());
            // Only the first segment of each item of the group names a module of std.
            group[..end]
                .split(',')
                .filter_map(|item| item.split(':').next())
                .map(str::to_string)
                .collect::<Vec<_>>()
        } else {
            let end = rest
                .find(|c: char| !(c.is_alphanumeric() || c == '_'))
                .unwrap_or(rest.len());
            vec![rest[..end].to_string()]
        };
        for module in FORBIDDEN {
            if path.iter().any(|segment| segment == module) {
                named.insert(module);
            }
        }
    }
    FORBIDDEN
        .into_iter()
        .filter(|m| named.contains(m))
        .collect()
}

#[test]
fn the_source_scan_finds_std_net_and_std_process() {
    for (text, found) in [
        ("use std::net::TcpStream;", vec!["net"]),
        (
            "let c = std :: process :: Command::new(\"x\");",
            vec!["process"],
        ),
        ("use ::std::net;", vec!["net"]),
        ("use std::{io, net::UdpSocket};", vec!["net"]),
        (
            "use std::{\n    collections::{BTreeMap},\n    process,\n};",
            vec!["process"],
        ),
        ("use std::{net, process};", vec!["net", "process"]),
        ("use std::io;\nuse core::fmt;\nlet network = 1;", vec![]),
        ("use std::{io, network_like};", vec![]),
    ] {
        assert_eq!(std_uses(text), found, "in {text:?}");
    }
}

#[test]
fn topospec_core_src_names_no_std_net_or_process() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    let mut dirs = vec![src];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).expect("read src") {
            let path = entry.expect("dir entry").path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                files.push(path);
            }
        }
    }
    assert!(!files.is_empty(), "no source file under src/");
    let offending: Vec<String> = files
        .iter()
        .filter_map(|path| {
            let text = std::fs::read_to_string(path).expect("read source");
            let found = std_uses(&text);
            (!found.is_empty())
                .then(|| format!("{}: std::{}", path.display(), found.join(", std::")))
        })
        .collect();
    assert!(offending.is_empty(), "the core names: {offending:?}");
}
