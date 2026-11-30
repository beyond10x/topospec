//! Tests of the spec-diff gate (design § 22 R20): `task check` runs `task spec-diff`, which
//! compares `spec/` with its baseline through `ci/spec-diff.sh`, and a breaking or unknown change
//! fails until `spec/acknowledgements.yaml` acknowledges it with a reason.
//!
//! The diff runs on the fixture pair under `tests/fixtures/spec-diff/`: `unchanged` and
//! `variant-removed`, which differs only in one removed enum variant. One test runs every case
//! of the pair; `ess verify diff` of the pair takes milliseconds.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The one change of the fixture pair.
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

/// `sh ci/spec-diff.sh <from> <to> [<acknowledgements>]`, the comparison `task spec-diff` runs.
fn spec_diff(from: &Path, to: &Path, acknowledgements: Option<&Path>) -> Output {
    let root = repo_root();
    let mut command = Command::new("sh");
    command
        .arg(root.join("ci/spec-diff.sh"))
        .arg(from)
        .arg(to)
        .current_dir(&root);
    if let Some(path) = acknowledgements {
        command.arg(path);
    }
    command
        .output()
        .expect("sh ci/spec-diff.sh runs (install the ess release spec/ess-inputs.yaml requires)")
}

/// The `before` and `after` spec digests of the comparison of `from` with `to`, read from
/// `ess verify diff --format json` run in `to`, so that its `requires:` pin decides the release.
fn digests(from: &Path, to: &Path) -> (String, String) {
    let output = Command::new("ess")
        .current_dir(to)
        .args([
            "verify",
            "diff",
            "--compatibility",
            "--format",
            "json",
            "--from",
        ])
        .arg(from)
        .args(["--to", "."])
        .output()
        .expect("the `ess` CLI runs");
    assert!(
        output.status.success(),
        "ess verify diff --format json:\n{}",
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

/// An acknowledgements file in the form of `spec/acknowledgements.yaml`: the
/// `ess-diff-acknowledgements/1` JSON document, each acknowledged id preceded by a `#` line that
/// gives its reason (no comment line where the reason is `None`).
fn acknowledgements(before: &str, after: &str, ids: &[(&str, Option<&str>)]) -> String {
    let mut items = Vec::new();
    for (id, reason) in ids {
        let mut item = String::new();
        if let Some(reason) = reason {
            item.push_str(&format!("    # {reason}\n"));
        }
        item.push_str(&format!("    \"{id}\""));
        items.push(item);
    }
    format!(
        "# Reviewed breaking changes of spec/ against the baseline of task spec-diff.\n\
         {{\n  \"format\": \"ess-diff-acknowledgements/1\",\n  \"before\": \"{before}\",\n  \
         \"after\": \"{after}\",\n  \"acknowledged\": [\n{}\n  ]\n}}\n",
        items.join(",\n")
    )
}

fn write(dir: &Path, name: &str, contents: &str) -> PathBuf {
    std::fs::create_dir_all(dir).expect("scratch directory");
    let path = dir.join(name);
    std::fs::write(&path, contents).expect("write acknowledgements");
    path
}

#[test]
fn a_removed_variant_fails_until_acknowledged() {
    let unchanged = fixture("unchanged");
    let removed = fixture("variant-removed");
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR")).join("spec-diff");

    let same = spec_diff(&unchanged, &unchanged, None);
    assert_eq!(
        same.status.code(),
        Some(0),
        "the unchanged copy against itself:\n{}",
        text(&same)
    );

    let broken = spec_diff(&unchanged, &removed, None);
    assert_eq!(
        broken.status.code(),
        Some(4),
        "the removed variant passes unacknowledged:\n{}",
        text(&broken)
    );
    assert!(
        text(&broken).contains(&format!("fails --fail-on breaking-or-unknown: {REMOVED}")),
        "the failure does not name the removed variant:\n{}",
        text(&broken)
    );

    let (before, after) = digests(&unchanged, &removed);
    let reviewed = write(
        &scratch,
        "reviewed.yaml",
        &acknowledgements(
            &before,
            &after,
            &[(REMOVED, Some("`calls` is retired; no stored edge holds it"))],
        ),
    );
    let acknowledged = spec_diff(&unchanged, &removed, Some(&reviewed));
    assert_eq!(
        acknowledged.status.code(),
        Some(0),
        "the acknowledged removal still fails:\n{}",
        text(&acknowledged)
    );
    assert!(
        text(&acknowledged).contains("passed (1 acknowledged)"),
        "the gate does not count the acknowledgement:\n{}",
        text(&acknowledged)
    );

    let (_, other) = digests(&unchanged, &unchanged);
    let stale = write(
        &scratch,
        "stale.yaml",
        &acknowledgements(
            &before,
            &other,
            &[(REMOVED, Some("reviewed against another revision"))],
        ),
    );
    let refused = spec_diff(&unchanged, &removed, Some(&stale));
    assert_eq!(
        refused.status.code(),
        Some(1),
        "an acknowledgement of another pair of revisions is not refused:\n{}",
        text(&refused)
    );

    let unreasoned = write(
        &scratch,
        "unreasoned.yaml",
        &acknowledgements(&before, &after, &[(REMOVED, None)]),
    );
    let refused = spec_diff(&unchanged, &removed, Some(&unreasoned));
    assert_eq!(
        refused.status.code(),
        Some(1),
        "an acknowledgement without a reason is not refused:\n{}",
        text(&refused)
    );
    assert!(
        text(&refused).contains(REMOVED),
        "the refusal does not name the id without a reason:\n{}",
        text(&refused)
    );

    let absent = spec_diff(&unchanged, &removed, Some(&scratch.join("absent.yaml")));
    assert_eq!(
        absent.status.code(),
        Some(4),
        "a missing acknowledgements file lets the removal pass:\n{}",
        text(&absent)
    );

    let unneeded = spec_diff(&unchanged, &unchanged, Some(&stale));
    assert_eq!(
        unneeded.status.code(),
        Some(0),
        "acknowledgements of an earlier change fail a comparison that needs none:\n{}",
        text(&unneeded)
    );
}

/// The fixture pair runs under the `ess` release `spec/` pins.
#[test]
fn the_fixture_pair_pins_the_ess_release_of_the_specification() {
    let requires = |path: PathBuf| {
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{} reads: {error}", path.display()));
        text.lines()
            .filter(|line| line.starts_with("requires:"))
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    let pinned = requires(repo_root().join("spec/ess-inputs.yaml"));
    assert_eq!(pinned.len(), 1, "spec/ess-inputs.yaml: {pinned:?}");
    for name in ["unchanged", "variant-removed"] {
        assert_eq!(
            requires(fixture(name).join("ess-inputs.yaml")),
            pinned,
            "the fixture {name} pins another ess release than spec/"
        );
    }
}

#[test]
fn the_check_task_runs_the_spec_diff_task() {
    let path = repo_root().join("Taskfile.yml");
    let text = std::fs::read_to_string(&path).expect("Taskfile.yml reads");
    let taskfile: serde_yaml_ng::Value = serde_yaml_ng::from_str(&text).expect("Taskfile.yml");
    let tasks = &taskfile["tasks"];
    assert!(
        tasks["spec-diff"].is_mapping(),
        "Taskfile.yml has no task spec-diff"
    );
    let cmds = tasks["check"]["cmds"]
        .as_sequence()
        .expect("the check task has cmds");
    assert!(
        cmds.iter()
            .any(|cmd| cmd["task"].as_str() == Some("spec-diff")),
        "the check task does not run spec-diff: {cmds:?}"
    );
}
