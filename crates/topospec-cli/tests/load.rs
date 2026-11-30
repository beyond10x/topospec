//! Command-line tests of what `topospec_core::load` and `topospec_core::resolve` do:
//! `topospec validate --spec <file>` exits 0 on every `fixtures/validate/pass-*.yaml` and exits 2
//! on every `fixtures/validate/fail-<code>.yaml`, printing `<code> <path>: <message>` lines.

use std::path::PathBuf;
use std::process::{Command, Output};

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/validate")
}

fn topospec(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_topospec"))
        .args(args)
        .output()
        .expect("run topospec")
}

/// The fixtures whose file name starts with `prefix`, sorted.
fn named(prefix: &str) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(fixtures())
        .expect("fixtures/validate/ exists")
        .map(|e| e.expect("entry").path())
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with(prefix))
        })
        .collect();
    paths.sort();
    paths
}

#[test]
fn validate_exits_0_on_every_pass_fixture() {
    let paths = named("pass-");
    assert!(paths.len() >= 3, "pass fixtures: {paths:?}");
    for path in paths {
        let output = topospec(&["validate", "--spec", path.to_str().unwrap()]);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}: {stderr}",
            path.display()
        );
        assert!(stderr.is_empty(), "{}: {stderr}", path.display());
    }
}

#[test]
fn validate_exits_2_on_every_fail_fixture_printing_its_code() {
    let paths = named("fail-");
    assert!(paths.len() >= 7, "fail fixtures: {paths:?}");
    for path in paths {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let code = name
            .strip_prefix("fail-")
            .and_then(|n| n.strip_suffix(".yaml"))
            .expect("fail-<code>.yaml");
        let output = topospec(&["validate", "--spec", path.to_str().unwrap()]);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{name}: {stderr}");
        assert!(output.stdout.is_empty(), "{name}: stdout is not empty");
        let lines: Vec<&str> = stderr.lines().collect();
        assert!(!lines.is_empty(), "{name}: no diagnostic");
        for line in &lines {
            assert!(
                line.starts_with(&format!("{code} $")) && line.contains(": "),
                "{name}: not a `{code} <path>: <message>` line: {line}"
            );
        }
    }
}

#[test]
fn the_acceptance_codes_each_have_a_fail_fixture() {
    for code in [
        "TS-DUPLICATE-KEY",
        "TS001",
        "TS-SCHEMA",
        "TS002",
        "TS-ALIAS-AMBIGUOUS",
        "TS-ALIAS-CYCLE",
        "TS-ID-CHARS",
    ] {
        assert!(
            fixtures().join(format!("fail-{code}.yaml")).is_file(),
            "no fail-{code}.yaml"
        );
    }
}

#[test]
fn digest_prints_one_digest_the_same_for_both_orders() {
    let digest = |name: &str| {
        let path = fixtures().join(name);
        let output = topospec(&["validate", "--spec", path.to_str().unwrap(), "--digest"]);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).expect("utf-8")
    };
    let minimal = digest("pass-minimal.yaml");
    assert!(
        minimal.starts_with("sha256:") && minimal.ends_with('\n') && minimal.lines().count() == 1,
        "{minimal:?}"
    );
    assert_eq!(minimal, digest("pass-reordered.yaml"));
    assert_ne!(minimal, digest("pass-references.yaml"));
}

#[test]
fn validate_without_spec_exits_2_with_usage() {
    for args in [
        &["validate"][..],
        &["validate", "--spec"],
        &["validate", "--bogus"],
    ] {
        let output = topospec(args);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{args:?}: {stderr}");
        assert!(
            stderr.contains("usage: topospec validate --spec <file> [--digest]"),
            "{args:?}: {stderr}"
        );
    }
}

#[test]
fn an_unreadable_spec_exits_2() {
    let path = fixtures().join("no-such-file.yaml");
    let output = topospec(&["validate", "--spec", path.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("cannot read"), "{stderr}");
}
