//! The benchmark of design § 16: `topospec validate` of 1,000 systems and 20,000 relationships,
//! as the command runs it: load and resolve, the graph checks and the policies, the lifecycle
//! check and the exceptions, the lines of the findings and the digest, both written to a sink. It bounds the work of the run, counted as the
//! heap allocations and the bytes allocated by the process, against the committed baseline
//! `load_speed_baseline.json` with its margin; the five seconds of § 16 stay the target and are
//! printed, not asserted (design § 22 R28 (8)). Design § 22 R5 keeps it out of the test step: the
//! benchmark is ignored there and run by `task slow` alone, which this module checks against
//! `Taskfile.yml` (design § 22 R28). The bound on the nesting of flow collections, which keeps the
//! parsers linear, is held here too (R28 (6)).

use std::alloc::{GlobalAlloc, Layout, System};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use serde_yaml_ng::Value as Yaml;

use topospec_core::approval;
use topospec_core::graph::LocalPredicates;
use topospec_core::lifecycle::{self, Finding};
use topospec_core::load::{MAX_FLOW_DEPTH, flow_depth, load_and_resolve_file, load_str};
use topospec_core::policy::{Checked, check};

const SYSTEMS: usize = 1000;
const RELATIONSHIPS: usize = 20_000;
/// The target of design § 16, printed beside the wall time of each topology, not asserted.
const TARGET: Duration = Duration::from_secs(5);
/// The benchmark's name, as `task slow` selects it.
const BENCHMARK: &str = "the_work_bound_holds_and_fails_on_added_work";
/// The committed baseline of the work bound, beside this file.
const BASELINE: &str = include_str!("load_speed_baseline.json");

/// The heap allocations of the process since it started: every call of `alloc`, `alloc_zeroed`
/// and `realloc` of the global allocator, on every thread.
static ALLOCATIONS: AtomicU64 = AtomicU64::new(0);
/// The bytes those calls asked for (the new size of a `realloc`).
static BYTES: AtomicU64 = AtomicU64::new(0);

/// The global allocator of this test binary: the system allocator, counting each allocation and
/// its bytes in [`ALLOCATIONS`] and [`BYTES`]. The core crate forbids unsafe code; this is the
/// test crate's own (design § 22 R28 (8)).
struct Counting;

fn count(bytes: usize) {
    ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
    BYTES.fetch_add(bytes as u64, Ordering::Relaxed);
}

// SAFETY: every call is passed on unchanged to `System`, which upholds the contract of
// `GlobalAlloc`; the counting touches two atomics and allocates nothing.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count(layout.size());
        // SAFETY: the caller's contract for `alloc`, passed on.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        count(layout.size());
        // SAFETY: the caller's contract for `alloc_zeroed`, passed on.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        count(new_size);
        // SAFETY: the caller's contract for `realloc`, passed on.
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: the caller's contract for `dealloc`, passed on.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// The work counted over a stretch of the run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Work {
    allocations: u64,
    bytes: u64,
}

impl Work {
    fn now() -> Work {
        Work {
            allocations: ALLOCATIONS.load(Ordering::Relaxed),
            bytes: BYTES.load(Ordering::Relaxed),
        }
    }

    fn since(self, start: Work) -> Work {
        Work {
            allocations: self.allocations - start.allocations,
            bytes: self.bytes - start.bytes,
        }
    }

    fn add(self, other: Work) -> Work {
        Work {
            allocations: self.allocations + other.allocations,
            bytes: self.bytes + other.bytes,
        }
    }
}

/// The CPU time of the process, user and system, of every thread it has run, from
/// `/proc/self/stat` (fields 14 and 15, in clock ticks of 1/100 s, the `USER_HZ` of Linux); `None`
/// where that file cannot be read.
fn cpu_time() -> Option<Duration> {
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
    let fields: Vec<&str> = stat[stat.rfind(')')? + 1..].split_whitespace().collect();
    let ticks = fields.get(11)?.parse::<u64>().ok()? + fields.get(12)?.parse::<u64>().ok()?;
    Some(Duration::from_millis(ticks * 10))
}

/// One phase of a measured run: its wall time, the CPU time of the process and the work counted.
#[derive(Debug, Clone, Copy)]
struct Phase {
    name: &'static str,
    wall: Duration,
    cpu: Option<Duration>,
    work: Work,
}

/// Measures the phases of one run, each with [`Meter::phase`].
#[derive(Default)]
struct Meter {
    phases: Vec<Phase>,
}

impl Meter {
    fn phase<T>(&mut self, name: &'static str, run: impl FnOnce() -> T) -> T {
        let cpu = cpu_time();
        let work = Work::now();
        let started = Instant::now();
        let out = run();
        let wall = started.elapsed();
        let work = Work::now().since(work);
        let cpu = cpu
            .zip(cpu_time())
            .map(|(from, to)| to.saturating_sub(from));
        self.phases.push(Phase {
            name,
            wall,
            cpu,
            work,
        });
        out
    }

    fn wall(&self) -> Duration {
        self.phases.iter().map(|p| p.wall).sum()
    }

    fn work(&self) -> Work {
        self.phases
            .iter()
            .fold(Work::default(), |sum, p| sum.add(p.work))
    }

    fn print(&self, name: &str) {
        let cpu: Option<Duration> = self.phases.iter().map(|p| p.cpu).sum();
        let total = Phase {
            name: "total",
            wall: self.wall(),
            cpu,
            work: self.work(),
        };
        for p in self.phases.iter().chain([&total]) {
            eprintln!(
                "load-speed {name}: {:<16} {:>8.3} s wall, {:>8} s CPU, {:>10} allocations, {:>12} bytes",
                p.name,
                p.wall.as_secs_f64(),
                p.cpu
                    .map_or("n/a".to_string(), |c| format!("{:.2}", c.as_secs_f64())),
                p.work.allocations,
                p.work.bytes,
            );
        }
    }
}

/// The layer of system `i` of `systems`: the systems are ordered from the highest layer to the
/// lowest, a fifth of them to a layer, so every edge from a system to one after it points to the
/// same or a lower layer.
fn layer(i: usize, systems: usize) -> &'static str {
    [
        "experience",
        "composition",
        "execution",
        "primitives",
        "semantics",
    ][i * 5 / systems]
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

/// Writes the topology of `shape`, of `systems` systems and `relationships` relationships, under
/// `dir`, as the b10x fixture is written: an ecosystem file holding the relationships, one system
/// file per system and one policy file per policy (the three policies of the fixture). The
/// relationships of the clean shape are distinct pairs from a system to one after it, drawn by a
/// fixed xorshift, one in ten `generated_from` and the rest `build_depends_on`. Returns the bytes
/// written.
fn write_topology(dir: &Path, shape: Shape, systems: usize, relationships: usize) -> usize {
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
    for i in 0..systems {
        writeln!(ecosystem, "  - systems/s{i:04}.yaml").expect("string");
        let system = format!(
            "schema: topospec/0.1\nsystems:\n  - id: bench:s{i:04}\n    name: System {i}\n    kind: library\n    domain: systems\n    layer: {layer}\n    lifecycle: experimental\n    owner: bench:maintainers\n    purpose: Hold one node of the benchmark\n    bindings:\n      - id: bench:s{i:04}/repository\n        kind: repository\n        locator: https://example.org/bench/s{i:04}\n    capabilities:\n      - id: bench:s{i:04}/capability\n        context: bench\n    contracts:\n      - id: bench:s{i:04}/api\n        kind: package_api\n        stability: unstable\n        reference: https://example.org/bench/s{i:04}/api\n",
            layer = layer(i, systems)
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
        Shape::Upward => systems - 1,
    };
    let mut pairs = std::collections::BTreeSet::new();
    let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % systems as u64) as usize
    };
    while pairs.len() < relationships - upward {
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

/// What one measured run of [`validate_as_the_command_does`] found.
struct Run {
    checked: Checked,
    lifecycle: Vec<Finding>,
    exceptions: Vec<Finding>,
    failed: bool,
    systems: usize,
    relationships: usize,
    policies: usize,
    bytes_out: usize,
}

/// The time of the run, in seconds since 1970-01-01T00:00:00Z, as `topospec validate` passes it
/// to `approval::exceptions`.
fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

/// What `topospec validate --strict --digest --spec <spec>` runs, every call of [`CALLS`] in its
/// order (`crates/topospec-cli/src/cmd/validate.rs`, held by
/// [`the_benchmark_runs_what_the_validate_command_runs`]): `load_and_resolve_file`, the policies
/// (`check`), `lifecycle::check`, `approval::exceptions`, the exit status of `--strict`, the lines
/// written, then the digest written, the two outputs to a sink in place of stderr and stdout.
/// Each phase is measured by `meter`.
fn validate_as_the_command_does(spec: &Path, meter: &mut Meter) -> Run {
    let mut sink = std::io::sink();
    let resolved = meter.phase("load and resolve", || {
        load_and_resolve_file(spec).unwrap_or_else(|d| panic!("load: {d:?}"))
    });

    let (checked, lifecycle, exceptions, failed) = meter.phase("checks", || {
        let checked = check(&resolved, &LocalPredicates);
        let lifecycle = lifecycle::check(&resolved);
        let exceptions = approval::exceptions(&resolved, now());
        let failed = checked.failed(true) || !lifecycle.is_empty() || !exceptions.is_empty();
        (checked, lifecycle, exceptions, failed)
    });

    let lines = meter.phase("lines", || {
        let lines: String = lifecycle
            .iter()
            .chain(&exceptions)
            .map(|f| format!("{f}\n"))
            .collect();
        let lines = format!("{}{lines}", checked.lines());
        sink.write_all(lines.as_bytes()).expect("the sink");
        sink.flush().expect("the sink");
        lines
    });

    let digest = meter.phase("digest", || {
        let digest = resolved.topology.digest();
        writeln!(sink, "{digest}").expect("the sink");
        sink.flush().expect("the sink");
        digest
    });

    Run {
        checked,
        lifecycle,
        exceptions,
        failed,
        systems: resolved.topology.systems.len(),
        relationships: resolved.topology.relationships.len(),
        policies: resolved.topology.policies.len(),
        bytes_out: lines.len() + digest.len() + 1,
    }
}

/// The work bound of one topology in the committed baseline: the counts it bounds (the largest of
/// the runs it was measured on), the smallest of those runs, their number and the wall time of
/// the run the counts were taken from.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Entry {
    work: Work,
    min: Work,
    runs: u64,
    wall_seconds: f64,
}

/// The committed baseline, `load_speed_baseline.json` (design § 22 R28 (8)).
#[derive(Debug, Clone, PartialEq)]
struct Baseline {
    commit: String,
    toolchain: String,
    profile: String,
    margin_percent: u64,
    clean: Entry,
    upward: Entry,
}

impl Baseline {
    fn entry(&self, shape: Shape) -> Entry {
        match shape {
            Shape::Clean => self.clean,
            Shape::Upward => self.upward,
        }
    }
}

/// The format of the baseline file.
const BASELINE_FORMAT: &str = "topospec-load-speed-baseline/1";

/// Reads a baseline and refuses one that cannot bound a run: another format, no commit (7 to 40
/// hexadecimal digits), no toolchain or profile named, a margin outside 1 to 10 %, a topology
/// missing, measured on fewer than five runs, with counts under the smallest run, a spread of the
/// runs wider than the margin, or measured on a run whose wall time is not within the 5 s of
/// design § 16. Whether the toolchain and profile are those of the benchmark is
/// [`stale_baseline`]'s.
fn read_baseline(text: &str) -> Result<Baseline, String> {
    let json: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("not JSON: {e}"))?;
    if json["format"] != BASELINE_FORMAT {
        return Err(format!(
            "format is not {BASELINE_FORMAT}: {}",
            json["format"]
        ));
    }
    let commit = json["commit"].as_str().unwrap_or_default().to_string();
    if !(7..=40).contains(&commit.len()) || !commit.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!(
            "no commit of 7 to 40 hexadecimal digits: {commit:?}"
        ));
    }
    let text_of = |key: &str| match json[key].as_str() {
        Some(value) if !value.is_empty() => Ok(value.to_string()),
        _ => Err(format!("no {key}: {}", json[key])),
    };
    let toolchain = text_of("toolchain")?;
    let profile = text_of("profile")?;
    let margin_percent = json["margin_percent"].as_u64().unwrap_or_default();
    if !(1..=10).contains(&margin_percent) {
        return Err(format!(
            "margin_percent is not 1 to 10: {}",
            json["margin_percent"]
        ));
    }
    let entry = |shape: Shape| -> Result<Entry, String> {
        let at = &json["topologies"][shape.name()];
        let count = |key: &str| {
            at[key]
                .as_u64()
                .ok_or_else(|| format!("{}: no count {key}", shape.name()))
        };
        let entry = Entry {
            work: Work {
                allocations: count("allocations")?,
                bytes: count("bytes")?,
            },
            min: Work {
                allocations: count("allocations_min")?,
                bytes: count("bytes_min")?,
            },
            runs: count("runs")?,
            wall_seconds: at["wall_seconds"]
                .as_f64()
                .ok_or_else(|| format!("{}: no wall_seconds", shape.name()))?,
        };
        let name = shape.name();
        if entry.runs < 5 {
            return Err(format!(
                "{name}: measured on {} runs, not at least 5",
                entry.runs
            ));
        }
        if entry.min.allocations > entry.work.allocations || entry.min.bytes > entry.work.bytes {
            return Err(format!("{name}: the counts are under the smallest run"));
        }
        let spread = over_bound(name, entry.min, margin_percent, entry.work);
        if !spread.is_empty() {
            return Err(format!(
                "{name}: the runs spread wider than the margin: {spread:?}"
            ));
        }
        if !(entry.wall_seconds > 0.0 && entry.wall_seconds < TARGET.as_secs_f64()) {
            return Err(format!(
                "{name}: measured on a run of {} s, not within the {TARGET:?} of design § 16",
                entry.wall_seconds
            ));
        }
        Ok(entry)
    };
    Ok(Baseline {
        commit,
        toolchain,
        profile,
        margin_percent,
        clean: entry(Shape::Clean)?,
        upward: entry(Shape::Upward)?,
    })
}

/// The bound of `count` under a margin of `margin_percent`: the count and that share of it.
fn bound(count: u64, margin_percent: u64) -> u64 {
    count + count * margin_percent / 100
}

/// Each count of `measured` above the bound of the same count of `baseline`, one line each.
fn over_bound(name: &str, baseline: Work, margin_percent: u64, measured: Work) -> Vec<String> {
    [
        ("allocations", baseline.allocations, measured.allocations),
        ("bytes", baseline.bytes, measured.bytes),
    ]
    .into_iter()
    .filter(|(_, base, at)| *at > bound(*base, margin_percent))
    .map(|(count, base, at)| {
        format!(
            "{name}: {at} {count}, over the bound {} (baseline {base}, margin {margin_percent} %)",
            bound(base, margin_percent)
        )
    })
    .collect()
}

/// Each count of `measured` below the baseline by more than the margin: a baseline left that far
/// above the run would let a regression of that size pass, so it is lowered with the change.
fn under_bound(name: &str, baseline: Work, margin_percent: u64, measured: Work) -> Vec<String> {
    [
        ("allocations", baseline.allocations, measured.allocations),
        ("bytes", baseline.bytes, measured.bytes),
    ]
    .into_iter()
    .filter(|(_, base, at)| bound(*at, margin_percent) < *base)
    .map(|(count, base, at)| {
        format!(
            "{name}: {at} {count}, more than the margin {margin_percent} % under the baseline \
             {base}: lower the baseline"
        )
    })
    .collect()
}

/// The work added to a run to show the bound fails on it: three times the margin of each count
/// of `baseline`, so it lies above the margin even for a run as far under the baseline as
/// [`under_bound`] lets pass.
fn added_work(baseline: Work, margin_percent: u64) -> Work {
    Work {
        allocations: baseline.allocations * 3 * margin_percent / 100 + 1,
        bytes: baseline.bytes * 3 * margin_percent / 100 + 1,
    }
}

/// Allocates `work.allocations` blocks of the same size, at least `work.bytes` together, each
/// freed at once.
fn allocate(work: Work) {
    let size = work.bytes.div_ceil(work.allocations).max(1) as usize;
    for _ in 0..work.allocations {
        std::hint::black_box(Vec::<u8>::with_capacity(size));
    }
}

/// The length in bytes of the path of the directory a topology of the benchmark is written to and
/// loaded from ([`topology_dir`]).
const TOPOLOGY_PATH: usize = 320;
/// The longest component of that path the padding of [`topology_dir`] writes.
const COMPONENT: usize = 200;

/// The directory the topology `name` of the benchmark is written to and loaded from: under `base`
/// made canonical, `load-speed-<name>-` padded with `x` to a path of [`TOPOLOGY_PATH`] bytes, a
/// `/` after every [`COMPONENT`] bytes so no component is longer than a file system takes. The
/// loader canonicalizes the path of each file it reads, so the bytes it allocates grow with the
/// length of that path, by about 4 bytes per byte of path and file; a path of one length keeps the
/// counts the same wherever the repository is checked out (design § 22 R28 (8)). Refused, naming
/// the bound, where `base` is too long for it.
fn topology_dir(base: &Path, name: &str) -> Result<PathBuf, String> {
    std::fs::create_dir_all(base).map_err(|e| format!("{}: {e}", base.display()))?;
    let base = base
        .canonicalize()
        .map_err(|e| format!("{}: {e}", base.display()))?;
    let mut tail = format!("load-speed-{name}-").into_bytes();
    let used = base.as_os_str().len() + 1;
    let room = TOPOLOGY_PATH
        .checked_sub(used)
        .filter(|room| *room > tail.len())
        .ok_or_else(|| {
            format!(
                "the build directory {} has {} bytes; the benchmark writes each topology under a \
                 path of {TOPOLOGY_PATH} bytes, so the build directory has at most {} bytes",
                base.display(),
                used - 1,
                TOPOLOGY_PATH - tail.len() - 2
            )
        })?;
    tail.resize(room, b'x');
    let mut slash = COMPONENT;
    while slash < room - 1 {
        tail[slash] = b'/';
        slash += COMPONENT + 1;
    }
    Ok(base.join(String::from_utf8(tail).expect("ASCII")))
}

/// The arguments of libtest that select no test and run the selected one as nextest runs it.
const ALONE_FLAGS: [&str; 4] = ["--exact", "--nocapture", "--ignored", "--include-ignored"];

/// Whether a test process with the nextest execution mode `mode` and the arguments `args` (after
/// the program) runs the test `test` alone, so the counters of the process count that test
/// only: `NEXTEST_EXECUTION_MODE` is `process-per-test`, which cargo-nextest sets in each test's
/// process, and libtest's arguments select exactly `test` (`--exact` and its one name, nothing but
/// [`ALONE_FLAGS`] besides). Else the reason it does not.
fn alone_in_process(mode: Option<&str>, args: &[String], test: &str) -> Result<(), String> {
    let run = "run it under cargo-nextest, one test to a process, as `task slow` does";
    match mode {
        Some("process-per-test") => {}
        Some(other) => {
            return Err(format!(
                "NEXTEST_EXECUTION_MODE is {other:?}, not \"process-per-test\": {run}"
            ));
        }
        None => return Err(format!("NEXTEST_EXECUTION_MODE is not set: {run}")),
    }
    if let Some(other) = args
        .iter()
        .find(|a| a.starts_with('-') && !ALONE_FLAGS.contains(&a.as_str()))
    {
        return Err(format!(
            "the arguments {args:?} pass {other}, which may run other tests or threads beside \
             {test}: {run}"
        ));
    }
    if !args.iter().any(|a| a == "--exact") {
        return Err(format!(
            "the arguments {args:?} select tests without --exact: {run}"
        ));
    }
    let names: Vec<&String> = args.iter().filter(|a| !a.starts_with('-')).collect();
    match names.as_slice() {
        [one] if one.as_str() == test => Ok(()),
        [] | [_] => Err(format!(
            "the filter of the arguments {args:?} selects no test named {test}: {run}"
        )),
        _ => Err(format!(
            "the filter of the arguments {args:?} selects more than the one test {test}: {run}"
        )),
    }
}

/// Refuses, with the reason, unless this process runs the test `test` alone
/// ([`alone_in_process`] on the environment and arguments of the process).
fn this_process_runs_alone(test: &str) -> Result<(), String> {
    let mode = std::env::var("NEXTEST_EXECUTION_MODE").ok();
    let args: Vec<String> = std::env::args().skip(1).collect();
    alone_in_process(mode.as_deref(), &args, &format!("load_speed::{test}"))
}

/// The toolchain `rust-toolchain.toml` pins (its `channel`).
fn pinned_toolchain() -> String {
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rust-toolchain.toml"),
    )
    .expect("rust-toolchain.toml");
    text.lines()
        .find_map(|line| {
            let value = line
                .trim()
                .strip_prefix("channel")?
                .trim()
                .strip_prefix('=')?;
            Some(value.trim().trim_matches('"').to_string())
        })
        .expect("rust-toolchain.toml pins a channel")
}

/// The profile the benchmark runs in, as the baseline names it: the cargo profile of the step of
/// `task slow` that runs it (`test`, nextest's, unless the step passes `--release` or
/// `--cargo-profile`); `unoptimized` where neither the workspace manifest nor
/// `.cargo/config.toml` gives that profile a table of its own (nor `dev`, which `test` inherits),
/// else the tables that do; and whether debug assertions are on in this build, which the test
/// step builds in the same profile as `task slow`.
fn profile_of_the_benchmark() -> String {
    let (slow, _) = task_parts(&taskfile(), "slow");
    let step = slow.first().expect("task slow has a step");
    let words: Vec<&str> = step.split_whitespace().collect();
    let cargo = if words.contains(&"--release") {
        "release"
    } else {
        words
            .iter()
            .position(|w| *w == "--cargo-profile")
            .and_then(|at| words.get(at + 1))
            .copied()
            .unwrap_or("test")
    };
    let mut headers = vec![format!("[profile.{cargo}]")];
    if cargo == "test" {
        headers.push("[profile.dev]".to_string());
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut tables = Vec::new();
    for file in ["Cargo.toml", ".cargo/config.toml"] {
        let text = std::fs::read_to_string(root.join(file)).unwrap_or_default();
        for line in text.lines().map(str::trim) {
            if headers.iter().any(|h| h == line) {
                tables.push(format!("{line} of {file}"));
            }
        }
    }
    let optimized = if tables.is_empty() {
        "unoptimized".to_string()
    } else {
        format!("as set in {}", tables.join(", "))
    };
    format!(
        "{cargo}, {optimized}, debug assertions {}",
        if cfg!(debug_assertions) { "on" } else { "off" }
    )
}

/// Each way `baseline` was measured in another toolchain than `toolchain`, the one
/// `rust-toolchain.toml` pins, or another profile than `profile`, the one the benchmark runs in,
/// one line each naming the step that measures it again: its counts do not hold then, and the
/// test step fails on it before `task slow` would fail on a regression that is none.
fn stale_baseline(baseline: &Baseline, toolchain: &str, profile: &str) -> Vec<String> {
    let again = "measure again with `task slow` (at least 5 runs, design § 22 R28 (8)) and write \
                 the counts, the commit, the toolchain and the profile into \
                 crates/topospec-core/tests/load_speed_baseline.json";
    let mut stale = Vec::new();
    if baseline.toolchain != toolchain {
        stale.push(format!(
            "the baseline was measured with toolchain {}; rust-toolchain.toml pins {toolchain}: \
             {again}",
            baseline.toolchain
        ));
    }
    if baseline.profile != profile {
        stale.push(format!(
            "the baseline was measured in profile {:?}; the benchmark runs in {profile:?}: \
             {again}",
            baseline.profile
        ));
    }
    stale
}

/// The number of findings of each code in `run`: of the policies, the built-in TS003 cycles under
/// `TS003 built-in`, of `lifecycle::check` and of `approval::exceptions`.
fn counts(run: &Run) -> Vec<(&'static str, usize)> {
    let mut counts = std::collections::BTreeMap::new();
    if !run.checked.cycles.is_empty() {
        counts.insert("TS003 built-in", run.checked.cycles.len());
    }
    let codes = run.checked.findings.iter().map(|f| f.code);
    for code in codes.chain(run.lifecycle.iter().chain(&run.exceptions).map(|f| f.code)) {
        *counts.entry(code).or_default() += 1;
    }
    counts.into_iter().collect()
}

/// The assertions of the benchmark on the findings of each [`Shape`]: the sizes, the exit status
/// of `--strict`, the findings by code and the TS005 line.
fn assert_findings(shape: Shape, run: &Run) {
    assert_eq!(run.systems, SYSTEMS);
    assert_eq!(run.relationships, RELATIONSHIPS);
    assert_eq!(run.policies, POLICIES.len());
    match shape {
        Shape::Clean => {
            assert!(!run.failed, "the clean topology passes --strict");
            assert!(counts(run).is_empty(), "{:?}", counts(run));
        }
        Shape::Upward => {
            assert!(run.failed, "the upward chain fails --strict");
            assert_eq!(
                counts(run),
                [
                    ("TS003", 1),
                    ("TS003 built-in", 1),
                    ("TS004", 4),
                    ("TS005", 1)
                ],
                "one cycle through every system; the four upward edges between layers; the one \
                 edge out of the foundation layers"
            );
            let ts005 = run.checked.findings.last().expect("the TS005 finding");
            assert_eq!(
                ts005.to_string(),
                "TS005 $.policies[bench:foundation-independence]: bench:s0600 -> bench:s0599 (execution) in the projection of build_depends_on, generated_from is reached from 400 selected systems; the nearest, bench:s0600 (primitives), reaches bench:s0599 through bench:s0600 -> bench:s0599; primitives may reach semantics, primitives"
            );
        }
    }
}

/// Design § 16 and § 22 R28 (8): the whole of `topospec validate --strict --digest` over 1,000
/// systems and 20,000 relationships, as the command runs it ([`validate_as_the_command_does`]),
/// in the test profile the gate builds, once over each [`Shape`]: the clean topology, and the
/// same systems with the upward chain of 1,000 systems among the relationships. On each it holds
/// the findings ([`assert_findings`]) and bounds the heap allocations and the bytes allocated by
/// the process over the run, every thread counted, by the topology's committed baseline and its
/// margin; a run more than the margin under the baseline fails too, the baseline then being stale.
/// The same run with [`added_work`] in it must exceed the bound in both counts. Each phase prints
/// its wall time, the CPU time of the process, its allocations and its bytes; the wall time of
/// each topology is printed against the 5 s target of § 16, not asserted. Writing the files is not
/// measured; they are written under a path of [`TOPOLOGY_PATH`] bytes ([`topology_dir`]). Run by
/// `task slow` only (design § 22 R5, R28). It refuses to measure unless it is the one test of its
/// process ([`alone_in_process`]), so no other test's allocations are counted, and unless the
/// baseline is of the pinned toolchain and of the profile it runs in ([`stale_baseline`]).
#[test]
#[ignore = "the § 16 benchmark runs in `task slow`, not in the test step (design § 22 R5)"]
fn the_work_bound_holds_and_fails_on_added_work() {
    this_process_runs_alone(BENCHMARK)
        .unwrap_or_else(|e| panic!("the benchmark refuses to measure: {e}"));
    let baseline = read_baseline(BASELINE).unwrap_or_else(|e| panic!("the baseline: {e}"));
    let stale = stale_baseline(&baseline, &pinned_toolchain(), &profile_of_the_benchmark());
    assert!(
        stale.is_empty(),
        "the benchmark refuses to measure: {stale:#?}"
    );
    let margin = baseline.margin_percent;
    let mut failures = Vec::new();
    for shape in [Shape::Clean, Shape::Upward] {
        let name = shape.name();
        let entry = baseline.entry(shape);
        let dir = topology_dir(Path::new(env!("CARGO_TARGET_TMPDIR")), name)
            .unwrap_or_else(|e| panic!("the benchmark refuses to measure: {e}"));
        let bytes = write_topology(&dir, shape, SYSTEMS, RELATIONSHIPS);
        let spec = dir.join("ecosystem.yaml");

        let mut meter = Meter::default();
        let run = validate_as_the_command_does(&spec, &mut meter);
        eprintln!(
            "load-speed {name}: {} systems, {} relationships, {} policies, {} files, {bytes} bytes in, {} bytes out, findings {:?}, debug assertions {}, the tag pass of each file on a second thread, every thread counted",
            run.systems,
            run.relationships,
            run.policies,
            SYSTEMS + POLICIES.len() + 1,
            run.bytes_out,
            counts(&run),
            if cfg!(debug_assertions) { "on" } else { "off" },
        );
        meter.print(name);
        let wall = meter.wall();
        eprintln!(
            "load-speed {name}: wall time {:.3} s, {} the target of {TARGET:?} of design § 16 (printed, not asserted)",
            wall.as_secs_f64(),
            if wall < TARGET { "within" } else { "over" },
        );
        assert_findings(shape, &run);
        let work = meter.work();
        eprintln!(
            "load-speed {name}: work {} allocations, {} bytes; baseline {} allocations, {} bytes at {}, margin {margin} %, bound {} allocations, {} bytes",
            work.allocations,
            work.bytes,
            entry.work.allocations,
            entry.work.bytes,
            baseline.commit,
            bound(entry.work.allocations, margin),
            bound(entry.work.bytes, margin),
        );
        failures.extend(over_bound(name, entry.work, margin, work));
        failures.extend(under_bound(name, entry.work, margin, work));

        let added = added_work(entry.work, margin);
        let mut meter = Meter::default();
        let run = validate_as_the_command_does(&spec, &mut meter);
        meter.phase("added work", || allocate(added));
        assert_findings(shape, &run);
        let with_added = meter.work();
        let over = over_bound(name, entry.work, margin, with_added);
        eprintln!(
            "load-speed {name} with {} allocations and {} bytes added: {} allocations, {} bytes: {over:?}",
            added.allocations, added.bytes, with_added.allocations, with_added.bytes,
        );
        if over.len() != 2 {
            failures.push(format!(
                "{name}: the run with {added:?} added exceeds the bound in {} of the two counts: {over:?}",
                over.len()
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "the work of validate of {SYSTEMS} systems and {RELATIONSHIPS} relationships is not \
         within the committed baseline (crates/topospec-core/tests/load_speed_baseline.json, \
         design § 22 R28 (8)): {failures:#?}"
    );
}

/// The counting allocator is the global allocator of the test binary and counts the allocations
/// of every thread of the process, with their bytes.
#[test]
fn the_counting_allocator_counts_every_thread() {
    let start = Work::now();
    std::thread::spawn(|| std::hint::black_box(Vec::<u8>::with_capacity(1 << 20)))
        .join()
        .expect("the thread");
    let counted = Work::now().since(start);
    assert!(counted.allocations >= 1, "{counted:?}");
    assert!(counted.bytes >= 1 << 20, "{counted:?}");

    let start = Work::now();
    allocate(Work {
        allocations: 1000,
        bytes: 10_001,
    });
    let counted = Work::now().since(start);
    assert!(
        counted.allocations >= 1000 && counted.bytes >= 11_000,
        "{counted:?}"
    );
}

/// The bound fails on each count alone: a run at the bound passes, one more allocation or one
/// more byte fails and is named; a run more than the margin under the baseline is named; the
/// added work lies above the bound even from a run at the lower edge.
#[test]
fn the_work_bound_fails_on_either_count_over_the_margin() {
    let base = Work {
        allocations: 1_000_000,
        bytes: 80_000_000,
    };
    let at = Work {
        allocations: 1_010_000,
        bytes: 80_800_000,
    };
    assert_eq!(over_bound("t", base, 1, at), Vec::<String>::new());
    assert_eq!(under_bound("t", base, 1, at), Vec::<String>::new());
    let more = over_bound(
        "t",
        base,
        1,
        Work {
            allocations: at.allocations + 1,
            ..at
        },
    );
    assert_eq!(
        more,
        ["t: 1010001 allocations, over the bound 1010000 (baseline 1000000, margin 1 %)"]
    );
    let more = over_bound(
        "t",
        base,
        1,
        Work {
            bytes: at.bytes + 1,
            ..at
        },
    );
    assert_eq!(
        more,
        ["t: 80800001 bytes, over the bound 80800000 (baseline 80000000, margin 1 %)"]
    );
    let low = Work {
        allocations: 980_000,
        bytes: 80_000_000,
    };
    assert_eq!(under_bound("t", base, 1, low).len(), 1);
    let lowest = Work {
        allocations: 990_100,
        bytes: 79_207_921,
    };
    assert_eq!(under_bound("t", base, 1, lowest), Vec::<String>::new());
    let added = added_work(base, 1);
    assert_eq!(over_bound("t", base, 1, lowest.add(added)).len(), 2);
}

/// The committed baseline bounds both topologies: it reads ([`read_baseline`]), and a baseline
/// measured on fewer than five runs, on a run over the 5 s, with runs spread wider than its
/// margin, or without a commit, a toolchain or a profile is refused.
#[test]
fn the_baseline_bounds_both_topologies_and_a_bad_one_is_refused() {
    let baseline = read_baseline(BASELINE).unwrap_or_else(|e| panic!("the baseline: {e}"));
    for shape in [Shape::Clean, Shape::Upward] {
        let entry = baseline.entry(shape);
        assert!(
            entry.work.allocations > 0 && entry.work.bytes > 0,
            "{entry:?}"
        );
    }
    let json: serde_json::Value = serde_json::from_str(BASELINE).expect("JSON");
    let refused = |path: &[&str], value: serde_json::Value, why: &str| {
        let mut bad = json.clone();
        let mut at = &mut bad;
        for key in path {
            at = &mut at[*key];
        }
        *at = value;
        let error = read_baseline(&bad.to_string()).expect_err(why);
        assert!(error.contains(why), "{error}");
    };
    refused(&["format"], "x/1".into(), "format");
    refused(&["commit"], "".into(), "commit");
    refused(&["toolchain"], "".into(), "no toolchain");
    refused(&["profile"], serde_json::Value::Null, "no profile");
    refused(&["margin_percent"], 0.into(), "margin_percent");
    refused(&["topologies", "upward", "runs"], 4.into(), "4 runs");
    refused(
        &["topologies", "clean", "wall_seconds"],
        5.0.into(),
        "not within",
    );
    let count = |shape: &str| {
        json["topologies"][shape]["allocations"]
            .as_u64()
            .expect("a count")
    };
    refused(
        &["topologies", "clean", "allocations_min"],
        (count("clean") / 2).into(),
        "spread wider",
    );
    refused(
        &["topologies", "upward", "allocations_min"],
        (count("upward") + 1).into(),
        "under the smallest",
    );
}

/// Each call of `topospec validate` on the resolved topology or on what its checks found, as
/// `crates/topospec-cli/src/cmd/validate.rs` writes it, and as [`validate_as_the_command_does`]
/// writes it, in the order of both.
const CALLS: [(&str, &str); 8] = [
    (
        "load_and_resolve_file(Path::new(spec))",
        "load_and_resolve_file(spec)",
    ),
    (
        "check(&resolved, &LocalPredicates)",
        "check(&resolved, &LocalPredicates)",
    ),
    ("lifecycle::check(&resolved)", "lifecycle::check(&resolved)"),
    (
        "approval::exceptions(&resolved, now())",
        "approval::exceptions(&resolved, now())",
    ),
    ("checked.failed(strict)", "checked.failed(true)"),
    (".chain(&exceptions)", ".chain(&exceptions)"),
    ("checked.lines()", "checked.lines()"),
    ("resolved.topology.digest()", "resolved.topology.digest()"),
];

/// The byte offsets of each use of the name `name` in the code of `source`, comment lines left
/// out.
fn uses_of(source: &str, name: &str) -> Vec<usize> {
    let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut uses = Vec::new();
    let mut line_start = 0;
    for line in source.split_inclusive('\n') {
        if !line.trim_start().starts_with("//") {
            for (at, _) in line.match_indices(name) {
                let before = line[..at].chars().next_back();
                let after = line[at + name.len()..].chars().next();
                if !before.is_some_and(ident) && !after.is_some_and(ident) {
                    uses.push(line_start + at);
                }
            }
        }
        line_start += line.len();
    }
    uses
}

/// Design § 22 R28 (5) and (8): the benchmark runs what the command runs. The calls of
/// [`CALLS`] come in `crates/topospec-cli/src/cmd/validate.rs` in this order, each once; every
/// use of the resolved topology there is one of them or its binding, so a check the command adds
/// on it fails this test until the benchmark runs it too; nothing else there loads, checks or
/// writes the topology; and [`validate_as_the_command_does`] makes the same calls in the same
/// order.
#[test]
fn the_benchmark_runs_what_the_validate_command_runs() {
    let source = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../topospec-cli/src/cmd/validate.rs"),
    )
    .expect("validate.rs");
    let mut from = 0;
    for (call, _) in CALLS {
        let at = source[from..]
            .find(call)
            .unwrap_or_else(|| panic!("validate.rs does not call `{call}` after the call before"));
        from += at + call.len();
        assert_eq!(source.matches(call).count(), 1, "`{call}` once");
    }
    let known: Vec<(usize, usize)> = CALLS
        .iter()
        .map(|(call, _)| *call)
        .chain(["let resolved = match", "Ok(resolved) => resolved"])
        .flat_map(|known| {
            source
                .match_indices(known)
                .map(move |(at, _)| (at, at + known.len()))
        })
        .collect();
    let unknown: Vec<&str> = uses_of(&source, "resolved")
        .into_iter()
        .filter(|at| !known.iter().any(|(start, end)| start <= at && at < end))
        .map(|at| source[at..].lines().next().unwrap_or_default().trim())
        .collect();
    assert!(
        unknown.is_empty(),
        "validate.rs uses the resolved topology where the benchmark does not: {unknown:?}; \
         run it in validate_as_the_command_does and name it in CALLS"
    );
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
    for (_, call) in CALLS {
        let at = body[from..].find(call).unwrap_or_else(|| {
            panic!("the benchmark does not call `{call}` after the call before")
        });
        from += at + call.len();
    }
}

#[test]
fn uses_of_reads_the_name_alone_and_skips_comments() {
    let source = "// resolved\nlet resolved = x;\nf(&resolved_other, unresolved);\ng(&resolved)\n";
    assert_eq!(uses_of(source, "resolved"), [16, 65]);
}

/// Design § 22 R28 (8): the counts of the baseline hold for the toolchain and the profile they
/// were measured in. The test step fails when the baseline names another toolchain than
/// `rust-toolchain.toml` pins, or another profile than the one the benchmark runs in, so a
/// toolchain bump fails `task check` naming the step that measures again, not `task slow` with a
/// regression; a baseline of another toolchain or profile is named as such.
#[test]
fn the_baseline_is_of_the_pinned_toolchain_and_the_profile_of_the_benchmark() {
    let baseline = read_baseline(BASELINE).unwrap_or_else(|e| panic!("the baseline: {e}"));
    let toolchain = pinned_toolchain();
    let profile = profile_of_the_benchmark();
    let stale = stale_baseline(&baseline, &toolchain, &profile);
    assert!(stale.is_empty(), "{stale:#?}");

    let other = Baseline {
        toolchain: "1.0.0".into(),
        ..baseline.clone()
    };
    let stale = stale_baseline(&other, &toolchain, &profile);
    assert_eq!(stale.len(), 1, "{stale:?}");
    assert!(
        stale[0].contains(&format!(
            "toolchain 1.0.0; rust-toolchain.toml pins {toolchain}"
        )) && stale[0].contains("measure again with `task slow`"),
        "{stale:?}"
    );
    let other = Baseline {
        profile: "release".into(),
        ..baseline
    };
    let stale = stale_baseline(&other, &toolchain, &profile);
    assert_eq!(stale.len(), 1, "{stale:?}");
    assert!(
        stale[0].contains(&format!(
            "profile \"release\"; the benchmark runs in {profile:?}"
        )) && stale[0].contains("measure again with `task slow`"),
        "{stale:?}"
    );
}

/// The profile the benchmark runs in is the test profile with no opt-level of its own and debug
/// assertions on, which the test step reads from the same build.
#[test]
fn the_profile_of_the_benchmark_is_read_from_its_build() {
    assert_eq!(
        profile_of_the_benchmark(),
        "test, unoptimized, debug assertions on"
    );
}

/// Design § 22 R28 (8): the counters count the whole process, so the benchmark measures only
/// where it is the one test of its process: cargo-nextest's process-per-test mode
/// (`NEXTEST_EXECUTION_MODE`), and libtest's arguments selecting exactly that test. Anything
/// else is refused with the reason. The test step runs under the pinned nextest, so this test
/// also holds that nextest sets both for a test of this binary.
#[test]
fn the_benchmark_refuses_unless_it_runs_alone_in_its_process() {
    let name = format!("load_speed::{BENCHMARK}");
    let args = |list: &[&str]| -> Vec<String> { list.iter().map(|a| a.to_string()).collect() };
    let mode = Some("process-per-test");
    assert_eq!(
        alone_in_process(
            mode,
            &args(&["--exact", &name, "--nocapture", "--ignored"]),
            &name
        ),
        Ok(())
    );
    let refused = |mode: Option<&str>, list: &[&str], why: &str| {
        let error = alone_in_process(mode, &args(list), &name).expect_err(why);
        assert!(error.contains(why), "{error}");
    };
    refused(
        None,
        &["--exact", &name],
        "NEXTEST_EXECUTION_MODE is not set",
    );
    refused(
        Some("process-per-binary"),
        &["--exact", &name],
        "NEXTEST_EXECUTION_MODE is \"process-per-binary\"",
    );
    refused(mode, &[&name], "without --exact");
    refused(mode, &["--exact"], "selects no test");
    refused(mode, &["--exact", "load_speed::other"], "selects no test");
    refused(mode, &["--exact", &name, &name], "selects more than");
    refused(
        mode,
        &["--exact", &name, "--include-ignored", "--test-threads", "2"],
        "--test-threads",
    );
    refused(mode, &["--exact", &name, "--skip", "x"], "--skip");

    this_process_runs_alone("the_benchmark_refuses_unless_it_runs_alone_in_its_process")
        .unwrap_or_else(|e| panic!("the pinned nextest runs this test alone: {e}"));
}

/// Design § 22 R28 (8): the counts do not depend on where the repository is checked out. The
/// loader canonicalizes the path of every file it reads, so the bytes it allocates grow with the
/// length of that path; the benchmark writes and loads each topology under a directory whose
/// path has [`TOPOLOGY_PATH`] bytes wherever the build directory is ([`topology_dir`]). A small
/// topology, validated under two build directories whose paths differ by 64 bytes, makes the same
/// counts; a build directory too long for the fixed length is refused.
#[test]
fn the_work_does_not_depend_on_the_length_of_the_checkout_path() {
    this_process_runs_alone("the_work_does_not_depend_on_the_length_of_the_checkout_path")
        .unwrap_or_else(|e| panic!("the counts are of this test alone: {e}"));
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("load-speed-path");
    let short = root.join("p");
    let long = root.join("p".repeat(65));
    let run = |base: &Path| {
        let dir = topology_dir(base, "small").unwrap_or_else(|e| panic!("{e}"));
        write_topology(&dir, Shape::Upward, 20, 100);
        let mut meter = Meter::default();
        validate_as_the_command_does(&dir.join("ecosystem.yaml"), &mut meter);
        (meter.work(), dir.as_os_str().len())
    };
    run(&short);
    let ((at_short, short_length), (at_long, long_length)) = (run(&short), run(&long));
    assert_eq!(
        at_short, at_long,
        "the same topology under build directories 64 bytes apart"
    );
    assert_eq!((short_length, long_length), (TOPOLOGY_PATH, TOPOLOGY_PATH));

    let too_long = root.join("p".repeat(200)).join("p".repeat(200));
    let error = topology_dir(&too_long, "small").expect_err("a base over the fixed length");
    assert!(error.contains("at most"), "{error}");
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
