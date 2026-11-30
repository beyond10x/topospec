//! Adversarial cases for the § 16 target of story `load-speed` (design § 16, § 22 R28): the
//! benchmark of `load_speed.rs` measures a topology that no policy refuses, so the time of
//! `topospec validate` on a topology with findings is not bounded by it. These cases are ignored
//! in the test step (design § 22 R5) and run alone.

use std::fmt::Write as _;
use std::time::{Duration, Instant};

use topospec_core::graph::LocalPredicates;
use topospec_core::load::load_str;
use topospec_core::policy::check;
use topospec_core::resolve::resolve;

/// The bound of design § 16 for 1,000 systems and 20,000 relationships.
const BOUND: Duration = Duration::from_secs(5);

/// `n` systems spread over the five layers from the highest to the lowest, each depending on the
/// one before it (`s1 -> s0`, `s2 -> s1`, ...), so every edge points one system up, and the
/// foundation-independence policy of the b10x fixture.
fn upward_chain(n: usize) -> String {
    let layer = |i: usize| {
        [
            "experience",
            "composition",
            "execution",
            "primitives",
            "semantics",
        ][i * 5 / n]
    };
    let mut text = String::from("schema: topospec/0.1\necosystem: {id: chain}\nsystems:\n");
    for i in 0..n {
        writeln!(
            text,
            "  - {{id: chain:s{i:04}, kind: library, domain: d, layer: {}, lifecycle: experimental, owner: chain:o, purpose: P}}",
            layer(i)
        )
        .expect("string");
    }
    text.push_str(
        "policies:\n  - id: chain:foundation-independence\n    select: {source_layers: [semantics, primitives], edge_types: [build_depends_on]}\n    assert: {reachable_layers: [semantics, primitives]}\n    severity: error\n    mode: report\n    explanation: The foundations reach no higher layer\nrelationships:\n",
    );
    for i in 1..n {
        writeln!(
            text,
            "  - {{id: chain:e{i:04}, type: build_depends_on, source: {{kind: system, id: chain:s{i:04}}}, target: {{kind: system, id: chain:s{:04}}}, status: proposed, justification: J}}",
            i - 1
        )
        .expect("string");
    }
    text
}

/// Design § 16: validate of 1,000 systems and 20,000 relationships within 5 s, "ensure bounded
/// memory". A topology of 600 systems and 599 relationships, far under that size, takes longer:
/// each TS005 finding carries its whole witness path, one per foundation and higher system, so the
/// work and the output grow with the cube of a chain's length (measured: 100, 200, 400 systems
/// give 1.7 MB, 12 MB, 91 MB of lines in 0.09, 0.42, 3.26 s). The benchmark of `load_speed.rs`
/// does not see it, since no policy refuses its topology. Ignored in the test step (R5).
#[test]
#[ignore = "an adversary case of the § 16 target; runs alone, not in the test step (design § 22 R5)"]
fn validate_of_600_systems_in_an_upward_chain_ends_within_5_s() {
    let text = upward_chain(600);
    let started = Instant::now();
    let topology = load_str(&text).expect("the chain loads");
    let resolved = resolve(&topology).expect("the chain resolves");
    let checked = check(&resolved, &LocalPredicates);
    let lines = checked.lines();
    let took = started.elapsed();
    eprintln!(
        "upward chain: 600 systems, 599 relationships, {} findings, {} bytes of lines, {took:?}",
        checked.findings.len(),
        lines.len()
    );
    assert!(
        took < BOUND,
        "validate of 600 systems and 599 relationships took {took:?}, over the {BOUND:?} of design § 16 for 1,000 and 20,000"
    );
}
