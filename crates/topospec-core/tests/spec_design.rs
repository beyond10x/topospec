//! The ESS system in `spec/` against the design it types (docs/design/topospec-v0.1.md § 6.1,
//! § 6.3, § 7, § 11.1) and against the story's scope. Each expected value is a literal taken
//! from the design, read back from the resolved IR of the pinned `ess` release
//! (`ess specify inspect`), not from `spec/` itself.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

fn spec_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec")
}

/// The resolved IR of one declaration of `spec/`, run in `spec/` so that its `requires:` pin
/// decides the `ess` release.
fn inspect(name: &str) -> Value {
    let output = Command::new("ess")
        .current_dir(spec_dir())
        .args([
            "specify",
            "inspect",
            "--path",
            ".",
            "--format",
            "json",
            "--strict-requires",
            name,
        ])
        .output()
        .expect("the `ess` CLI runs (install the release spec/ess-inputs.yaml requires)");
    assert!(
        output.status.success(),
        "ess specify inspect {name} failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("ess specify inspect prints JSON")
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .expect("an array")
        .iter()
        .map(|v| v.as_str().expect("a string").to_string())
        .collect()
}

/// The 14 edge types of design § 7, in its order.
const EDGE_TYPES: [&str; 14] = [
    "build_depends_on",
    "test_depends_on",
    "uses_contract",
    "requires_capability",
    "provides_capability",
    "realizes",
    "runtime_calls",
    "publishes_event",
    "subscribes_event",
    "deploys_on",
    "contains",
    "governed_by",
    "supersedes",
    "generated_from",
];

/// `spec/` declares exactly the 14 edge types of § 7, and the negative example that claims to
/// copy them ("as spec/domains/topology.yaml declares them") does. Without this, a 15th edge
/// type such as `depends_on` added to `spec/` leaves every other test green: the negative
/// example only reads its own copy.
#[test]
fn edge_type_is_the_closed_set_of_section_7_in_spec_and_its_negative_example() {
    let spec = strings(&inspect("topospec.topology.EdgeType")["types"]["body"]["variants"]);
    assert_eq!(spec, EDGE_TYPES, "spec/ EdgeType is not the § 7 set");

    let path = spec_dir().join("negative/edge-type-outside-enumeration/domains/topology.yaml");
    let text = std::fs::read_to_string(&path).expect("the negative example reads");
    let doc: serde_yaml_ng::Value =
        serde_yaml_ng::from_str(&text).expect("the negative example parses");
    let edge = doc["types"]
        .as_sequence()
        .expect("types")
        .iter()
        .find(|t| t["name"].as_str() == Some("topospec.topology.EdgeType"))
        .expect("the negative example declares EdgeType");
    let copied: Vec<String> = edge["variants"]
        .as_sequence()
        .expect("variants")
        .iter()
        .map(|v| v.as_str().expect("a variant").to_string())
        .collect();
    assert_eq!(
        copied, spec,
        "the negative example's EdgeType is not the one spec/ declares"
    );
}

/// The System lifecycle is § 6.3's six values, spelled on the wire as § 6.3 spells them,
/// entered at `experimental` and moved by exactly the nine arrows of § 11.1.
#[test]
fn system_lifecycle_is_section_6_3_and_section_11_1() {
    let lifecycle = &inspect("topospec.topology.System")["entities"]["lifecycle"];
    assert_eq!(lifecycle["initial"], "Experimental");
    assert_eq!(strings(&lifecycle["terminal"]), ["Retired"]);

    let wire: BTreeSet<String> = lifecycle["naming"]
        .as_object()
        .expect("lifecycle naming")
        .values()
        .map(|n| n["wire"].as_str().expect("a wire name").to_string())
        .collect();
    let expected: BTreeSet<String> = [
        "experimental",
        "incubating",
        "validated",
        "graduated",
        "deprecated",
        "retired",
    ]
    .map(String::from)
    .into();
    assert_eq!(wire, expected, "the wire values are not § 6.3's");

    let mut arrows = BTreeSet::new();
    for transition in lifecycle["transitions"].as_array().expect("transitions") {
        let to = transition["to"].as_str().expect("to").to_string();
        for from in strings(&transition["from"]) {
            arrows.insert((from, to.clone()));
        }
    }
    let expected: BTreeSet<(String, String)> = [
        ("Experimental", "Incubating"),
        ("Incubating", "Validated"),
        ("Validated", "Graduated"),
        ("Experimental", "Retired"),
        ("Incubating", "Deprecated"),
        ("Validated", "Deprecated"),
        ("Graduated", "Deprecated"),
        ("Deprecated", "Retired"),
        ("Validated", "Incubating"),
    ]
    .map(|(f, t)| (f.to_string(), t.to_string()))
    .into();
    assert_eq!(arrows, expected, "the transitions are not § 11.1's");
}

/// The field names (identity and fields) of one entity of `spec/`.
fn field_names(entity: &str) -> BTreeSet<String> {
    let ir = inspect(entity);
    let entity = &ir["entities"];
    let mut names: BTreeSet<String> = entity["fields"]
        .as_array()
        .expect("fields")
        .iter()
        .map(|f| f["name"].as_str().expect("a field name").to_string())
        .collect();
    names.insert(
        entity["identity"]["name"]
            .as_str()
            .expect("an identity")
            .to_string(),
    );
    names
}

/// Each of the ten nouns the story scopes carries the required minimum of § 6.1, under the
/// field names `spec/` gives them (lifecycle is the System's ESS lifecycle, tested above).
#[test]
fn each_noun_carries_the_section_6_1_minimum_fields() {
    let minimum: [(&str, &[&str]); 10] = [
        (
            "Ecosystem",
            &["ecosystem_id", "schema_version", "policy_refs"],
        ),
        ("System", &["system_id", "kind", "purpose", "owner"]),
        ("Binding", &["binding_id", "system_id", "kind", "locator"]),
        (
            "Relationship",
            &["relationship_id", "source", "target", "type"],
        ),
        ("Capability", &["capability_id", "context", "provider"]),
        (
            "Contract",
            &["contract_id", "provider", "kind", "stability", "reference"],
        ),
        ("Policy", &["policy_id", "scope", "severity", "predicate"]),
        (
            "Exception",
            &[
                "exception_id",
                "policy_id",
                "scope",
                "rationale",
                "approval",
                "expiry",
            ],
        ),
        (
            "Observation",
            &["subject", "assertion", "source", "revision", "collector"],
        ),
        (
            "Change",
            &["change_id", "base_revision", "operations", "actor"],
        ),
    ];
    for (noun, fields) in minimum {
        let have = field_names(&format!("topospec.topology.{noun}"));
        for field in fields {
            assert!(
                have.contains(*field),
                "{noun} lacks `{field}` of § 6.1; it has {have:?}"
            );
        }
    }
}

/// The story leaves out "Domain, Layer, Component and Ownership beyond a reference field", so a
/// System keeps a reference to its domain and its layer (§ 6.3 classifies every system by
/// both; § 8 writes `domain:` and `layer:` on each system). The slice fixture gives each system
/// "kind, domain, layer, lifecycle, purpose", and the layer matrix (§ 9.3, TS004) reads the
/// layer of each system.
#[test]
fn system_keeps_a_reference_to_its_domain_and_its_layer() {
    let have = field_names("topospec.topology.System");
    for field in ["domain", "layer"] {
        assert!(
            have.contains(field),
            "System has no `{field}` reference field; it has {have:?}"
        );
    }
}
