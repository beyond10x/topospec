//! Negative fixtures: a specification the `topospec` command must refuse, and the two steps of the
//! `check` workflow over the b10x fixture (design § 18.1, § 22 R25).
//!
//! `fixtures/negative/upward-build-edge/` is the b10x fixture with one added `build_depends_on`
//! from a semantics-layer system to an execution-layer system. The `check` job runs `task
//! topology:validate` (`topospec validate --strict`, blocking) and `task topology:check`
//! (`topospec check`, report-only, its answer uploaded) before the gate, and `task check` runs
//! both, so the local gate runs what the forge runs. The tests here run the command lines of those
//! tasks, read from `Taskfile.yml`, from the repository root.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;
use serde_yaml_ng::Value as Yaml;

use crate::prose_paths::{build_words, carries_skip, steps_of};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

/// How `Taskfile.yml` runs the `topospec` command: the binary of this package, built first.
const RUN: &str = "cargo run --locked --quiet -p topospec-cli --";

/// The arguments of `task topology:validate`.
const VALIDATE: [&str; 4] = [
    "validate",
    "--strict",
    "--spec",
    "fixtures/b10x/ecosystem.yaml",
];

/// The arguments of `task topology:check`; the shell expands the glob.
const CHECK: [&str; 7] = [
    "check",
    "--spec",
    "fixtures/b10x/ecosystem.yaml",
    "--observations",
    "fixtures/b10x/observations/*.json",
    "--format",
    "json",
];

/// Where `task topology:check` writes the answer and the workflow uploads it from.
const ANSWER: &str = "target/topology/check.json";

const B10X: &str = "fixtures/b10x";
const NEGATIVE: &str = "fixtures/negative/upward-build-edge";

/// The ID of the relationship the negative fixture adds.
const EDGE: &str = "b10x:ess-build-depends-on-slot";

/// `args` with a `*.json` glob expanded as the shell expands it: the matching names, sorted.
fn expand(args: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for arg in args {
        match arg.strip_suffix("/*.json") {
            Some(dir) => {
                let mut names: Vec<String> = std::fs::read_dir(repo_root().join(dir))
                    .unwrap_or_else(|e| panic!("{dir}: {e}"))
                    .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
                    .filter(|name| name.ends_with(".json"))
                    .collect();
                names.sort();
                assert!(!names.is_empty(), "{arg} matches nothing");
                out.extend(names.into_iter().map(|name| format!("{dir}/{name}")));
            }
            None => out.push((*arg).to_string()),
        }
    }
    out
}

/// Runs `topospec` with `args` from the repository root.
fn topospec(args: &[String]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_topospec"))
        .args(args)
        .current_dir(repo_root())
        .output()
        .expect("run topospec")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// `args` with the `--spec` value replaced by `spec`.
fn with_spec(args: &[&str], spec: &str) -> Vec<String> {
    let mut out: Vec<String> = args.iter().map(|a| (*a).to_string()).collect();
    let at = out.iter().position(|a| a == "--spec").expect("--spec") + 1;
    out[at] = spec.to_string();
    out
}

fn taskfile() -> Yaml {
    let text = std::fs::read_to_string(repo_root().join("Taskfile.yml")).expect("Taskfile.yml");
    serde_yaml_ng::from_str(&text).expect("Taskfile.yml is YAML")
}

/// The commands of task `name`: a string, the `cmd` of a mapping, or `task: <name>` as written.
fn task_cmds(taskfile: &Yaml, name: &str) -> Vec<String> {
    let cmds = taskfile["tasks"][name]["cmds"]
        .as_sequence()
        .unwrap_or_else(|| panic!("task {name} has no cmds"));
    cmds.iter()
        .map(|cmd| match cmd {
            Yaml::String(s) => s.clone(),
            other => match (other["cmd"].as_str(), other["task"].as_str()) {
                (Some(cmd), _) => cmd.to_string(),
                (None, Some(task)) => format!("task: {task}"),
                _ => panic!("task {name}: a command of an unknown shape: {other:?}"),
            },
        })
        .collect()
}

/// Every command task `name` runs, the tasks it calls expanded, as one text.
pub(crate) fn task_text(taskfile: &Yaml, name: &str, depth: usize) -> String {
    assert!(depth < 16, "task {name}: tasks call each other in a loop");
    let mut out = String::new();
    for cmd in task_cmds(taskfile, name) {
        match cmd.strip_prefix("task: ") {
            Some(called) => out.push_str(&task_text(taskfile, called, depth + 1)),
            None => out.push_str(&cmd),
        }
        out.push('\n');
    }
    out
}

/// The tasks a workflow step runs with `task <name>...` on a line of its `run:`.
pub(crate) fn step_tasks(step: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in step.lines() {
        let line = line.trim_start();
        let line = line.strip_prefix("run:").map_or(line, str::trim_start);
        if let Some(rest) = line.strip_prefix("task ") {
            out.extend(
                rest.split_whitespace()
                    .take_while(|w| !w.starts_with('-'))
                    .map(str::to_string),
            );
        }
    }
    out
}

fn workflow_steps() -> Vec<String> {
    let text = std::fs::read_to_string(repo_root().join(".github/workflows/check.yml"))
        .expect("read .github/workflows/check.yml");
    steps_of(&text)
}

fn yaml_file(path: &Path) -> Yaml {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    serde_yaml_ng::from_str(&text).unwrap_or_else(|e| panic!("{path:?}: {e}"))
}

/// The files of `dir`, by name, with their bytes.
fn files_of(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{dir:?}: {e}"))
        .map(|e| {
            let e = e.expect("entry");
            (
                e.file_name().to_string_lossy().into_owned(),
                std::fs::read(e.path()).expect("read"),
            )
        })
        .collect()
}

/// The layer of system `id` in the system files of the fixture in `dir`.
fn layer_of(dir: &Path, id: &str) -> String {
    for (name, _) in files_of(&dir.join("systems")) {
        let file = yaml_file(&dir.join("systems").join(name));
        for system in file["systems"].as_sequence().expect("systems") {
            if system["id"].as_str() == Some(id) {
                return system["layer"].as_str().expect("layer").to_string();
            }
        }
    }
    panic!("no system {id} in {dir:?}");
}

/// The negative fixture is the b10x fixture, byte for byte, with one relationship appended: a
/// `build_depends_on` from a semantics-layer system to an execution-layer system. The same
/// append, applied to `fixtures/b10x/ecosystem.yaml`, is the demonstration pull request.
#[test]
fn the_negative_fixture_is_the_b10x_fixture_with_one_upward_build_edge() {
    let root = repo_root();
    let (b10x, negative) = (root.join(B10X), root.join(NEGATIVE));
    for sub in ["systems", "policies"] {
        assert_eq!(
            files_of(&negative.join(sub)),
            files_of(&b10x.join(sub)),
            "{NEGATIVE}/{sub} is not {B10X}/{sub}"
        );
    }
    let mut names: Vec<String> = std::fs::read_dir(&negative)
        .expect("negative fixture")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, ["ecosystem.yaml", "policies", "systems"]);

    let base = std::fs::read_to_string(b10x.join("ecosystem.yaml")).expect("b10x");
    let with_edge = std::fs::read_to_string(negative.join("ecosystem.yaml")).expect("negative");
    let added = with_edge
        .strip_prefix(&base)
        .expect("the negative ecosystem.yaml starts with the b10x one, unchanged");
    assert!(added.starts_with("  - id: "), "{added}");

    let mut parsed = yaml_file(&negative.join("ecosystem.yaml"));
    let relationships = parsed["relationships"]
        .as_sequence_mut()
        .expect("relationships");
    let edge = relationships.pop().expect("the added edge");
    assert_eq!(
        parsed,
        yaml_file(&b10x.join("ecosystem.yaml")),
        "the negative fixture differs from b10x in more than its last relationship"
    );
    assert_eq!(edge["id"].as_str(), Some(EDGE), "{edge:?}");
    assert_eq!(edge["type"].as_str(), Some("build_depends_on"), "{edge:?}");
    assert_eq!(edge["source"]["kind"].as_str(), Some("system"));
    assert_eq!(edge["target"]["kind"].as_str(), Some("system"));
    let source = edge["source"]["id"].as_str().expect("source");
    let target = edge["target"]["id"].as_str().expect("target");
    assert_eq!(layer_of(&b10x, source), "semantics", "{source}");
    assert_eq!(layer_of(&b10x, target), "execution", "{target}");
}

/// The command line of `task topology:validate`, over the negative fixture: exit 1, a TS004
/// finding on the added edge, and every finding is about that edge (its TS004, and the TS005 any
/// edge from a foundation to a higher layer also gives).
#[test]
fn strict_validate_refuses_the_upward_edge_with_ts004() {
    let output = topospec(&with_spec(&VALIDATE, &format!("{NEGATIVE}/ecosystem.yaml")));
    let stderr = text(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
    assert!(
        stderr.lines().any(|l| l.starts_with(
            "TS004 $.policies[b10x:layer-matrix]: b10x:ess (semantics) depends on b10x:slot (execution)"
        )),
        "stderr: {stderr}"
    );
    for line in stderr.lines() {
        assert!(
            (line.starts_with("TS004 ") || line.starts_with("TS005 "))
                && (line.contains("b10x:ess -> b10x:slot")
                    || line.contains("b10x:ess (semantics) depends on b10x:slot (execution)")),
            "a finding that is not about the added edge: {line}"
        );
    }
}

/// `topospec check --strict` over the negative fixture: FAIL, exit 1, a TS004 `layer-violation`
/// on the added edge among the violations, and no violation that is not about it.
#[test]
fn strict_check_refuses_the_upward_edge_with_ts004() {
    let args: Vec<String> = [
        "check",
        "--strict",
        "--spec",
        &format!("{NEGATIVE}/ecosystem.yaml"),
        "--format",
        "json",
    ]
    .iter()
    .map(|a| (*a).to_string())
    .collect();
    let output = topospec(&args);
    assert_eq!(
        output.status.code(),
        Some(1),
        "stdout: {}stderr: {}",
        text(&output.stdout),
        text(&output.stderr)
    );
    let answer: Value = serde_json::from_slice(&output.stdout).expect("stdout is JSON");
    assert_eq!(answer["verdict"], "FAIL", "{answer}");
    let violations = answer["violations"].as_array().expect("violations");
    assert!(
        violations.iter().any(|v| v["code"] == "TS004"
            && v["type"] == "layer-violation"
            && v["rule"] == "b10x:layer-matrix"
            && v["entities"] == serde_json::json!(["b10x:ess", "b10x:slot"])),
        "{answer}"
    );
    for v in violations {
        assert!(
            (v["code"] == "TS004" || v["code"] == "TS005")
                && v["evidence"]
                    .as_array()
                    .is_some_and(|e| e.iter().any(|id| id == EDGE)),
            "a violation that is not about the added edge: {v}"
        );
    }
}

/// `task topology:validate` runs [`VALIDATE`], and over the b10x fixture it passes silently.
#[test]
fn the_topology_validate_task_runs_strict_validate_and_b10x_passes_it() {
    assert_eq!(
        task_cmds(&taskfile(), "topology:validate"),
        [format!("{RUN} {}", VALIDATE.join(" "))]
    );
    let output = topospec(&expand(&VALIDATE));
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        text(&output.stderr)
    );
    assert!(output.stderr.is_empty(), "{}", text(&output.stderr));
}

/// The script of `task topology:check`: the one command that runs `topospec check`.
fn check_script() -> String {
    let cmds = task_cmds(&taskfile(), "topology:check");
    assert_eq!(cmds.len(), 1, "{cmds:?}");
    let script = cmds.into_iter().next().expect("one");
    let line = format!("{RUN} {} > {ANSWER}", CHECK.join(" "));
    assert_eq!(
        script.matches(&line).count(),
        1,
        "the script does not run `{line}` once: {script}"
    );
    script
}

/// `task topology:check` runs [`CHECK`]; over the b10x fixture with both observation files that
/// is UNKNOWN, exit 3, whose JSON answer the task keeps (docs/conformance.md).
#[test]
fn the_topology_check_task_runs_check_and_b10x_is_unknown() {
    check_script();
    let output = topospec(&expand(&CHECK));
    assert_eq!(
        output.status.code(),
        Some(3),
        "stderr: {}",
        text(&output.stderr)
    );
    let answer: Value = serde_json::from_slice(&output.stdout).expect("stdout is JSON");
    assert_eq!(answer["format"], "topospec-check/1");
    assert_eq!(answer["verdict"], "UNKNOWN", "{answer}");
}

/// The script of `task topology:check` is report-only: it passes when `topospec check` exits 0,
/// 1 or 3 (PASS, FAIL, UNKNOWN) and fails on any other exit, 2 (invalid input), 4 (output not
/// written), or a build that failed. Run with `topospec` replaced by a command that exits so.
#[test]
fn the_topology_check_task_fails_only_on_invalid_input_or_a_failed_run() {
    let script = check_script();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("topology-check-exit");
    for code in [0, 1, 2, 3, 4, 101] {
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        let stub = script.replace(
            RUN,
            &format!("sh -c 'printf \"{{}}\\n\"; exit {code}' topospec"),
        );
        let output = Command::new("sh")
            .args(["-eu", "-c", &stub])
            .current_dir(&dir)
            .output()
            .expect("run sh");
        let passes = matches!(code, 0 | 1 | 3);
        assert_eq!(
            output.status.success(),
            passes,
            "topospec exit {code}: stdout {} stderr {}",
            text(&output.stdout),
            text(&output.stderr)
        );
        assert!(dir.join(ANSWER).is_file(), "exit {code}: no {ANSWER}");
    }
}

/// `task check`, the local gate, runs both topology tasks, as the forge's `check` job does.
#[test]
fn the_local_gate_runs_both_topology_tasks() {
    let cmds = task_cmds(&taskfile(), "check");
    for name in ["topology:validate", "topology:check"] {
        assert!(cmds.contains(&format!("task: {name}")), "{cmds:?}");
    }
}

/// The `check` job runs `task topology:validate`, then `task topology:check`, then uploads its
/// answer with an action pinned by commit, all before the gate (so a demonstration pull request
/// fails in the validate step, not in a test of the gate), and a prose-only pull request skips
/// all three.
#[test]
fn the_check_job_runs_the_topology_steps_before_the_gate_and_skips_them_on_prose_only() {
    let steps = workflow_steps();
    let find = |what: &str| {
        let found: Vec<usize> = (0..steps.len())
            .filter(|&i| steps[i].contains(what))
            .collect();
        assert_eq!(found.len(), 1, "steps holding `{what}`: {found:?}");
        found[0]
    };
    let validate = find("run: task topology:validate\n");
    let check = find("run: task topology:check\n");
    let upload = find("uses: actions/upload-artifact@");
    let gate = find("run: task check\n");
    assert!(
        validate < check && check < upload && upload < gate,
        "{steps:?}"
    );
    assert!(
        steps[validate].contains("name: topospec validate --strict"),
        "{}",
        steps[validate]
    );
    for i in [validate, check, upload] {
        assert!(carries_skip(&steps[i]), "{}", steps[i]);
    }
    let pin = steps[upload]
        .split_once("uses: actions/upload-artifact@")
        .expect("uses")
        .1
        .lines()
        .next()
        .expect("pin");
    assert!(
        pin.len() == 40 && pin.bytes().all(|b| b.is_ascii_hexdigit()),
        "not pinned by commit: {pin}"
    );
    assert!(
        steps[upload].contains(&format!("path: {ANSWER}\n")),
        "{}",
        steps[upload]
    );
    assert!(
        steps[check].contains("id: topology_check\n"),
        "{}",
        steps[check]
    );
}

/// The class the skip check of `prose_paths` reads by the words of a step: a step that reaches the
/// build through a task (`task topology:validate` runs cargo) names no build word itself. Every
/// step whose tasks, expanded through `Taskfile.yml`, name a build word carries the skip.
#[test]
fn every_step_that_builds_through_a_task_is_skipped_on_prose_only() {
    let taskfile = taskfile();
    let mut reached = 0;
    for step in workflow_steps() {
        let builds: Vec<&str> = step_tasks(&step)
            .iter()
            .flat_map(|t| build_words(&task_text(&taskfile, t, 0)))
            .collect();
        if !builds.is_empty() {
            reached += 1;
            assert!(carries_skip(&step), "{builds:?}: {step}");
        }
    }
    assert!(
        reached >= 3,
        "the gate and both topology steps build: {reached}"
    );
}

#[test]
fn step_tasks_reads_the_task_names_of_a_run_line() {
    assert_eq!(
        step_tasks("      - name: x\n        run: task files plan\n"),
        ["files", "plan"]
    );
    assert_eq!(
        step_tasks("        run: |\n          set -eu\n          task check --force\n"),
        ["check"]
    );
    assert!(step_tasks("        run: echo task\n").is_empty());
}

/// The checks above read the workflow as text, line by line; the forge reads it as YAML. A step
/// name holding `: ` unquoted is text these checks accept and YAML refuses, so the whole workflow
/// would not run. The workflow parses, and each step the text parser finds is a step of the YAML.
#[test]
fn the_workflow_parses_as_yaml_with_the_steps_the_text_checks_read() {
    let path = repo_root().join(".github/workflows/check.yml");
    let workflow = yaml_file(&path);
    let steps = workflow["jobs"]["check"]["steps"]
        .as_sequence()
        .expect("jobs.check.steps");
    assert_eq!(steps.len(), workflow_steps().len());
    let names: Vec<&str> = steps.iter().filter_map(|s| s["name"].as_str()).collect();
    assert!(
        names
            .iter()
            .any(|n| n.starts_with("topospec validate --strict")),
        "{names:?}"
    );
}
