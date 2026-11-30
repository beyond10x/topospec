//! The `documents` section of the draft MetaSpec manifest `ci/pack-manifest.yaml` (story
//! `pack-manifest`, design § 22 R19), the recorded `metaspec pack check` of the pack
//! (`docs/pack-check.json`) and the page that tells a reader how to run MetaSpec over topospec
//! (`docs/metaspec-pack.md`). The gate does not run MetaSpec: each case states the rule of
//! MetaSpec 0.2.0 it holds the manifest to (`schema/metaspec-pack-1.schema.json`, tag 0.2.0).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::Value as Json;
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

fn texts(value: &Yaml) -> Vec<String> {
    value
        .as_sequence()
        .map(|items| {
            items
                .iter()
                .map(|item| item.as_str().unwrap_or("?").to_string())
                .collect()
        })
        .unwrap_or_default()
}

/// The one document class of the manifest.
fn class() -> Yaml {
    let manifest = yaml("ci/pack-manifest.yaml");
    let classes = manifest["documents"]
        .as_sequence()
        .expect("ci/pack-manifest.yaml holds a list `documents`");
    assert_eq!(
        classes.len(),
        1,
        "ci/pack-manifest.yaml: one document class"
    );
    classes[0].clone()
}

/// The blocks of `spec/`: the stem of each `<n>-<layer>/<block>.yaml`.
fn spec_blocks() -> BTreeSet<String> {
    let mut blocks = BTreeSet::new();
    let spec = repo().join("spec");
    for entry in std::fs::read_dir(&spec).expect("spec/ reads") {
        let path = entry.expect("an entry").path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let numbered = name
            .split_once('-')
            .is_some_and(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        if !path.is_dir() || !numbered {
            continue;
        }
        for file in std::fs::read_dir(&path).expect("a layer directory reads") {
            let file = file.expect("an entry").path();
            if file.extension().is_some_and(|e| e == "yaml") {
                blocks.insert(
                    file.file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned(),
                );
            }
        }
    }
    blocks
}

/// The edge types of `spec/`, the closed set `topospec.shared.EdgeType` (§ 7).
fn edge_types() -> Vec<String> {
    let shared = yaml("spec/0-foundation/shared.yaml");
    let types = shared["types"]
        .as_sequence()
        .expect("spec/0-foundation/shared.yaml holds `types`");
    let edge = types
        .iter()
        .find(|t| t["name"].as_str() == Some("topospec.shared.EdgeType"))
        .expect("topospec.shared.EdgeType is declared");
    texts(&edge["variants"])
}

/// The files a class path `<dir>/*.yaml` matches: MetaSpec's `*` does not cross a slash.
fn matched(glob: &str) -> Vec<String> {
    let (dir, pattern) = glob.rsplit_once('/').expect("a path with a directory");
    let suffix = pattern
        .strip_prefix('*')
        .expect("a pattern `*<suffix>`, the one form this manifest writes");
    let mut found: Vec<String> = std::fs::read_dir(repo().join(dir))
        .unwrap_or_else(|error| panic!("{dir} reads: {error}"))
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| path.is_file())
        .filter_map(|path| path.file_name().map(|n| n.to_string_lossy().into_owned()))
        .filter(|name| name.ends_with(suffix))
        .map(|name| format!("{dir}/{name}"))
        .collect();
    found.sort();
    found
}

/// The class reads the b10x projection (R16) as a parts/links document: its name key is the
/// projection's `ecosystem`, a capability or contract sits in the part its `in` names, and the
/// projection's `source` (the digest) is left unread on purpose. MetaSpec 0.2.0 refuses a
/// `formats` key, so the class holds none.
#[test]
fn the_document_class_reads_the_b10x_projection_as_parts_links() {
    let class = class();
    assert_eq!(class["class"].as_str(), Some("ecosystem"));
    assert!(
        class["title"].as_str().is_some_and(|t| !t.is_empty()),
        "the class has a title"
    );
    assert_eq!(texts(&class["paths"]), ["fixtures/b10x/generated/*.yaml"]);
    assert_eq!(class["shape"].as_str(), Some("parts-links/1"));
    assert_eq!(class["name"].as_str(), Some("ecosystem"));
    assert_eq!(class["contain"]["in"].as_str(), Some("in"));
    assert_eq!(
        class["contain"].as_mapping().map(|m| m.len()),
        Some(1),
        "`contain` is `{{in: in}}` only"
    );
    assert_eq!(texts(&class["ignore"]), ["source"]);
    let keys: BTreeSet<&str> = class
        .as_mapping()
        .expect("the class is a mapping")
        .keys()
        .filter_map(Yaml::as_str)
        .collect();
    assert_eq!(
        keys,
        BTreeSet::from([
            "class", "title", "paths", "shape", "name", "contain", "ignore", "views"
        ]),
        "the keys of the class (MetaSpec 0.2.0 refuses `formats`)"
    );
}

/// Every file the class reads is a projection `topospec-graph/1`, and each of its top-level keys
/// is one MetaSpec reads (`format`, `summary`, `parts`, `links`, `border`, the name key) or one
/// the class ignores, so no document draws an `unread_key` finding. Without `formats` the glob
/// alone selects the documents, so this case is what keeps another file out of it.
#[test]
fn every_file_the_class_reads_is_a_projection_whose_keys_metaspec_reads() {
    let class = class();
    let name = class["name"].as_str().expect("a name key");
    let mut read: BTreeSet<String> = ["format", "summary", "parts", "links", "border", name]
        .iter()
        .map(|k| k.to_string())
        .collect();
    read.extend(texts(&class["ignore"]));
    let mut documents = Vec::new();
    for glob in texts(&class["paths"]) {
        documents.extend(matched(&glob));
    }
    assert_eq!(
        documents,
        ["fixtures/b10x/generated/b10x.topospec-graph.yaml"],
        "the class reads the b10x projection and nothing else"
    );
    for document in documents {
        let doc = yaml(&document);
        assert_eq!(
            doc["format"].as_str(),
            Some("topospec-graph/1"),
            "{document}"
        );
        assert!(
            doc[name].as_str().is_some_and(|n| !n.is_empty()),
            "{document}: the name key `{name}` holds a text"
        );
        for key in doc.as_mapping().expect("a mapping").keys() {
            let key = key.as_str().unwrap_or("?");
            assert!(
                read.contains(key),
                "{document}: `{key}` is neither read nor ignored by the class"
            );
        }
    }
}

/// The views are the edge families of § 7, in this order: each edge type of `spec/` is carried
/// by exactly one view, so no link of a document falls to an implicit `all` view.
const FAMILIES: [(&str, &[&str]); 4] = [
    (
        "build",
        &["build_depends_on", "test_depends_on", "contains"],
    ),
    (
        "contracts",
        &[
            "uses_contract",
            "requires_capability",
            "provides_capability",
            "realizes",
            "governed_by",
        ],
    ),
    (
        "runtime",
        &[
            "runtime_calls",
            "publishes_event",
            "subscribes_event",
            "deploys_on",
        ],
    ),
    ("lineage", &["supersedes", "generated_from"]),
];

#[test]
fn the_views_are_the_edge_families_and_carry_each_edge_type_once() {
    let class = class();
    let views = class["views"]
        .as_sequence()
        .expect("the class holds a list `views`");
    let ids: Vec<&str> = views.iter().filter_map(|v| v["id"].as_str()).collect();
    assert_eq!(
        ids,
        FAMILIES.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
        "one view per edge family"
    );
    let mut carried = Vec::new();
    for (view, (id, family)) in views.iter().zip(FAMILIES) {
        assert!(
            view["title"].as_str().is_some_and(|t| !t.is_empty()),
            "view {id} has a title"
        );
        assert!(
            matches!(view["layout"].as_str(), Some("rows" | "nested" | "matrix")),
            "view {id}: a layout MetaSpec 0.2.0 draws"
        );
        assert_eq!(texts(&view["carries"]), family, "view {id} carries");
        carried.extend(texts(&view["carries"]));
    }
    let mut sorted = carried.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), carried.len(), "an edge type in two views");
    let mut expected = edge_types();
    expected.sort();
    assert_eq!(sorted, expected, "the views carry the edge types of spec/");
}

/// The build view draws one box per layer of the systems (the MetaSpec owner's answer 2: a row
/// key by part field is not there yet, so a view groups by the field with `collapse.groups`).
/// Every block a view names is a block of `spec/` that a part of the projection has, and `by`
/// names a field of such a part.
#[test]
fn the_build_view_groups_the_systems_by_layer() {
    let class = class();
    let build = &class["views"][0];
    assert_eq!(build["id"].as_str(), Some("build"));
    assert_eq!(build["layout"].as_str(), Some("rows"));
    let groups = build["collapse"]["groups"]
        .as_sequence()
        .expect("the build view collapses `groups`");
    assert_eq!(groups.len(), 1, "one group");
    assert_eq!(groups[0]["block"].as_str(), Some("system"));
    assert_eq!(groups[0]["by"].as_str(), Some("layer"));

    let blocks = spec_blocks();
    let projection = yaml("fixtures/b10x/generated/b10x.topospec-graph.yaml");
    let parts = projection["parts"].as_mapping().expect("parts");
    let mut named = Vec::new();
    for view in class["views"].as_sequence().expect("views") {
        named.extend(texts(&view["blocks"]));
        if let Some(groups) = view["collapse"]["groups"].as_sequence() {
            for group in groups {
                let block = group["block"].as_str().unwrap_or("?").to_string();
                if let Some(by) = group["by"].as_str() {
                    assert!(
                        parts.values().any(
                            |p| p["block"].as_str() == Some(block.as_str()) && !p[by].is_null()
                        ),
                        "no part of block {block} has the field {by}"
                    );
                }
                named.push(block);
            }
        }
    }
    for block in named {
        assert!(blocks.contains(&block), "{block} is no block of spec/");
        assert!(
            parts
                .values()
                .any(|p| p["block"].as_str() == Some(block.as_str())),
            "no part of the projection has the block {block}"
        );
    }
}

/// Every text of a JSON value.
fn json_strings<'a>(value: &'a Json, found: &mut Vec<&'a str>) {
    match value {
        Json::String(text) => found.push(text),
        Json::Array(items) => items.iter().for_each(|item| json_strings(item, found)),
        Json::Object(members) => members.iter().for_each(|(key, item)| {
            found.push(key);
            json_strings(item, found);
        }),
        _ => {}
    }
}

/// `docs/pack-check.json` is the recorded `metaspec pack check --json` over the manifest
/// (`metaspec-pack-check/1`): the pack loads with every section of the manifest, the one document
/// class among them, and no text of it is a path of the machine it ran on. Its name does not
/// start with `metaspec`: the pack directory holds no `metaspec*.json` (R13 (4)).
#[test]
fn the_recorded_pack_check_is_valid_and_holds_no_local_path() {
    let text = read("docs/pack-check.json");
    let check: Json = serde_json::from_str(&text).expect("docs/pack-check.json parses");
    assert_eq!(check["format"].as_str(), Some("metaspec-pack-check/1"));
    assert_eq!(check["valid"], Json::Bool(true), "the pack loads");
    assert_eq!(check["errors"], Json::Array(Vec::new()), "no error");
    assert_eq!(check["pack"].as_str(), Some("topospec"));
    let classes: Vec<&str> = check["documents"]
        .as_array()
        .expect("`documents` is a list")
        .iter()
        .filter_map(|d| d["class"].as_str())
        .collect();
    assert_eq!(classes, ["ecosystem"], "the recorded check read the class");

    let root = repo()
        .canonicalize()
        .expect("the repository root resolves")
        .display()
        .to_string();
    let mut strings = Vec::new();
    json_strings(&check, &mut strings);
    for string in strings {
        assert!(
            !string.starts_with('/') && !string.contains(&root) && !string.contains("/home/"),
            "docs/pack-check.json holds a local path: {string}"
        );
    }
}

/// `docs/metaspec-pack.md` builds MetaSpec from the tag the answers name and runs the two
/// commands of the story over this repository with this manifest.
#[test]
fn the_pack_page_builds_metaspec_from_its_tag_and_runs_it_over_topospec() {
    let page = read("docs/metaspec-pack.md");
    for needle in [
        "cargo install --locked --git https://github.com/beyond10x/metaspec --tag 0.2.0 metaspec",
        "metaspec pack check --manifest ci/pack-manifest.yaml --pack . --json",
        "metaspec docs build --manifest ci/pack-manifest.yaml --pack . --out",
        "pack-check.json",
    ] {
        assert!(
            page.contains(needle),
            "docs/metaspec-pack.md names `{needle}`"
        );
    }
}
