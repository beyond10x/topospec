//! Policies (design § 9.1) and their evaluation over the projections of a resolved topology.
//!
//! A policy has an ID, a selector, one built-in predicate, a severity, an enforcement mode and an
//! explanation. The loader reads it (`docs/policy.md`); [`evaluate`] judges it through the
//! [`GraphPredicates`] trait (design § 22 R7) and adds no graph algorithm of its own:
//! `graph: acyclic` is TS003, `target_layers` (the layer matrix of § 9.3) is TS004 and
//! `reachable_layers` (foundation independence over the configured reachability) is TS005.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::Serialize;

use crate::graph::{BuildCycle, GraphPredicates, Projection, build_cycles};
use crate::model::{EdgeType, Layer, closed_enum};
use crate::resolve::Resolved;

closed_enum! {
    /// The severity of a policy (§ 9.1): the one value the design lists (§ 22 R10 (6)).
    Severity {
        Error => "error",
    }
}

closed_enum! {
    /// The enforcement mode of a policy (§ 9.1, § 12.2): a finding of a `report` policy is printed
    /// and the run still succeeds unless it is strict; an `enforce` policy's `error` finding fails
    /// the run.
    Mode {
        Report => "report",
        Enforce => "enforce",
    }
}

closed_enum! {
    /// A property of the whole selected projection.
    GraphProperty {
        Acyclic => "acyclic",
    }
}

/// A policy document (§ 9.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Policy {
    pub id: String,
    pub select: Selector,
    #[serde(rename = "assert")]
    pub predicate: Predicate,
    pub severity: Severity,
    pub mode: Mode,
    pub explanation: String,
}

/// What a policy judges: the projection of `edge_types`, and the systems whose layer is one of
/// `source_layers` (every layer when absent). A capability or contract endpoint stands for the
/// system that provides it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Selector {
    pub edge_types: Vec<EdgeType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_layers: Option<Vec<Layer>>,
}

/// The one built-in predicate of a policy (`assert:` in § 9.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Predicate {
    /// TS003: the projection has no cycle.
    Graph(GraphProperty),
    /// TS004: each edge from a selected system ends at a system of an allowed layer.
    TargetLayers(TargetLayers),
    /// TS005: each system reachable from a selected system has one of these layers.
    ReachableLayers(Vec<Layer>),
}

/// The layers a selected system may build on: one list for every selected layer, or one row of
/// the matrix of § 9.3 per layer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum TargetLayers {
    List(Vec<Layer>),
    Matrix(BTreeMap<Layer, Vec<Layer>>),
}

impl Policy {
    /// Puts every list in canonical order: sorted, each value once.
    pub(crate) fn canonicalize(&mut self) {
        fn sort<T: Ord>(list: &mut Vec<T>) {
            list.sort();
            list.dedup();
        }
        sort(&mut self.select.edge_types);
        if let Some(layers) = &mut self.select.source_layers {
            sort(layers);
        }
        match &mut self.predicate {
            Predicate::Graph(_) => {}
            Predicate::TargetLayers(TargetLayers::List(layers)) => sort(layers),
            Predicate::TargetLayers(TargetLayers::Matrix(rows)) => rows.values_mut().for_each(sort),
            Predicate::ReachableLayers(layers) => sort(layers),
        }
    }

    /// Whether the selector selects a system of `layer`.
    fn selects(&self, layer: Layer) -> bool {
        self.select.selects(layer)
    }
}

impl Selector {
    /// Whether the selector selects a system of `layer`.
    fn selects(&self, layer: Layer) -> bool {
        self.source_layers
            .as_ref()
            .is_none_or(|layers| layers.contains(&layer))
    }
}

/// Why a policy of `select` and `predicate` can never report, whatever the topology: the field
/// under `assert` that makes it so and the message (`docs/policy.md` § A policy that can never
/// report). The loader refuses such a policy. An empty `source_layers`, an empty `edge_types` and
/// a matrix without a row are refused as empty lists before this is asked.
pub(crate) fn never_reports(
    select: &Selector,
    predicate: &Predicate,
) -> Option<(&'static str, String)> {
    const EVERY: &str = "allows every layer to each selected layer, so the policy can never report";
    let full = |row: &[Layer]| Layer::ALL.iter().all(|layer| row.contains(layer));
    match predicate {
        Predicate::Graph(_) => None,
        Predicate::TargetLayers(TargetLayers::List(row)) => {
            full(row).then(|| ("target_layers", EVERY.to_string()))
        }
        Predicate::TargetLayers(TargetLayers::Matrix(rows)) => {
            let selected: Vec<Layer> = Layer::ALL
                .iter()
                .copied()
                .filter(|layer| select.selects(*layer))
                .collect();
            let judged: Vec<&Vec<Layer>> = selected.iter().filter_map(|l| rows.get(l)).collect();
            if judged.is_empty() {
                Some((
                    "target_layers",
                    format!(
                        "has no row for a selected layer ({}), so the policy can never report",
                        names(&selected, ", ")
                    ),
                ))
            } else if judged.iter().all(|row| full(row)) {
                Some(("target_layers", EVERY.to_string()))
            } else {
                None
            }
        }
        Predicate::ReachableLayers(row) => {
            full(row).then(|| ("reachable_layers", EVERY.to_string()))
        }
    }
}

/// One finding of a policy: `<code> $.policies[<policy>]: <message>`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    pub code: &'static str,
    pub policy: String,
    pub message: String,
    pub severity: Severity,
    pub mode: Mode,
    /// The labels of the projection's nodes the finding names: a cycle's members in byte order
    /// (TS003), the source and target of a refused edge (TS004), or the witness path from the
    /// nearest selected system through the edge that leaves the allowed layers (TS005), at most
    /// [`WITNESS_NODES`] of them. `topospec check` reads them; the line does not print them.
    pub nodes: Vec<String>,
    /// TS005: the number of nodes of the witness path left out after the first [`WITNESS_ENDS`]
    /// of `nodes`; 0 when the path is named whole, and for every other code.
    pub omitted: usize,
}

impl Finding {
    /// Whether the finding fails the run: an `error` finding of an `enforce` policy, or of any
    /// policy when the run is `strict`.
    pub fn enforced(&self, strict: bool) -> bool {
        self.severity == Severity::Error && (strict || self.mode == Mode::Enforce)
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} $.policies[{}]: {}",
            self.code, self.policy, self.message
        )
    }
}

/// The code of a cycle in a selected projection (§ 9.2).
pub const TS003: &str = "TS003";
/// The code of an edge the layer matrix refuses (§ 9.2, § 9.3).
pub const TS004: &str = "TS004";
/// The code of a foundation that reaches a system of a refused layer (§ 9.2).
pub const TS005: &str = "TS005";

fn names<T: fmt::Display>(items: &[T], separator: &str) -> String {
    items
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(separator)
}

fn allowed(layers: &[Layer]) -> String {
    if layers.is_empty() {
        "no layer".to_string()
    } else {
        names(layers, ", ")
    }
}

/// Every finding of the policies of `resolved`, sorted by code, policy and message, each found
/// through `predicates`.
pub fn evaluate(resolved: &Resolved, predicates: &dyn GraphPredicates) -> Vec<Finding> {
    let layers: BTreeMap<&str, Layer> = resolved
        .topology
        .systems
        .iter()
        .filter_map(|s| s.layer.map(|layer| (s.id.as_str(), layer)))
        .collect();
    let mut findings = Vec::new();
    for policy in &resolved.topology.policies {
        let graph = Projection::select_by_provider(resolved, &policy.select.edge_types);
        let types = names(graph.edge_types(), ", ");
        let mut found =
            |code: &'static str, message: String, nodes: Vec<String>, omitted: usize| {
                findings.push(Finding {
                    code,
                    policy: policy.id.clone(),
                    message,
                    severity: policy.severity,
                    mode: policy.mode,
                    nodes,
                    omitted,
                })
            };
        match &policy.predicate {
            Predicate::Graph(GraphProperty::Acyclic) => {
                for members in predicates.cycles(&graph) {
                    found(
                        TS003,
                        format!(
                            "a cycle in the projection of {types}: {}",
                            members.join(", ")
                        ),
                        members,
                        0,
                    );
                }
            }
            Predicate::TargetLayers(target) => {
                let rows: BTreeMap<Layer, Vec<Layer>> = match target {
                    TargetLayers::List(list) => Layer::ALL
                        .iter()
                        .map(|layer| (*layer, list.clone()))
                        .collect(),
                    TargetLayers::Matrix(rows) => rows.clone(),
                };
                let rows: BTreeMap<Layer, Vec<Layer>> = rows
                    .into_iter()
                    .filter(|(layer, _)| policy.selects(*layer))
                    .collect();
                let matrix: BTreeMap<String, BTreeSet<String>> = rows
                    .iter()
                    .map(|(layer, row)| {
                        let row = row.iter().map(|l| l.as_str().to_string()).collect();
                        (layer.as_str().to_string(), row)
                    })
                    .collect();
                let by_name: BTreeMap<String, String> = layers
                    .iter()
                    .map(|(id, layer)| (id.to_string(), layer.as_str().to_string()))
                    .collect();
                for (source, target) in predicates.layer_violations(&graph, &by_name, &matrix) {
                    let from = layers[source.as_str()];
                    let to = layers[target.as_str()];
                    found(
                        TS004,
                        format!(
                            "{source} ({from}) depends on {target} ({to}) in the projection of {types}; {from} may depend on {}",
                            allowed(&rows[&from])
                        ),
                        vec![source, target],
                        0,
                    );
                }
            }
            Predicate::ReachableLayers(reachable) => {
                let node_layers: Vec<Option<Layer>> = graph
                    .nodes()
                    .map(|node| layers.get(node).copied())
                    .collect();
                let refused =
                    |node: usize| node_layers[node].is_some_and(|l| !reachable.contains(&l));
                let starts: Vec<usize> = layers
                    .iter()
                    .filter(|(_, layer)| policy.selects(**layer))
                    .map(|(id, _)| graph.position(id).expect("a system is a node"))
                    .collect();
                // How many selected systems are each node or reach it.
                let mut reached_from = vec![0usize; node_layers.len()];
                for tree in predicates.reachable(&graph, &starts) {
                    reached_from[tree.start] += 1;
                    for &(node, _) in &tree.reached {
                        if node != tree.start {
                            reached_from[node] += 1;
                        }
                    }
                }
                let forest = predicates.nearest(&graph, &starts);
                for (source, target) in graph.edges() {
                    let s = graph.position(source).expect("an edge joins two nodes");
                    let t = graph.position(target).expect("an edge joins two nodes");
                    let leaves = reached_from[s] > 0
                        && refused(t)
                        && (!refused(s) || forest.parent[s] == Some(s));
                    if !leaves {
                        continue;
                    }
                    let mut path = forest.path(s).expect("a reached node has a path");
                    path.push(t);
                    let (nodes, omitted) = witness(&graph, &path);
                    let start = path[0];
                    let from = node_layers[start].expect("a selected system has a layer");
                    let to = node_layers[t].expect("a refused node has a layer");
                    let count = reached_from[s];
                    found(
                        TS005,
                        format!(
                            "{source} -> {target} ({to}) in the projection of {types} is reached from {count} selected system{}; the nearest, {} ({from}), reaches {target} through {}; {from} may reach {}",
                            if count == 1 { "" } else { "s" },
                            graph.label(start),
                            witness_text(&nodes, omitted),
                            allowed(reachable)
                        ),
                        nodes,
                        omitted,
                    );
                }
            }
        }
    }
    findings.sort();
    findings
}

/// The most nodes of a TS005 witness path a finding names: a longer path names its first and
/// last [`WITNESS_ENDS`] nodes and the number left out between them, so that the output of a
/// finding is bounded (design § 22 R15 (8)).
pub const WITNESS_NODES: usize = 2 * WITNESS_ENDS;

/// The nodes a long TS005 witness path names at each end ([`WITNESS_NODES`]).
pub const WITNESS_ENDS: usize = 4;

/// The labels of the witness path `path` that a finding names, and the number left out.
fn witness(graph: &Projection, path: &[usize]) -> (Vec<String>, usize) {
    let label = |&node: &usize| graph.label(node).to_string();
    if path.len() <= WITNESS_NODES {
        return (path.iter().map(label).collect(), 0);
    }
    let nodes = path[..WITNESS_ENDS]
        .iter()
        .chain(&path[path.len() - WITNESS_ENDS..])
        .map(label)
        .collect();
    (nodes, path.len() - WITNESS_NODES)
}

/// A witness path as a finding prints it: `a -> b`, with `(<n> more)` after the first
/// [`WITNESS_ENDS`] nodes when `omitted` nodes are left out.
pub fn witness_text(nodes: &[String], omitted: usize) -> String {
    if omitted == 0 {
        return nodes.join(" -> ");
    }
    let (head, tail) = nodes.split_at(WITNESS_ENDS.min(nodes.len()));
    format!(
        "{} -> ({omitted} more) -> {}",
        head.join(" -> "),
        tail.join(" -> ")
    )
}

/// What `topospec validate` checks on a topology that resolves, and what `topospec change
/// validate` checks on a post-state (design § 22 R18 (3), (7)): the built-in TS003 cycles of the
/// build projection (`docs/graph.md`), then the findings of the policies in the order [`evaluate`]
/// returns them (`docs/policy.md`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    pub cycles: Vec<BuildCycle>,
    pub findings: Vec<Finding>,
}

impl Checked {
    /// Whether the run fails: a TS003 cycle, or an enforced finding ([`Finding::enforced`]).
    pub fn failed(&self, strict: bool) -> bool {
        !self.cycles.is_empty() || self.findings.iter().any(|f| f.enforced(strict))
    }

    /// One line per TS003 cycle, then one per finding, each ending in a newline, in that order and
    /// not sorted again as text.
    pub fn lines(&self) -> String {
        self.cycles
            .iter()
            .map(ToString::to_string)
            .chain(self.findings.iter().map(ToString::to_string))
            .map(|line| format!("{line}\n"))
            .collect()
    }
}

/// The checks of [`Checked`] on `resolved`, each found through `predicates`.
pub fn check(resolved: &Resolved, predicates: &dyn GraphPredicates) -> Checked {
    Checked {
        cycles: build_cycles(resolved, predicates),
        findings: evaluate(resolved, predicates),
    }
}
