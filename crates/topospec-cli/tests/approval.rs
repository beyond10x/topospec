//! The acceptance of story `approval-records` (design § 22 R31, `docs/policy.md`): an approval
//! is a typed record, and a topology declares which owners must approve which decision. One table
//! over `fixtures/approval/`: four cases that lack what their rule requires, each refused with its
//! code, and four twins that pass, each the case with one value changed (and, where that value is
//! digested, its approval's revision). Every approval of a fixture names its subject's digest, and
//! `topospec check --strict` fails on TS015 as `validate --strict` does (R31 (11)).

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

/// `body` without the revisions of its approvals. An approval's revision is the digest of its
/// subject, so a twin that changes the expiry of its exception changes it too;
/// [`every_approval_of_a_fixture_is_at_its_subjects_digest`] holds each revision to that digest.
fn unrevised(body: &str) -> String {
    body.lines()
        .filter(|line| !line.trim_start().starts_with("revision: "))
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
            if unrevised(&body(row.file)) != unrevised(&made.replacen(from, to, 1)) {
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

/// The change cases are written against `fixtures/approval/ecosystem.yaml` as it is: their base
/// revision is the digest `topospec validate --digest` prints.
#[test]
fn the_change_cases_are_based_on_their_topology() {
    let output = topospec(&["validate", "--digest", "--spec", &fixture("ecosystem.yaml")]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    let digest = text(&output.stdout).trim().to_string();
    for row in TABLE.iter().filter(|row| matches!(row.run, Run::Change)) {
        let file = body(row.file);
        assert!(
            file.contains(&format!("  base_revision: {digest}\n")),
            "{}: the base revision is not {digest}",
            row.file
        );
    }
}

/// Every YAML file under `dir` and its directories, in byte order.
fn yaml_files(dir: &std::path::Path, found: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("read {}: {e}", dir.display()))
        .map(|entry| entry.expect("an entry").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            yaml_files(&path, found);
        } else if path.extension().is_some_and(|e| e == "yaml") {
            found.push(path);
        }
    }
}

/// The lines `topospec approval digest <flag> <file>` prints, as `(kind, id, digest)`.
fn digests(flag: &str, file: &str) -> Vec<(String, String, String)> {
    let output = topospec(&["approval", "digest", flag, file]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "approval digest {flag} {file}: {}",
        text(&output.stderr)
    );
    text(&output.stdout)
        .lines()
        .map(|line| {
            let parts: Vec<&str> = line.split(' ').collect();
            assert_eq!(parts.len(), 3, "`<kind> <id> <digest>`: {line:?}");
            (
                parts[0].to_string(),
                parts[1].to_string(),
                parts[2].to_string(),
            )
        })
        .collect()
}

/// Decision 3 of the approval-records review: an approval counts only at the digest topospec
/// computes over its subject, and every fixture that holds approvals carries those digests, so its
/// cases fail or pass for the reason their comments name. `topospec approval digest` prints them:
/// one `exception <id> <digest>` line per exception of a declaration file, one `change <id>
/// <digest>` line for a change file.
#[test]
fn every_approval_of_a_fixture_is_at_its_subjects_digest() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures");
    let mut files = Vec::new();
    yaml_files(&root, &mut files);
    let mut checked = 0;
    let mut failures = Vec::new();
    for path in files {
        let source = fs::read_to_string(&path).expect("a fixture reads");
        if !source.contains("approved_at:") {
            continue;
        }
        checked += 1;
        let name = path
            .strip_prefix(&root)
            .unwrap_or(&path)
            .display()
            .to_string();
        let file = path.to_string_lossy().into_owned();
        let yaml: serde_yaml_ng::Value = serde_yaml_ng::from_str(&source).expect("YAML");
        let (printed, approvals) = match yaml.get("change") {
            Some(change) => (digests("--change", &file), change["approvals"].clone()),
            None => (digests("--spec", &file), yaml["approvals"].clone()),
        };
        let approvals = approvals.as_sequence().cloned().unwrap_or_default();
        if approvals.is_empty() {
            failures.push(format!("{name}: no approvals read"));
        }
        for approval in approvals {
            let subject = approval["subject"]["id"].as_str().unwrap_or_default();
            let kind = match approval["subject"]["kind"].as_str() {
                Some("exception") => "exception",
                _ => "change",
            };
            let revision = approval["revision"].as_str().unwrap_or_default();
            match printed.iter().find(|(k, id, _)| k == kind && id == subject) {
                Some((_, _, digest)) if digest == revision => {}
                Some((_, _, digest)) => failures.push(format!(
                    "{name}: the approval {:?} is at {revision}, not at the digest {digest} of {kind} {subject}",
                    approval["id"].as_str().unwrap_or_default()
                )),
                None => failures.push(format!(
                    "{name}: approval digest prints no {kind} {subject}: {printed:?}"
                )),
            }
        }
    }
    assert!(
        checked >= 10,
        "{checked} fixtures with approvals; the approval, change and declared-lifecycle fixtures hold 10"
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// `topospec approval digest` takes exactly one of `--spec` and `--change`, and refuses a file
/// that does not load, exit 2 with the loader's lines.
#[test]
fn the_digest_command_refuses_what_it_cannot_read() {
    for args in [
        vec!["approval"],
        vec!["approval", "sign"],
        vec!["approval", "digest"],
        vec![
            "approval", "digest", "--spec", "a.yaml", "--change", "b.yaml",
        ],
        vec!["approval", "digest", "--spec"],
    ] {
        let output = topospec(&args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(
            text(&output.stderr).contains("usage: topospec approval digest"),
            "{args:?}: {}",
            text(&output.stderr)
        );
    }
    let output = topospec(&["approval", "digest", "--change", &fixture("ecosystem.yaml")]);
    assert_eq!(output.status.code(), Some(2), "{}", text(&output.stderr));
    assert!(text(&output.stdout).is_empty());
    assert!(
        text(&output.stderr).starts_with("TS-SCHEMA "),
        "{}",
        text(&output.stderr)
    );
}

/// `topospec check --strict` gives a TS015 finding as `validate --strict` does: a violation, FAIL,
/// exit 1. Without `--strict` it reads no exception: the answer has no TS015, as its twin's has
/// none.
#[test]
fn check_fails_on_ts015_only_with_strict() {
    for (fail, pass) in [
        ("fail-TS015-expired.yaml", "pass-TS015-unexpired.yaml"),
        ("fail-TS015-unapproved.yaml", "pass-TS015-approved.yaml"),
    ] {
        let check = |file: &str, strict: bool| {
            let file = fixture(file);
            let mut args = vec!["check", "--format", "json", "--spec", &file];
            if strict {
                args.push("--strict");
            }
            let output = topospec(&args);
            let answer: serde_json::Value = serde_json::from_slice(&output.stdout)
                .unwrap_or_else(|e| panic!("{file}: JSON: {e}: {}", text(&output.stdout)));
            (output.status.code(), answer)
        };
        let (code, answer) = check(fail, true);
        assert_eq!(code, Some(1), "{fail}: {answer}");
        assert_eq!(answer["verdict"], "FAIL", "{fail}");
        let rules: Vec<&str> = answer["violations"]
            .as_array()
            .expect("violations")
            .iter()
            .map(|v| v["rule"].as_str().expect("a rule"))
            .collect();
        assert_eq!(rules, ["TS015"], "{fail}: {answer}");
        assert_eq!(answer["counts"]["TS015"], 1, "{fail}");
        let (code, answer) = check(pass, true);
        assert_eq!(code, Some(3), "{pass}: {answer}");
        assert_eq!(answer["counts"]["TS015"], 0, "{pass}");
        for file in [fail, pass] {
            let (code, answer) = check(file, false);
            assert_eq!(code, Some(3), "{file}: {answer}");
            assert!(
                !answer.to_string().contains("TS015"),
                "{file} without --strict: {answer}"
            );
        }
    }
}
