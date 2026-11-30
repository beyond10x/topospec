//! Adversarial cases for the spec-diff gate (design § 22 R20 (3)): `ci/spec-diff.sh` refuses an
//! acknowledged id of `spec/acknowledgements.yaml` that has no `#` reason line above it, exit 1.
//! The file is JSON, so the same document can be laid out in more than one way; the rule holds
//! for the document, not for one layout of it.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The one change of the fixture pair of `spec_diff.rs`.
const REMOVED: &str = "type/spec_diff_fixture.edges.EdgeType/variant-removed/calls";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/spec-diff")
        .join(name)
}

fn text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// `sh ci/spec-diff.sh unchanged variant-removed <acknowledgements>`.
fn gate(acknowledgements: &Path) -> Output {
    let root = repo_root();
    Command::new("sh")
        .arg(root.join("ci/spec-diff.sh"))
        .arg(fixture("unchanged"))
        .arg(fixture("variant-removed"))
        .arg(acknowledgements)
        .current_dir(&root)
        .output()
        .expect("sh ci/spec-diff.sh runs")
}

/// The `before` and `after` digests of the fixture pair, from `ess verify diff --format json`.
fn digests() -> (String, String) {
    let output = Command::new("ess")
        .current_dir(fixture("variant-removed"))
        .args([
            "verify",
            "diff",
            "--compatibility",
            "--format",
            "json",
            "--from",
        ])
        .arg(fixture("unchanged"))
        .args(["--to", "."])
        .output()
        .expect("the `ess` CLI runs");
    assert!(
        output.status.success(),
        "ess verify diff:\n{}",
        text(&output)
    );
    let delta: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("ess verify diff writes JSON");
    let digest = |side: &str| {
        delta[side]["spec_digest"]
            .as_str()
            .unwrap_or_else(|| panic!("no {side}.spec_digest in {delta}"))
            .to_string()
    };
    (digest("before"), digest("after"))
}

/// The acknowledgements document with the given `acknowledged` member, written as is.
fn document(before: &str, after: &str, acknowledged: &str) -> String {
    format!(
        "# Reviewed breaking changes of spec/ against the baseline of task spec-diff.\n\
         {{\n  \"format\": \"ess-diff-acknowledgements/1\",\n  \"before\": \"{before}\",\n  \
         \"after\": \"{after}\",\n{acknowledged}\n}}\n"
    )
}

fn write(name: &str, contents: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("spec-diff-adversary");
    std::fs::create_dir_all(&dir).expect("scratch directory");
    let path = dir.join(name);
    std::fs::write(&path, contents).expect("write acknowledgements");
    path
}

/// Each layout acknowledges the removed variant with the right digests and no reason line at
/// all. R20 (3): "`ci/spec-diff.sh` refuses an acknowledged id without one (exit 1)". The
/// script recognises an id only on a line that holds nothing but one quoted string, so an id on
/// the line of the `acknowledged` key, or on the line that closes the list, is never checked,
/// and `ess` accepts the acknowledgement: the gate passes a breaking change with no reason.
#[test]
fn an_acknowledged_id_without_a_reason_is_refused_in_every_json_layout() {
    let (before, after) = digests();
    let layouts = [
        (
            "on-the-key-line.yaml",
            format!("  \"acknowledged\": [\"{REMOVED}\"]"),
        ),
        (
            "with-the-closing-bracket.yaml",
            format!("  \"acknowledged\": [\n    \"{REMOVED}\"]"),
        ),
    ];
    let mut passed = Vec::new();
    for (name, acknowledged) in layouts {
        let path = write(name, &document(&before, &after, &acknowledged));
        let output = gate(&path);
        if output.status.code() != Some(1) || !text(&output).contains("without a reason") {
            passed.push(format!(
                "{name}: exit {:?}, no reason line refused:\n{}",
                output.status.code(),
                text(&output)
            ));
        }
    }
    assert!(
        passed.is_empty(),
        "an acknowledgement without a reason is not refused:\n{}",
        passed.join("\n")
    );
}

/// A reason line that holds no reason, and an id that is not the last of its list, are refused
/// as an id without a reason (R20 (3)). The cases of `spec_diff.rs` give either a written
/// reason or no `#` line at all, and only one id, which never carries the list's comma.
#[test]
fn an_empty_reason_and_an_unreasoned_first_id_are_refused() {
    let (before, after) = digests();
    let cases = [
        (
            "hash-only.yaml",
            format!("  \"acknowledged\": [\n    #\n    \"{REMOVED}\"\n  ]"),
        ),
        (
            "hashes-and-blanks.yaml",
            format!("  \"acknowledged\": [\n    #  #  \n    \"{REMOVED}\"\n  ]"),
        ),
        (
            "first-of-two.yaml",
            format!(
                "  \"acknowledged\": [\n    \"{REMOVED}\",\n    # reviewed\n    \
                 \"type/spec_diff_fixture.edges.EdgeType/variant-removed/other\"\n  ]"
            ),
        ),
    ];
    let mut passed = Vec::new();
    for (name, acknowledged) in cases {
        let path = write(name, &document(&before, &after, &acknowledged));
        let output = gate(&path);
        let refused = text(&output).contains(&format!("\"{REMOVED}\" without a reason"));
        if output.status.code() != Some(1) || !refused {
            passed.push(format!(
                "{name}: exit {:?}, the id without a reason is not named:\n{}",
                output.status.code(),
                text(&output)
            ));
        }
    }
    assert!(
        passed.is_empty(),
        "an acknowledgement without a reason is not refused:\n{}",
        passed.join("\n")
    );
}
