//! Negative fixtures: a specification the `topospec` command must refuse, and the two steps of the
//! `check` workflow over the b10x fixture (design § 18.1, § 22 R25).
//!
//! `fixtures/negative/upward-build-edge/` is the b10x fixture with one added `build_depends_on`
//! from a semantics-layer system to an execution-layer system. The `check` job runs `task
//! topology:validate` (`topospec validate --strict`, blocking) and `task topology:check`
//! (`topospec check`, report-only, its answer uploaded) before the gate, and `task check` runs
//! both in that order before any of its tasks builds, so the local gate runs what the forge runs. The tests here run the command lines of those
//! tasks, read from `Taskfile.yml`, from the repository root.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;
use serde_yaml_ng::Value as Yaml;
use topospec_core::graph::{GraphPredicates, LocalPredicates, Projection};
use topospec_core::model::Layer;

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

/// One thing Task runs for a task: a shell command, or another task.
enum TaskRun {
    Shell(String),
    Task(String),
}

/// The shell commands of the dynamic variables (`NAME: {sh: <command>}`) of a `vars` or `env`.
fn sh_values(vars: &Yaml) -> Vec<TaskRun> {
    vars.as_mapping()
        .into_iter()
        .flatten()
        .filter_map(|(_, value)| value["sh"].as_str())
        .map(|sh| TaskRun::Shell(sh.to_string()))
        .collect()
}

/// What one command of task `name` runs: a string, a mapping with `cmd`, a `task` call with the
/// dynamic variables it passes, or a `defer` of either. Any other shape panics.
fn command_runs(name: &str, cmd: &Yaml) -> Vec<TaskRun> {
    if let Yaml::String(s) = cmd {
        return vec![TaskRun::Shell(s.clone())];
    }
    let mut runs = sh_values(&cmd["vars"]);
    match (cmd["cmd"].as_str(), cmd["task"].as_str(), &cmd["defer"]) {
        (Some(shell), _, _) => runs.push(TaskRun::Shell(shell.to_string())),
        (None, Some(task), _) => runs.push(TaskRun::Task(task.to_string())),
        (None, None, Yaml::Null) => panic!("task {name}: a command of an unknown shape: {cmd:?}"),
        (None, None, deferred) => runs.extend(command_runs(name, deferred)),
    }
    runs
}

/// Everything Task runs for task `name`, its called tasks not expanded: the dynamic variables of
/// the Taskfile and of the task, its `deps` (run first), `preconditions`, `status`, `cmd` and
/// `cmds`; a task written as one command or as a list of commands is that list.
fn task_runs(taskfile: &Yaml, name: &str) -> Vec<TaskRun> {
    let task = &taskfile["tasks"][name];
    let mut runs = sh_values(&taskfile["vars"]);
    runs.extend(sh_values(&taskfile["env"]));
    match task {
        Yaml::String(s) => runs.push(TaskRun::Shell(s.clone())),
        Yaml::Sequence(cmds) => runs.extend(cmds.iter().flat_map(|c| command_runs(name, c))),
        Yaml::Mapping(_) => {
            for dep in task["deps"].as_sequence().into_iter().flatten() {
                runs.extend(sh_values(&dep["vars"]));
                let called = match dep {
                    Yaml::String(s) => s.as_str(),
                    other => other["task"].as_str().unwrap_or_else(|| {
                        panic!("task {name}: a dependency of an unknown shape: {other:?}")
                    }),
                };
                runs.push(TaskRun::Task(called.to_string()));
            }
            runs.extend(sh_values(&task["vars"]));
            runs.extend(sh_values(&task["env"]));
            for key in ["preconditions", "status"] {
                for check in task[key].as_sequence().into_iter().flatten() {
                    let shell = check
                        .as_str()
                        .or_else(|| check["sh"].as_str())
                        .unwrap_or_else(|| {
                            panic!("task {name}: a {key} of an unknown shape: {check:?}")
                        });
                    runs.push(TaskRun::Shell(shell.to_string()));
                }
            }
            if !task["cmd"].is_null() {
                runs.extend(command_runs(name, &task["cmd"]));
            }
            for cmd in task["cmds"].as_sequence().into_iter().flatten() {
                runs.extend(command_runs(name, cmd));
            }
        }
        Yaml::Null => panic!("no task {name} in the Taskfile"),
        other => panic!("task {name}: an unknown shape: {other:?}"),
    }
    runs
}

/// Every command task `name` runs, the tasks it calls and depends on expanded, as one text.
pub(crate) fn task_text(taskfile: &Yaml, name: &str, depth: usize) -> String {
    assert!(depth < 16, "task {name}: tasks call each other in a loop");
    let mut out = String::new();
    for run in task_runs(taskfile, name) {
        match run {
            TaskRun::Task(called) => out.push_str(&task_text(taskfile, &called, depth + 1)),
            TaskRun::Shell(shell) => out.push_str(&shell),
        }
        out.push('\n');
    }
    out
}

/// Task's long flags that take a value (`task --help`, Task 3.54): the next word, unless the flag
/// is written `--flag=value`.
const TASK_VALUE_FLAGS: [&str; 17] = [
    "--cacert",
    "--cert",
    "--cert-key",
    "--completion",
    "--concurrency",
    "--dir",
    "--expiry",
    "--interval",
    "--output",
    "--output-group-begin",
    "--output-group-end",
    "--remote-cache-dir",
    "--sort",
    "--taskfile",
    "--temp-dir",
    "--timeout",
    "--trusted-hosts",
];

/// The letters of Task's short flags that take a value: `-C`, `-d`, `-I`, `-o`, `-t`.
const TASK_VALUE_LETTERS: &str = "CdIot";

/// Whether `word` is a variable assignment, `NAME=value`.
fn is_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

/// The task names among the words after `task`: flags are skipped with their values, variables
/// are skipped, and the words after `--` or a redirection are not task names.
fn task_names<'a>(mut words: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut out = Vec::new();
    while let Some(word) = words.next() {
        if word == "--" || ["<", ">", "2>", "&>"].iter().any(|r| word.starts_with(r)) {
            break;
        }
        if word.starts_with("--") {
            if TASK_VALUE_FLAGS.contains(&word) {
                words.next();
            }
        } else if let Some(letters) = word.strip_prefix('-') {
            let value_at = letters.find(|c| TASK_VALUE_LETTERS.contains(c));
            if value_at.is_some_and(|at| at + 1 == letters.len()) {
                words.next();
            }
        } else if !is_assignment(word) {
            out.push(word.to_string());
        }
    }
    out
}

/// The tasks a workflow step runs with `task <name>...` on a line of its `run:`: each command of
/// the line, split at `;`, `&&`, `||` and `|`, that is `task` after shell keywords and variable
/// assignments.
pub(crate) fn step_tasks(step: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in step.lines() {
        let line = line.trim_start();
        let line = line.strip_prefix("run:").map_or(line, str::trim_start);
        let line = line.replace("&&", ";").replace("||", ";").replace('|', ";");
        for command in line.split(';') {
            let mut words = command
                .split_whitespace()
                .skip_while(|w| ["then", "do", "else", "!", "{"].contains(w) || is_assignment(w));
            if words.next() == Some("task") {
                out.extend(task_names(words));
            }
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
/// finding on the added edge, and every finding is about that edge: its TS004, and one TS005 on
/// it, the one edge out of the foundation layers, naming the three foundations whose reach takes
/// it, `b10x:cloudspec`, `b10x:ess` and `b10x:substrate` (docs/policy.md § In CI, design § 22
/// R15 (8)).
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
    let reaching: Vec<&str> = stderr.lines().filter(|l| l.starts_with("TS005 ")).collect();
    assert_eq!(
        reaching,
        [
            "TS005 $.policies[b10x:foundation-independence]: b10x:ess -> b10x:slot (execution) in the projection of build_depends_on, generated_from is reached from 3 selected systems; the nearest, b10x:ess (semantics), reaches b10x:slot through b10x:ess -> b10x:slot; semantics may reach semantics, primitives"
        ],
        "stderr: {stderr}"
    );
    // The three: each foundation of the fixture that is `b10x:ess` or reaches it.
    let resolved = topospec_core::load::load_and_resolve_file(
        &repo_root().join(NEGATIVE).join("ecosystem.yaml"),
    )
    .expect("the negative fixture resolves");
    let policy = resolved
        .topology
        .policies
        .iter()
        .find(|p| p.id == "b10x:foundation-independence")
        .expect("the policy");
    let graph = Projection::select_by_provider(&resolved, &policy.select.edge_types);
    let ess = graph.position("b10x:ess").expect("b10x:ess");
    let foundations: Vec<usize> = resolved
        .topology
        .systems
        .iter()
        .filter(|s| matches!(s.layer, Some(Layer::Semantics | Layer::Primitives)))
        .map(|s| graph.position(&s.id).expect("a system is a node"))
        .collect();
    let through: Vec<&str> = LocalPredicates
        .reachable(&graph, &foundations)
        .iter()
        .filter(|tree| tree.start == ess || tree.path(&graph, ess).is_some())
        .map(|tree| graph.label(tree.start))
        .collect();
    assert_eq!(through, ["b10x:cloudspec", "b10x:ess", "b10x:substrate"]);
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

/// `task check`, the local gate, runs `task topology:validate` and then `task topology:check`
/// before any of its tasks builds, in the order of the forge's `check` job, which runs only `task
/// files plan` before its two topology steps: so the tests of the gate run after them locally as
/// in CI.
#[test]
fn the_local_gate_runs_both_topology_tasks_before_it_builds() {
    let taskfile = taskfile();
    let cmds = task_cmds(&taskfile, "check");
    let at = |name: &str| {
        let found: Vec<usize> = (0..cmds.len())
            .filter(|&i| cmds[i] == format!("task: {name}"))
            .collect();
        assert_eq!(found.len(), 1, "`task: {name}` in task check: {cmds:?}");
        found[0]
    };
    let (validate, check, test) = (at("topology:validate"), at("topology:check"), at("test"));
    assert_eq!(check, validate + 1, "{cmds:?}");
    assert!(check < test, "{cmds:?}");
    for cmd in &cmds[..validate] {
        let text = match cmd.strip_prefix("task: ") {
            Some(called) => task_text(&taskfile, called, 0),
            None => cmd.clone(),
        };
        assert!(
            build_words(&text).is_empty(),
            "`{cmd}` builds before topology:validate: {text}"
        );
    }
}

/// A value of a GitHub Actions expression.
#[derive(Clone, Debug, PartialEq)]
enum ExprValue {
    Bool(bool),
    Str(String),
}

impl ExprValue {
    fn truthy(&self) -> bool {
        match self {
            ExprValue::Bool(b) => *b,
            ExprValue::Str(s) => !s.is_empty(),
        }
    }
}

/// One run of the `check` job as an `if:` of a later step reads it: the output `prose_only` of
/// step `paths`, the outcome of each earlier step by id, and whether the run was cancelled.
struct JobState<'a> {
    prose_only: bool,
    outcomes: &'a [(&'a str, &'a str)],
    cancelled: bool,
}

/// Evaluates the `if:` of a step with the forge's rules: `&&`, `||`, `!`, `==`, `!=`, parentheses,
/// string literals, `steps.<id>.outcome`, `steps.paths.outputs.prose_only` and the status
/// functions `success()`, `failure()`, `cancelled()` and `always()`; an expression that calls no
/// status function is `success() && (<expression>)`. Anything else panics.
fn evaluate_if(expr: &str, state: &JobState) -> bool {
    let tokens = expr_tokens(expr);
    let mut at = 0;
    let value = expr_or(&tokens, &mut at, state);
    assert_eq!(at, tokens.len(), "trailing tokens in `{expr}`: {tokens:?}");
    let status = ["success(", "failure(", "cancelled(", "always("];
    let implicit = !status.iter().any(|f| expr.contains(f));
    let failed = state.outcomes.iter().any(|(_, o)| *o == "failure");
    value.truthy() && (!implicit || (!failed && !state.cancelled))
}

fn expr_tokens(expr: &str) -> Vec<String> {
    let chars: Vec<char> = expr.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let two: String = chars[i..chars.len().min(i + 2)].iter().collect();
        if c.is_whitespace() {
            i += 1;
        } else if ["&&", "||", "==", "!="].contains(&two.as_str()) {
            out.push(two);
            i += 2;
        } else if "!()".contains(c) {
            out.push(c.to_string());
            i += 1;
        } else if c == '\'' {
            let end = (i + 1..chars.len())
                .find(|&j| chars[j] == '\'')
                .unwrap_or_else(|| panic!("an unclosed string in `{expr}`"));
            out.push(chars[i..=end].iter().collect());
            i = end + 1;
        } else if c.is_ascii_alphanumeric() || c == '_' {
            let end = (i..chars.len())
                .find(|&j| !(chars[j].is_ascii_alphanumeric() || "_.-".contains(chars[j])))
                .unwrap_or(chars.len());
            out.push(chars[i..end].iter().collect());
            i = end;
        } else {
            panic!("an unknown character `{c}` in `{expr}`");
        }
    }
    out
}

fn expr_or(tokens: &[String], at: &mut usize, state: &JobState) -> ExprValue {
    let mut value = expr_and(tokens, at, state);
    while tokens.get(*at).is_some_and(|t| t == "||") {
        *at += 1;
        let right = expr_and(tokens, at, state);
        value = if value.truthy() { value } else { right };
    }
    value
}

fn expr_and(tokens: &[String], at: &mut usize, state: &JobState) -> ExprValue {
    let mut value = expr_unary(tokens, at, state);
    while tokens.get(*at).is_some_and(|t| t == "&&") {
        *at += 1;
        let right = expr_unary(tokens, at, state);
        value = if value.truthy() { right } else { value };
    }
    value
}

fn expr_unary(tokens: &[String], at: &mut usize, state: &JobState) -> ExprValue {
    if tokens.get(*at).is_some_and(|t| t == "!") {
        *at += 1;
        return ExprValue::Bool(!expr_unary(tokens, at, state).truthy());
    }
    let left = expr_primary(tokens, at, state);
    match tokens.get(*at).map(String::as_str) {
        Some(op @ ("==" | "!=")) => {
            let op = op.to_string();
            *at += 1;
            let right = expr_primary(tokens, at, state);
            ExprValue::Bool((left == right) == (op == "=="))
        }
        _ => left,
    }
}

fn expr_primary(tokens: &[String], at: &mut usize, state: &JobState) -> ExprValue {
    let token = tokens
        .get(*at)
        .unwrap_or_else(|| panic!("an expression ends early: {tokens:?}"))
        .clone();
    *at += 1;
    if token == "(" {
        let value = expr_or(tokens, at, state);
        assert_eq!(tokens.get(*at).map(String::as_str), Some(")"), "{tokens:?}");
        *at += 1;
        return value;
    }
    if let Some(s) = token.strip_prefix('\'') {
        return ExprValue::Str(s.trim_end_matches('\'').to_string());
    }
    if tokens.get(*at).is_some_and(|t| t == "(") {
        assert_eq!(
            tokens.get(*at + 1).map(String::as_str),
            Some(")"),
            "{tokens:?}"
        );
        *at += 2;
        let failed = state.outcomes.iter().any(|(_, o)| *o == "failure");
        return ExprValue::Bool(match token.as_str() {
            "success" => !failed && !state.cancelled,
            "failure" => failed && !state.cancelled,
            "cancelled" => state.cancelled,
            "always" => true,
            other => panic!("an unknown function {other}()"),
        });
    }
    if token == "steps.paths.outputs.prose_only" {
        return ExprValue::Str(state.prose_only.to_string());
    }
    if let Some(id) = token
        .strip_prefix("steps.")
        .and_then(|t| t.strip_suffix(".outcome"))
    {
        let outcome = state
            .outcomes
            .iter()
            .find(|(step, _)| *step == id)
            .unwrap_or_else(|| panic!("no outcome of step {id}"));
        return ExprValue::Str(outcome.1.to_string());
    }
    panic!("an unknown operand `{token}`: {tokens:?}");
}

/// The upload of `target/topology/check.json` runs when `task topology:check` ran, whether it
/// passed or failed, and not when it was skipped (a prose-only pull request, or the validate step
/// failed first) or the run was cancelled; a missing answer fails the upload (design § 22 R25
/// (2)). The `if:` of the upload step is evaluated over each of those runs.
#[test]
fn the_upload_runs_when_the_check_step_ran_and_a_missing_answer_fails_it() {
    let workflow = yaml_file(&repo_root().join(".github/workflows/check.yml"));
    let steps = workflow["jobs"]["check"]["steps"]
        .as_sequence()
        .expect("jobs.check.steps");
    let uploads: Vec<&Yaml> = steps
        .iter()
        .filter(|s| {
            s["uses"]
                .as_str()
                .is_some_and(|u| u.starts_with("actions/upload-artifact@"))
        })
        .collect();
    assert_eq!(uploads.len(), 1, "{uploads:?}");
    let upload = uploads[0];
    assert_eq!(
        upload["with"]["if-no-files-found"].as_str(),
        Some("error"),
        "{upload:?}"
    );
    let condition = upload["if"].as_str().expect("the upload step has an if:");
    let ran = |check: &'static str| [("validate", "success"), ("topology_check", check)];
    let (passed, failed, interrupted) = (ran("success"), ran("failure"), ran("cancelled"));
    let validate_failed = [("validate", "failure"), ("topology_check", "skipped")];
    let prose_only = [("validate", "skipped"), ("topology_check", "skipped")];
    let state = |prose_only, outcomes, cancelled| JobState {
        prose_only,
        outcomes,
        cancelled,
    };
    let runs = [
        ("check passed", state(false, &passed[..], false), true),
        ("check failed", state(false, &failed[..], false), true),
        (
            "validate failed first",
            state(false, &validate_failed[..], false),
            false,
        ),
        (
            "cancelled during check",
            state(false, &interrupted[..], true),
            false,
        ),
        (
            "cancelled after a failed check",
            state(false, &failed[..], true),
            false,
        ),
        ("prose-only", state(true, &prose_only[..], false), false),
    ];
    for (what, state, uploads) in runs {
        assert_eq!(
            evaluate_if(condition, &state),
            uploads,
            "{what}: if: {condition}"
        );
    }
}

/// The evaluator above reads the forge's rules: the implicit `success()`, `!`, `==`, `||`.
#[test]
fn the_expression_evaluator_adds_success_when_no_status_function_is_called() {
    let failed = [("topology_check", "failure")];
    let state = JobState {
        prose_only: false,
        outcomes: &failed,
        cancelled: false,
    };
    assert!(!evaluate_if(
        "steps.topology_check.outcome == 'failure'",
        &state
    ));
    assert!(evaluate_if(
        "always() && steps.topology_check.outcome == 'failure'",
        &state
    ));
    assert!(evaluate_if("failure()", &state));
    assert!(!evaluate_if(
        "!cancelled() && steps.paths.outputs.prose_only == 'true'",
        &state
    ));
    assert!(evaluate_if(
        "!cancelled() && (steps.topology_check.outcome == 'x' || !success())",
        &state
    ));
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

/// The rest of the class of `task --silent <name>`: a flag before the names, a flag with its
/// value as the next word or in the same word, a cluster of short flags, variables, the
/// arguments after `--`, and a `task` after a shell operator or keyword.
#[test]
fn step_tasks_reads_the_task_names_around_flags_variables_and_shell_operators() {
    let cases: [(&str, &[&str]); 12] = [
        ("run: task -s files", &["files"]),
        (
            "run: task --dir sub --taskfile T.yml files plan",
            &["files", "plan"],
        ),
        ("run: task -d sub -t T.yml check", &["check"]),
        ("run: task --output=group check", &["check"]),
        ("run: task -sfd sub check", &["check"]),
        ("run: task -dsub check", &["check"]),
        ("run: task check VAR=1 test", &["check", "test"]),
        ("run: task check -- topology:validate", &["check"]),
        ("run: set -eu; task check", &["check"]),
        ("run: cd sub && CI=1 task check > log", &["check"]),
        ("run: if true; then task check; fi", &["check"]),
        ("run: echo x | task check || task test", &["check", "test"]),
    ];
    for (line, tasks) in cases {
        assert_eq!(step_tasks(&format!("        {line}\n")), tasks, "{line}");
    }
}

/// The rest of the class of `deps`: everything Task runs for a task is in `task_text`: a task
/// written as one command or a list, `cmd`, `defer`, `preconditions`, `status`, the `sh` of a
/// variable of the task or of the Taskfile, and a dependency written as a mapping.
#[test]
fn task_text_reads_every_command_task_runs_for_a_task() {
    let taskfile: Yaml = serde_yaml_ng::from_str(concat!(
        "version: '3'\n",
        "vars:\n  TOP: {sh: top-var}\n",
        "env:\n  TOP_ENV: {sh: top-env}\n",
        "tasks:\n",
        "  short: short-cmd\n",
        "  listed: [listed-cmd]\n",
        "  full:\n",
        "    deps: [{task: dep}]\n",
        "    vars: {V: {sh: task-var}}\n",
        "    env: {E: {sh: task-env}}\n",
        "    preconditions: [pre-cmd, {sh: pre-sh, msg: m}]\n",
        "    status: [status-cmd]\n",
        "    cmd: one-cmd\n",
        "  dep:\n",
        "    cmds: [{defer: defer-cmd}, {defer: {task: short}}, {task: listed}]\n",
    ))
    .expect("YAML");
    let text = task_text(&taskfile, "full", 0);
    for word in [
        "top-var",
        "top-env",
        "task-var",
        "task-env",
        "pre-cmd",
        "pre-sh",
        "status-cmd",
        "one-cmd",
        "defer-cmd",
        "short-cmd",
        "listed-cmd",
    ] {
        assert!(text.contains(word), "{word} not in {text}");
    }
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
