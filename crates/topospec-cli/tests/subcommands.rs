//! The `topospec` command registers its subcommands, refuses an unknown one with exit 2, and
//! each subcommand no story has implemented yet exits 2 with "not implemented".

use std::process::{Command, Output};

const SUBCOMMANDS: &[&str] = &["validate", "graph", "change", "discover", "check"];

fn topospec(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_topospec"))
        .args(args)
        .output()
        .expect("run topospec")
}

#[test]
fn an_unknown_subcommand_exits_2_and_names_the_known_ones() {
    let output = topospec(&["no-such-subcommand"]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "stderr: {stderr}");
    assert!(stderr.contains("unknown subcommand"), "stderr: {stderr}");
    for name in SUBCOMMANDS {
        assert!(
            stderr.contains(name),
            "usage does not name {name}: {stderr}"
        );
    }
}

#[test]
fn no_subcommand_exits_2() {
    let output = topospec(&[]);
    assert_eq!(
        output.status.code(),
        Some(2),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn every_subcommand_is_registered() {
    for name in SUBCOMMANDS {
        let output = topospec(&[name]);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            !stderr.contains("unknown subcommand"),
            "{name} is not registered: {stderr}"
        );
        assert!(
            output.status.code().is_some(),
            "{name} ended without an exit code"
        );
    }
}

/// A skeleton subcommand exits exactly 2 and says it is not implemented, naming itself.
///
/// Each `<name>_is_a_skeleton` test below holds until the story that implements `<name>`; that
/// story deletes its test and replaces it with tests of the behaviour in its own module.
fn assert_skeleton(name: &str) {
    let output = topospec(&[name]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "{name}: stderr: {stderr}");
    assert!(
        stderr.contains(&format!("topospec {name}: not implemented")),
        "{name}: stderr: {stderr}"
    );
}

#[test]
fn validate_is_a_skeleton() {
    assert_skeleton("validate");
}

#[test]
fn graph_is_a_skeleton() {
    assert_skeleton("graph");
}

#[test]
fn change_is_a_skeleton() {
    assert_skeleton("change");
}

#[test]
fn discover_is_a_skeleton() {
    assert_skeleton("discover");
}

#[test]
fn check_is_a_skeleton() {
    assert_skeleton("check");
}
