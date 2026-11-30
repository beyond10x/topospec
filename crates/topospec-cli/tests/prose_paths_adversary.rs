//! Adversarial cases of story `prose-read-by-tests` (design § 22 R27): a pull request that
//! changes only files the tests read runs the tests. The derivation of `prose_paths` finds the
//! files a test names in a string literal; a test that lists a directory reads every file in it
//! without naming one, and `*.md` calls a Markdown file added there prose.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

/// The exit code of `sh ci/prose-only.sh` with the one changed path `path` on stdin.
fn prose_only(path: &str) -> Option<i32> {
    let root = repo_root();
    let mut child = Command::new("sh")
        .arg(root.join("ci/prose-only.sh"))
        .current_dir(&root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run sh ci/prose-only.sh");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(format!("{path}\n").as_bytes())
        .expect("write the path");
    child
        .wait_with_output()
        .expect("wait for ci/prose-only.sh")
        .status
        .code()
}

/// Each directory here is listed whole by a test, which fails on a file it does not expect: a
/// pull request that adds only a `README.md` to one of them skips the tests and leaves `main`
/// red. The tests that list them:
///
/// - `fixtures/policy/`: `policy::strict_validate_passes_each_pass_fixture_and_fails_each_fail_fixture_with_its_code`
///   (`names.len() == 9`) of topospec-cli, `policy::every_policy_fixture_passes_or_fails_with_its_code`
///   (the exact list) of topospec-core;
/// - `fixtures/graph/`: `graph::every_graph_fixture_validates_or_fails_with_its_code` (a name that
///   is neither `pass-*` nor `fail-<code>-*` panics);
/// - `fixtures/change/`: `change::each_change_fixture_passes_or_fails_with_its_code` (runs every
///   entry as a fixture);
/// - `fixtures/conform/`: `conform::each_conform_fixture_exits_with_its_verdict_and_prints_its_expected_document`
///   (the exact list);
/// - `fixtures/negative/upward-build-edge/`: `negative::the_negative_fixture_is_the_b10x_fixture_with_one_upward_build_edge`
///   (the exact list `ecosystem.yaml`, `policies`, `systems`);
/// - `fixtures/b10x/systems/`: the same test (its files equal those of the negative fixture).
#[test]
fn a_markdown_file_added_to_a_directory_a_test_lists_runs_the_build() {
    let prose: Vec<&str> = [
        "fixtures/policy/README.md",
        "fixtures/graph/README.md",
        "fixtures/change/README.md",
        "fixtures/conform/README.md",
        "fixtures/negative/upward-build-edge/README.md",
        "fixtures/b10x/systems/README.md",
    ]
    .into_iter()
    .filter(|path| prose_only(path) != Some(1))
    .collect();
    assert_eq!(
        prose,
        Vec::<&str>::new(),
        "ci/prose-only.sh calls these prose, so a pull request that adds only one of them skips \
         the tests that list its directory and fail on it"
    );
}
