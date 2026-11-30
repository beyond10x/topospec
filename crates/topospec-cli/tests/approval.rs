//! The acceptance of story `approval-records` (design § 22 R31, `docs/policy.md`): an approval
//! is a typed record, and a topology declares which owners must approve which decision. One table
//! over `fixtures/approval/`: four cases that lack what their rule requires, each refused with its
//! code, and four twins that pass, each the case with one value changed.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/approval")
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

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Which command a row runs.
#[derive(Clone, Copy, Debug)]
enum Run {
    /// `topospec validate --strict --spec <file>`.
    Validate,
    /// `topospec change validate --spec ecosystem.yaml --file <file>`.
    Change,
}

/// One row: a fixture, the command, the exit status and the start of each finding line it must
/// print (no other line). A twin names the case it is made from and the one value it changes.
struct Row {
    file: &'static str,
    run: Run,
    exit: i32,
    findings: &'static [&'static str],
    twin_of: Option<(&'static str, &'static str, &'static str)>,
}

const TABLE: &[Row] = &[
    Row {
        file: "fail-TS015-unapproved.yaml",
        run: Run::Validate,
        exit: 1,
        findings: &["TS015 $.exceptions[demo:alpha-may-build-up].approval: "],
        twin_of: None,
    },
    Row {
        file: "fail-TS015-expired.yaml",
        run: Run::Validate,
        exit: 1,
        findings: &["TS015 $.exceptions[demo:alpha-may-build-up].expiry: "],
        twin_of: None,
    },
    Row {
        file: "fail-TS013-relocation.yaml",
        run: Run::Change,
        exit: 1,
        findings: &["TS013 $.change.operations[0]: "],
        twin_of: None,
    },
    Row {
        file: "fail-TS013-transition.yaml",
        run: Run::Change,
        exit: 1,
        findings: &["TS013 $.change.operations[0]: "],
        twin_of: None,
    },
    Row {
        file: "pass-TS015-approved.yaml",
        run: Run::Validate,
        exit: 0,
        findings: &[],
        twin_of: Some((
            "fail-TS015-unapproved.yaml",
            "approver: demo:stewards",
            "approver: demo:maintainers",
        )),
    },
    Row {
        file: "pass-TS015-unexpired.yaml",
        run: Run::Validate,
        exit: 0,
        findings: &[],
        twin_of: Some((
            "fail-TS015-expired.yaml",
            "expiry: 2026-01-01T00:00:00Z",
            "expiry: 2099-12-31T00:00:00Z",
        )),
    },
    Row {
        file: "pass-TS013-relocation.yaml",
        run: Run::Change,
        exit: 0,
        findings: &[],
        twin_of: Some((
            "fail-TS013-relocation.yaml",
            "approver: demo:stewards",
            "approver: demo:maintainers",
        )),
    },
    Row {
        file: "pass-TS013-transition.yaml",
        run: Run::Change,
        exit: 0,
        findings: &[],
        twin_of: Some((
            "fail-TS013-transition.yaml",
            "approver: demo:stewards",
            "approver: demo:maintainers",
        )),
    },
];

fn run(row: &Row) -> Output {
    match row.run {
        Run::Validate => topospec(&["validate", "--strict", "--spec", &fixture(row.file)]),
        Run::Change => topospec(&[
            "change",
            "validate",
            "--spec",
            &fixture("ecosystem.yaml"),
            "--file",
            &fixture(row.file),
        ]),
    }
}

/// The lines of a fixture that are not comments.
fn body(name: &str) -> String {
    fs::read_to_string(fixtures().join(name))
        .unwrap_or_else(|e| panic!("read {name}: {e}"))
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| format!("{line}\n"))
        .collect()
}

/// Each case that lacks its owner's approval, or whose exception expired, is refused with its
/// code; its twin, the same file with the owner's approval or a future expiry, passes.
#[test]
fn each_decision_needs_its_owners_approval() {
    let mut failures = Vec::new();
    for row in TABLE {
        if let Some((case, from, to)) = row.twin_of {
            let made = body(case);
            assert_eq!(made.matches(from).count(), 1, "{case} holds `{from}` once");
            if body(row.file) != made.replacen(from, to, 1) {
                failures.push(format!(
                    "{}: not {case} with `{from}` replaced by `{to}`",
                    row.file
                ));
            }
        }
        let output = run(row);
        let stderr = text(&output.stderr);
        let lines: Vec<&str> = stderr.lines().collect();
        let code = output.status.code();
        let mut problems = Vec::new();
        if code != Some(row.exit) {
            problems.push(format!("exit {code:?}, expected {}", row.exit));
        }
        for expected in row.findings {
            if !lines.iter().any(|line| line.starts_with(expected)) {
                problems.push(format!("no line starting `{expected}`"));
            }
        }
        if lines.len() != row.findings.len() {
            problems.push(format!(
                "{} lines, expected {}",
                lines.len(),
                row.findings.len()
            ));
        }
        if !problems.is_empty() {
            failures.push(format!(
                "{} ({:?}): {}\nstderr:\n{stderr}stdout:\n{}",
                row.file,
                row.run,
                problems.join("; "),
                text(&output.stdout)
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

/// Without `--strict` a TS015 finding is printed and the run exits 0, as a finding of a `mode:
/// report` policy is (design § 9.4: an expired exception fails strict validation).
#[test]
fn a_ts015_finding_fails_only_strict_validation() {
    for file in ["fail-TS015-unapproved.yaml", "fail-TS015-expired.yaml"] {
        let output = topospec(&["validate", "--spec", &fixture(file)]);
        let stderr = text(&output.stderr);
        assert_eq!(output.status.code(), Some(0), "{file}: {stderr}");
        assert!(
            stderr.lines().count() == 1 && stderr.starts_with("TS015 "),
            "{file} prints its one TS015 line: {stderr}"
        );
    }
}

/// The change cases are written against `fixtures/approval/ecosystem.yaml` as it is, and their
/// approvals at that revision: both name the digest `topospec validate --digest` prints.
#[test]
fn the_change_cases_name_the_digest_of_their_topology() {
    let output = topospec(&["validate", "--digest", "--spec", &fixture("ecosystem.yaml")]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    let digest = text(&output.stdout).trim().to_string();
    for row in TABLE.iter().filter(|row| matches!(row.run, Run::Change)) {
        let file = body(row.file);
        assert!(
            file.contains(&format!("  base_revision: {digest}\n"))
                && file.contains(&format!("      revision: {digest}\n")),
            "{}: base revision and approval revision are not {digest}",
            row.file
        );
    }
}
