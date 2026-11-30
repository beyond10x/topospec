//! The performance target of design § 16: `topospec validate` of 1,000 systems and 20,000
//! relationships within five seconds, load, resolve, graph checks and policy evaluation together.
//! Design § 22 R5 keeps it out of the test step: the benchmark is ignored there and run by
//! `task slow` alone, which this module checks against `Taskfile.yml` (design § 22 R28).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_yaml_ng::Value as Yaml;

use topospec_core::graph::{LocalPredicates, build_cycles};
use topospec_core::load::{load_file, load_str};
use topospec_core::policy::evaluate;
use topospec_core::resolve::resolve;

const SYSTEMS: usize = 1000;
const RELATIONSHIPS: usize = 20_000;
/// The bound of design § 16.
const BOUND: Duration = Duration::from_secs(5);
/// The benchmark's name, as `task slow` selects it.
const BENCHMARK: &str = "validate_of_1000_systems_and_20000_relationships_ends_within_5_s";

/// The layer of system `i`: the systems are ordered from the highest layer to the lowest, 200 to
/// a layer, so every edge from a system to one after it points to the same or a lower layer.
fn layer(i: usize) -> &'static str {
    [
        "experience",
        "composition",
        "execution",
        "primitives",
        "semantics",
    ][i * 5 / SYSTEMS]
}

/// Writes the topology under `dir`, as the b10x fixture is written: an ecosystem file holding the
/// relationships, one system file per system and one policy file per policy (the three policies
/// of the fixture). Every relationship runs from a system to one after it, 20,000 distinct pairs
/// drawn by a fixed xorshift, one in ten `generated_from` and the rest `build_depends_on`, so the
/// build projection is dense, acyclic and refused by no policy. Returns the bytes written.
fn write_topology(dir: &Path) -> usize {
    if dir.exists() {
        std::fs::remove_dir_all(dir).expect("remove the old topology");
    }
    std::fs::create_dir_all(dir.join("systems")).expect("systems directory");
    std::fs::create_dir_all(dir.join("policies")).expect("policies directory");
    let mut written = 0;
    let mut write = |name: &str, text: &str| {
        std::fs::write(dir.join(name), text).expect("write a file");
        written += text.len();
    };

    let mut ecosystem = String::from(
        "schema: topospec/0.1\necosystem:\n  id: bench\n  name: Benchmark\n  purpose: Measure validate\nsystem_files:\n",
    );
    for i in 0..SYSTEMS {
        writeln!(ecosystem, "  - systems/s{i:04}.yaml").expect("string");
        let system = format!(
            "schema: topospec/0.1\nsystems:\n  - id: bench:s{i:04}\n    name: System {i}\n    kind: library\n    domain: systems\n    layer: {layer}\n    lifecycle: experimental\n    owner: bench:maintainers\n    purpose: Hold one node of the benchmark\n    bindings:\n      - id: bench:s{i:04}/repository\n        kind: repository\n        locator: https://example.org/bench/s{i:04}\n    capabilities:\n      - id: bench:s{i:04}/capability\n        context: bench\n    contracts:\n      - id: bench:s{i:04}/api\n        kind: package_api\n        stability: unstable\n        reference: https://example.org/bench/s{i:04}/api\n",
            layer = layer(i)
        );
        write(&format!("systems/s{i:04}.yaml"), &system);
    }
    ecosystem.push_str("policy_files:\n");
    for (name, text) in POLICIES {
        writeln!(ecosystem, "  - policies/{name}.yaml").expect("string");
        write(&format!("policies/{name}.yaml"), text);
    }

    let mut pairs = std::collections::BTreeSet::new();
    let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % SYSTEMS as u64) as usize
    };
    while pairs.len() < RELATIONSHIPS {
        let (a, b) = (next(), next());
        if a != b {
            pairs.insert((a.min(b), a.max(b)));
        }
    }
    ecosystem.push_str("relationships:\n");
    for (n, (source, target)) in pairs.iter().enumerate() {
        let edge_type = if n % 10 == 0 {
            "generated_from"
        } else {
            "build_depends_on"
        };
        writeln!(
            ecosystem,
            "  - id: bench:e{n:05}\n    type: {edge_type}\n    source: {{kind: system, id: bench:s{source:04}}}\n    target: {{kind: system, id: bench:s{target:04}}}\n    status: proposed\n    justification: Edge {n} of the benchmark"
        )
        .expect("string");
    }
    write("ecosystem.yaml", &ecosystem);
    written
}

/// The three policies of the b10x fixture, named as there.
const POLICIES: [(&str, &str); 3] = [
    (
        "acyclic-build",
        "schema: topospec/0.1\npolicies:\n  - id: bench:acyclic-build\n    select: {edge_types: [build_depends_on, generated_from]}\n    assert: {graph: acyclic}\n    severity: error\n    mode: report\n    explanation: No build cycle\n",
    ),
    (
        "layer-matrix",
        "schema: topospec/0.1\npolicies:\n  - id: bench:layer-matrix\n    select: {edge_types: [build_depends_on, generated_from]}\n    assert:\n      target_layers:\n        semantics: [semantics]\n        primitives: [semantics, primitives]\n        execution: [semantics, primitives, execution]\n        composition: [semantics, primitives, execution, composition]\n        experience: [semantics, primitives, execution, composition, experience]\n    severity: error\n    mode: report\n    explanation: Build on the own layer or a lower one\n",
    ),
    (
        "foundation-independence",
        "schema: topospec/0.1\npolicies:\n  - id: bench:foundation-independence\n    select: {source_layers: [semantics, primitives], edge_types: [build_depends_on, generated_from]}\n    assert: {reachable_layers: [semantics, primitives]}\n    severity: error\n    mode: report\n    explanation: The foundations reach no higher layer\n",
    ),
];

/// Design § 16: what `topospec validate --strict` runs (`crates/topospec-cli/src/cmd/validate.rs`:
/// load and resolve, then `policy::check`, the built-in TS003 graph check and the policies) over
/// 1,000 systems and 20,000 relationships, each phase timed and printed, within five seconds
/// together in the test profile the gate builds. Writing the files is not timed. Run by
/// `task slow` only (design § 22 R5, R28).
#[test]
#[ignore = "the § 16 benchmark runs in `task slow`, not in the test step (design § 22 R5)"]
fn validate_of_1000_systems_and_20000_relationships_ends_within_5_s() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("load-speed");
    let bytes = write_topology(&dir);
    let spec = dir.join("ecosystem.yaml");

    let started = Instant::now();
    let topology = load_file(&spec).unwrap_or_else(|d| panic!("load: {d:?}"));
    let load = started.elapsed();

    let started = Instant::now();
    let resolved = resolve(&topology).unwrap_or_else(|d| panic!("resolve: {d:?}"));
    let resolve = started.elapsed();

    let started = Instant::now();
    let cycles = build_cycles(&resolved, &LocalPredicates);
    let graph = started.elapsed();

    let started = Instant::now();
    let findings = evaluate(&resolved, &LocalPredicates);
    let policy = started.elapsed();

    let total = load + resolve + graph + policy;
    eprintln!(
        "load-speed: {} systems, {} relationships, {} policies, {} files, {bytes} bytes, debug assertions {}, the tag pass of each file on a second thread",
        resolved.topology.systems.len(),
        resolved.topology.relationships.len(),
        resolved.topology.policies.len(),
        SYSTEMS + POLICIES.len() + 1,
        if cfg!(debug_assertions) { "on" } else { "off" },
    );
    for (phase, time) in [
        ("load", load),
        ("resolve", resolve),
        ("graph checks", graph),
        ("policy evaluation", policy),
        ("total", total),
    ] {
        eprintln!("load-speed: {phase:<17} {:>8.3} s", time.as_secs_f64());
    }

    assert_eq!(resolved.topology.systems.len(), SYSTEMS);
    assert_eq!(resolved.topology.relationships.len(), RELATIONSHIPS);
    assert_eq!(resolved.topology.policies.len(), POLICIES.len());
    assert!(cycles.is_empty(), "the build projection is acyclic");
    assert!(
        findings.is_empty(),
        "no policy refuses an edge: {findings:?}"
    );
    assert!(
        total < BOUND,
        "validate of {SYSTEMS} systems and {RELATIONSHIPS} relationships took {total:?}, over the {BOUND:?} of design § 16"
    );
}

/// The loader writes the canonical form of an item only to order items that share an ID (design
/// § 22 R28): two relationships, two aliases and two bindings with one key each come out in the
/// byte order of their canonical form (JSON) whatever order they are given in.
#[test]
fn items_that_share_an_id_are_ordered_by_their_canonical_form() {
    let text = |first: &str, second: &str, alias_first: &str, alias_second: &str| {
        format!(
            "schema: topospec/0.1\necosystem: {{id: demo}}\nsystems:\n  - id: demo:a\n    kind: tool\n    domain: d\n    lifecycle: experimental\n    owner: demo:o\n    purpose: P\n    bindings:\n      - {{id: demo:a/b, kind: repository, locator: {first}}}\n      - {{id: demo:a/b, kind: repository, locator: {second}}}\naliases:\n  - {{name: demo:x, target: {alias_first}}}\n  - {{name: demo:x, target: {alias_second}}}\nrelationships:\n  - {{id: demo:r, type: build_depends_on, source: {{kind: system, id: demo:a}}, target: {{kind: system, id: {first}}}}}\n  - {{id: demo:r, type: build_depends_on, source: {{kind: system, id: demo:a}}, target: {{kind: system, id: {second}}}}}\n"
        )
    };
    let given = load_str(&text("demo:z", "demo:m", "demo:q", "demo:c")).expect("loads");
    let reversed = load_str(&text("demo:m", "demo:z", "demo:c", "demo:q")).expect("loads");
    assert_eq!(given, reversed);
    let targets: Vec<&str> = given
        .relationships
        .iter()
        .map(|r| r.target.id.as_str())
        .collect();
    assert_eq!(targets, ["demo:m", "demo:z"]);
    let aliases: Vec<&str> = given.aliases.iter().map(|a| a.target.as_str()).collect();
    assert_eq!(aliases, ["demo:c", "demo:q"]);
    let locators: Vec<&str> = given.systems[0]
        .bindings
        .iter()
        .map(|b| b.locator.as_str())
        .collect();
    assert_eq!(locators, ["demo:m", "demo:z"]);
}

/// The tag pass, which now reads the text beside the first parser, still refuses a tag, and the
/// first parser's finding still comes before it when both refuse the text.
#[test]
fn a_tag_is_refused_and_a_yaml_error_comes_first() {
    let tagged = "schema: topospec/0.1\necosystem: {id: !!str demo}\nsystems: []\n";
    let lines: Vec<String> = load_str(tagged)
        .expect_err("a tag is refused")
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].starts_with("TS-YAML $: a YAML tag (tag:yaml.org,2002:str) at line 2"),
        "{lines:?}"
    );
    let broken = "schema: topospec/0.1\necosystem: {id: !!str demo\n";
    let lines: Vec<String> = load_str(broken)
        .expect_err("broken YAML is refused")
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].starts_with("TS-YAML $: ") && !lines[0].contains("a YAML tag"),
        "{lines:?}"
    );
}

pub(crate) fn taskfile() -> Yaml {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Taskfile.yml");
    let text = std::fs::read_to_string(&path).expect("Taskfile.yml");
    serde_yaml_ng::from_str(&text).expect("Taskfile.yml is YAML")
}

/// The command lines of `task` in `taskfile` (each `cmds` entry, a string or a `cmd`), and the
/// tasks it runs (`deps` and the `task` entries of `cmds`).
pub(crate) fn task_parts(taskfile: &Yaml, task: &str) -> (Vec<String>, Vec<String>) {
    let body = &taskfile["tasks"][task];
    assert!(!body.is_null(), "Taskfile.yml has no task `{task}`");
    let mut lines = Vec::new();
    let mut tasks = Vec::new();
    for dep in body["deps"].as_sequence().into_iter().flatten() {
        match dep {
            Yaml::String(name) => tasks.push(name.clone()),
            other => tasks.extend(other["task"].as_str().map(str::to_string)),
        }
    }
    for cmd in body["cmds"].as_sequence().into_iter().flatten() {
        match cmd {
            Yaml::String(line) => lines.push(line.clone()),
            other => {
                lines.extend(other["cmd"].as_str().map(str::to_string));
                tasks.extend(other["task"].as_str().map(str::to_string));
            }
        }
    }
    (lines, tasks)
}

/// Every command line `task` runs, through the tasks it runs, each task once.
pub(crate) fn expanded(taskfile: &Yaml, task: &str) -> Vec<String> {
    let mut seen = std::collections::BTreeSet::new();
    let mut open = vec![task.to_string()];
    let mut lines = Vec::new();
    while let Some(task) = open.pop() {
        if !seen.insert(task.clone()) {
            continue;
        }
        let (own, called) = task_parts(taskfile, &task);
        lines.extend(own);
        open.extend(called);
    }
    lines
}

/// Whether a command line runs ignored tests.
fn runs_ignored(line: &str) -> bool {
    ["--run-ignored", "--ignored", "--include-ignored"]
        .iter()
        .any(|flag| line.contains(flag))
}

/// Design § 22 R5, R28: `task slow` runs the benchmark as its first step, through nextest with the
/// ignored tests and a filter that selects it; nothing `task check` runs (`deps` and `cmds`,
/// through every task they run) runs an ignored test, and the benchmark is ignored, so the test
/// step never runs it.
#[test]
fn task_slow_runs_the_benchmark_and_task_check_does_not() {
    let taskfile = taskfile();
    let (slow, _) = task_parts(&taskfile, "slow");
    let first = slow.first().expect("task slow has a step");
    assert!(
        first.contains("cargo nextest run")
            && first.contains("--run-ignored only")
            && first.contains(&format!("test(=load_speed::{BENCHMARK})")),
        "the first step of task slow runs the benchmark: {first}"
    );
    let check = expanded(&taskfile, "check");
    assert!(
        check
            .iter()
            .any(|line| line.contains("cargo nextest run --workspace")),
        "task check runs the tests"
    );
    let ignored: Vec<&String> = check.iter().filter(|line| runs_ignored(line)).collect();
    assert!(
        ignored.is_empty(),
        "task check runs ignored tests: {ignored:?}"
    );

    let source = include_str!("load_speed.rs");
    let at = source
        .find(&format!("fn {BENCHMARK}()"))
        .expect("the benchmark is in this module");
    let attributes = source[..at].rsplit("\n\n").next().expect("a block");
    assert!(
        attributes.contains("#[test]\n#[ignore = "),
        "the benchmark is ignored in the test step"
    );
}

#[test]
fn runs_ignored_reads_each_flag_of_nextest_and_cargo_test() {
    assert!(runs_ignored("cargo nextest run --run-ignored only"));
    assert!(runs_ignored("cargo test -- --ignored"));
    assert!(runs_ignored("cargo test -- --include-ignored"));
    assert!(!runs_ignored("cargo nextest run --workspace --locked"));
}
