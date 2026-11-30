//! The CI lane `slow` (`.github/workflows/slow.yml`, design § 22 R29): it reruns the mutation
//! audit of `spec/` through the task `task slow` calls for it, group by group, and fails when a
//! group's result is not its committed file byte for byte, whenever a pull request or a push to
//! `main` changes `spec/`, a committed result, the test that reads them or another file that
//! decides what the run makes or how it is judged (R29 (12)). These tests read the workflow
//! file: its path filter on both sides, and the job that runs the audit.

use std::path::PathBuf;

use serde_yaml_ng::Value as Yaml;

use crate::mutation_audit::{AUDIT_TASK, GROUPS, result_file};

/// The workflow of the lane, relative to the repository root.
const WORKFLOW: &str = ".github/workflows/slow.yml";
/// The workflow whose ESS install step the lane repeats.
const CHECK_WORKFLOW: &str = ".github/workflows/check.yml";
/// The name of the step that installs the ESS CLI, in both workflows.
const ESS_STEP: &str = "Install the ESS CLI the specification requires";

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn workflow(path: &str) -> Yaml {
    let path = repo_root().join(path);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    serde_yaml_ng::from_str(&text).unwrap_or_else(|e| panic!("{path:?}: {e}"))
}

/// Whether one segment of a path matches one segment of a pattern, `*` taking any run of
/// characters.
fn segment_matches(pattern: &str, segment: &str) -> bool {
    match pattern.split_once('*') {
        None => pattern == segment,
        Some((head, rest)) => {
            let Some(tail) = segment.strip_prefix(head) else {
                return false;
            };
            (0..=tail.len())
                .filter(|at| tail.is_char_boundary(*at))
                .any(|at| segment_matches(rest, &tail[at..]))
        }
    }
}

/// Whether the GitHub path filter `pattern` matches the changed path `path`: a segment `**`
/// matches any number of segments, `*` within a segment any run of characters but `/`, every
/// other character itself. Patterns of the lane use nothing else ([`plain_pattern`]).
fn filter_matches(pattern: &str, path: &str) -> bool {
    fn segments(pattern: &[&str], path: &[&str]) -> bool {
        match pattern.split_first() {
            None => path.is_empty(),
            Some((&"**", rest)) => (0..=path.len()).any(|skip| segments(rest, &path[skip..])),
            Some((first, rest)) => path.split_first().is_some_and(|(segment, path)| {
                segment_matches(first, segment) && segments(rest, path)
            }),
        }
    }
    let pattern: Vec<&str> = pattern.split('/').collect();
    let path: Vec<&str> = path.split('/').collect();
    segments(&pattern, &path)
}

/// Whether `pattern` holds only characters [`filter_matches`] reads as GitHub does: letters,
/// digits, `.`, `_`, `-`, `/` and `*`; no negation, `?`, `+`, `[` or `{`.
fn plain_pattern(pattern: &str) -> bool {
    !pattern.is_empty()
        && pattern
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-/*".contains(c))
}

/// The `paths` filter of `event` in the workflow `on`.
fn paths_of(on: &Yaml, event: &str) -> Vec<String> {
    on[event]["paths"]
        .as_sequence()
        .unwrap_or_else(|| panic!("{WORKFLOW}: on.{event}.paths"))
        .iter()
        .map(|p| p.as_str().expect("a path pattern").to_string())
        .collect()
}

#[test]
fn the_filter_matcher_reads_double_and_single_stars_as_github_does() {
    assert!(filter_matches("spec/**", "spec/a.yaml"));
    assert!(filter_matches("spec/**", "spec/a/b/c.yaml"));
    assert!(!filter_matches("spec/**", "specs/a.yaml"));
    assert!(!filter_matches("spec/**", "x/spec/a.yaml"));
    assert!(filter_matches("spec/*.yaml", "spec/a.yaml"));
    assert!(!filter_matches("spec/*.yaml", "spec/a/b.yaml"));
    assert!(filter_matches("a/**/c.rs", "a/c.rs"));
    assert!(filter_matches("a/**/c.rs", "a/b/b/c.rs"));
    assert!(filter_matches("a/b.rs", "a/b.rs"));
    assert!(!filter_matches("a/b.rs", "a/b.rs.orig"));
    assert!(!filter_matches("a/b.rs", "x/a/b.rs"));
    assert!(plain_pattern("spec/**"));
    for refused in [
        "!spec/**",
        "spec/?.yaml",
        "spec/[ab].yaml",
        "spec/{a,b}",
        "a+",
        "",
    ] {
        assert!(!plain_pattern(refused), "{refused}");
    }
}

/// The files besides `spec/`, the results, the test and the lane that decide what the lane's run
/// makes or how it judges it, each a path a change of which runs the lane: the task the lane runs
/// and the 60 s kill of the test runner; the toolchain the lane installs; the lock file and the
/// manifests, whose versions and features of `serde_json` and `sha2` decide the bytes of a result
/// (a feature of one crate's manifest reaches every crate of the build, so every manifest under
/// `crates/`, [`crate_manifests`], is one too).
const LANE_INPUTS: [&str; 5] = [
    "Taskfile.yml",
    ".config/nextest.toml",
    "rust-toolchain.toml",
    "Cargo.lock",
    "Cargo.toml",
];

/// The manifest of every crate under `crates/`, relative to the repository root.
fn crate_manifests() -> Vec<String> {
    let dir = repo_root().join("crates");
    let mut manifests: Vec<String> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{dir:?}: {e}"))
        .map(|entry| entry.expect("a directory entry").file_name())
        .map(|name| format!("crates/{}/Cargo.toml", name.to_string_lossy()))
        .filter(|manifest| repo_root().join(manifest).is_file())
        .collect();
    manifests.sort();
    assert!(!manifests.is_empty(), "crates/ holds a crate");
    manifests
}

/// Both sides of the path filter: the lane runs on a change of `spec/` (any file, any depth), of
/// the committed result of any group (each file named), of the test that reads them, of the lane
/// itself or of one of [`LANE_INPUTS`]; it does not run on a change of anything else, the other
/// tests and the sources of the audit's crate and the `check` workflow included. Pull requests
/// and pushes to `main` filter alike.
#[test]
fn the_slow_lane_runs_on_a_change_of_spec_the_result_or_its_test_and_nothing_else() {
    let lane = workflow(WORKFLOW);
    let on = &lane["on"];
    let pull = paths_of(on, "pull_request");
    let push = paths_of(on, "push");
    assert_eq!(pull, push, "pull requests and pushes filter alike");
    let branches: Vec<Option<&str>> = on["push"]["branches"]
        .as_sequence()
        .expect("on.push.branches")
        .iter()
        .map(Yaml::as_str)
        .collect();
    assert_eq!(branches, [Some("main")], "a push to main");
    assert!(
        on.get("workflow_dispatch").is_some(),
        "the lane can be started by hand"
    );
    for pattern in &pull {
        assert!(plain_pattern(pattern), "{pattern}");
    }
    let runs = |path: &str| pull.iter().any(|p| filter_matches(p, path));

    let audit_test = "crates/topospec-core/tests/mutation_audit.rs";
    let results: Vec<String> = GROUPS
        .iter()
        .map(|g| format!("crates/topospec-core/{}", result_file(g.name)))
        .collect();
    for file in results
        .iter()
        .map(String::as_str)
        .chain([audit_test, WORKFLOW, "spec/ess-inputs.yaml"])
        .chain(LANE_INPUTS)
    {
        assert!(repo_root().join(file).is_file(), "{file} is a file");
    }
    for path in results
        .iter()
        .map(String::as_str)
        .chain([
            "spec/ess-inputs.yaml",
            "spec/system.yaml",
            "spec/2-model/system.yaml",
            "spec/scenarios/new.yaml",
            "spec/negative/a/b/c.yaml",
            audit_test,
            WORKFLOW,
        ])
        .chain(LANE_INPUTS)
        .chain(crate_manifests().iter().map(String::as_str))
    {
        assert!(runs(path), "a change of {path} runs the lane");
    }
    for path in [
        "docs/notes.md",
        CHECK_WORKFLOW,
        ".config/other.toml",
        "crates/Cargo.toml",
        "docs/design/topospec-v0.1.md",
        "specs/x.yaml",
        "fixtures/spec/x.yaml",
        "crates/topospec-core/src/lib.rs",
        "crates/topospec-core/tests/mutation_audit_adversary.rs",
        "crates/topospec-core/tests/fixtures/other.json",
        "crates/topospec-core/tests/fixtures/mutation-audit.json",
        "crates/topospec-cli/tests/mutation_audit.rs",
    ] {
        assert!(
            !runs(path),
            "a change of {path} alone does not run the lane"
        );
    }
}

/// The steps of the one job of `workflow`, named `name`.
fn job_steps<'a>(workflow: &'a Yaml, name: &str) -> &'a Vec<Yaml> {
    workflow["jobs"][name]["steps"]
        .as_sequence()
        .unwrap_or_else(|| panic!("jobs.{name}.steps"))
}

/// The step of `steps` whose name starts with `name`.
fn named_step<'a>(steps: &'a [Yaml], name: &str) -> (usize, &'a Yaml) {
    let found: Vec<(usize, &Yaml)> = steps
        .iter()
        .enumerate()
        .filter(|(_, s)| s["name"].as_str().is_some_and(|n| n.starts_with(name)))
        .collect();
    assert_eq!(found.len(), 1, "one step named {name}…: {found:?}");
    found[0]
}

/// The lane is one job named `slow`, bounded by `timeout-minutes`, that runs the task
/// [`AUDIT_TASK`] (the audit alone, not the benchmark of `task slow`) and nothing else that
/// tests; the ESS CLI is installed by the same step as in the `check` workflow, before it.
#[test]
fn the_slow_lane_runs_the_audit_task_bounded_with_ess_installed_as_check_does() {
    let lane = workflow(WORKFLOW);
    let jobs = lane["jobs"].as_mapping().expect("jobs");
    assert_eq!(jobs.len(), 1, "one job: {jobs:?}");
    let job = &lane["jobs"]["slow"];
    assert_eq!(job["name"].as_str(), Some("slow"));
    let minutes = job["timeout-minutes"]
        .as_u64()
        .expect("the job is bounded by timeout-minutes");
    assert!((1..=30).contains(&minutes), "timeout-minutes {minutes}");

    let steps = job_steps(&lane, "slow");
    let runs: Vec<(usize, &str)> = steps
        .iter()
        .enumerate()
        .filter_map(|(i, s)| s["run"].as_str().map(|r| (i, r.trim())))
        .collect();
    let audit: Vec<usize> = runs
        .iter()
        .filter(|(_, r)| *r == format!("task {AUDIT_TASK}"))
        .map(|(i, _)| *i)
        .collect();
    assert_eq!(audit.len(), 1, "one step runs task {AUDIT_TASK}: {runs:?}");
    let other_tasks: Vec<&str> = runs
        .iter()
        .map(|(_, r)| *r)
        .filter(|r| r.contains("task ") && *r != format!("task {AUDIT_TASK}"))
        .collect();
    assert!(other_tasks.is_empty(), "other tasks: {other_tasks:?}");
    let cargo: Vec<&str> = runs
        .iter()
        .map(|(_, r)| *r)
        .filter(|r| r.contains("cargo "))
        .collect();
    assert!(cargo.is_empty(), "cargo outside the task: {cargo:?}");

    let (at, ess) = named_step(steps, ESS_STEP);
    assert!(at < audit[0], "ESS is installed before the audit");
    let check = workflow(CHECK_WORKFLOW);
    let (_, check_ess) = named_step(job_steps(&check, "check"), ESS_STEP);
    for key in ["name", "env", "run"] {
        assert_eq!(
            ess[key], check_ess[key],
            "the {key} of the ESS install step"
        );
    }
    let nextest = steps
        .iter()
        .position(|s| {
            s["with"]["tool"]
                .as_str()
                .is_some_and(|t| t.starts_with("cargo-nextest@"))
        })
        .expect("cargo-nextest is installed");
    assert!(
        nextest < audit[0],
        "cargo-nextest is installed before the audit"
    );
}
