//! Adversarial cases of `topospec graph` and TS003 in `topospec validate` (story `build-graph`,
//! `docs/graph.md`, design § 12.2): exit codes, output that cannot be written, IDs with every
//! character an ID may hold, and the order of system files.

use std::fs::OpenOptions;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

const HEAD: &str = "schema: topospec/0.1\necosystem:\n  id: demo\n";

fn system(id: &str) -> String {
    format!(
        "  - id: {id}\n    kind: library\n    domain: systems\n    lifecycle: experimental\n    owner: demo:maintainers\n    purpose: Hold a node\n"
    )
}

fn edge(id: &str, source: &str, target: &str) -> String {
    format!(
        "  - id: {id}\n    type: build_depends_on\n    source: {{kind: system, id: {source}}}\n    target: {{kind: system, id: {target}}}\n"
    )
}

/// A fresh directory under the target's scratch directory holding `files` (path, text).
fn tree(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("graph-adversary")
        .join(name);
    if root.exists() {
        std::fs::remove_dir_all(&root).expect("removes the old tree");
    }
    std::fs::create_dir_all(&root).expect("creates the root");
    for (path, text) in files {
        std::fs::write(root.join(path), text).expect("writes");
    }
    root
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_topospec"))
        .args(args)
        .output()
        .expect("run topospec")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// IDs holding `.`, `_`, `:`, `/` and `-` (R11) render as quoted labels and stay one line each.
#[test]
fn ids_with_every_allowed_punctuation_render_as_quoted_labels() {
    let spec = format!(
        "{HEAD}systems:\n{}{}relationships:\n{}",
        system("demo:a.b_c/d-e"),
        system("demo:end"),
        edge("demo:x", "demo:end", "demo:a.b_c/d-e")
    );
    let root = tree("punctuation", &[("ecosystem.yaml", &spec)]);
    let path = root.join("ecosystem.yaml");
    let output = run(&[
        "graph",
        "--spec",
        path.to_str().unwrap(),
        "--view",
        "build",
        "--format",
        "mermaid",
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    assert_eq!(
        text(&output.stdout),
        "flowchart LR\n    n0[\"demo:a.b_c/d-e\"]\n    n1[\"demo:end\"]\n    n1 --> n0\n"
    );
}

/// A topology with no systems and no edges renders as the header alone.
#[test]
fn an_empty_topology_renders_as_the_header_alone() {
    let root = tree(
        "empty",
        &[("ecosystem.yaml", &format!("{HEAD}systems: []\n"))],
    );
    let path = root.join("ecosystem.yaml");
    let output = run(&[
        "graph",
        "--spec",
        path.to_str().unwrap(),
        "--view",
        "build",
        "--format",
        "mermaid",
    ]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    assert_eq!(text(&output.stdout), "flowchart LR\n");
}

/// A resolver finding and a build cycle in one file: exit 2 with the finding, no TS003.
#[test]
fn an_input_finding_wins_over_a_build_cycle() {
    let spec = format!(
        "{HEAD}systems:\n{}{}relationships:\n{}{}{}",
        system("demo:a"),
        system("demo:b"),
        edge("demo:ab", "demo:a", "demo:b"),
        edge("demo:ba", "demo:b", "demo:a"),
        edge("demo:bad", "demo:a", "demo:missing")
    );
    let root = tree("input-wins", &[("ecosystem.yaml", &spec)]);
    let path = root.join("ecosystem.yaml");
    let output = run(&["validate", "--spec", path.to_str().unwrap(), "--digest"]);
    let stderr = text(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert!(output.stdout.is_empty());
    assert!(!stderr.contains("TS003"), "{stderr}");
    assert!(
        stderr.starts_with("TS002 $.relationships[demo:bad].target"),
        "{stderr}"
    );
}

/// Two cycles in two system files, named in either order: one byte-identical stderr.
#[test]
fn system_file_order_does_not_change_the_ts003_lines() {
    let one = format!(
        "schema: topospec/0.1\nsystems:\n{}{}",
        system("demo:z"),
        system("demo:y")
    );
    let two = format!(
        "schema: topospec/0.1\nsystems:\n{}{}",
        system("demo:a"),
        system("demo:b")
    );
    let rels = format!(
        "relationships:\n{}{}{}{}",
        edge("demo:zy", "demo:z", "demo:y"),
        edge("demo:yz", "demo:y", "demo:z"),
        edge("demo:ab", "demo:a", "demo:b"),
        edge("demo:ba", "demo:b", "demo:a")
    );
    let forward = format!("{HEAD}system_files:\n  - one.yaml\n  - two.yaml\n{rels}");
    let backward = format!("{HEAD}system_files:\n  - two.yaml\n  - one.yaml\n{rels}");
    let a = tree(
        "order-forward",
        &[
            ("ecosystem.yaml", &forward),
            ("one.yaml", &one),
            ("two.yaml", &two),
        ],
    );
    let b = tree(
        "order-backward",
        &[
            ("ecosystem.yaml", &backward),
            ("one.yaml", &one),
            ("two.yaml", &two),
        ],
    );
    let first = run(&[
        "validate",
        "--spec",
        a.join("ecosystem.yaml").to_str().unwrap(),
    ]);
    let second = run(&[
        "validate",
        "--spec",
        b.join("ecosystem.yaml").to_str().unwrap(),
    ]);
    assert_eq!(first.status.code(), Some(1), "{}", text(&first.stderr));
    assert_eq!(first.stderr, second.stderr);
    assert_eq!(
        text(&first.stderr),
        "TS003 $.relationships: a cycle in the build projection: demo:a, demo:b\nTS003 $.relationships: a cycle in the build projection: demo:y, demo:z\n"
    );
}

/// The rendering on a device that refuses every write exits 4 (design § 12.2, `docs/graph.md`).
#[test]
fn graph_output_that_cannot_be_written_exits_4() {
    let spec = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/b10x/ecosystem.yaml");
    let full = OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("/dev/full opens");
    let output = Command::new(env!("CARGO_BIN_EXE_topospec"))
        .args([
            "graph",
            "--spec",
            spec.to_str().unwrap(),
            "--view",
            "build",
            "--format",
            "mermaid",
        ])
        .stdout(Stdio::from(full))
        .stderr(Stdio::piped())
        .output()
        .expect("run topospec");
    assert_eq!(output.status.code(), Some(4), "{}", text(&output.stderr));
}

/// TS003 lines that cannot be written exit 4, not 1.
#[test]
fn ts003_lines_that_cannot_be_written_exit_4() {
    let spec = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/graph/fail-TS003-cycle.yaml");
    let full = OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("/dev/full opens");
    let output = Command::new(env!("CARGO_BIN_EXE_topospec"))
        .args(["validate", "--spec", spec.to_str().unwrap()])
        .stderr(Stdio::from(full))
        .output()
        .expect("run topospec");
    assert_eq!(output.status.code(), Some(4));
}
