//! Tests of the list of planning and prose paths a pull request may change without the build.
//!
//! `ci/prose-only.sh` reads changed paths on stdin and exits 0 only when every one matches a
//! pattern of `ci/prose-paths.txt`; the `check` workflow runs it first and, on a prose-only pull
//! request, skips every step that installs or runs the build and runs the files and plan checks.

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
pub(crate) fn steps_of(text: &str) -> Vec<String> {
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

/// The skip condition every step that builds or tests carries.
const SKIP: &str = "if: steps.paths.outputs.prose_only != 'true'";

/// Whether `step` carries [`SKIP`]: an `if:` that is the condition itself, or the condition
/// joined to others with `&&` only. Any `||` could run the step on a prose-only pull request.
pub(crate) fn carries_skip(step: &str) -> bool {
    let condition = SKIP.strip_prefix("if:").expect("SKIP is an if:").trim();
    step.lines().any(|line| {
        line.trim_start().strip_prefix("if:").is_some_and(|expr| {
            !expr.contains("||") && expr.split("&&").any(|part| part.trim() == condition)
        })
    })
}

/// The steps among `steps` that do not carry [`SKIP`].
fn unskipped(steps: &[String]) -> Vec<&String> {
    steps.iter().filter(|s| !carries_skip(s)).collect()
}

/// What in a step's text says it installs or runs the Rust build: a step that names one of these
/// must carry [`SKIP`], and a skipped job's log must not show one.
const BUILD_WORDS: [&str; 6] = [
    "cargo",
    "rustup",
    "rustc",
    "rust-cache",
    "nextest",
    "task check",
];

/// The words of [`BUILD_WORDS`] that `text` names, in any case.
pub(crate) fn build_words(text: &str) -> Vec<&'static str> {
    let text = text.to_lowercase();
    BUILD_WORDS
        .into_iter()
        .filter(|w| text.contains(w))
        .collect()
}

#[test]
fn the_step_parser_finds_a_step_without_the_skip_condition() {
    let text = format!(
        "jobs:\n  check:\n    steps:\n      - uses: a\n\n      - name: b\n        {SKIP} && x\n        run: |\n          b\n      - name: c\n        if: steps.other.outputs.y != 'true'\n        run: c\n      - name: d\n        if: x && !({SKIP_CONDITION} && y)\n  other:\n    steps:\n      - run: d\n",
        SKIP_CONDITION = SKIP.strip_prefix("if: ").expect("if:")
    );
    let steps = steps_of(&text);
    assert_eq!(steps.len(), 4, "{steps:?}");
    assert_eq!(unskipped(&steps[1..]), vec![&steps[2], &steps[3]]);
}

#[test]
fn a_build_word_is_found_in_any_case() {
    assert_eq!(
        build_words("env:\n  CARGO_TERM_COLOR: always\n"),
        vec!["cargo"]
    );
    assert_eq!(
        build_words("run: rustup toolchain install x; rustc --version"),
        vec!["rustup", "rustc"]
    );
    assert_eq!(build_words("run: task files plan"), Vec::<&str>::new());
}

#[test]
fn the_check_job_runs_prose_only_first_and_skips_every_build_step() {
    let text = std::fs::read_to_string(repo_root().join(".github/workflows/check.yml"))
        .expect("read .github/workflows/check.yml");
    let steps = steps_of(&text);
    let before_steps = text.split_once("\n    steps:\n").expect("steps:").0;
    assert_eq!(
        build_words(before_steps),
        Vec::<&str>::new(),
        "a workflow or job setting names the build; a skipped job's log shows it"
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
    let later = &steps[2..];
    assert!(
        later
            .iter()
            .any(|s| s.contains("run: task check") && carries_skip(s)),
        "the gate step is not after the path check or does not carry `{SKIP}`"
    );
    assert!(
        later
            .iter()
            .any(|s| s.contains("run: task files plan") && !carries_skip(s)),
        "no step runs the files and plan checks on a prose-only pull request"
    );
    let unskipped_builds: Vec<(&String, Vec<&str>)> = steps[..2]
        .iter()
        .chain(unskipped(later))
        .map(|s| (s, build_words(s)))
        .filter(|(_, words)| !words.is_empty())
        .collect();
    assert!(
        unskipped_builds.is_empty(),
        "steps a prose-only pull request runs that name the build (carry `{SKIP}`): \
         {unskipped_builds:?}"
    );
}

/// The `run: |` body of the path check step (the second step of the `check` job).
fn paths_step_script() -> String {
    let text = std::fs::read_to_string(repo_root().join(".github/workflows/check.yml"))
        .expect("read .github/workflows/check.yml");
    let steps = steps_of(&text);
    let step = &steps[1];
    let body = step
        .split_once("        run: |\n")
        .expect("run: | of the path check step")
        .1;
    let mut script = String::new();
    for line in body.lines() {
        script.push_str(line.strip_prefix("          ").unwrap_or(line.trim_start()));
        script.push('\n');
    }
    script
}

/// Runs `git` in `dir` with no user or system configuration.
fn git(dir: &std::path::Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
        .output()
        .expect("run git");
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

/// The `prose_only` output the path check step `script` writes for a pull request whose head
/// applies `edits` (a path and its new content, `None` to delete it) to a small base tree, run
/// on the merge commit as `actions/checkout` leaves it.
fn paths_step_output(name: &str, script: &str, edits: &[(&str, Option<&str>)]) -> String {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("prose-step-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let repo = dir.join("repo");
    std::fs::create_dir_all(&repo).expect("fixture dir");
    let root = repo_root();
    let base: [(&str, String); 6] = [
        (
            "ci/prose-only.sh",
            std::fs::read_to_string(root.join("ci/prose-only.sh")).expect("prose-only.sh"),
        ),
        (
            "ci/prose-paths.txt",
            std::fs::read_to_string(root.join("ci/prose-paths.txt")).expect("prose-paths.txt"),
        ),
        ("README.md", "readme\n".to_string()),
        ("CLAUDE.md", "Read AGENTS.md.\n".to_string()),
        ("crates/x/src/lib.rs", "pub fn x() {}\n".to_string()),
        (".engineering/project.yaml", "name: x\n".to_string()),
    ];
    let write = |path: &str, content: Option<&str>| {
        let file = repo.join(path);
        match content {
            Some(content) => {
                std::fs::create_dir_all(file.parent().expect("parent")).expect("mkdir");
                std::fs::write(&file, content).expect("write fixture file");
            }
            None => std::fs::remove_file(&file).expect("delete fixture file"),
        }
    };
    git(&repo, &["init", "-q", "-b", "base"]);
    for (path, content) in &base {
        write(path, Some(content));
    }
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "base"]);
    git(&repo, &["switch", "-q", "-c", "pr"]);
    for (path, content) in edits {
        write(path, *content);
    }
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "pr"]);
    let head = git(&repo, &["rev-parse", "HEAD"]);
    git(&repo, &["switch", "-q", "base"]);
    git(
        &repo,
        &["commit", "-q", "--allow-empty", "-m", "base moves"],
    );
    git(&repo, &["merge", "-q", "--no-ff", "-m", "merge", "pr"]);
    let script_file = dir.join("step.sh");
    std::fs::write(&script_file, script).expect("write step script");
    let output_file = dir.join("github-output");
    let run = Command::new("bash")
        .args(["--noprofile", "--norc", "-eo", "pipefail"])
        .arg(&script_file)
        .current_dir(&repo)
        .env("EVENT", "pull_request")
        .env("PR_HEAD", &head)
        .env("GITHUB_OUTPUT", &output_file)
        .env("RUNNER_TEMP", &dir)
        .output()
        .expect("run the path check step");
    assert!(
        run.status.success(),
        "path check step: {:?}\n{}\n{}",
        run.status,
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    let outputs = std::fs::read_to_string(&output_file).expect("read GITHUB_OUTPUT");
    let value = outputs
        .lines()
        .find_map(|l| l.strip_prefix("prose_only="))
        .expect("prose_only output")
        .to_string();
    let _ = std::fs::remove_dir_all(&dir);
    value
}

#[test]
fn the_path_check_step_skips_a_planning_pull_request_and_runs_a_code_one() {
    let script = paths_step_script();
    assert_eq!(
        paths_step_output(
            "planning",
            &script,
            &[(".engineering/planning/stories/y.md", Some("y\n"))]
        ),
        "true"
    );
    assert_eq!(
        paths_step_output(
            "code",
            &script,
            &[("README.md", Some("new\n")), ("crates/x/src/lib.rs", None)]
        ),
        "false"
    );
}

#[test]
fn a_pull_request_that_breaks_the_files_check_does_not_pass_without_it() {
    let taskfile = std::fs::read_to_string(repo_root().join("Taskfile.yml")).expect("Taskfile");
    assert!(
        taskfile.contains("grep -q 'AGENTS.md' CLAUDE.md"),
        "the files check of the gate no longer reads CLAUDE.md; this case is stale"
    );
    let skipped = paths_step_output(
        "files-check",
        &paths_step_script(),
        &[("CLAUDE.md", Some("no pointer\n"))],
    ) == "true";
    let text = std::fs::read_to_string(repo_root().join(".github/workflows/check.yml"))
        .expect("read .github/workflows/check.yml");
    let steps = steps_of(&text);
    let runs_files_check = steps[2..].iter().any(|s| {
        !unskipped(std::slice::from_ref(s)).is_empty()
            && (s.contains("task files") || s.contains("grep -q 'AGENTS.md' CLAUDE.md"))
    });
    assert!(
        !skipped || runs_files_check,
        "a pull request that only drops the AGENTS.md pointer from CLAUDE.md skips every later \
         step, and no step run on a prose-only pull request runs the files check that fails on it"
    );
}

#[test]
fn the_skip_condition_check_refuses_a_condition_that_widens_it() {
    let text = format!(
        "jobs:\n  check:\n    steps:\n      - uses: a\n      - name: b\n        {SKIP} || always()\n        run: cargo build\n      - name: c\n        {SKIP} || github.event_name == 'pull_request'\n        run: cargo test\n"
    );
    let steps = steps_of(&text);
    assert_eq!(steps.len(), 3, "{steps:?}");
    assert_eq!(
        unskipped(&steps[1..]),
        vec![&steps[1], &steps[2]],
        "a step whose condition is the skip condition `||` something else runs on a prose-only \
         pull request"
    );
}
