//! Tests of the list of planning and prose paths a pull request may change without the build.
//!
//! `ci/prose-only.sh` reads changed paths on stdin and exits 0 only when every one matches a
//! pattern of `ci/prose-paths.txt`; the `check` workflow runs it first and skips every later step
//! on a prose-only pull request.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

/// The exit code of `sh ci/prose-only.sh` with `paths` on stdin, one per line.
fn prose_only(paths: &[&str]) -> Option<i32> {
    let root = repo_root();
    let mut child = Command::new("sh")
        .arg(root.join("ci/prose-only.sh"))
        .current_dir(&root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run sh ci/prose-only.sh");
    let mut input = String::new();
    for path in paths {
        input.push_str(path);
        input.push('\n');
    }
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(input.as_bytes())
        .expect("write paths");
    let output = child.wait_with_output().expect("wait for ci/prose-only.sh");
    assert!(
        output.status.code().is_some_and(|c| c == 0 || c == 1),
        "ci/prose-only.sh {paths:?}: {:?}, stderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    output.status.code()
}

#[test]
fn a_planning_and_prose_only_set_skips_the_build() {
    assert_eq!(
        prose_only(&[
            ".engineering/planning/stories/x.md",
            ".engineering/project.yaml",
            "README.md",
            "docs/design/topospec-v0.1.md",
        ]),
        Some(0)
    );
}

#[test]
fn a_set_with_one_code_path_runs_the_build() {
    assert_eq!(prose_only(&["README.md", "crates/x/src/lib.rs"]), Some(1));
    assert_eq!(
        prose_only(&[".engineering/project.yaml", ".github/workflows/check.yml"]),
        Some(1)
    );
}

#[test]
fn an_empty_set_runs_the_build() {
    assert_eq!(prose_only(&[]), Some(1));
}

#[test]
fn a_path_that_only_contains_md_runs_the_build() {
    for path in [
        "docs/x.md.rs",
        "x.mdx",
        "engineering/x.rs",
        "a/.engineering/x.rs",
    ] {
        assert_eq!(prose_only(&[path]), Some(1), "{path}");
    }
}

/// The steps of the job in a workflow `text` whose job's steps sit under `    steps:`, each as
/// its lines of text.
fn steps_of(text: &str) -> Vec<String> {
    let steps = text
        .split_once("\n    steps:\n")
        .expect("steps: of the check job")
        .1;
    let mut blocks: Vec<String> = Vec::new();
    for line in steps.lines() {
        if line.starts_with("      - ") {
            blocks.push(String::new());
        } else if !line.is_empty() && !line.starts_with("       ") {
            break;
        }
        if let Some(block) = blocks.last_mut() {
            block.push_str(line);
            block.push('\n');
        }
    }
    blocks
}

/// The skip condition every step after the path check carries.
const SKIP: &str = "if: steps.paths.outputs.prose_only != 'true'";

/// The steps among `steps` that do not carry [`SKIP`] at the start of an `if:`.
fn unskipped(steps: &[String]) -> Vec<&String> {
    steps
        .iter()
        .filter(|s| !s.lines().any(|l| l.trim_start().starts_with(SKIP)))
        .collect()
}

#[test]
fn the_step_parser_finds_a_step_without_the_skip_condition() {
    let text = format!(
        "jobs:\n  check:\n    steps:\n      - uses: a\n\n      - name: b\n        {SKIP} && x\n        run: |\n          b\n      - name: c\n        if: steps.other.outputs.y != 'true'\n        run: c\n  other:\n    steps:\n      - run: d\n"
    );
    let steps = steps_of(&text);
    assert_eq!(steps.len(), 3, "{steps:?}");
    assert_eq!(unskipped(&steps[1..]), vec![&steps[2]]);
}

#[test]
fn the_check_job_runs_prose_only_first_and_skips_every_later_step() {
    let text = std::fs::read_to_string(repo_root().join(".github/workflows/check.yml"))
        .expect("read .github/workflows/check.yml");
    let steps = steps_of(&text);
    let before_steps = text.split_once("\n    steps:\n").expect("steps:").0;
    assert!(
        !before_steps.to_lowercase().contains("cargo")
            && !steps[0].to_lowercase().contains("cargo"),
        "a workflow or job setting before the path check names cargo; a skipped job's log shows it"
    );
    assert!(
        steps[0].contains("uses: actions/checkout@") && steps[0].contains("fetch-depth: 2"),
        "the first step must check out the merge commit with its parents: {}",
        steps[0]
    );
    let paths = &steps[1];
    assert!(
        paths.contains("id: paths") && paths.contains("sh ci/prose-only.sh"),
        "the second step must be the path check: {paths}"
    );
    assert!(
        !paths.to_lowercase().contains("cargo"),
        "the path check names cargo: {paths}"
    );
    let later = &steps[2..];
    assert!(
        later.iter().any(|s| s.contains("run: task check")),
        "the gate step is not after the path check"
    );
    assert_eq!(
        unskipped(later),
        Vec::<&String>::new(),
        "steps after the path check without `{SKIP}`"
    );
}
