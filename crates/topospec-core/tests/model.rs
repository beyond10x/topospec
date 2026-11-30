//! Tests of `topospec_core::model`, and of the ESS system in `spec/` that types its nouns: it
//! validates, and each negative example under `spec/negative/` is refused for its defect.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde::Deserialize;

/// Each directory under `spec/negative/`, and the refusal `ess specify validate` must answer it
/// with. A directory missing from this list fails the test, so every negative example names its
/// reason.
const NEGATIVE: &[(&str, &str)] = &[
    (
        "duplicate-entity-name",
        "[duplicate_declaration] entity topospec.system.System",
    ),
    (
        "edge-type-outside-enumeration",
        "compares `type` to `depends_on`, which `topospec.shared.EdgeType` (Text) does not declare as an enum variant",
    ),
];

/// The ESS system of the TopoSpec nouns.
fn spec_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec")
}

/// `ess specify validate --path <path> --strict-requires`, run in `spec/` so that the
/// `requires:` pin of `spec/ess-inputs.yaml` decides which `ess` release runs.
fn validate(path: &str) -> Output {
    Command::new("ess")
        .current_dir(spec_dir())
        .args(["specify", "validate", "--path", path, "--strict-requires"])
        .output()
        .expect("the `ess` CLI runs (install the release spec/ess-inputs.yaml requires)")
}

/// The one `requires: ess …` line of an `ess-inputs.yaml`. `spec/ess-inputs.yaml` is the
/// authority; each negative example carries a copy, since `ess` refuses a `..` path in a
/// specification list.
fn requires_line(path: &Path) -> String {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("{} reads: {error}", path.display()));
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| line.starts_with("requires:"))
        .collect();
    assert_eq!(
        lines.len(),
        1,
        "{} has not exactly one `requires:` line",
        path.display()
    );
    assert!(
        lines[0].starts_with("requires: ess "),
        "{} requires no `ess` release: {}",
        path.display(),
        lines[0]
    );
    lines[0].to_string()
}

fn text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

#[test]
fn the_specification_validates() {
    let output = validate(".");
    let text = text(&output);
    assert!(output.status.success(), "spec/ is refused:\n{text}");
    // Every scenario `spec/ess-inputs.yaml` lists is read: its count follows the list.
    let inputs = std::fs::read_to_string(spec_dir().join("ess-inputs.yaml"))
        .expect("spec/ess-inputs.yaml reads");
    let scenarios = inputs
        .lines()
        .filter(|line| line.starts_with("  - scenarios/"))
        .count();
    assert!(scenarios > 0, "spec/ess-inputs.yaml lists no scenario");
    assert!(
        text.contains(&format!(
            "topospec v1 — 10 file(s), {scenarios} scenario(s), valid"
        )),
        "spec/ does not report itself valid with its {scenarios} scenarios:\n{text}"
    );
}

#[test]
fn each_negative_example_is_refused_for_its_defect() {
    let mut found: Vec<String> = std::fs::read_dir(spec_dir().join("negative"))
        .expect("spec/negative/ exists")
        .map(|entry| entry.expect("a readable directory entry"))
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    found.sort();
    let mut known: Vec<String> = NEGATIVE.iter().map(|(name, _)| name.to_string()).collect();
    known.sort();
    assert_eq!(
        found, known,
        "spec/negative/ and the NEGATIVE list differ: give each directory its expected refusal"
    );
    let pin = requires_line(&spec_dir().join("ess-inputs.yaml"));
    for (name, refusal) in NEGATIVE {
        let negative_pin =
            requires_line(&spec_dir().join(format!("negative/{name}/ess-inputs.yaml")));
        assert_eq!(
            negative_pin, pin,
            "spec/negative/{name}/ess-inputs.yaml pins another ess release than spec/ess-inputs.yaml"
        );
        let output = validate(&format!("negative/{name}"));
        let text = text(&output);
        assert!(
            !output.status.success(),
            "spec/negative/{name} is accepted:\n{text}"
        );
        assert!(
            text.contains(refusal),
            "spec/negative/{name} is refused, but not for its defect `{refusal}`:\n{text}"
        );
    }
}

const DUPLICATE: &str = "system: b10x:weft\nsystem: b10x:substrate\n";

#[test]
fn the_yaml_value_rejects_a_duplicate_mapping_key() {
    let parsed: Result<serde_yaml_ng::Value, _> = serde_yaml_ng::from_str(DUPLICATE);
    let error = parsed.expect_err("a duplicate key must not parse");
    assert!(
        error.to_string().contains("duplicate entry"),
        "the error does not name the duplicate key: {error}"
    );
}

#[test]
fn a_derived_struct_rejects_a_duplicate_field() {
    #[derive(Debug, Deserialize)]
    #[allow(dead_code)]
    struct Declaration {
        system: String,
    }
    let parsed: Result<Declaration, _> = serde_yaml_ng::from_str(DUPLICATE);
    let error = parsed.expect_err("a duplicate field must not parse");
    assert!(
        error.to_string().contains("duplicate field"),
        "the error does not name the duplicate field: {error}"
    );
}

/// A standard map keeps the last value without an error: a loader that reads a map must parse
/// through `serde_yaml_ng::Value` (or a derived struct) to see a duplicate key.
#[test]
fn a_standard_map_keeps_the_last_duplicate_without_an_error() {
    let parsed: BTreeMap<String, String> =
        serde_yaml_ng::from_str(DUPLICATE).expect("a standard map accepts a duplicate key");
    assert_eq!(parsed["system"], "b10x:substrate");
}
