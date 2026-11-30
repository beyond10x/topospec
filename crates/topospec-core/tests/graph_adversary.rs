//! Adversarial cases of `topospec_core::graph` (story `build-graph`): node identity across
//! endpoint kinds, long cycles and chains, and the order of the input.

use std::time::Instant;

use topospec_core::graph::{LocalPredicates, Projection, View, build_cycles};
use topospec_core::load::load_str;
use topospec_core::resolve::{Resolved, resolve};

const HEAD: &str = "schema: topospec/0.1\necosystem:\n  id: demo\n";

fn system(id: &str) -> String {
    format!(
        "  - id: {id}\n    kind: library\n    domain: systems\n    lifecycle: experimental\n    owner: demo:maintainers\n    purpose: Hold a node\n"
    )
}

fn resolved(text: &str) -> Resolved {
    let topology = load_str(text).unwrap_or_else(|d| panic!("does not load: {d:?}\n{text}"));
    resolve(&topology).unwrap_or_else(|d| panic!("does not resolve: {d:?}\n{text}"))
}

fn cycle_lines(resolved: &Resolved) -> Vec<String> {
    build_cycles(resolved, &LocalPredicates)
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// An `artifact` endpoint belongs to another specification and is not resolved (`format.md`), so
/// TS001's one namespace does not hold its ID. A system that builds on an artifact whose ID equals
/// its own builds on something else, not on itself: no cycle.
#[test]
fn an_artifact_that_shares_a_system_id_is_not_that_system() {
    let text = format!(
        "{HEAD}systems:\n{}relationships:\n  - id: demo:alpha-builds-on-its-artifact\n    type: build_depends_on\n    source: {{kind: system, id: demo:alpha}}\n    target: {{kind: artifact, id: demo:alpha}}\n",
        system("demo:alpha")
    );
    let resolved = resolved(&text);
    assert_eq!(cycle_lines(&resolved), Vec::<String>::new());
}

/// The same with `infrastructure` and `authority`: the two halves of a cycle through one ID meet
/// only when the kinds are ignored.
#[test]
fn a_build_cycle_needs_the_same_entity_not_only_the_same_id() {
    let text = format!(
        "{HEAD}systems:\n{}{}relationships:\n  - id: demo:alpha-on-infra\n    type: build_depends_on\n    source: {{kind: system, id: demo:alpha}}\n    target: {{kind: infrastructure, id: demo:beta}}\n  - id: demo:beta-on-alpha\n    type: build_depends_on\n    source: {{kind: system, id: demo:beta}}\n    target: {{kind: system, id: demo:alpha}}\n",
        system("demo:alpha"),
        system("demo:beta")
    );
    let resolved = resolved(&text);
    assert_eq!(cycle_lines(&resolved), Vec::<String>::new());
    let build = Projection::view(&resolved, View::Build);
    assert_eq!(build.nodes().count(), 3, "{}", build.mermaid());
}

fn ring(n: usize, close: bool) -> String {
    let mut text = format!("{HEAD}systems:\n");
    for i in 0..n {
        text.push_str(&system(&format!("demo:n{i:05}")));
    }
    text.push_str("relationships:\n");
    let edges = if close { n } else { n - 1 };
    for i in 0..edges {
        text.push_str(&format!(
            "  - id: demo:e{i:05}\n    type: build_depends_on\n    source: {{kind: system, id: demo:n{i:05}}}\n    target: {{kind: system, id: demo:n{:05}}}\n",
            (i + 1) % n
        ));
    }
    text
}

#[test]
fn a_cycle_of_1000_systems_is_one_finding_in_well_under_a_second() {
    let resolved = resolved(&ring(1000, true));
    let start = Instant::now();
    let cycles = build_cycles(&resolved, &LocalPredicates);
    let took = start.elapsed();
    assert_eq!(cycles.len(), 1);
    assert_eq!(cycles[0].members.len(), 1000);
    assert!(took.as_millis() < 500, "{took:?}");
}

#[test]
fn a_chain_of_10000_systems_does_not_exhaust_the_stack() {
    let resolved = resolved(&ring(10_000, false));
    let start = Instant::now();
    assert!(build_cycles(&resolved, &LocalPredicates).is_empty());
    assert!(start.elapsed().as_secs() < 5, "{:?}", start.elapsed());
}

/// Reordered lists give the same findings and the same rendering (design § 17, reproducibility).
#[test]
fn reordered_input_gives_byte_identical_findings_and_rendering() {
    let names = ["c", "a", "e", "b", "d"];
    let edges = [("a", "b"), ("b", "a"), ("c", "d"), ("d", "c"), ("e", "e")];
    let render = |names: &[&str], edges: &[(&str, &str)]| {
        let mut text = format!("{HEAD}systems:\n");
        for n in names {
            text.push_str(&system(&format!("demo:{n}")));
        }
        text.push_str("relationships:\n");
        for (s, t) in edges {
            text.push_str(&format!(
                "  - id: demo:{s}-{t}\n    type: build_depends_on\n    source: {{kind: system, id: demo:{s}}}\n    target: {{kind: system, id: demo:{t}}}\n"
            ));
        }
        let r = resolved(&text);
        (cycle_lines(&r), Projection::view(&r, View::Build).mermaid())
    };
    let first = render(&names, &edges);
    let mut names_rev = names;
    names_rev.reverse();
    let mut edges_rev = edges;
    edges_rev.reverse();
    assert_eq!(first, render(&names_rev, &edges_rev));
    assert_eq!(first.0.len(), 3);
}
