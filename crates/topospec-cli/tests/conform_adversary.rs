//! Adversarial command-line cases of `topospec check` on the committed b10x fixture: design
//! § 10.5 gives PASS only "with sufficient evidence and coverage", and § 18.2 does not treat zero
//! reported violations under incomplete coverage as success.

use std::path::PathBuf;
use std::process::{Command, Output};

fn b10x() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/b10x")
}

fn check(observations: &[&str]) -> Output {
    let dir = b10x();
    let mut args = vec![
        "check".to_string(),
        "--format".to_string(),
        "json".to_string(),
        "--spec".to_string(),
        dir.join("ecosystem.yaml").to_string_lossy().into_owned(),
        "--observations".to_string(),
    ];
    for name in observations {
        args.push(
            dir.join("observations")
                .join(name)
                .to_string_lossy()
                .into_owned(),
        );
    }
    Command::new(env!("CARGO_BIN_EXE_topospec"))
        .args(&args)
        .output()
        .expect("run topospec")
}

/// `github.json` holds repository metadata only: no manifest of any system was read, so TS006
/// judged nothing.
#[test]
fn b10x_with_repository_metadata_alone_is_not_pass() {
    let output = check(&["github.json"]);
    assert_eq!(
        output.status.code(),
        Some(3),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}

/// `cargo.json` lists `unexamined` dependencies for every system and `unresolved` ones for
/// CloudSpec, ESS and Weft: the evidence is not whole, so zero unexpected edges is no PASS.
#[test]
fn b10x_with_incomplete_cargo_coverage_is_not_pass() {
    let output = check(&["github.json", "cargo.json"]);
    assert_eq!(
        output.status.code(),
        Some(3),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}
