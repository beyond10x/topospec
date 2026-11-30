//! Command-line tests of what `topospec_core::graph` does: `topospec graph --spec <file> --view
//! build --format mermaid` renders the build projection, and `topospec validate` reports each
//! cycle of the build projection as TS003 and exits 1 (design § 9.2, § 12.2).

use std::path::PathBuf;
use std::process::{Command, Output};

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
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

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// The acceptance of story `build-graph`.
#[test]
fn the_b10x_build_graph_is_the_committed_mermaid_file() {
    let spec = fixture("b10x/ecosystem.yaml");
    let output = topospec(&[
        "graph", "--spec", &spec, "--view", "build", "--format", "mermaid",
    ]);
    assert_eq!(output.status.code(), Some(0), "stderr: {}", stderr(&output));
    assert!(output.stderr.is_empty(), "stderr: {}", stderr(&output));
    let committed = std::fs::read(fixtures().join("b10x/generated/build.mmd"))
        .expect("fixtures/b10x/generated/build.mmd");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&committed)
    );
    assert_eq!(output.stdout, committed);
    let text = String::from_utf8(committed).expect("UTF-8");
    for system in [
        "b10x:ess",
        "b10x:cloudspec",
        "b10x:weft",
        "b10x:substrate",
        "b10x:cortex",
        "b10x:slot",
    ] {
        assert!(
            text.contains(&format!("[\"{system}\"]")),
            "build.mmd does not name {system}"
        );
    }
}

#[test]
fn validate_reports_a_build_cycle_as_ts003_and_exits_1() {
    let output = topospec(&[
        "validate",
        "--spec",
        &fixture("graph/fail-TS003-cycle.yaml"),
    ]);
    assert_eq!(output.status.code(), Some(1), "stderr: {}", stderr(&output));
    assert!(output.stdout.is_empty());
    assert_eq!(
        stderr(&output),
        "TS003 $.relationships: a cycle in the build projection: demo:alpha, demo:beta, demo:gamma\n"
    );
}

#[test]
fn validate_reports_a_self_loop_as_a_cycle_of_one() {
    let output = topospec(&[
        "validate",
        "--spec",
        &fixture("graph/fail-TS003-self-loop.yaml"),
    ]);
    assert_eq!(output.status.code(), Some(1), "stderr: {}", stderr(&output));
    assert_eq!(
        stderr(&output),
        "TS003 $.relationships: a cycle in the build projection: demo:alpha\n"
    );
}

#[test]
fn validate_reports_a_build_cycle_through_a_providers_contract() {
    let output = topospec(&[
        "validate",
        "--spec",
        &fixture("graph/fail-TS003-contract.yaml"),
    ]);
    assert_eq!(output.status.code(), Some(1), "stderr: {}", stderr(&output));
    assert!(output.stdout.is_empty());
    assert_eq!(
        stderr(&output),
        "TS003 $.relationships: a cycle in the build projection: demo:alpha, demo:beta\n"
    );
}

/// Design § 22 R18 (10): the digest identifies the input, not its verdict, so a topology with a
/// build cycle exits 1 and still prints its digest with `--digest`; a change to it can name it
/// as its base. This replaces the choice of story `build-graph` to print no digest.
#[test]
fn validate_prints_the_digest_of_a_topology_with_a_build_cycle() {
    let spec = fixture("graph/fail-TS003-cycle.yaml");
    let output = topospec(&["validate", "--spec", &spec, "--digest"]);
    assert_eq!(output.status.code(), Some(1), "stderr: {}", stderr(&output));
    assert!(stderr(&output).starts_with("TS003 "), "{}", stderr(&output));
    let digest = topospec_core::load::load_and_resolve_file(std::path::Path::new(&spec))
        .expect("the fixture resolves")
        .topology
        .digest();
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("{digest}\n")
    );
}

/// Every `fixtures/graph/pass-*.yaml` validates; every `fail-<code>-<case>.yaml` exits 1 with
/// `<code>` findings only.
#[test]
fn every_graph_fixture_validates_or_fails_with_its_code() {
    let mut names: Vec<String> = std::fs::read_dir(fixtures().join("graph"))
        .expect("fixtures/graph/")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert!(names.len() >= 3, "{names:?}");
    for name in names {
        let output = topospec(&["validate", "--spec", &fixture(&format!("graph/{name}"))]);
        let text = stderr(&output);
        if name.starts_with("pass-") {
            assert_eq!(output.status.code(), Some(0), "{name}: {text}");
            assert!(text.is_empty(), "{name}: {text}");
        } else {
            let code = name
                .strip_prefix("fail-")
                .and_then(|n| n.split('-').next())
                .unwrap_or_else(|| panic!("{name} is neither pass-* nor fail-<code>-*"));
            assert_eq!(output.status.code(), Some(1), "{name}: {text}");
            assert!(!text.is_empty(), "{name}: no finding");
            for line in text.lines() {
                assert!(line.starts_with(&format!("{code} $")), "{name}: {line}");
            }
        }
    }
}

#[test]
fn graph_renders_a_cyclic_build_projection_and_exits_0() {
    let output = topospec(&[
        "graph",
        "--spec",
        &fixture("graph/fail-TS003-cycle.yaml"),
        "--view",
        "build",
        "--format",
        "mermaid",
    ]);
    assert_eq!(output.status.code(), Some(0), "stderr: {}", stderr(&output));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "flowchart LR\n    n0[\"demo:alpha\"]\n    n1[\"demo:beta\"]\n    n2[\"demo:gamma\"]\n    n0 --> n1\n    n1 --> n2\n    n2 --> n0\n"
    );
}

#[test]
fn graph_refuses_bad_arguments_with_exit_2() {
    let spec = fixture("b10x/ecosystem.yaml");
    for args in [
        vec!["graph"],
        vec!["graph", "--view", "build", "--format", "mermaid"],
        vec!["graph", "--spec", &spec, "--format", "mermaid"],
        vec!["graph", "--spec", &spec, "--view", "build"],
        vec![
            "graph", "--spec", &spec, "--view", "runtime", "--format", "mermaid",
        ],
        vec![
            "graph", "--spec", &spec, "--view", "build", "--format", "dot",
        ],
        vec![
            "graph", "--spec", &spec, "--spec", &spec, "--view", "build", "--format", "mermaid",
        ],
        vec![
            "graph", "--spec", &spec, "--view", "build", "--format", "mermaid", "--extra",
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
fn graph_refuses_an_invalid_spec_with_its_findings_and_exit_2() {
    let output = topospec(&[
        "graph",
        "--spec",
        &fixture("validate/fail-TS002.yaml"),
        "--view",
        "build",
        "--format",
        "mermaid",
    ]);
    let text = stderr(&output);
    assert_eq!(output.status.code(), Some(2), "{text}");
    assert!(output.stdout.is_empty());
    assert!(!text.is_empty());
    for line in text.lines() {
        assert!(line.starts_with("TS002 $"), "{line}");
    }
}
