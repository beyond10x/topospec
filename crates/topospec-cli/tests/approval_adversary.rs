//! Adversarial cases for story `approval-records` (design § 22 R31, § 9.4): what the acceptance
//! table over `fixtures/approval/` does not say.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture(name: &str) -> String {
    root()
        .join("fixtures/approval")
        .join(name)
        .to_string_lossy()
        .into_owned()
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

/// § 9.4: "Expired exceptions fail strict validation". `topospec check --strict` "checks [a
/// declaration file] as `topospec validate` does" (`docs/conformance.md`, `--strict`: "as in
/// `topospec validate --strict`"), and before this story a file with `exceptions` did not load at
/// all, so `check` refused it. Now it loads, and `check --strict` gives an expired or unapproved
/// exception the same answer as its passing twin: the strict gate a pack runs no longer sees
/// TS015. `docs/conformance.md` still says this version reads no exceptions.
#[test]
fn check_strict_refuses_what_validate_strict_refuses_for_exceptions() {
    let mut problems = Vec::new();
    for (fail, pass) in [
        ("fail-TS015-expired.yaml", "pass-TS015-unexpired.yaml"),
        ("fail-TS015-unapproved.yaml", "pass-TS015-approved.yaml"),
    ] {
        let validate = topospec(&["validate", "--strict", "--spec", &fixture(fail)]);
        assert_eq!(
            validate.status.code(),
            Some(1),
            "validate --strict refuses {fail}: {}",
            text(&validate.stderr)
        );
        let check = |file: &str| {
            topospec(&[
                "check",
                "--strict",
                "--format",
                "json",
                "--spec",
                &fixture(file),
            ])
        };
        let (failed, passed) = (check(fail), check(pass));
        let answer = |o: &Output| format!("{}{}", text(&o.stdout), text(&o.stderr));
        if failed.status.code() != Some(1) || !answer(&failed).contains("TS015") {
            problems.push(format!(
                "check --strict {fail}: exit {:?}, no TS015 FAIL (its twin {pass} exits {:?}); answer:\n{}",
                failed.status.code(),
                passed.status.code(),
                answer(&failed)
            ));
        }
    }
    let conformance =
        fs::read_to_string(root().join("docs/conformance.md")).expect("conformance.md reads");
    if conformance.contains("this version reads no exceptions") {
        problems.push(
            "docs/conformance.md says `this version reads no exceptions`; the loader reads them since R31"
                .to_string(),
        );
    }
    assert!(problems.is_empty(), "{}", problems.join("\n\n"));
}
