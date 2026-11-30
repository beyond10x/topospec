//! Command-line tests of what `topospec_core::conform` does: `topospec check` compares the
//! topology with its observations and prints a `topospec-check/1` document with a verdict and
//! fingerprinted findings (design § 10.4, § 10.5), exit 0, 1 or 3, and exit 2 with `{"error":
//! …}` (§ 12.2; `docs/conformance.md`).

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

fn conform() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/conform")
}

fn arg(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn topospec(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_topospec"))
        .args(args)
        .output()
        .expect("run topospec")
}

fn check(dir: &Path) -> Output {
    topospec(&[
        "check",
        "--strict",
        "--format",
        "json",
        "--spec",
        &arg(&dir.join("ecosystem.yaml")),
        "--observations",
        &arg(&dir.join("observations.json")),
    ])
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// The findings of `answer` (violations, then warnings) of the finding type `kind`.
fn of_type<'a>(answer: &'a Value, kind: &str) -> Vec<&'a Value> {
    ["violations", "warnings"]
        .iter()
        .flat_map(|key| answer[key].as_array().expect("a list").iter())
        .filter(|finding| finding["type"] == kind)
        .collect()
}

/// The acceptance of story `conformance-report`: each `fixtures/conform/<verdict>-<type>/` exits
/// 1 for `fail` and 3 for `unknown`, prints one finding of `<type>` whose fingerprint is the same
/// on the copy in `reordered/`, and prints its `expected.json` byte for byte.
#[test]
fn each_conform_fixture_exits_with_its_verdict_and_prints_its_expected_document() {
    let mut names: Vec<String> = std::fs::read_dir(conform())
        .expect("fixtures/conform/")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .filter(|name| !name.starts_with("error-"))
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "fail-missing-required-edge",
            "fail-unexpected-edge",
            "unknown-missing-observation",
            "unknown-stale-evidence",
            "unknown-unresolved-target",
        ]
    );
    for name in names {
        let (verdict, kind) = name.split_once('-').unwrap();
        let (exit, word) = match verdict {
            "fail" => (1, "FAIL"),
            "unknown" => (3, "UNKNOWN"),
            other => panic!("{name}: verdict {other}"),
        };
        let dir = conform().join(&name);
        let output = check(&dir);
        let text = stdout(&output);
        assert_eq!(
            output.status.code(),
            Some(exit),
            "{name}: {text}{}",
            stderr(&output)
        );
        let answer: Value = serde_json::from_str(&text).expect("stdout is JSON");
        assert_eq!(answer["format"], "topospec-check/1", "{name}");
        assert_eq!(answer["verdict"], word, "{name}");
        let found = of_type(&answer, kind);
        assert_eq!(found.len(), 1, "{name}: {text}");
        let fingerprint = found[0]["fingerprint"].as_str().expect("a fingerprint");
        assert!(fingerprint.starts_with("sha256:"), "{name}: {fingerprint}");

        let reordered = check(&dir.join("reordered"));
        assert_eq!(reordered.status.code(), Some(exit), "{name}/reordered");
        let again: Value = serde_json::from_str(&stdout(&reordered)).expect("stdout is JSON");
        let found = of_type(&again, kind);
        assert_eq!(found.len(), 1, "{name}/reordered: {}", stdout(&reordered));
        assert_eq!(found[0]["fingerprint"], fingerprint, "{name}/reordered");

        let expected = std::fs::read_to_string(dir.join("expected.json")).expect("expected.json");
        assert_eq!(text, expected, "{name}");
        assert_eq!(stdout(&reordered), expected, "{name}/reordered");
    }
}

/// `fixtures/conform/error-stale-projection/`: a projection whose `source.digest` is not the digest
/// of its `ecosystem.yaml` is refused with exit 2 and `{"error": …}`, run in that directory: found
/// beside it, `expected.json`, or named by `--spec`, `expected-spec.json`.
#[test]
fn a_stale_projection_exits_2_printing_its_expected_error() {
    let dir = std::fs::canonicalize(conform().join("error-stale-projection")).expect("the fixture");
    let read = |name: &str| std::fs::read_to_string(dir.join(name)).expect(name);
    for (expected, args) in [
        (
            read("expected.json"),
            vec![
                "check",
                "--strict",
                "--format",
                "json",
                "--projection",
                "projection.yaml",
            ],
        ),
        (
            read("expected-spec.json"),
            vec![
                "check",
                "--format",
                "json",
                "--spec",
                "ecosystem.yaml",
                "--projection",
                "projection.yaml",
            ],
        ),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_topospec"))
            .current_dir(&dir)
            .args(&args)
            .output()
            .expect("run topospec");
        assert_eq!(
            output.status.code(),
            Some(2),
            "{args:?}: {}",
            stderr(&output)
        );
        assert_eq!(stdout(&output), expected, "{args:?}");
    }
}

/// A projection that is current is checked as its source is.
#[test]
fn a_current_projection_is_checked_as_its_source() {
    let dir = conform().join("fail-unexpected-edge");
    let spec = arg(&dir.join("ecosystem.yaml"));
    let graph = topospec(&["graph", "--spec", &spec, "--format", "parts-links"]);
    assert_eq!(graph.status.code(), Some(0), "{}", stderr(&graph));
    let scratch = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("conform-current-projection");
    std::fs::create_dir_all(&scratch).expect("scratch");
    let projection = scratch.join("projection.yaml");
    std::fs::write(&projection, &graph.stdout).expect("projection written");
    let observations = arg(&dir.join("observations.json"));
    let by_projection = topospec(&[
        "check",
        "--strict",
        "--format",
        "json",
        "--spec",
        &spec,
        "--projection",
        &arg(&projection),
        "--observations",
        &observations,
    ]);
    let expected = std::fs::read_to_string(dir.join("expected.json")).expect("expected.json");
    assert_eq!(
        by_projection.status.code(),
        Some(1),
        "{}",
        stderr(&by_projection)
    );
    assert_eq!(stdout(&by_projection), expected);
}

/// Without observations the comparison is listed in `not_run`, and the verdict is UNKNOWN.
#[test]
fn without_observations_the_comparison_is_not_run_and_the_run_exits_3() {
    let spec = arg(&conform().join("fail-unexpected-edge/ecosystem.yaml"));
    let output = topospec(&["check", "--format", "json", "--spec", &spec]);
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    let answer: Value = serde_json::from_str(&stdout(&output)).expect("stdout is JSON");
    assert_eq!(answer["verdict"], "UNKNOWN");
    assert_eq!(answer["valid"], true);
    assert_eq!(answer["not_run"], serde_json::json!(["TS006", "TS017"]));
}

/// Bad arguments and unreadable inputs exit 2 with `{"error": …}` on stdout in JSON form, and a
/// message on stderr in text form.
#[test]
fn bad_input_exits_2_with_an_error_document() {
    let dir = conform().join("fail-unexpected-edge");
    let spec = arg(&dir.join("ecosystem.yaml"));
    let missing = arg(&dir.join("no-such-file.json"));
    for args in [
        vec!["check", "--format", "json"],
        vec!["check", "--format", "json", "--spec", &spec, "--bogus"],
        vec![
            "check",
            "--format",
            "json",
            "--spec",
            &spec,
            "--observations",
            &missing,
        ],
        vec![
            "check",
            "--format",
            "json",
            "--spec",
            &spec,
            "--observations",
            &spec,
        ],
    ] {
        let output = topospec(&args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        let answer: Value = serde_json::from_str(&stdout(&output))
            .unwrap_or_else(|e| panic!("{args:?}: {e}: {}", stdout(&output)));
        let keys: Vec<&String> = answer.as_object().expect("an object").keys().collect();
        assert_eq!(keys, ["error"], "{args:?}");
        assert!(answer["error"].as_str().is_some_and(|e| !e.is_empty()));
    }
    let output = topospec(&["check", "--spec", &spec, "--bogus"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(
        stderr(&output).contains("topospec check:"),
        "{}",
        stderr(&output)
    );
}

/// `topospec check --format json` over the b10x fixture with the named files of
/// `fixtures/b10x/observations/`, and its answer.
fn b10x(files: &[&str]) -> (Output, Value) {
    let dir = conform().join("../b10x");
    let spec = arg(&dir.join("ecosystem.yaml"));
    let paths: Vec<String> = files
        .iter()
        .map(|name| arg(&dir.join("observations").join(name)))
        .collect();
    let mut args = vec![
        "check",
        "--format",
        "json",
        "--spec",
        &spec,
        "--observations",
    ];
    args.extend(paths.iter().map(String::as_str));
    let output = topospec(&args);
    let answer = serde_json::from_str(&stdout(&output))
        .unwrap_or_else(|e| panic!("{e}: {}{}", stdout(&output), stderr(&output)));
    (output, answer)
}

/// With both observation files every b10x system is read at its head, and each read left
/// dependencies unexamined: one `incomplete-coverage` finding per system naming its counts, no
/// violation, UNKNOWN, exit 3 (R23 (10)).
#[test]
fn b10x_with_both_observation_files_is_unknown_for_its_incomplete_coverage() {
    let (output, answer) = b10x(&["github.json", "cargo.json"]);
    assert_eq!(output.status.code(), Some(3), "{answer}");
    assert_eq!(answer["verdict"], "UNKNOWN");
    assert_eq!(answer["violations"], serde_json::json!([]), "{answer}");
    let incomplete = of_type(&answer, "incomplete-coverage");
    let systems: Vec<&str> = incomplete
        .iter()
        .map(|f| f["subject"].as_str().expect("a subject"))
        .collect();
    assert_eq!(
        systems,
        [
            "b10x:cloudspec",
            "b10x:cortex",
            "b10x:ess",
            "b10x:slot",
            "b10x:substrate",
            "b10x:weft"
        ],
        "{answer}"
    );
    for finding in incomplete {
        let observed = finding["observed"].as_str().expect("observed");
        assert!(observed.contains("unexamined "), "{finding}");
    }
}

/// `cargo.json` alone has no repository observation to judge its freshness by: one
/// `freshness-unknown` finding per system, UNKNOWN, exit 3, never FAIL (R23 (12)).
#[test]
fn b10x_cargo_evidence_alone_has_unknown_freshness() {
    let (output, answer) = b10x(&["cargo.json"]);
    assert_eq!(output.status.code(), Some(3), "{answer}");
    assert_eq!(answer["verdict"], "UNKNOWN");
    assert_eq!(answer["violations"], serde_json::json!([]), "{answer}");
    assert_eq!(of_type(&answer, "freshness-unknown").len(), 6, "{answer}");
}

/// The text form names the verdict and each finding, and exits as the JSON form does.
#[test]
fn the_text_form_names_the_verdict_and_each_finding() {
    let dir = conform().join("fail-unexpected-edge");
    let output = topospec(&[
        "check",
        "--strict",
        "--spec",
        &arg(&dir.join("ecosystem.yaml")),
        "--observations",
        &arg(&dir.join("observations.json")),
    ]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.starts_with("verdict FAIL\n"), "{text}");
    assert!(
        text.lines()
            .any(|line| line.starts_with("violation TS006 unexpected-edge demo:alpha: ")),
        "{text}"
    );
}

/// Every YAML file under `dir` and its directories, in byte order.
fn yaml_files(dir: &Path, found: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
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

/// `topospec check --strict` refuses what `topospec validate --strict` refuses and passes what it
/// passes, over every declaration file under `fixtures/` (the class of the review finding that
/// `check --strict` passed an expired exception, design § 22 R31 (11)): without observations,
/// validate's exit 1 is check's FAIL (1), or its refusal (2) for a lifecycle finding, which
/// `check` refuses as invalid input (R30 (4)); validate's exit 0 is check's UNKNOWN (3); validate's
/// exit 2 is check's 2. A file that is no declaration file (a change, a system file) exits 2 in
/// both.
#[test]
fn check_strict_agrees_with_validate_strict_over_every_fixture() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures");
    let mut files = Vec::new();
    yaml_files(&root, &mut files);
    assert!(files.len() > 50, "{} fixture files", files.len());
    let mut failures = Vec::new();
    let mut failing = 0;
    for path in &files {
        let file = arg(path);
        let validate = topospec(&["validate", "--strict", "--spec", &file])
            .status
            .code();
        let check = topospec(&["check", "--strict", "--format", "json", "--spec", &file])
            .status
            .code();
        let agrees = match validate {
            Some(1) => matches!(check, Some(1 | 2)),
            Some(0) => check == Some(3),
            Some(2) => check == Some(2),
            _ => false,
        };
        failing += usize::from(validate == Some(1));
        if !agrees {
            failures.push(format!(
                "{}: validate --strict exits {validate:?}, check --strict {check:?}",
                path.strip_prefix(&root).unwrap_or(path).display()
            ));
        }
    }
    assert!(failing >= 5, "{failing} fixtures validate --strict refuses");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
