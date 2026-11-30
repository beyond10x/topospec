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

fn read(relative: &str) -> String {
    let path = repo().join(relative);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{} reads: {error}", path.display()))
}

fn yaml(relative: &str) -> Yaml {
    serde_yaml_ng::from_str(&read(relative))
        .unwrap_or_else(|error| panic!("{relative} parses: {error}"))
}

/// The rule R19 (3) and `docs/metaspec-pack.md` state for the build view, in their words.
const RULE: [&str; 2] = [
    "one box per `layer` that holds two or more systems",
    "a layer with one system shows that system without a layer box",
];

/// R19 (3) and `docs/metaspec-pack.md` say the build view draws one box per `layer` that holds two
/// or more systems, and a layer with one system shows that system without a layer box.
/// MetaSpec 0.2.0 makes a group from the parts of its block that sit in no region (no part sits
/// `in` them and they sit `in` no part), one box per value of `by`, and "a group of one part stays
/// a plain part, with no view". The case applies that rule to the groups the manifest's build view
/// collapses and holds the result to the documented rule over the systems of the projection: every
/// layer with two or more systems is a box of exactly those systems, every layer with one system
/// is a plain part. A build view without its collapse draws no box and fails here. Measured with
/// `metaspec docs build` over the committed b10x projection: the boxes `system=semantics` and
/// `system=execution` and the plain parts `b10x:substrate` (primitives) and `b10x:cortex`
/// (composition).
#[test]
fn every_layer_of_two_or_more_systems_is_a_box_and_a_layer_of_one_is_a_plain_part() {
    let manifest = yaml("ci/pack-manifest.yaml");
    let class = &manifest["documents"][0];
    let build = class["views"]
        .as_sequence()
        .expect("views")
        .iter()
        .find(|v| v["id"].as_str() == Some("build"))
        .expect("a build view");
    let groups: Vec<(String, String)> = build["collapse"]["groups"]
        .as_sequence()
        .map(|groups| {
            groups
                .iter()
                .map(|g| {
                    (
                        g["block"].as_str().unwrap_or("?").to_string(),
                        g["by"].as_str().unwrap_or("?").to_string(),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    let contain = class["contain"]["in"].as_str().expect("a contain field");

    let mut problems = Vec::new();
    for path in ["fixtures/b10x/generated/b10x.topospec-graph.yaml"] {
        let projection = yaml(path);
        let parts = projection["parts"].as_mapping().expect("parts");
        let hosts: BTreeSet<&str> = parts.values().filter_map(|p| p[contain].as_str()).collect();

        // What MetaSpec 0.2.0 draws: per group, a box for each value of `by` held by two or more
        // parts of the block that sit in no region; a value held by one part draws no box.
        let mut boxes: BTreeSet<(String, Vec<String>)> = BTreeSet::new();
        for (block, by) in &groups {
            let mut members: BTreeMap<String, Vec<String>> = BTreeMap::new();
            for (id, part) in parts {
                let id = id.as_str().expect("a part id");
                let in_region = part[contain].as_str().is_some() || hosts.contains(id);
                if part["block"].as_str() != Some(block.as_str()) || in_region {
                    continue;
                }
                let value = part[by.as_str()].as_str().unwrap_or("").to_string();
                members.entry(value).or_default().push(id.to_string());
            }
            for (value, ids) in members {
                if ids.len() >= 2 {
                    boxes.insert((value, ids));
                }
            }
        }
        let boxed: BTreeSet<&str> = boxes
            .iter()
            .flat_map(|(_, ids)| ids.iter().map(String::as_str))
            .collect();

        // The documented rule, over the systems of the projection by their `layer`.
        let mut layers: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (id, part) in parts {
            if part["block"].as_str() == Some("system") {
                let layer = part["layer"].as_str().unwrap_or("").to_string();
                layers
                    .entry(layer)
                    .or_default()
                    .push(id.as_str().expect("a part id").to_string());
            }
        }
        assert!(
            layers.values().any(|ids| ids.len() >= 2),
            "{path}: no layer holds two systems, so the rule is not exercised"
        );
        for (layer, ids) in &layers {
            if ids.len() >= 2 {
                if !boxes.contains(&(layer.clone(), ids.clone())) {
                    problems.push(format!(
                        "{path}: layer {layer:?} holds {ids:?} but the build view draws no box of them"
                    ));
                }
            } else if ids.iter().any(|id| boxed.contains(id.as_str())) {
                problems.push(format!(
                    "{path}: layer {layer:?} holds one system {ids:?}, drawn inside a box"
                ));
            }
        }
        for (value, ids) in &boxes {
            if layers.get(value) != Some(ids) {
                problems.push(format!(
                    "{path}: the build view draws a box {value:?} of {ids:?}, no layer of two or more systems"
                ));
            }
        }
    }

    for page in ["docs/metaspec-pack.md", "docs/design/topospec-v0.1.md"] {
        let text = read(page).split_whitespace().collect::<Vec<_>>().join(" ");
        for needle in RULE {
            if !text.contains(needle) {
                problems.push(format!("{page} does not state the rule: `{needle}`"));
            }
        }
    }
    assert!(
        problems.is_empty(),
        "the build view draws one box per layer of two or more systems and a layer of one system \
         as a plain part (MetaSpec 0.2.0 keeps a group of one part a plain part): {problems:#?}"
    );
}
