//! Adversarial cases for story `spec-review-fixes` (design § 22 R14): the ESS model in `spec/`
//! against the loader it claims to be a superset of, and against the mutation audit of the
//! pinned `ess` release.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;
use topospec_core::load::load_str;

fn spec_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec")
}

/// Runs one `ess` command in `spec/`, so that its `requires:` pin decides the release, and
/// returns its standard output parsed as JSON.
fn ess_json(args: &[&str]) -> Value {
    let output = Command::new("ess")
        .current_dir(spec_dir())
        .args(args)
        .output()
        .expect("the `ess` CLI runs (install the release spec/ess-inputs.yaml requires)");
    serde_json::from_slice(&output.stdout).unwrap_or_else(|e| {
        panic!(
            "ess {args:?} printed no JSON ({e}), exit {:?}:\n{}",
            output.status.code(),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

/// R14 says the loader reads a subset of the model, and docs/format.md lists only the model
/// fields the loader does not read. The reverse must hold too: every field of the ecosystem the
/// loader reads has a home in the ESS `Ecosystem`. The loader reads `name` and `purpose`
/// (docs/format.md "Shape"; the graph projection of R16 publishes both), and the model holds
/// neither.
#[test]
fn every_ecosystem_field_the_loader_reads_is_a_field_of_the_model() {
    let topology = load_str(
        "schema: topospec/0.1\necosystem:\n  id: demo\n  name: Demo\n  purpose: An example\nsystems: []\n",
    )
    .expect("the minimal topology with an ecosystem name and purpose loads");
    let read = serde_json::to_value(&topology.ecosystem).expect("the ecosystem serializes");
    let read: BTreeSet<String> = read
        .as_object()
        .expect("an object")
        .keys()
        .filter(|k| k.as_str() != "id")
        .cloned()
        .collect();
    assert!(
        read.contains("name") && read.contains("purpose"),
        "the loader no longer reads the ecosystem's name and purpose: {read:?}"
    );

    let ir = ess_json(&[
        "specify",
        "inspect",
        "--path",
        ".",
        "--format",
        "json",
        "--strict-requires",
        "topospec.ecosystem.Ecosystem",
    ]);
    let model: BTreeSet<String> = ir["entities"]["fields"]
        .as_array()
        .expect("the entity's fields")
        .iter()
        .map(|f| f["name"].as_str().expect("a field name").to_string())
        .collect();
    let missing: Vec<&String> = read.difference(&model).collect();
    assert!(
        missing.is_empty(),
        "the loader reads ecosystem fields the ESS model does not hold: {missing:?}; the model has {model:?}"
    );
}

/// The keys the loader writes for one read value, its `id` left out (the model calls it by the
/// entity's identity name).
fn read_keys(value: &Value) -> BTreeSet<String> {
    value
        .as_object()
        .expect("an object")
        .keys()
        .filter(|k| k.as_str() != "id")
        .cloned()
        .collect()
}

/// The fields and the relations of one entity of the ESS model.
fn model_names(entity: &str) -> BTreeSet<String> {
    let ir = ess_json(&[
        "specify",
        "inspect",
        "--path",
        ".",
        "--format",
        "json",
        "--strict-requires",
        entity,
    ]);
    let mut names = BTreeSet::new();
    for key in ["fields", "relations"] {
        for item in ir["entities"][key].as_array().into_iter().flatten() {
            names.insert(item["name"].as_str().expect("a name").to_string());
        }
    }
    assert!(!names.is_empty(), "{entity} has no fields: {ir}");
    names
}

/// A topology that fills every field the loader reads, optional ones included.
const EVERY_FIELD: &str = "schema: topospec/0.1
ecosystem:
  id: demo
  name: Demo
  purpose: An example
  system_lifecycle:
    states:
      - {name: experimental, requirements: [a proposal], organization: incubator}
      - {name: retired, terminal: true}
    transitions:
      - {from: experimental, to: retired, requirements: [no consumer], note: abandonment}
  assessments:
    - {name: graduation, readings: [true, false, later]}
systems:
  - id: demo:alpha
    name: Alpha
    kind: library
    domain: systems
    layer: primitives
    lifecycle: experimental
    owner: demo:maintainers
    purpose: Read the nouns
    bindings: [{id: demo:alpha/repository, kind: repository, locator: https://example.org/alpha}]
    capabilities: [{id: demo:alpha/parse, context: parsing}]
    contracts: [{id: demo:alpha/api, kind: package_api, stability: stable, reference: alpha@1}]
    assessments: [{name: graduation, reading: later, reason: No second consumer yet}]
relationships:
  - id: demo:alpha-uses-api
    type: uses_contract
    source: {kind: system, id: demo:alpha}
    target: {kind: contract, id: demo:alpha/api}
    status: proposed
    justification: a line of a manifest
policies:
  - id: demo:layers
    select: {edge_types: [build_depends_on]}
    assert: {target_layers: [semantics, primitives]}
    severity: error
    mode: report
    explanation: Build down or across
";

/// Design § 22 R15 (7): every field of a policy the loader reads (docs/policy.md) is a field of
/// the ESS `Policy`. The authored keys `select:` and `assert:` of § 9.1 are the fields `scope`
/// and `predicate` § 6.1 names (docs/format.md), and every other key has its own name.
#[test]
fn every_policy_field_the_loader_reads_is_a_field_of_the_model() {
    let topology = load_str(EVERY_FIELD).expect("the topology loads");
    let policy = serde_json::to_value(&topology.policies[0]).expect("the policy serializes");
    let read = read_keys(&policy);
    for field in ["select", "assert", "severity", "mode", "explanation"] {
        assert!(read.contains(field), "the loader no longer reads {field}");
    }
    let read: BTreeSet<String> = read
        .into_iter()
        .map(|k| match k.as_str() {
            "select" => "scope".to_string(),
            "assert" => "predicate".to_string(),
            _ => k,
        })
        .collect();
    let model = model_names("topospec.policy.Policy");
    let missing: Vec<&String> = read.difference(&model).collect();
    assert!(
        missing.is_empty(),
        "the loader reads policy fields the ESS model does not hold: {missing:?}; the model has {model:?}"
    );
}

/// The class of the two cases above: every field the loader reads of any noun is a field or a
/// relation of its ESS entity, except where the model holds it another way, each named here
/// and in docs/format.md: a system's `lifecycle` is the state of the System lifecycle (or, under
/// a declared lifecycle, its field `declared_lifecycle`), its `capabilities` and `contracts` are
/// the Capability and Contract entities that name it as their `provider`, and its `assessments`
/// the Assessment entities that name it; an ecosystem's `system_lifecycle` is the
/// SystemLifecycle entity that names it (design § 22 R30). The declared states and transitions
/// hold the fields of their ESS types.
#[test]
fn every_field_of_every_noun_the_loader_reads_is_held_by_the_model() {
    let topology = load_str(EVERY_FIELD).expect("the topology loads");
    let value = serde_json::to_value(&topology).expect("the topology serializes");
    let system = &value["systems"][0];
    let ecosystem = &value["ecosystem"];
    let held_otherwise: BTreeSet<String> =
        ["lifecycle", "capabilities", "contracts", "assessments"]
            .into_iter()
            .map(String::from)
            .collect();
    let ecosystem_otherwise: BTreeSet<String> = BTreeSet::from(["system_lifecycle".to_string()]);
    let none = BTreeSet::new();
    let cases: [(&str, &Value, &BTreeSet<String>); 8] = [
        (
            "topospec.ecosystem.Ecosystem",
            ecosystem,
            &ecosystem_otherwise,
        ),
        (
            "topospec.ecosystem.SystemLifecycle",
            &ecosystem["system_lifecycle"],
            &none,
        ),
        (
            "topospec.ecosystem.Assessment",
            &system["assessments"][0],
            &none,
        ),
        ("topospec.system.System", system, &held_otherwise),
        (
            "topospec.system.Binding",
            &system["bindings"][0],
            &BTreeSet::new(),
        ),
        (
            "topospec.capability.Capability",
            &system["capabilities"][0],
            &BTreeSet::new(),
        ),
        (
            "topospec.contract.Contract",
            &system["contracts"][0],
            &BTreeSet::new(),
        ),
        (
            "topospec.relationship.Relationship",
            &value["relationships"][0],
            &BTreeSet::new(),
        ),
    ];
    for (entity, read, otherwise) in cases {
        let read = read_keys(read);
        let model = model_names(entity);
        let missing: BTreeSet<&String> = read
            .difference(&model)
            .filter(|f| !otherwise.contains(*f))
            .collect();
        assert!(
            missing.is_empty(),
            "the loader reads fields of {entity} the ESS model does not hold: {missing:?}; the model has {model:?}"
        );
    }
    let lifecycle = &ecosystem["system_lifecycle"];
    for (ty, read) in [
        ("topospec.shared.DeclaredState", &lifecycle["states"][0]),
        (
            "topospec.shared.DeclaredTransition",
            &lifecycle["transitions"][0],
        ),
        (
            "topospec.shared.AssessmentKind",
            &ecosystem["assessments"][0],
        ),
    ] {
        let read: BTreeSet<String> = read
            .as_object()
            .expect("an object")
            .keys()
            .cloned()
            .collect();
        let ir = ess_json(&[
            "specify",
            "inspect",
            "--path",
            ".",
            "--format",
            "json",
            "--strict-requires",
            ty,
        ]);
        let model: BTreeSet<String> = ir["types"]["body"]["fields"]
            .as_array()
            .unwrap_or_else(|| panic!("{ty} has fields: {ir}"))
            .iter()
            .map(|f| f["name"].as_str().expect("a field name").to_string())
            .collect();
        assert_eq!(read, model, "the loader reads the fields of {ty}");
    }
    let ir = ess_json(&[
        "specify",
        "inspect",
        "--path",
        ".",
        "--format",
        "json",
        "--strict-requires",
        "topospec.system.System",
    ]);
    assert_eq!(
        ir["entities"]["lifecycle"]["initial"], "Experimental",
        "a system's lifecycle is the System lifecycle: {}",
        ir["entities"]["lifecycle"]
    );
    for entity in [
        "topospec.capability.Capability",
        "topospec.contract.Contract",
    ] {
        assert!(
            model_names(entity).contains("provider"),
            "{entity} names its providing system"
        );
    }
}

/// R14 (5) and (11): IntroduceSystem refuses an ID a system holds, "so nothing was introduced",
/// and the conformance suite is meant to pin it. The mutation audit of the pinned `ess` names
/// every `sets:` entry of IntroduceSystem (`kind`, `purpose`, `owner`, `domain`, `layer`) as
/// `unobserved_field`: `SystemById` publishes only `system_id` and `state`, so no scenario can
/// tell a target that stores other values, or that overwrites them on the refused
/// reintroduction, from a correct one.
///
/// The audit runs once per change of `spec/` (design § 22 R29): this test reads the committed
/// result `task slow` makes, whose digest `mutation_audit::the_committed_mutation_audit_is_of_spec_as_it_is`
/// holds to `spec/` as it is.
#[test]
fn the_mutation_audit_observes_every_field_introduce_system_sets() {
    let report = crate::mutation_audit::committed_report();
    let found = crate::mutation_audit::findings(&report);
    assert!(found.is_empty(), "{found:?}");
}
