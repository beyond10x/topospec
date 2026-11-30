//! The performance target of design § 16: `topospec validate` of 1,000 systems and 20,000
//! relationships within five seconds, as the command runs it: load and resolve, the graph checks
//! and the policies, the lines of the findings and the digest, both written to a sink. Design
//! § 22 R5 keeps it out of the test step: the benchmark is ignored there and run by `task slow`
//! alone, which this module checks against `Taskfile.yml` (design § 22 R28). The bound on the
//! nesting of flow collections, which keeps the parsers linear, is held here too (R28 (6)).

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_yaml_ng::Value as Yaml;

use topospec_core::graph::LocalPredicates;
use topospec_core::load::{MAX_FLOW_DEPTH, flow_depth, load_and_resolve_file, load_str};
use topospec_core::policy::{Checked, check};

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

/// The two topologies of the benchmark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shape {
    /// 20,000 relationships, each from a system to one after it: dense, acyclic and refused by
    /// no policy.
    Clean,
    /// The upward chain of the adversary of story `load-speed` over all 1,000 systems, each
    /// system building on the one before it (999 relationships, each one system up), and 19,001
    /// relationships of the clean shape: every policy reports, and each foundation reaches
    /// every system.
    Upward,
}

impl Shape {
    fn name(self) -> &'static str {
        match self {
            Shape::Clean => "clean",
            Shape::Upward => "upward",
        }
    }
}

/// Writes the topology of `shape` under `dir`, as the b10x fixture is written: an ecosystem file
/// holding the relationships, one system file per system and one policy file per policy (the
/// three policies of the fixture). The relationships of the clean shape are distinct pairs from a
/// system to one after it, drawn by a fixed xorshift, one in ten `generated_from` and the rest
/// `build_depends_on`. Returns the bytes written.
fn write_topology(dir: &Path, shape: Shape) -> usize {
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

    let upward = match shape {
        Shape::Clean => 0,
        Shape::Upward => SYSTEMS - 1,
    };
    let mut pairs = std::collections::BTreeSet::new();
    let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % SYSTEMS as u64) as usize
    };
    while pairs.len() < RELATIONSHIPS - upward {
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
    for i in 1..=upward {
        writeln!(
            ecosystem,
            "  - id: bench:u{i:04}\n    type: build_depends_on\n    source: {{kind: system, id: bench:s{i:04}}}\n    target: {{kind: system, id: bench:s{:04}}}\n    status: proposed\n    justification: Edge {i} of the upward chain",
            i - 1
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

/// What one timed run of [`validate_as_the_command_does`] found.
struct Run {
    phases: Vec<(&'static str, Duration)>,
    checked: Checked,
    failed: bool,
    systems: usize,
    relationships: usize,
    policies: usize,
    bytes_out: usize,
}

/// What `topospec validate --strict --digest --spec <spec>` runs
/// (`crates/topospec-cli/src/cmd/validate.rs`, held by
/// [`the_benchmark_runs_what_the_validate_command_runs`]): `load_and_resolve_file`, `check`,
/// `failed`, the lines written, then the digest written, the two outputs to a sink in place of
/// stderr and stdout. Each phase is timed.
fn validate_as_the_command_does(spec: &Path) -> Run {
    let mut sink = std::io::sink();
    let mut phases = Vec::new();
    let started = Instant::now();
    let resolved = load_and_resolve_file(spec).unwrap_or_else(|d| panic!("load: {d:?}"));
    phases.push(("load and resolve", started.elapsed()));

    let started = Instant::now();
    let checked = check(&resolved, &LocalPredicates);
    let failed = checked.failed(true);
    phases.push(("checks", started.elapsed()));

    let started = Instant::now();
    let lines = checked.lines();
    sink.write_all(lines.as_bytes()).expect("the sink");
    sink.flush().expect("the sink");
    phases.push(("lines", started.elapsed()));

    let started = Instant::now();
    let digest = resolved.topology.digest();
    writeln!(sink, "{digest}").expect("the sink");
    sink.flush().expect("the sink");
    phases.push(("digest", started.elapsed()));

    Run {
        phases,
        checked,
        failed,
        systems: resolved.topology.systems.len(),
        relationships: resolved.topology.relationships.len(),
        policies: resolved.topology.policies.len(),
        bytes_out: lines.len() + digest.len() + 1,
    }
}

/// The number of findings of each code in `checked`, the built-in TS003 cycles under `TS003
/// built-in`.
fn counts(checked: &Checked) -> Vec<(&'static str, usize)> {
    let mut counts = std::collections::BTreeMap::new();
    if !checked.cycles.is_empty() {
        counts.insert("TS003 built-in", checked.cycles.len());
    }
    for finding in &checked.findings {
        *counts.entry(finding.code).or_default() += 1;
    }
    counts.into_iter().collect()
}

/// Design § 16: the whole of `topospec validate --strict --digest` over 1,000 systems and 20,000
/// relationships, as the command runs it ([`validate_as_the_command_does`]), within five seconds
/// in the test profile the gate builds, once over each [`Shape`]: the clean topology, and the
/// same systems with the upward chain of 1,000 systems among the relationships. Each phase is
/// timed and printed. Writing the files is not timed. Run by `task slow` only (design § 22 R5,
/// R28).
#[test]
#[ignore = "the § 16 benchmark runs in `task slow`, not in the test step (design § 22 R5)"]
fn validate_of_1000_systems_and_20000_relationships_ends_within_5_s() {
    let mut over = Vec::new();
    for shape in [Shape::Clean, Shape::Upward] {
        let dir =
            PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("load-speed-{}", shape.name()));
        let bytes = write_topology(&dir, shape);
        let run = validate_as_the_command_does(&dir.join("ecosystem.yaml"));
        let total: Duration = run.phases.iter().map(|(_, time)| *time).sum();
        let name = shape.name();
        eprintln!(
            "load-speed {name}: {} systems, {} relationships, {} policies, {} files, {bytes} bytes in, {} bytes out, findings {:?}, debug assertions {}, the tag pass of each file on a second thread",
            run.systems,
            run.relationships,
            run.policies,
            SYSTEMS + POLICIES.len() + 1,
            run.bytes_out,
            counts(&run.checked),
            if cfg!(debug_assertions) { "on" } else { "off" },
        );
        for (phase, time) in run.phases.iter().chain([&("total", total)]) {
            eprintln!(
                "load-speed {name}: {phase:<16} {:>8.3} s",
                time.as_secs_f64()
            );
        }

        assert_eq!(run.systems, SYSTEMS);
        assert_eq!(run.relationships, RELATIONSHIPS);
        assert_eq!(run.policies, POLICIES.len());
        match shape {
            Shape::Clean => {
                assert!(!run.failed, "the clean topology passes --strict");
                assert!(counts(&run.checked).is_empty(), "{:?}", run.checked);
            }
            Shape::Upward => {
                assert!(run.failed, "the upward chain fails --strict");
                assert_eq!(
                    counts(&run.checked),
                    [
                        ("TS003", 1),
                        ("TS003 built-in", 1),
                        ("TS004", 4),
                        ("TS005", 1)
                    ],
                    "one cycle through every system; the four upward edges between layers; the \
                     one edge out of the foundation layers"
                );
                let ts005 = run.checked.findings.last().expect("the TS005 finding");
                assert_eq!(
                    ts005.to_string(),
                    "TS005 $.policies[bench:foundation-independence]: bench:s0600 -> bench:s0599 (execution) in the projection of build_depends_on, generated_from is reached from 400 selected systems; the nearest, bench:s0600 (primitives), reaches bench:s0599 through bench:s0600 -> bench:s0599; primitives may reach semantics, primitives"
                );
            }
        }
        if total >= BOUND {
            over.push(format!("{name}: {total:?}"));
        }
    }
    assert!(
        over.is_empty(),
        "validate of {SYSTEMS} systems and {RELATIONSHIPS} relationships ran over the {BOUND:?} of design § 16: {over:?}"
    );
}

/// The benchmark runs what the command runs: the calls of [`validate_as_the_command_does`] come
/// in `crates/topospec-cli/src/cmd/validate.rs` in this order, and nothing else there loads,
/// checks or writes the topology.
#[test]
fn the_benchmark_runs_what_the_validate_command_runs() {
    let source = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../topospec-cli/src/cmd/validate.rs"),
    )
    .expect("validate.rs");
    let calls = [
        "load_and_resolve_file(Path::new(spec))",
        "check(&resolved, &LocalPredicates)",
        "checked.failed(strict)",
        "checked.lines()",
        "resolved.topology.digest()",
    ];
    let mut from = 0;
    for call in calls {
        let at = source[from..]
            .find(call)
            .unwrap_or_else(|| panic!("validate.rs does not call `{call}` after the call before"));
        from += at + call.len();
        assert_eq!(source.matches(call).count(), 1, "`{call}` once");
    }
    for other in [
        "load_file(",
        "load_str(",
        "resolve(&",
        "evaluate(",
        "build_cycles(",
    ] {
        assert!(!source.contains(other), "validate.rs calls `{other}`");
    }
    let this = include_str!("load_speed.rs");
    let body = &this[this
        .find("fn validate_as_the_command_does")
        .expect("the function")..];
    let body = &body[..body.find("\n}\n").expect("its end")];
    let mut from = 0;
    for call in [
        "load_and_resolve_file(spec)",
        "check(&resolved, &LocalPredicates)",
        "checked.failed(true)",
        "checked.lines()",
        "resolved.topology.digest()",
    ] {
        let at = body[from..].find(call).unwrap_or_else(|| {
            panic!("the benchmark does not call `{call}` after the call before")
        });
        from += at + call.len();
    }
}

/// Design § 22 R28 (6): a file whose flow collections nest deeper than [`MAX_FLOW_DEPTH`] is
/// refused before either parser reads it, with TS-INPUT-SIZE naming the line, and the scan is
/// linear: the adversary's inputs of 16 MiB, nested flow sequences, nested flow mappings,
/// sequences of mappings, one bracket per line, and lines that each nest one deeper than the
/// bound, are refused within one second together.
#[test]
fn flow_collections_nested_deeper_than_the_bound_are_refused_before_parsing() {
    const SIZE: usize = 16 * 1024 * 1024;
    let fill = |head: &str, unit: &str| -> String {
        format!("{head}{}", unit.repeat((SIZE - head.len()) / unit.len()))
    };
    let depth = MAX_FLOW_DEPTH + 1;
    let item = format!("  - {}a{}\n", "[".repeat(depth), "]".repeat(depth));
    let inputs = [
        ("sequences", 2, fill("schema: topospec/0.1\nsystems: ", "[")),
        (
            "mappings",
            2,
            fill("schema: topospec/0.1\nsystems: ", "{a: "),
        ),
        (
            "sequences of mappings",
            2,
            fill("schema: topospec/0.1\nsystems: ", "[{a: "),
        ),
        (
            "one per line",
            34,
            fill("schema: topospec/0.1\nsystems: ", "[\n"),
        ),
        (
            "balanced",
            3,
            fill("schema: topospec/0.1\nsystems:\n", &item),
        ),
    ];
    let started = Instant::now();
    for (name, line, text) in &inputs {
        assert!(
            text.len() > SIZE - item.len() && text.len() <= SIZE,
            "{name}"
        );
        let lines: Vec<String> = load_str(text)
            .expect_err("refused")
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(
            lines,
            [format!(
                "TS-INPUT-SIZE $: flow collections nest deeper than {MAX_FLOW_DEPTH} at line {line}"
            )],
            "{name}"
        );
    }
    let took = started.elapsed();
    eprintln!("five inputs of 16 MiB refused in {took:?}");
    assert!(took < Duration::from_secs(1), "{took:?}");
}

/// The scan skips comments and the lines of block scalars; a bracket in a quoted scalar closes
/// only what the same scalar opened; a bracket in a plain scalar counts (the count may be deeper
/// than the parsers nest, never shallower); and a file nested exactly to the bound is parsed.
#[test]
fn the_nesting_scan_skips_comments_and_block_scalars_and_quotes_close_only_their_own() {
    assert_eq!(flow_depth("a: [b, {c: [d]}]\n"), 3);
    assert_eq!(flow_depth("--- [[x]]\n"), 2);
    assert_eq!(flow_depth("# [[[[\nc: x # [[\nd: x#[\n"), 1);
    assert_eq!(flow_depth("a: |\n  [[[[\n  {{{{\nb: >-\n    [[[\n"), 0);
    assert_eq!(flow_depth("- k: |+2 # c\n    [[[\n  o: [x]\n"), 1);
    assert_eq!(flow_depth("a: \"]]]]\"\nb: [c]\n"), 1);
    assert_eq!(flow_depth("a: \"[x] {y}\"\nb: '[x]'' {y}'\n"), 1);
    assert_eq!(flow_depth("- [a, \"]\", b]\n- {a: \"x\\\"]\"}\n"), 1);
    assert_eq!(flow_depth("a: '[['\n"), 2, "counted, never less");
    assert_eq!(flow_depth("a: b [c {d\n"), 2, "counted, never less");
    assert_eq!(flow_depth("- - [a]\n? [b]\n: [[c]]\n"), 2);
    assert_eq!(flow_depth("a: &x [b]\nc: !t {d: [e]}\nd: &y[[z]]\n"), 2);
    let deep = |depth: usize| {
        format!(
            "schema: topospec/0.1\necosystem: {{id: demo}}\nsystems: []\nx: {}1{}\n",
            "[".repeat(depth),
            "]".repeat(depth)
        )
    };
    let at_bound: Vec<String> = load_str(&deep(MAX_FLOW_DEPTH))
        .expect_err("an unknown field")
        .iter()
        .map(ToString::to_string)
        .collect();
    assert!(
        at_bound.iter().all(|l| !l.starts_with("TS-INPUT-SIZE")),
        "{at_bound:?}"
    );
    let over: Vec<String> = load_str(&deep(MAX_FLOW_DEPTH + 1))
        .expect_err("refused")
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        over,
        [format!(
            "TS-INPUT-SIZE $: flow collections nest deeper than {MAX_FLOW_DEPTH} at line 4"
        )]
    );
}

/// What only looks like a quoted scalar, a comment or a block scalar hides no nesting: a quote
/// within a plain scalar opens no quoted scalar, a `|` followed by text is no block scalar, the
/// lines of a block scalar end at the first line no deeper than the node that holds it, and a
/// quote that is part of a plain scalar and runs on over lines cannot close what is outside it.
#[test]
fn what_only_looks_like_a_quote_or_a_block_scalar_hides_no_nesting() {
    assert_eq!(flow_depth("a: b \"c\nd: [[[[1]]]]\n"), 4);
    assert_eq!(flow_depth("a: |x\nb: [[[[1]]]]\n"), 4);
    assert_eq!(flow_depth("- k: |\n    t\n  o: [[[[1]]]]\n"), 4);
    assert_eq!(flow_depth("a: [[x,\n  \"y]]\nb: [[[[1]]]]\n"), 6);
    assert_eq!(flow_depth("a: [b, c # ]]]]\n  , [[d]]]\n"), 3);
}

/// The bound is at least the deepest nesting of flow collections in any YAML file of the
/// repository (fixtures, specification, catalogue, manifests, workflows) times a margin of
/// eight, and at least 32.
#[test]
fn the_nesting_bound_is_at_least_eight_times_the_deepest_file_of_the_repository() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut open = vec![root.clone()];
    let mut deepest = (0, String::new());
    let mut files = 0;
    while let Some(dir) = open.pop() {
        for entry in std::fs::read_dir(&dir).expect("a directory") {
            let path = entry.expect("an entry").path();
            let name = path.file_name().expect("a name").to_string_lossy();
            if path.is_dir() {
                if !matches!(name.as_ref(), "target" | ".git") {
                    open.push(path);
                }
            } else if name.ends_with(".yaml") || name.ends_with(".yml") {
                let text = std::fs::read_to_string(&path).expect("a YAML file reads");
                files += 1;
                let depth = flow_depth(&text);
                if depth > deepest.0 {
                    deepest = (depth, path.display().to_string());
                }
            }
        }
    }
    eprintln!("{files} YAML files, the deepest nesting of flow collections {deepest:?}");
    assert!(files > 100, "{files}");
    assert!(deepest.0 >= 2, "{deepest:?}");
    assert!(
        MAX_FLOW_DEPTH >= deepest.0 * 8 && MAX_FLOW_DEPTH >= 32,
        "{MAX_FLOW_DEPTH} for {deepest:?}"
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
