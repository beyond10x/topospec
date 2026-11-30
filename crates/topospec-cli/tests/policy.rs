//! Command-line tests of what `topospec_core::policy` does: `topospec validate` evaluates the
//! policies of the topology (design § 9.1, § 9.2 TS003 to TS005). A finding of a policy in `mode:
//! report` is printed and the run exits 0; with `--strict`, or in `mode: enforce`, an `error`
//! finding exits 1 (§ 12.2).

use std::path::PathBuf;
use std::process::{Command, Output};

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

fn fixture(name: &str) -> String {
    fixtures().join(name).to_string_lossy().into_owned()
}

fn topospec(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_topospec"))
        .args(args)
        .output()
        .expect("run topospec")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

const TS004: &str = "TS004 $.policies[demo:layer-matrix]: demo:kernel (primitives) depends on demo:engine (execution) in the projection of build_depends_on; primitives may depend on semantics, primitives\n";

/// The acceptance of story `boundary-policies`: `topospec validate --strict` exits 0 on each
/// `fixtures/policy/pass-*.yaml` and exits 1 on each `fail-<code>-*.yaml` printing that `<code>`;
/// a `fail-TS-SCHEMA-*.yaml`, a policy that can never report, is refused at load with exit 2.
#[test]
fn strict_validate_passes_each_pass_fixture_and_fails_each_fail_fixture_with_its_code() {
    let mut names: Vec<String> = std::fs::read_dir(fixtures().join("policy"))
        .expect("fixtures/policy/")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names.len(), 9, "{names:?}");
    for name in names {
        let output = topospec(&[
            "validate",
            "--strict",
            "--spec",
            &fixture(&format!("policy/{name}")),
        ]);
        let text = stderr(&output);
        if name.starts_with("pass-") {
            assert_eq!(output.status.code(), Some(0), "{name}: {text}");
            assert!(text.is_empty(), "{name}: {text}");
        } else {
            let code = name
                .strip_prefix("fail-")
                .unwrap()
                .split('-')
                .take_while(|part| !part.chars().any(|c| c.is_ascii_lowercase()))
                .collect::<Vec<_>>()
                .join("-");
            let exit = if code.starts_with("TS-") { 2 } else { 1 };
            assert_eq!(output.status.code(), Some(exit), "{name}: {text}");
            assert!(output.stdout.is_empty(), "{name}");
            assert!(!text.is_empty(), "{name}");
            for line in text.lines() {
                assert!(line.starts_with(&format!("{code} ")), "{name}: {line}");
            }
        }
    }
}

#[test]
fn a_report_mode_finding_is_printed_and_the_run_exits_0_with_its_digest() {
    let output = topospec(&[
        "validate",
        "--spec",
        &fixture("policy/fail-TS004-upward.yaml"),
        "--digest",
    ]);
    assert_eq!(output.status.code(), Some(0), "stderr: {}", stderr(&output));
    assert_eq!(stderr(&output), TS004);
    assert!(
        String::from_utf8_lossy(&output.stdout).starts_with("sha256:"),
        "{output:?}"
    );
}

/// `--strict` makes the same finding exit 1; the digest identifies the input, not its verdict,
/// so it is printed all the same, and it is the digest of the run without `--strict` (design
/// § 22 R18 (10)).
#[test]
fn strict_makes_the_same_finding_exit_1_and_prints_the_same_digest() {
    let spec = fixture("policy/fail-TS004-upward.yaml");
    let output = topospec(&["validate", "--spec", &spec, "--strict", "--digest"]);
    assert_eq!(output.status.code(), Some(1), "stderr: {}", stderr(&output));
    assert_eq!(stderr(&output), TS004);
    let report = topospec(&["validate", "--spec", &spec, "--digest"]);
    assert_eq!(report.status.code(), Some(0), "stderr: {}", stderr(&report));
    assert!(
        String::from_utf8_lossy(&output.stdout).starts_with("sha256:"),
        "{output:?}"
    );
    assert_eq!(output.stdout, report.stdout);
}

#[test]
fn an_enforced_policy_exits_1_without_strict() {
    let text = std::fs::read_to_string(fixtures().join("policy/fail-TS004-upward.yaml"))
        .unwrap()
        .replace("mode: report", "mode: enforce");
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("policy-enforce");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ecosystem.yaml");
    std::fs::write(&path, text).unwrap();
    let output = topospec(&["validate", "--spec", path.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1), "stderr: {}", stderr(&output));
    assert_eq!(stderr(&output), TS004);
}

#[test]
fn the_b10x_fixture_meets_its_three_policies_under_strict() {
    let output = topospec(&[
        "validate",
        "--strict",
        "--spec",
        &fixture("b10x/ecosystem.yaml"),
    ]);
    assert_eq!(output.status.code(), Some(0), "stderr: {}", stderr(&output));
    assert!(output.stderr.is_empty(), "stderr: {}", stderr(&output));
}

/// `docs/policy.md`: the lines of the built-in TS003 check come first, then the policy findings
/// in the order `evaluate` returns them (code, policy ID, message), not sorted as text: as text,
/// `TS003 $.policies[` would sort before `TS003 $.relationships:`, and `TS004 $.policies[demo:b-x]`
/// before `TS004 $.policies[demo:b]`.
#[test]
fn validate_prints_the_built_in_lines_first_then_the_findings_in_evaluate_order() {
    let text = "schema: topospec/0.1
ecosystem:
  id: demo
systems:
  - {id: demo:kernel, kind: runtime, domain: systems, layer: primitives, lifecycle: experimental, owner: demo:o, purpose: Run}
  - {id: demo:engine, kind: runtime, domain: systems, layer: execution, lifecycle: experimental, owner: demo:o, purpose: Schedule}
relationships:
  - {id: demo:up, type: build_depends_on, source: {kind: system, id: demo:kernel}, target: {kind: system, id: demo:engine}}
  - {id: demo:down, type: build_depends_on, source: {kind: system, id: demo:engine}, target: {kind: system, id: demo:kernel}}
policies:
  - {id: demo:b-x, select: {source_layer: primitives, edge_types: [build_depends_on]}, assert: {target_layers: [primitives]}, severity: error, mode: report, explanation: E}
  - {id: demo:b, select: {source_layer: primitives, edge_types: [build_depends_on]}, assert: {target_layers: [primitives]}, severity: error, mode: report, explanation: E}
  - {id: demo:a, select: {edge_types: [build_depends_on]}, assert: {graph: acyclic}, severity: error, mode: report, explanation: E}
";
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("policy-line-order");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("ecosystem.yaml");
    std::fs::write(&path, text).unwrap();
    let output = topospec(&["validate", "--spec", path.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1), "stderr: {}", stderr(&output));
    let edge = "demo:kernel (primitives) depends on demo:engine (execution) in the projection of build_depends_on; primitives may depend on primitives";
    assert_eq!(
        stderr(&output),
        format!(
            "TS003 $.relationships: a cycle in the build projection: demo:engine, demo:kernel
TS003 $.policies[demo:a]: a cycle in the projection of build_depends_on: demo:engine, demo:kernel
TS004 $.policies[demo:b]: {edge}
TS004 $.policies[demo:b-x]: {edge}
"
        )
    );
}

#[test]
fn strict_given_twice_is_a_usage_error() {
    let output = topospec(&[
        "validate",
        "--strict",
        "--strict",
        "--spec",
        &fixture("policy/pass-layers.yaml"),
    ]);
    assert_eq!(output.status.code(), Some(2), "stderr: {}", stderr(&output));
    assert!(
        stderr(&output).contains("usage: topospec validate --spec <file> [--digest] [--strict]"),
        "{}",
        stderr(&output)
    );
}
