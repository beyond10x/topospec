//! The `topospec` command registers its subcommands and refuses an unknown one with exit 2. Each
//! subcommand's behaviour is tested in its own module; `check`, the last skeleton, is tested in
//! `conform`.

use std::process::{Command, Output};

const SUBCOMMANDS: &[&str] = &[
    "validate", "graph", "change", "discover", "check", "approval",
];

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
