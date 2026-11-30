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

/// The acknowledgements file has one layout (design § 22 R20 (3)): inside the `acknowledged`
/// list one id per line, each directly below a `#` line that gives its reason; the key line
/// ends with `[`, the closing `]` stands on its own line, and the other members are one
/// `"key": "value"` line each. Every other layout is refused, exit 1, with a message naming
/// the line, before `ess` reads the file: an id the script does not see on a line of its own is
/// an id whose reason it cannot check.
#[test]
fn an_acknowledgements_file_in_another_layout_is_refused_naming_its_line() {
    let unchanged = fixture("unchanged");
    let removed = fixture("variant-removed");
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR")).join("spec-diff-layout");
    let (before, after) = digests(&unchanged, &removed);
    let head = format!(
        "# Reviewed breaking changes of spec/ against the baseline of task spec-diff.\n{{\n  \
         \"format\": \"ess-diff-acknowledgements/1\",\n  \"before\": \"{before}\",\n  \
         \"after\": \"{after}\",\n"
    );
    let other = "type/spec_diff_fixture.edges.EdgeType/variant-removed/other";
    // (name, document, the line the refusal names); lines 1-5 are `head`.
    let cases = [
        (
            "two-ids-on-a-line",
            format!(
                "{head}  \"acknowledged\": [\n    # reviewed\n    \"{REMOVED}\", \"{other}\"\n  ]\n}}\n"
            ),
            8,
        ),
        (
            "a-comment-after-the-id",
            format!(
                "{head}  \"acknowledged\": [\n    # reviewed\n    \"{REMOVED}\" # reviewed\n  ]\n}}\n"
            ),
            8,
        ),
        (
            "a-blank-line-between-reason-and-id",
            format!("{head}  \"acknowledged\": [\n    # reviewed\n\n    \"{REMOVED}\"\n  ]\n}}\n"),
            9,
        ),
        (
            "the-bracket-below-the-key",
            format!("{head}  \"acknowledged\":\n  [\n    # reviewed\n    \"{REMOVED}\"\n  ]\n}}\n"),
            6,
        ),
        (
            "an-escaped-key",
            format!("{head}  \"acknowledg\\u0065d\": [\n    \"{REMOVED}\"\n  ]\n}}\n"),
            6,
        ),
        (
            "an-empty-list-on-the-key-line",
            format!("{head}  \"acknowledged\": []\n}}\n"),
            6,
        ),
        (
            "a-second-list",
            format!(
                "{head}  \"acknowledged\": [\n    # reviewed\n    \"{REMOVED}\"\n  ],\n  \
                 \"acknowledged\": [\n    \"{REMOVED}\"\n  ]\n}}\n"
            ),
            10,
        ),
        (
            "a-list-not-closed",
            format!("{head}  \"acknowledged\": [\n    # reviewed\n    \"{REMOVED}\"\n}}\n"),
            9,
        ),
        (
            "a-one-line-document",
            format!(
                "# Reviewed.\n{{\"format\": \"ess-diff-acknowledgements/1\", \"before\": \
                 \"{before}\", \"after\": \"{after}\", \"acknowledged\": [\"{REMOVED}\"]}}\n"
            ),
            2,
        ),
        (
            "a-member-after-the-document",
            format!(
                "{head}  \"acknowledged\": [\n    # reviewed\n    \"{REMOVED}\"\n  ]\n}}\n[]\n"
            ),
            11,
        ),
    ];
    let mut passed = Vec::new();
    for (name, document, line) in cases {
        let path = write(&scratch, &format!("{name}.yaml"), &document);
        let output = spec_diff(&unchanged, &removed, Some(&path));
        if output.status.code() != Some(1) || !text(&output).contains(&format!("line {line}:")) {
            passed.push(format!(
                "{name}: exit {:?}, line {line} is not named:\n{}",
                output.status.code(),
                text(&output)
            ));
        }
    }
    assert!(
        passed.is_empty(),
        "an acknowledgements file in another layout is not refused:\n{}",
        passed.join("\n")
    );
}

/// A git repository of its own under the test's temporary directory, for the baseline choice of
/// `ci/spec-diff-baseline.sh` (design § 22 R20 (2)). Git reads neither the user's nor the
/// system's configuration, and nothing is fetched: a remote branch is a ref set by hand.
struct Repo {
    dir: PathBuf,
}

impl Repo {
    fn new(name: &str) -> Repo {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("spec-diff-baseline")
            .join(name);
        if dir.exists() {
            std::fs::remove_dir_all(&dir).expect("remove the repository of an earlier run");
        }
        std::fs::create_dir_all(&dir).expect("repository directory");
        let repo = Repo { dir };
        repo.git(&["init", "--quiet", "--initial-branch=main"]);
        std::fs::write(repo.dir.join(".gitignore"), "/target/\n").expect("write .gitignore");
        repo
    }

    fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        command
            .current_dir(&self.dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "spec-diff test")
            .env("GIT_AUTHOR_EMAIL", "spec-diff@example.invalid")
            .env("GIT_COMMITTER_NAME", "spec-diff test")
            .env("GIT_COMMITTER_EMAIL", "spec-diff@example.invalid")
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .env_remove("GITHUB_BASE_REF")
            .env_remove("SPEC_DIFF_TARGET");
        command
    }

    fn git(&self, args: &[&str]) -> String {
        let output = self.command("git").args(args).output().expect("git runs");
        assert!(output.status.success(), "git {args:?}:\n{}", text(&output));
        String::from_utf8_lossy(&output.stdout).trim().to_string()
    }

    /// Commits the tree with `spec/` a copy of the fixture `spec`, or without `spec/`.
    fn commit(&self, spec: Option<&str>, message: &str) -> String {
        let dir = self.dir.join("spec");
        if dir.exists() {
            std::fs::remove_dir_all(&dir).expect("remove spec/");
        }
        if let Some(name) = spec {
            std::fs::create_dir_all(&dir).expect("spec/");
            for entry in std::fs::read_dir(fixture(name)).expect("fixture reads") {
                let entry = entry.expect("fixture entry");
                std::fs::copy(entry.path(), dir.join(entry.file_name())).expect("copy fixture");
            }
        }
        std::fs::write(self.dir.join("README"), message).expect("write README");
        self.git(&["add", "--all"]);
        self.git(&["commit", "--quiet", "--no-gpg-sign", "--message", message]);
        self.git(&["rev-parse", "HEAD"])
    }

    /// A commit of the tree of HEAD with no parent: a history unrelated to HEAD's.
    fn unrelated(&self) -> String {
        self.git(&[
            "commit-tree",
            "--no-gpg-sign",
            "HEAD^{tree}",
            "-m",
            "an unrelated history",
        ])
    }

    /// `sh ci/spec-diff-baseline.sh`, the command of `task spec-diff`, run in this repository.
    fn gate(&self, env: &[(&str, &str)]) -> Output {
        let mut command = self.command("sh");
        command.arg(repo_root().join("ci/spec-diff-baseline.sh"));
        for (key, value) in env {
            command.env(key, value);
        }
        command.output().expect("sh ci/spec-diff-baseline.sh runs")
    }
}

/// The newest release tag reachable from HEAD is the baseline even where the merge base with the
/// target branch is another revision: here the merge base has no `spec/` and would pass, the tag
/// `0.10.0` holds the unchanged copy and HEAD the removed variant, so the comparison fails.
/// `0.10.0` is newer than `0.9.0`, which holds HEAD's own copy, and `2.0.0` is not reachable.
#[test]
fn a_release_tag_is_the_baseline_before_the_merge_base() {
    let repo = Repo::new("release-tag");
    let base = repo.commit(None, "before spec/");
    repo.git(&["update-ref", "refs/remotes/origin/main", &base]);
    repo.commit(Some("variant-removed"), "release 0.9.0");
    repo.git(&["tag", "0.9.0"]);
    repo.commit(Some("unchanged"), "release 0.10.0");
    repo.git(&["tag", "0.10.0"]);
    repo.commit(Some("variant-removed"), "remove a variant");
    let unreachable = repo.unrelated();
    repo.git(&["tag", "2.0.0", &unreachable]);

    let output = repo.gate(&[]);
    assert_eq!(
        output.status.code(),
        Some(4),
        "the release tag 0.10.0 is not the baseline:\n{}",
        text(&output)
    );
    assert!(
        text(&output).contains("the newest release tag 0.10.0") && text(&output).contains(REMOVED),
        "the gate does not name the tag and the removed variant:\n{}",
        text(&output)
    );
}

/// A tag that is not `<major>.<minor>.<patch>` in digits is never the baseline: the merge base
/// with `origin/main`, HEAD itself, is.
#[test]
fn a_tag_that_is_not_a_release_is_never_the_baseline() {
    let repo = Repo::new("other-tags");
    repo.commit(Some("unchanged"), "tagged, not released");
    for tag in ["v0.1.0", "0.1.0-rc.1", "0.1", "nightly"] {
        repo.git(&["tag", tag]);
    }
    let head = repo.commit(Some("variant-removed"), "remove a variant");
    repo.git(&["update-ref", "refs/remotes/origin/main", &head]);

    let output = repo.gate(&[]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "a tag that is not a release is the baseline:\n{}",
        text(&output)
    );
    assert!(
        text(&output).contains("no release tag")
            && text(&output).contains("the merge base of HEAD with origin/main"),
        "the gate does not name the merge base as its baseline:\n{}",
        text(&output)
    );
}

#[test]
fn a_baseline_without_spec_passes_with_nothing_to_compare() {
    let repo = Repo::new("no-spec");
    let base = repo.commit(None, "before spec/");
    repo.git(&["update-ref", "refs/remotes/origin/main", &base]);
    repo.commit(Some("unchanged"), "add spec/");

    let output = repo.gate(&[]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "a baseline without spec/ fails:\n{}",
        text(&output)
    );
    assert!(
        text(&output).contains(&format!(
            "the baseline {base} has no spec/; nothing to compare"
        )),
        "the gate does not say there is nothing to compare:\n{}",
        text(&output)
    );
}

/// No merge base fails, exit 1, naming the target: a target branch that was never fetched, and
/// one with a history unrelated to HEAD's.
#[test]
fn no_merge_base_fails_naming_the_target() {
    let repo = Repo::new("no-merge-base");
    repo.commit(Some("unchanged"), "add spec/");
    let unrelated = repo.unrelated();
    repo.git(&["branch", "unrelated", &unrelated]);

    for (env, target) in [
        (vec![], "origin/main"),
        (vec![("SPEC_DIFF_TARGET", "unrelated")], "unrelated"),
    ] {
        let output = repo.gate(&env);
        assert_eq!(
            output.status.code(),
            Some(1),
            "no merge base with {target} passes:\n{}",
            text(&output)
        );
        assert!(
            text(&output).contains(&format!("no merge base of HEAD with {target}")),
            "the failure does not name {target}:\n{}",
            text(&output)
        );
    }
}

/// On a pull request the target branch `origin/$GITHUB_BASE_REF` comes before
/// `$SPEC_DIFF_TARGET`, which comes before `origin/main` (design § 22 R20 (2)).
#[test]
fn the_pull_request_target_comes_before_the_named_target() {
    let repo = Repo::new("target-order");
    let base = repo.commit(None, "before spec/");
    repo.git(&["update-ref", "refs/remotes/origin/base", &base]);
    repo.git(&["branch", "integration", &base]);
    repo.commit(Some("unchanged"), "add spec/");

    for (env, target) in [
        (
            vec![("GITHUB_BASE_REF", "base"), ("SPEC_DIFF_TARGET", "absent")],
            "origin/base",
        ),
        (vec![("SPEC_DIFF_TARGET", "integration")], "integration"),
    ] {
        let output = repo.gate(&env);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{env:?}: the target is not {target}:\n{}",
            text(&output)
        );
        assert!(
            text(&output).contains(&format!("the merge base of HEAD with {target}")),
            "{env:?}: the gate does not name {target}:\n{}",
            text(&output)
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
    let spec_diff = serde_yaml_ng::to_string(&tasks["spec-diff"]["cmds"]).expect("cmds");
    assert!(
        spec_diff.contains("sh ci/spec-diff-baseline.sh") && !spec_diff.contains("git "),
        "the spec-diff task does not leave the baseline to ci/spec-diff-baseline.sh: {spec_diff}"
    );
}
