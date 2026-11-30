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
/// `fixtures/policy/pass-*.yaml` and exits 1 on each `fail-<code>-*.yaml` printing that `<code>`.
#[test]
fn strict_validate_passes_each_pass_fixture_and_fails_each_fail_fixture_with_its_code() {
    let mut names: Vec<String> = std::fs::read_dir(fixtures().join("policy"))
        .expect("fixtures/policy/")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names.len(), 4, "{names:?}");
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
                .next()
                .unwrap();
            assert_eq!(output.status.code(), Some(1), "{name}: {text}");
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

#[test]
fn strict_makes_the_same_finding_exit_1_without_a_digest() {
    let output = topospec(&[
        "validate",
        "--spec",
        &fixture("policy/fail-TS004-upward.yaml"),
        "--strict",
        "--digest",
    ]);
    assert_eq!(output.status.code(), Some(1), "stderr: {}", stderr(&output));
    assert_eq!(stderr(&output), TS004);
    assert!(output.stdout.is_empty());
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
