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

/// R14 (5) and (11): IntroduceSystem refuses an ID a system holds, "so nothing was introduced",
/// and the conformance suite is meant to pin it. The mutation audit of the pinned `ess` names
/// every `sets:` entry of IntroduceSystem (`kind`, `purpose`, `owner`, `domain`, `layer`) as
/// `unobserved_field`: `SystemById` publishes only `system_id` and `state`, so no scenario can
/// tell a target that stores other values, or that overwrites them on the refused
/// reintroduction, from a correct one.
#[test]
fn the_mutation_audit_observes_every_field_introduce_system_sets() {
    let report = ess_json(&[
        "verify",
        "conform",
        "mutate",
        "--path",
        ".",
        "--target",
        "interpreted",
        "--scenarios",
        "scenarios",
        "--strict-requires",
        "--format",
        "json",
    ]);
    assert_eq!(
        report["counts"]["survived"], 0,
        "a mutant survived: {}",
        report["counts"]
    );
    let unobserved: Vec<&str> = report["unmutated_sites"]
        .as_array()
        .expect("the report lists its unmutated sites")
        .iter()
        .filter(|s| s["reason"] == "unobserved_field")
        .map(|s| s["id"].as_str().expect("a site id"))
        .collect();
    assert!(
        unobserved.is_empty(),
        "sets no view observes, so no scenario pins them: {unobserved:?}"
    );
}
