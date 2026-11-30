//! Tests of `topospec_core::project`: the parts/links projection `topospec-graph/1` of a resolved
//! topology (design § 13, § 22 R13; `docs/projection.md`) and the link IDs MetaSpec derives from
//! it, `<from>-><to>:<carries>` with `#<n>` on a repeat.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use topospec_core::load::{load_and_resolve_file, load_str};
use topospec_core::model::EndpointKind;
use topospec_core::project::{FORMAT, GraphDocument, derived_link_ids};
use topospec_core::resolve::{Resolved, resolve};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

fn resolved_file(name: &str) -> Resolved {
    let path = fixtures().join(name);
    load_and_resolve_file(&path).unwrap_or_else(|d| panic!("{}: {d:?}", path.display()))
}

fn resolved_text(text: &str) -> Resolved {
    let topology = load_str(text).unwrap_or_else(|d| panic!("does not load: {d:?}\n{text}"));
    resolve(&topology).unwrap_or_else(|d| panic!("does not resolve: {d:?}\n{text}"))
}

/// The projection as YAML, read back as a JSON value.
fn parsed(document: &GraphDocument) -> Value {
    serde_yaml_ng::from_str(&document.to_yaml()).expect("the projection is YAML")
}

const TWO_SYSTEMS: &str = "schema: topospec/0.1
ecosystem:
  id: demo
systems:
  - id: demo:a
    kind: library
    domain: systems
    lifecycle: experimental
    owner: demo:maintainers
    purpose: Hold a node
  - id: demo:b
    kind: library
    domain: systems
    lifecycle: experimental
    owner: demo:maintainers
    purpose: Hold another node
relationships:
  - id: demo:r3
    type: build_depends_on
    source: {kind: system, id: demo:a}
    target: {kind: system, id: demo:b}
  - id: demo:r2
    type: build_depends_on
    source: {kind: system, id: demo:a}
    target: {kind: system, id: demo:b}
    status: accepted
  - id: demo:r1
    type: runtime_calls
    source: {kind: system, id: demo:a}
    target: {kind: system, id: demo:b}
  - id: demo:r4
    type: build_depends_on
    source: {kind: system, id: demo:b}
    target: {kind: system, id: demo:a}
  - id: demo:r5
    type: build_depends_on
    source: {kind: system, id: demo:a}
    target: {kind: system, id: demo:b}
";

/// The acceptance of story `graph-projection`: two relationships of one type between the same
/// pair share a derived ID; the second in `links` (sorted by relationship ID) gets `#2`, the third
/// `#3`, and the first none, as MetaSpec numbers a repeat.
#[test]
fn links_sharing_a_derived_id_are_numbered() {
    let document = GraphDocument::project(&resolved_text(TWO_SYSTEMS));
    let relationships: Vec<&str> = document
        .links
        .iter()
        .map(|l| l.relationship.as_str())
        .collect();
    assert_eq!(
        relationships,
        ["demo:r1", "demo:r2", "demo:r3", "demo:r4", "demo:r5"]
    );
    assert_eq!(
        derived_link_ids(&document.links),
        [
            "demo:a->demo:b:runtime_calls",
            "demo:a->demo:b:build_depends_on",
            "demo:a->demo:b:build_depends_on#2",
            "demo:b->demo:a:build_depends_on",
            "demo:a->demo:b:build_depends_on#3",
        ]
    );
    let by_relationship = document.link_ids();
    assert_eq!(
        by_relationship.get("demo:r3").map(String::as_str),
        Some("demo:a->demo:b:build_depends_on#2")
    );
    assert_eq!(by_relationship.len(), 5);
}

/// The derived IDs do not move when the authored file lists its relationships in another order.
#[test]
fn derived_link_ids_do_not_depend_on_the_authored_order() {
    let reordered = TWO_SYSTEMS
        .replace("demo:r3", "demo:rX")
        .replace("demo:r5", "demo:r3");
    let reordered = reordered.replace("demo:rX", "demo:r5");
    let a = GraphDocument::project(&resolved_text(TWO_SYSTEMS));
    let b = GraphDocument::project(&resolved_text(&reordered));
    assert_eq!(derived_link_ids(&a.links), derived_link_ids(&b.links));
    assert_eq!(a.to_yaml(), b.to_yaml());
}

/// The acceptance of story `graph-projection`: the committed projection of the b10x fixture is a
/// fresh projection of `fixtures/b10x/ecosystem.yaml`, byte for byte.
#[test]
fn the_b10x_projection_is_the_committed_file() {
    let resolved = resolved_file("b10x/ecosystem.yaml");
    let fresh = GraphDocument::project(&resolved).to_yaml();
    let committed =
        std::fs::read_to_string(fixtures().join("b10x/generated/b10x.topospec-graph.yaml"))
            .expect("fixtures/b10x/generated/b10x.topospec-graph.yaml");
    assert_eq!(fresh, committed);
}

#[test]
fn the_document_names_its_format_ecosystem_summary_and_source() {
    let resolved = resolved_file("b10x/ecosystem.yaml");
    let document = GraphDocument::project(&resolved);
    let value = parsed(&document);
    assert_eq!(FORMAT, "topospec-graph/1");
    assert_eq!(value["format"], json!("topospec-graph/1"));
    assert_eq!(value["ecosystem"], json!("beyond10x"));
    assert_eq!(
        value["summary"],
        json!("Incubate and graduate specification-native systems")
    );
    assert_eq!(
        value["source"],
        json!({"digest": resolved.topology.digest()})
    );
    let text = document.to_yaml();
    let keys: Vec<&str> = text
        .lines()
        .filter(|line| !line.starts_with([' ', '-']))
        .filter_map(|line| line.split(':').next())
        .collect();
    assert_eq!(
        keys,
        ["format", "ecosystem", "summary", "source", "parts", "links"]
    );
    let parts = value["parts"].as_object().expect("parts is a mapping");
    assert_eq!(parts.len(), 6);
    for (id, part) in parts {
        assert_eq!(part["block"], json!("system"), "{id}");
    }
    let links = value["links"].as_array().expect("links is a list");
    assert_eq!(links.len(), resolved.topology.relationships.len());
}

/// An ecosystem without a name is named by its ID; one without a purpose has no summary.
#[test]
fn an_unnamed_ecosystem_is_named_by_its_id_and_has_no_summary() {
    let document = GraphDocument::project(&resolved_text(TWO_SYSTEMS));
    let value = parsed(&document);
    assert_eq!(value["ecosystem"], json!("demo"));
    assert!(value.get("summary").is_none(), "{value}");
}

/// Every part block, the provider as `in`, every field of a part, and the ends of links: an alias
/// is the system it names, a capability or contract its own part, and an endpoint of another
/// specification `<kind> <id>`, an end no part has.
#[test]
fn parts_and_links_carry_blocks_providers_fields_and_plain_ends() {
    let value = parsed(&GraphDocument::project(&resolved_file(
        "validate/pass-references.yaml",
    )));
    assert_eq!(
        value["parts"],
        json!({
            "demo:alpha": {
                "block": "system",
                "kind": "runtime",
                "domain": "execution",
                "layer": "execution",
                "lifecycle": "validated",
                "owner": "demo:maintainers",
                "purpose": "Run confined work",
                "bindings": [],
            },
            "demo:alpha/api": {
                "block": "contract",
                "in": "demo:alpha",
                "kind": "package_api",
                "stability": "unstable",
                "reference": "alpha-api@0.1",
            },
            "demo:alpha/confined-execution": {
                "block": "capability",
                "in": "demo:alpha",
                "context": "execution",
            },
            "demo:beta": {
                "block": "system",
                "kind": "service",
                "domain": "infrastructure",
                "lifecycle": "incubating",
                "owner": "demo:maintainers",
                "purpose": "Place workloads",
                "bindings": [],
            },
        })
    );
    assert_eq!(
        value["links"],
        json!([
            {"from": "demo:beta", "to": "demo:alpha", "carries": "runtime_calls", "relationship": "demo:beta-calls-alpha"},
            {"from": "demo:beta", "to": "infrastructure cloud:cluster-a", "carries": "deploys_on", "relationship": "demo:beta-deploys"},
            {"from": "artifact pkg:beta-client", "to": "demo:beta", "carries": "generated_from", "relationship": "demo:beta-generated"},
            {"from": "demo:beta", "to": "authority org:platform-board", "carries": "governed_by", "relationship": "demo:beta-governed"},
            {"from": "demo:beta", "to": "demo:alpha/confined-execution", "carries": "requires_capability", "relationship": "demo:beta-requires-confinement"},
            {"from": "demo:beta", "to": "demo:alpha/api", "carries": "uses_contract", "relationship": "demo:beta-uses-alpha-api"},
        ])
    );
}

/// The keys of a part and a link come in one fixed order: `block`, `in`, then the fields in the
/// model's order; `from`, `to`, `carries`, `status`, `relationship`.
#[test]
fn keys_come_in_a_fixed_order() {
    let document = GraphDocument::project(&resolved_text(TWO_SYSTEMS));
    let text = document.to_yaml();
    assert!(
        text.contains(
            "  demo:a:\n    block: system\n    kind: library\n    domain: systems\n    lifecycle: experimental\n    owner: demo:maintainers\n    purpose: Hold a node\n    bindings: []\n"
        ),
        "{text}"
    );
    assert!(
        text.contains(
            "- from: demo:a\n  to: demo:b\n  carries: build_depends_on\n  status: accepted\n  relationship: demo:r2\n"
        ),
        "{text}"
    );
    assert!(
        text.starts_with("format: topospec-graph/1\necosystem: demo\nsource:\n"),
        "{text}"
    );
}

/// Text that YAML would read as another type or as structure reads back as the same text.
#[test]
fn text_that_yaml_would_misread_reads_back_unchanged() {
    let tricky = [
        "null",
        "true",
        "~",
        "0x1F",
        "1e3",
        "- a",
        "a: b",
        "a #b",
        "'q'",
        "\"q\"",
        "{x}",
        "@at",
        "*ref",
        "&anchor",
        "!tag",
        "%dir",
        " lead",
        "trail ",
        "line\nbreak",
        "tab\there",
    ];
    for text in tricky {
        let quoted = serde_json::to_string(text).expect("JSON string");
        let yaml = format!(
            "schema: topospec/0.1\necosystem:\n  id: demo\n  name: {quoted}\n  purpose: {quoted}\nsystems:\n  - id: demo:a\n    name: {quoted}\n    kind: library\n    domain: systems\n    lifecycle: experimental\n    owner: demo:maintainers\n    purpose: {quoted}\n"
        );
        let topology = load_str(&yaml).unwrap_or_else(|d| panic!("{text:?}: {d:?}"));
        let resolved = resolve(&topology).expect("resolves");
        let value = parsed(&GraphDocument::project(&resolved));
        assert_eq!(value["ecosystem"], json!(text), "{text:?}");
        assert_eq!(value["summary"], json!(text), "{text:?}");
        assert_eq!(value["parts"]["demo:a"]["name"], json!(text), "{text:?}");
        assert_eq!(value["parts"]["demo:a"]["purpose"], json!(text), "{text:?}");
    }
}

/// A system with bindings carries them as a field, each with its ID, kind and locator.
#[test]
fn a_systems_bindings_are_a_field_of_its_part() {
    let value = parsed(&GraphDocument::project(&resolved_file(
        "b10x/ecosystem.yaml",
    )));
    assert_eq!(
        value["parts"]["b10x:cloudspec"]["bindings"],
        json!([{
            "id": "b10x:cloudspec/repository",
            "kind": "repository",
            "locator": "https://github.com/beyond10x/cloudspec",
        }])
    );
}

/// A policy is neither a part nor a link: the projection draws the topology's parts and links, and
/// only its digest, the digest of the whole topology, covers the policies.
#[test]
fn policies_are_no_parts_or_links_and_only_the_digest_covers_them() {
    let resolved = resolved_file("b10x/ecosystem.yaml");
    assert!(
        !resolved.topology.policies.is_empty(),
        "the b10x fixture holds policies"
    );
    let mut without = resolved.clone();
    without.topology.policies.clear();
    let with = GraphDocument::project(&resolved);
    let bare = GraphDocument::project(&without);
    assert_eq!(with.parts, bare.parts);
    assert_eq!(with.links, bare.links);
    assert_eq!(with.source.digest, resolved.topology.digest());
    assert_ne!(with.source.digest, bare.source.digest);
}

/// The class of `project_adversary`: a link end is a plain ID only when it names a part of its own
/// endpoint kind (a system end after its aliases); every other end is `<kind> <id>`, which holds a
/// space and so is the key of no part. Every endpoint kind is tried against the ID of every part
/// block, an alias and an ID nothing declares. `resolve` refuses some of these ends (TS002), so the
/// topology is changed after it.
#[test]
fn a_link_end_is_a_part_only_when_the_part_has_its_kind() {
    let base = resolved_file("validate/pass-references.yaml");
    let ids = [
        "demo:alpha",
        "demo:alpha/confined-execution",
        "demo:alpha/api",
        "alpha",
        "demo:outside",
    ];
    for &kind in EndpointKind::ALL {
        for id in ids {
            let mut resolved = base.clone();
            let r = &mut resolved.topology.relationships[0];
            r.target.kind = kind;
            r.target.id = id.to_string();
            let relationship = r.id.clone();
            let document = GraphDocument::project(&resolved);
            let value = parsed(&document);
            let named = match kind {
                EndpointKind::System => resolved.aliases.get(id).map_or(id, String::as_str),
                _ => id,
            };
            let expected = if value["parts"][named]["block"] == json!(kind.as_str()) {
                named.to_string()
            } else {
                format!("{kind} {id}")
            };
            let link = document
                .links
                .iter()
                .find(|l| l.relationship == relationship)
                .expect("the changed link");
            assert_eq!(link.to, expected, "{kind} {id}");
            for l in &document.links {
                for end in [&l.from, &l.to] {
                    assert_eq!(
                        document.parts.contains_key(end.as_str()),
                        !end.contains(' '),
                        "{kind} {id}: end {end}"
                    );
                }
            }
        }
    }
}
