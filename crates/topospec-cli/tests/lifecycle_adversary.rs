//! Adversary cases of story `declared-lifecycle` (design § 22 R30) against the commands that
//! read a topology besides `validate` and `change validate`.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

fn topospec(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_topospec"))
        .args(args)
        .output()
        .expect("run topospec")
}

/// An ecosystem that declares no lifecycle, with one system in `graduatd`, a misspelling of a
/// § 6.3 state.
const MISSPELLED_STATE: &str = "schema: topospec/0.1
ecosystem:
  id: demo
systems:
  - id: demo:alpha
    kind: library
    domain: systems
    lifecycle: graduatd
    owner: demo:maintainers
    purpose: Read the nouns
";

/// Before this story `lifecycle` was a closed set the loader read: `graduatd` was TS-SCHEMA, and
/// `topospec check --spec` (which reads its file "as `topospec validate` reads it",
/// docs/conformance.md) refused it with exit 2, which fails the CI step. Now the loader reads any
/// string and only `validate` and `change validate` run `lifecycle::check`, so `check` answers a
/// verdict over a topology `validate` refuses: UNKNOWN (exit 3) here, which passes the CI step and
/// reads "Valid." on a MetaSpec page, PASS with full observations. `check` must refuse it (exit 2)
/// or fail it (exit 1).
#[test]
fn check_does_not_answer_a_verdict_for_a_system_in_an_undeclared_state() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("lifecycle-adversary-check");
    fs::create_dir_all(&dir).expect("the scratch directory is created");
    let spec = dir.join("ecosystem.yaml");
    fs::write(&spec, MISSPELLED_STATE).expect("the topology is written");
    let spec = spec.to_str().expect("a UTF-8 path");

    let validate = topospec(&["validate", "--spec", spec]);
    assert_eq!(
        validate.status.code(),
        Some(1),
        "validate refuses the state: {}",
        String::from_utf8_lossy(&validate.stderr)
    );
    assert!(
        String::from_utf8_lossy(&validate.stderr)
            .starts_with("TS-LIFECYCLE-STATE $.systems[demo:alpha].lifecycle: "),
        "{}",
        String::from_utf8_lossy(&validate.stderr)
    );

    for strict in [false, true] {
        let mut args = vec!["check", "--spec", spec, "--format", "text"];
        if strict {
            args.push("--strict");
        }
        let check = topospec(&args);
        assert!(
            matches!(check.status.code(), Some(1 | 2)),
            "topospec {args:?} exits {:?} on a topology validate refuses with TS-LIFECYCLE-STATE \
             (exit 2 before the story):\nstdout:\n{}stderr:\n{}",
            check.status.code(),
            String::from_utf8_lossy(&check.stdout),
            String::from_utf8_lossy(&check.stderr)
        );
    }
}
