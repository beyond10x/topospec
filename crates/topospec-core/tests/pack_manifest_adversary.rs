//! Adversarial cases of the `documents` section of `ci/pack-manifest.yaml` (story
//! `pack-manifest`, design § 22 R19): what MetaSpec 0.2.0 draws from the class, read against what
//! R19 and `docs/metaspec-pack.md` say it draws. The gate does not run MetaSpec; each case states
//! the rule of MetaSpec 0.2.0 it applies (its design, "Decided: block groups").

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_yaml_ng::Value as Yaml;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn yaml(relative: &str) -> Yaml {
    let path = repo().join(relative);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{} reads: {error}", path.display()));
    serde_yaml_ng::from_str(&text).unwrap_or_else(|error| panic!("{relative} parses: {error}"))
}

/// R19 (3) and `docs/metaspec-pack.md` say the build view collapses the systems "into one box per
/// `layer`". MetaSpec 0.2.0 makes a group from the parts of its block that sit in no region (no
/// part sits `in` them and they sit `in` no part), one box per value of `by`, and "a group of one
/// part stays a plain part, with no view". So a layer that holds one system of the projection
/// gets no box: the system is drawn bare beside the boxes, and the build view shows no layer for
/// it. Measured with `metaspec docs build` over the committed b10x projection: the build view
/// draws the boxes `system=semantics` and `system=execution` and the plain parts
/// `b10x:substrate` (primitives) and `b10x:cortex` (composition).
#[test]
fn every_layer_of_the_build_view_is_drawn_as_a_box() {
    let manifest = yaml("ci/pack-manifest.yaml");
    let class = &manifest["documents"][0];
    let build = class["views"]
        .as_sequence()
        .expect("views")
        .iter()
        .find(|v| v["id"].as_str() == Some("build"))
        .expect("a build view");
    let group = &build["collapse"]["groups"][0];
    let block = group["block"].as_str().expect("a grouped block");
    let by = group["by"].as_str().expect("a field `by`");
    let contain = class["contain"]["in"].as_str().expect("a contain field");

    let mut unboxed = Vec::new();
    for path in ["fixtures/b10x/generated/b10x.topospec-graph.yaml"] {
        let projection = yaml(path);
        let parts = projection["parts"].as_mapping().expect("parts");
        let hosts: BTreeSet<&str> = parts.values().filter_map(|p| p[contain].as_str()).collect();
        let mut members: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (id, part) in parts {
            let id = id.as_str().expect("a part id");
            let in_region = part[contain].as_str().is_some() || hosts.contains(id);
            if part["block"].as_str() != Some(block) || in_region {
                continue;
            }
            let value = part[by].as_str().unwrap_or("").to_string();
            members.entry(value).or_default().push(id.to_string());
        }
        for (value, ids) in members {
            if ids.len() < 2 {
                unboxed.push(format!("{path}: {by} {value:?} holds only {ids:?}"));
            }
        }
    }
    assert!(
        unboxed.is_empty(),
        "R19 (3) promises one box per {by} in the build view, but MetaSpec 0.2.0 keeps a group of \
         one part a plain part, so these layers get no box and their system shows no layer: {unboxed:#?}"
    );
}
