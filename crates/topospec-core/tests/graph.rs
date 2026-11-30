//! Tests of `topospec_core::graph`: typed projections by edge type, the cycles of a projection
//! through the `GraphPredicates` trait (design § 22 R7), TS003 on the build projection (§ 9.2)
//! and the mermaid rendering of a projection (§ 18.1).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use proptest::prelude::*;
use topospec_core::graph::{GraphPredicates, LocalPredicates, Projection, View, build_cycles};
use topospec_core::load::{load_and_resolve_file, load_str};
use topospec_core::model::EdgeType;
use topospec_core::resolve::{Resolved, resolve};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(name)
}

fn resolved_file(name: &str) -> Resolved {
    let path = fixture(name);
    load_and_resolve_file(&path).unwrap_or_else(|d| panic!("{}: {d:?}", path.display()))
}

/// A topology of the systems `demo:<name>` for each name, and one `build_depends_on` edge for each
/// `(source, target)` pair.
fn topology(systems: &[&str], build_edges: &[(&str, &str)]) -> Resolved {
    let mut text = String::from("schema: topospec/0.1\necosystem:\n  id: demo\nsystems:\n");
    for name in systems {
        text.push_str(&format!(
            "  - id: demo:{name}\n    kind: library\n    domain: systems\n    lifecycle: experimental\n    owner: demo:maintainers\n    purpose: Hold a node\n"
        ));
    }
    if !build_edges.is_empty() {
        text.push_str("relationships:\n");
        for (i, (source, target)) in build_edges.iter().enumerate() {
            text.push_str(&format!(
                "  - id: demo:edge-{i}\n    type: build_depends_on\n    source: {{kind: system, id: demo:{source}}}\n    target: {{kind: system, id: demo:{target}}}\n"
            ));
        }
    }
    let topology = load_str(&text).unwrap_or_else(|d| panic!("does not load: {d:?}\n{text}"));
    resolve(&topology).unwrap_or_else(|d| panic!("does not resolve: {d:?}\n{text}"))
}

fn cycle_lines(resolved: &Resolved) -> Vec<String> {
    build_cycles(resolved, &LocalPredicates)
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn a_cycle_of_three_systems_is_one_ts003_finding_with_its_sorted_members() {
    let resolved = resolved_file("graph/fail-TS003-cycle.yaml");
    assert_eq!(
        cycle_lines(&resolved),
        [
            "TS003 $.relationships: a cycle in the build projection: demo:alpha, demo:beta, demo:gamma"
        ]
    );
}

#[test]
fn a_self_loop_is_a_cycle_of_one_named_by_its_system_not_its_alias() {
    let resolved = resolved_file("graph/fail-TS003-self-loop.yaml");
    assert_eq!(
        cycle_lines(&resolved),
        ["TS003 $.relationships: a cycle in the build projection: demo:alpha"]
    );
}

#[test]
fn a_runtime_cycle_is_no_build_cycle_but_a_cycle_of_the_runtime_projection() {
    let resolved = resolved_file("graph/pass-runtime-cycle.yaml");
    assert!(cycle_lines(&resolved).is_empty());
    let runtime = Projection::select(&resolved, &[EdgeType::RuntimeCalls]);
    assert_eq!(
        LocalPredicates.cycles(&runtime),
        [vec!["demo:alpha".to_string(), "demo:beta".to_string()]]
    );
}

#[test]
fn each_cycle_is_reported_once_and_cycles_come_sorted() {
    // Two cycles, {d, e} and {a, b, c}, a self-loop on f, one edge given twice, and an acyclic
    // tail g -> a.
    let resolved = topology(
        &["a", "b", "c", "d", "e", "f", "g"],
        &[
            ("e", "d"),
            ("d", "e"),
            ("d", "e"),
            ("a", "b"),
            ("b", "c"),
            ("c", "a"),
            ("c", "b"),
            ("f", "f"),
            ("g", "a"),
        ],
    );
    assert_eq!(
        cycle_lines(&resolved),
        [
            "TS003 $.relationships: a cycle in the build projection: demo:a, demo:b, demo:c",
            "TS003 $.relationships: a cycle in the build projection: demo:d, demo:e",
            "TS003 $.relationships: a cycle in the build projection: demo:f",
        ]
    );
}

#[test]
fn the_build_projection_selects_build_edges_and_holds_every_system() {
    let resolved = resolved_file("graph/fail-TS003-cycle.yaml");
    let build = Projection::view(&resolved, View::Build);
    assert_eq!(build.edge_types(), [EdgeType::BuildDependsOn]);
    let nodes: Vec<&str> = build.nodes().collect();
    assert_eq!(nodes, ["demo:alpha", "demo:beta", "demo:gamma"]);
    let edges: Vec<(&str, &str)> = build.edges().collect();
    assert_eq!(
        edges,
        [
            ("demo:alpha", "demo:beta"),
            ("demo:beta", "demo:gamma"),
            ("demo:gamma", "demo:alpha"),
        ]
    );
}

#[test]
fn the_view_names_are_a_closed_set() {
    assert_eq!(View::from_wire("build"), Some(View::Build));
    assert_eq!(View::from_wire("runtime"), None);
    assert_eq!(View::Build.as_str(), "build");
}

#[test]
fn the_b10x_build_projection_has_no_cycle_and_holds_the_six_systems() {
    let resolved = resolved_file("b10x/ecosystem.yaml");
    assert!(cycle_lines(&resolved).is_empty());
    let build = Projection::view(&resolved, View::Build);
    let nodes: Vec<&str> = build.nodes().collect();
    assert_eq!(
        nodes,
        [
            "b10x:cloudspec",
            "b10x:cortex",
            "b10x:ess",
            "b10x:slot",
            "b10x:substrate",
            "b10x:weft",
        ]
    );
    let edges: Vec<(&str, &str)> = build.edges().collect();
    assert_eq!(
        edges,
        [
            ("b10x:cloudspec", "b10x:ess"),
            ("b10x:weft", "b10x:substrate")
        ]
    );
}

#[test]
fn the_mermaid_rendering_lists_nodes_then_edges_in_id_order() {
    let resolved = topology(&["b", "a", "c"], &[("c", "a"), ("b", "a")]);
    let build = Projection::view(&resolved, View::Build);
    assert_eq!(
        build.mermaid(),
        "flowchart LR\n    n0[\"demo:a\"]\n    n1[\"demo:b\"]\n    n2[\"demo:c\"]\n    n1 --> n0\n    n2 --> n0\n"
    );
}

/// The members of every cycle of `edges` over `n` nodes, by brute force: two nodes share a cycle
/// when each reaches the other; a node alone is a cycle when it reaches itself.
fn brute_force_cycles(n: usize, edges: &BTreeSet<(usize, usize)>) -> Vec<Vec<String>> {
    let mut reach = vec![vec![false; n]; n];
    for &(s, t) in edges {
        reach[s][t] = true;
    }
    for k in 0..n {
        for i in 0..n {
            for j in 0..n {
                if reach[i][k] && reach[k][j] {
                    reach[i][j] = true;
                }
            }
        }
    }
    let mut cycles: BTreeSet<Vec<String>> = BTreeSet::new();
    for (i, from) in reach.iter().enumerate() {
        if !from[i] {
            continue;
        }
        let mut members: Vec<String> = (0..n)
            .filter(|&j| j == i || (from[j] && reach[j][i]))
            .map(|j| format!("demo:n{j}"))
            .collect();
        members.sort();
        cycles.insert(members);
    }
    cycles.into_iter().collect()
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 48, ..ProptestConfig::default() })]

    /// The cycles the trait finds are exactly the strongly connected components that hold a cycle.
    #[test]
    fn cycles_are_the_strongly_connected_components_that_hold_a_cycle(
        n in 1usize..7,
        raw in proptest::collection::vec((0usize..7, 0usize..7), 0..16),
    ) {
        let edges: BTreeSet<(usize, usize)> =
            raw.into_iter().filter(|&(s, t)| s < n && t < n).collect();
        let names: Vec<String> = (0..n).map(|i| format!("n{i}")).collect();
        let systems: Vec<&str> = names.iter().map(String::as_str).collect();
        let pairs: Vec<(&str, &str)> =
            edges.iter().map(|&(s, t)| (systems[s], systems[t])).collect();
        let resolved = topology(&systems, &pairs);
        let build = Projection::view(&resolved, View::Build);
        prop_assert_eq!(LocalPredicates.cycles(&build), brute_force_cycles(n, &edges));
    }
}
