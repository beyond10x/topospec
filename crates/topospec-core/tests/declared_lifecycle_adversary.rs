//! Adversary cases of story `declared-lifecycle` against the ESS model (design § 22 R30 (5)).
//!
//! The loader reads one `system_lifecycle` per ecosystem (it sits in the `ecosystem` mapping)
//! and refuses a system that records two assessments of one name (TS-SCHEMA). The model says
//! the same in prose: `SystemLifecycleId` is "the ecosystem's ID ... since an ecosystem declares
//! at most one", and `AssessmentId` is `<system>/assessment/<name>` because "a system records at
//! most one assessment of each name". Nothing in the model holds either: both IDs are free
//! input. Each case runs two authored scenarios against the ESS reference implementation: the
//! setup alone, which must pass (so the second scenario fails for its last step and nothing
//! else), and the setup followed by the second declaration accepted, which must not pass.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

fn spec_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec")
}

/// Authors `scenario` (an `ess-scenario/1` document) and runs it against the interpreted
/// reference implementation, in `spec/` so that its `requires:` pin decides the release.
/// Returns `(passed, failed)` of the report.
fn run_scenario(name: &str, scenario: &str) -> (u64, u64) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("declared-lifecycle-adversary")
        .join(name);
    std::fs::create_dir_all(&dir).expect("the scratch directory is created");
    let file = dir.join("scenario.yaml");
    std::fs::write(&file, scenario).expect("the scenario is written");
    let suite = dir.join("suite.json");
    let report = dir.join("report.json");
    // `author` exits 0; `run` exits 0 when the scenario passes and 1 when it fails, and any
    // other status is a defect of the case, not a finding.
    let ess = |args: &[&str], allowed: &[i32]| {
        let output = Command::new("ess")
            .current_dir(spec_dir())
            .args(args)
            .output()
            .expect("the `ess` CLI runs (install the release spec/ess-inputs.yaml requires)");
        assert!(
            output.status.code().is_some_and(|c| allowed.contains(&c)),
            "ess {args:?} exited {:?}:\n{}\n{}",
            output.status.code(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    };
    ess(
        &[
            "verify",
            "conform",
            "author",
            "--path",
            ".",
            "--scenarios",
            file.to_str().expect("a UTF-8 path"),
            "--strict-requires",
            "--out",
            suite.to_str().expect("a UTF-8 path"),
        ],
        &[0],
    );
    ess(
        &[
            "verify",
            "conform",
            "run",
            "--target",
            "interpreted",
            "--path",
            ".",
            "--suite",
            suite.to_str().expect("a UTF-8 path"),
            "--report-format",
            "2",
            "--report-out",
            report.to_str().expect("a UTF-8 path"),
            "--strict-requires",
        ],
        &[0, 1],
    );
    let report: Value = serde_json::from_slice(&std::fs::read(&report).expect("the report reads"))
        .expect("the report is JSON");
    let count = |key: &str| report["counts"][key].as_u64().unwrap_or(u64::MAX);
    assert_eq!(count("error"), 0, "{}", report["counts"]);
    assert_eq!(count("total"), 1, "{}", report["counts"]);
    (count("passed"), count("failed"))
}

const LIFECYCLE_SETUP: &str = "type: ess-scenario/1
domain: topospec.ecosystem
scenario: an-ecosystem-declares-one-lifecycle
summary: An ecosystem declares a lifecycle, then a second one under another lifecycle ID.

arrange:
  - instance: declared
    entity: topospec.ecosystem.SystemLifecycle

timeline:
  - at: 2026-11-30T14:00:00Z
    command: topospec.ecosystem.DeclareEcosystem
    input:
      ecosystem_id: demo
      schema_version: topospec/0.1
      aliases: []
      approval_rules: []
      assessments: []
    outcome: declared

  - at: 2026-11-30T14:00:01Z
    command: topospec.ecosystem.DeclareSystemLifecycle
    input:
      lifecycle_id: demo
      ecosystem_id: demo
      states:
        - {name: maintained, requirements: [], organization: steward, terminal: false}
      transitions: []
    outcome: declared
    capture: {instance: declared, event: topospec.ecosystem.SystemLifecycleDeclared, field: lifecycle_id}
";

const SECOND_LIFECYCLE_ACCEPTED: &str = "
  - at: 2026-11-30T14:00:02Z
    command: topospec.ecosystem.DeclareSystemLifecycle
    input:
      lifecycle_id: demo-again
      ecosystem_id: demo
      states:
        - {name: archived, requirements: [], organization: steward, terminal: false}
      transitions: []
    outcome: declared
";

/// R30 (1), (5): one declaration per ecosystem. `DeclareSystemLifecycle` refuses only a second
/// record under the same `lifecycle_id`; a second lifecycle for the ecosystem `demo` under the
/// ID `demo-again` is accepted, so the model holds two lifecycles of one ecosystem with different
/// states, which the authored form cannot express and the CLI never reads.
#[test]
fn an_ecosystem_cannot_declare_a_second_lifecycle_under_another_id() {
    assert_eq!(
        run_scenario("one-lifecycle-setup", LIFECYCLE_SETUP),
        (1, 0),
        "the setup itself must pass"
    );
    let (passed, failed) = run_scenario(
        "one-lifecycle-second",
        &format!("{LIFECYCLE_SETUP}{SECOND_LIFECYCLE_ACCEPTED}"),
    );
    assert_eq!(
        (passed, failed),
        (0, 1),
        "the model accepts a second SystemLifecycle for the ecosystem `demo` (lifecycle_id \
         `demo-again`); SystemLifecycleId says an ecosystem declares at most one"
    );
}

const ASSESSMENT_SETUP: &str = "type: ess-scenario/1
domain: topospec.ecosystem
scenario: a-system-records-one-assessment-of-a-name
summary: A system records the assessment graduation, then a second one of that name.

arrange:
  - instance: beta
    entity: topospec.system.System

timeline:
  - at: 2026-11-30T15:00:00Z
    command: topospec.ecosystem.DeclareEcosystem
    input:
      ecosystem_id: demo
      schema_version: topospec/0.1
      aliases: []
      approval_rules: []
      assessments:
        - {name: graduation, readings: [\"true\", \"false\", later]}
    outcome: declared

  - at: 2026-11-30T15:00:01Z
    command: topospec.system.IntroduceSystem
    input:
      system_id: demo:beta
      kind: tool
      purpose: Grow a tool
      owner: demo:maintainers
      domain: engineering
      owns: []
      excludes: []
      roles: []
      domains: []
      placeholders: []
    outcome: introduced
    capture: {instance: beta, event: topospec.system.SystemLifecycleChanged, field: system_id}

  - at: 2026-11-30T15:00:02Z
    command: topospec.ecosystem.AssessSystem
    input:
      assessment_id: demo:beta/assessment/graduation
      ecosystem_id: demo
      system_id: {$instance: beta}
      name: graduation
      reading: later
      reason: No second consumer yet
    outcome: assessed
";

const SECOND_ASSESSMENT_ACCEPTED: &str = "
  - at: 2026-11-30T15:00:03Z
    command: topospec.ecosystem.AssessSystem
    input:
      assessment_id: demo:beta/assessment/graduation-2
      ecosystem_id: demo
      system_id: {$instance: beta}
      name: graduation
      reading: \"true\"
      reason: The criteria are met
    outcome: assessed
";

/// R30 (1), (3): a system records at most one assessment of each name; the loader refuses two
/// (TS-SCHEMA). `AssessSystem` refuses only a second record under the same `assessment_id`, so
/// `demo:beta` records `graduation` twice, `later` and `true`, under two IDs.
#[test]
fn a_system_cannot_record_two_assessments_of_one_name() {
    assert_eq!(
        run_scenario("one-assessment-setup", ASSESSMENT_SETUP),
        (1, 0),
        "the setup itself must pass"
    );
    let (passed, failed) = run_scenario(
        "one-assessment-second",
        &format!("{ASSESSMENT_SETUP}{SECOND_ASSESSMENT_ACCEPTED}"),
    );
    assert_eq!(
        (passed, failed),
        (0, 1),
        "the model accepts a second assessment `graduation` of `demo:beta` (assessment_id \
         `demo:beta/assessment/graduation-2`); the loader refuses two assessments of one name"
    );
}
