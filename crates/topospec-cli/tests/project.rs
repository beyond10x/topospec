//! Command-line tests of what `topospec_core::project` does: `topospec graph --spec <file> --format
//! parts-links` writes the `topospec-graph/1` projection of the whole topology
//! (`docs/projection.md`).

use std::path::PathBuf;
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `topospec <args>` run in the repository's root, as the committed projection was written.
fn topospec(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_topospec"))
        .args(args)
        .current_dir(root())
        .output()
        .expect("run topospec")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// The acceptance of story `graph-projection`.
#[test]
fn the_b10x_projection_is_the_committed_file() {
    let output = topospec(&[
        "graph",
        "--spec",
        "fixtures/b10x/ecosystem.yaml",
        "--format",
        "parts-links",
    ]);
    assert_eq!(output.status.code(), Some(0), "stderr: {}", stderr(&output));
    assert!(output.stderr.is_empty(), "stderr: {}", stderr(&output));
    let committed = std::fs::read(root().join("fixtures/b10x/generated/b10x.topospec-graph.yaml"))
        .expect("fixtures/b10x/generated/b10x.topospec-graph.yaml");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&committed)
    );
    assert_eq!(output.stdout, committed);
}

/// The projection is of the whole topology, so a view is refused with it; the format is required.
#[test]
fn parts_links_refuses_a_view_and_bad_arguments_with_exit_2() {
    let spec = "fixtures/b10x/ecosystem.yaml";
    for args in [
        vec![
            "graph",
            "--spec",
            spec,
            "--view",
            "build",
            "--format",
            "parts-links",
        ],
        vec!["graph", "--spec", spec],
        vec!["graph", "--format", "parts-links"],
        vec![
            "graph",
            "--spec",
            spec,
            "--format",
            "parts-links",
            "--format",
            "parts-links",
        ],
    ] {
        let output = topospec(&args);
        let text = stderr(&output);
        assert_eq!(output.status.code(), Some(2), "{args:?}: {text}");
        assert!(output.stdout.is_empty(), "{args:?}");
        assert!(text.starts_with("topospec graph: "), "{args:?}: {text}");
    }
}

#[test]
fn parts_links_refuses_an_invalid_spec_with_its_findings_and_exit_2() {
    let output = topospec(&[
        "graph",
        "--spec",
        "fixtures/validate/fail-TS002.yaml",
        "--format",
        "parts-links",
    ]);
    let text = stderr(&output);
    assert_eq!(output.status.code(), Some(2), "{text}");
    assert!(output.stdout.is_empty());
    assert!(!text.is_empty());
    for line in text.lines() {
        assert!(line.starts_with("TS002 $"), "{line}");
    }
}

/// The source path is the `--spec` argument as given: run from another directory with another
/// path to the same file, only that line differs.
#[test]
fn the_source_path_is_the_spec_argument_as_given() {
    let output = Command::new(env!("CARGO_BIN_EXE_topospec"))
        .args([
            "graph",
            "--spec",
            "b10x/ecosystem.yaml",
            "--format",
            "parts-links",
        ])
        .current_dir(root().join("fixtures"))
        .output()
        .expect("run topospec");
    assert_eq!(output.status.code(), Some(0), "stderr: {}", stderr(&output));
    let committed =
        std::fs::read_to_string(root().join("fixtures/b10x/generated/b10x.topospec-graph.yaml"))
            .expect("committed projection");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        committed.replacen(
            "  path: fixtures/b10x/ecosystem.yaml\n",
            "  path: b10x/ecosystem.yaml\n",
            1
        )
    );
}
