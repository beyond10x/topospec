//! Typed projections, reachability, cycles, path explanations and diffs.
//!
//! A [`Projection`] selects the relationships of some edge types from a resolved topology (design
//! § 7). Graph predicates over a projection sit behind the trait [`GraphPredicates`] (design § 22
//! R7): a shared graph-predicate library is requested from MetaSpec, and when it lands it
//! implements the trait and [`LocalPredicates`] is removed. Callers use the trait only. The
//! rendering and the checks of this module are documented in `docs/graph.md`.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;

use crate::model::{EdgeType, EndpointKind, EndpointRef, Relationship};
use crate::resolve::Resolved;

/// A named projection of `topospec graph --view` (design § 12.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum View {
    /// The declared build graph: `build_depends_on` edges (design § 7, § 9.2 TS003).
    Build,
}

impl View {
    /// Every view, in declaration order.
    pub const ALL: &[View] = &[View::Build];

    /// The name of the view on the command line.
    pub fn as_str(self) -> &'static str {
        match self {
            View::Build => "build",
        }
    }

    /// The view named `wire`, if any.
    pub fn from_wire(wire: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|v| v.as_str() == wire)
    }

    /// The edge types the view selects.
    pub fn edge_types(self) -> &'static [EdgeType] {
        match self {
            View::Build => &[EdgeType::BuildDependsOn],
        }
    }
}

/// The directed graph of the relationships of some edge types. A node is an endpoint kind and an
/// ID: every declared system, and every endpoint of a selected relationship. A system endpoint
/// named by an alias is the system the alias resolves to. Two endpoints of different kinds are two
/// nodes even when they share an ID (only the IDs a topology declares share one namespace,
/// TS001). A node is named by its label: a system by its ID, any other node by `<kind> <id>`,
/// which no ID can spell, since an ID holds no space. Its edges run from source to target; two
/// relationships between the same two nodes are one edge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Projection {
    edge_types: Vec<EdgeType>,
    /// The node labels in byte order, each once; a node's index is its position.
    nodes: Vec<String>,
    edges: BTreeSet<(String, String)>,
}

impl Projection {
    /// The projection of `resolved` onto the relationships whose type is one of `edge_types`. A
    /// capability or contract endpoint is its own node.
    pub fn select(resolved: &Resolved, edge_types: &[EdgeType]) -> Self {
        Self::project(resolved, edge_types, false)
    }

    /// The projection of `resolved` onto the relationships whose type is one of `edge_types`, a
    /// capability or contract endpoint standing for the system that provides it, as in the build
    /// view; one whose provider does not resolve is its own node. Policies judge this projection
    /// (`docs/policy.md`).
    pub fn select_by_provider(resolved: &Resolved, edge_types: &[EdgeType]) -> Self {
        Self::project(resolved, edge_types, true)
    }

    /// The projection of `resolved` that `view` names. In the build view a capability or contract
    /// endpoint stands for the system that provides it (design § 22 R7 (2)); one whose provider
    /// does not resolve is its own node.
    pub fn view(resolved: &Resolved, view: View) -> Self {
        let by_provider = match view {
            View::Build => true,
        };
        Self::project(resolved, view.edge_types(), by_provider)
    }

    /// Each relationship of `resolved` whose type is one of `edge_types`, in the topology's order,
    /// as `(relationship, source, target)` with its ends named by their node labels in
    /// [`Projection::select_by_provider`]: the edge of that projection the relationship makes.
    pub fn relationship_edges_by_provider<'a>(
        resolved: &'a Resolved,
        edge_types: &[EdgeType],
    ) -> Vec<(&'a Relationship, String, String)> {
        Self::relationship_edges(resolved, edge_types, true)
    }

    fn relationship_edges<'a>(
        resolved: &'a Resolved,
        edge_types: &[EdgeType],
        by_provider: bool,
    ) -> Vec<(&'a Relationship, String, String)> {
        let mut providers: BTreeMap<(EndpointKind, &str), &str> = BTreeMap::new();
        if by_provider {
            for system in &resolved.topology.systems {
                for c in &system.capabilities {
                    providers.insert((EndpointKind::Capability, &c.id), &system.id);
                }
                for c in &system.contracts {
                    providers.insert((EndpointKind::Contract, &c.id), &system.id);
                }
            }
        }
        let node = |end: &EndpointRef| -> String {
            match end.kind {
                EndpointKind::System => {
                    resolved.aliases.get(&end.id).unwrap_or(&end.id).to_string()
                }
                kind => match providers.get(&(kind, end.id.as_str())) {
                    Some(system) => system.to_string(),
                    None => format!("{kind} {}", end.id),
                },
            }
        };
        resolved
            .topology
            .relationships
            .iter()
            .filter(|r| edge_types.contains(&r.edge_type))
            .map(|r| (r, node(&r.source), node(&r.target)))
            .collect()
    }

    fn project(resolved: &Resolved, edge_types: &[EdgeType], by_provider: bool) -> Self {
        let mut edge_types = edge_types.to_vec();
        edge_types.sort();
        edge_types.dedup();
        let mut nodes: BTreeSet<String> = resolved
            .topology
            .systems
            .iter()
            .map(|s| s.id.clone())
            .collect();
        let mut edges = BTreeSet::new();
        for (_, source, target) in Self::relationship_edges(resolved, &edge_types, by_provider) {
            nodes.insert(source.clone());
            nodes.insert(target.clone());
            edges.insert((source, target));
        }
        Self {
            edge_types,
            nodes: nodes.into_iter().collect(),
            edges,
        }
    }

    /// The edge types the projection selects, sorted.
    pub fn edge_types(&self) -> &[EdgeType] {
        &self.edge_types
    }

    /// The node labels, in byte order.
    pub fn nodes(&self) -> impl Iterator<Item = &str> {
        self.nodes.iter().map(String::as_str)
    }

    /// The position of the node `label`: its index in the order of [`Projection::nodes`].
    pub fn position(&self, label: &str) -> Option<usize> {
        self.nodes.binary_search_by(|n| n.as_str().cmp(label)).ok()
    }

    /// The label of the node at `position`. A position that is no node's panics.
    pub fn label(&self, position: usize) -> &str {
        &self.nodes[position]
    }

    /// The edges as `(source, target)` labels, in byte order of source, then target.
    pub fn edges(&self) -> impl Iterator<Item = (&str, &str)> {
        self.edges.iter().map(|(s, t)| (s.as_str(), t.as_str()))
    }

    /// The projection as a mermaid flowchart: one node `n<i>` per node in label order, labelled
    /// with its label, then one `-->` line per edge in the order of [`Projection::edges`].
    pub fn mermaid(&self) -> String {
        let index: Vec<&str> = self.nodes().collect();
        let at = |id: &str| index.binary_search(&id).expect("an edge joins two nodes");
        let mut out = String::from("flowchart LR\n");
        for (i, id) in index.iter().enumerate() {
            out.push_str(&format!("    n{i}[\"{id}\"]\n"));
        }
        for (source, target) in self.edges() {
            out.push_str(&format!("    n{} --> n{}\n", at(source), at(target)));
        }
        out
    }
}

/// The graph predicates of design § 9.2 and § 12.1 over a [`Projection`] (design § 22 R7).
///
/// The trait holds what the checks built so far use: cycles (TS003), the layer matrix (TS004),
/// reachability from many starts, each a tree, and the forest of the nearest start, which gives
/// a witness path (TS005), and the graph diff (`topospec change validate`). Reverse reachability
/// and the containment tree join it with the first check that needs each, and with nothing else.
pub trait GraphPredicates {
    /// Every cycle of `graph`: each strongly connected component of two or more nodes, and each
    /// node with an edge to itself (a cycle of one). Each cycle is its member labels in byte order,
    /// and the cycles come in byte order of their member lists; each cycle comes once.
    fn cycles(&self, graph: &Projection) -> Vec<Vec<String>>;

    /// For each node position of `starts`, in the order given, the nodes reachable from it by a
    /// path of one or more edges of `graph`, as a [`Reach`]: a breadth-first tree, the targets of
    /// each node taken in byte order, so that each parent lies on a shortest path. A start reaches
    /// itself only through a cycle. The adjacency of `graph` is built once for all starts. Each
    /// start is a position of [`Projection::position`]; another one panics.
    fn reachable(&self, graph: &Projection, starts: &[usize]) -> Vec<Reach>;

    /// The breadth-first forest of all `starts` at once, as a [`Forest`]: each node any start
    /// reaches, with its parent on a shortest path from the start nearest to it. The starts are
    /// taken in the order given and the targets of each node in byte order, so a node at the same
    /// distance from two starts belongs to the one whose frontier reaches it first. The work is
    /// one search over the edges of `graph`, however many starts there are. Each start is a
    /// position of [`Projection::position`]; another one panics.
    fn nearest(&self, graph: &Projection, starts: &[usize]) -> Forest;

    /// Every edge of `graph` that the layer matrix `matrix` refuses, as `(source, target)` in the
    /// order of [`Projection::edges`]: both ends have a layer in `layers`, the source's layer has
    /// a row in `matrix`, and the row does not hold the target's layer. A node without a layer,
    /// and a source whose layer has no row, are not judged.
    fn layer_violations(
        &self,
        graph: &Projection,
        layers: &BTreeMap<String, String>,
        matrix: &BTreeMap<String, BTreeSet<String>>,
    ) -> Vec<(String, String)>;

    /// The edges `after` holds and `before` does not (`added`), and those `before` holds and
    /// `after` does not (`removed`), each as `(source, target)` in the order of
    /// [`Projection::edges`].
    fn diff(&self, before: &Projection, after: &Projection) -> GraphDiff;
}

/// The edges one projection holds and another does not ([`GraphPredicates::diff`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GraphDiff {
    pub added: Vec<(String, String)>,
    pub removed: Vec<(String, String)>,
}

/// The breadth-first tree of the nodes one start reaches in a [`Projection`]
/// ([`GraphPredicates::reachable`]), every node named by its position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reach {
    /// The position of the start node.
    pub start: usize,
    /// Each node reached by one or more edges, in position order, with its parent: the node
    /// before it on a shortest path from the start.
    pub reached: Vec<(usize, usize)>,
}

impl Reach {
    /// The parent of the node at `position`, if it is reached.
    fn parent(&self, position: usize) -> Option<usize> {
        self.reached
            .binary_search_by_key(&position, |&(node, _)| node)
            .ok()
            .map(|i| self.reached[i].1)
    }

    /// The witness path from the start to the reached node at `to`, as labels of `graph`, both
    /// ends included: a shortest one. `None` when `to` is not reached.
    pub fn path(&self, graph: &Projection, to: usize) -> Option<Vec<String>> {
        let mut at = self.parent(to)?;
        let mut path = vec![graph.label(to).to_string()];
        loop {
            path.push(graph.label(at).to_string());
            if at == self.start {
                break;
            }
            at = self
                .parent(at)
                .expect("a node on a witness path is reached");
        }
        path.reverse();
        Some(path)
    }
}

/// The breadth-first forest of many starts in a [`Projection`] ([`GraphPredicates::nearest`]),
/// every node named by its position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Forest {
    /// For each node position: the node itself for a start, the node before it on a shortest
    /// path from the nearest start for a node a start reaches, and `None` for any other node.
    pub parent: Vec<Option<usize>>,
}

impl Forest {
    /// The positions of a shortest path from the start nearest to `to` to `to`, both ends
    /// included: `[to]` when `to` is a start, `None` when no start reaches it.
    pub fn path(&self, to: usize) -> Option<Vec<usize>> {
        let mut at = to;
        let mut path = vec![at];
        loop {
            let parent = self.parent.get(at).copied().flatten()?;
            if parent == at {
                break;
            }
            path.push(parent);
            at = parent;
        }
        path.reverse();
        Some(path)
    }
}

/// The node labels of `graph` in byte order and, for each, the positions of its edges' targets
/// in byte order.
fn adjacency(graph: &Projection) -> (Vec<&str>, Vec<Vec<usize>>) {
    let ids: Vec<&str> = graph.nodes().collect();
    let mut adjacency: Vec<Vec<usize>> = vec![Vec::new(); ids.len()];
    for (source, target) in graph.edges() {
        let s = ids.binary_search(&source).expect("an edge joins two nodes");
        let t = ids.binary_search(&target).expect("an edge joins two nodes");
        adjacency[s].push(t);
    }
    (ids, adjacency)
}

/// TopoSpec's own implementation of [`GraphPredicates`], until the shared library lands.
#[derive(Debug, Clone, Copy, Default)]
pub struct LocalPredicates;

impl GraphPredicates for LocalPredicates {
    fn cycles(&self, graph: &Projection) -> Vec<Vec<String>> {
        let (ids, adjacency) = adjacency(graph);
        let mut cycles: Vec<Vec<String>> = strongly_connected(&adjacency)
            .into_iter()
            .filter(|c| c.len() > 1 || adjacency[c[0]].contains(&c[0]))
            .map(|c| {
                let mut members: Vec<String> = c.iter().map(|&i| ids[i].to_string()).collect();
                members.sort();
                members
            })
            .collect();
        cycles.sort();
        cycles
    }

    fn reachable(&self, graph: &Projection, starts: &[usize]) -> Vec<Reach> {
        if starts.is_empty() {
            return Vec::new();
        }
        let (_, adjacency) = adjacency(graph);
        let mut parent: Vec<Option<usize>> = vec![None; adjacency.len()];
        let mut queue = VecDeque::new();
        starts
            .iter()
            .map(|&start| {
                let mut reached = Vec::new();
                queue.push_back(start);
                while let Some(v) = queue.pop_front() {
                    for &w in &adjacency[v] {
                        if parent[w].is_none() {
                            parent[w] = Some(v);
                            reached.push(w);
                            if w != start {
                                queue.push_back(w);
                            }
                        }
                    }
                }
                reached.sort_unstable();
                let reached = reached
                    .into_iter()
                    .map(|w| (w, parent[w].take().expect("a node reached has a parent")))
                    .collect();
                Reach { start, reached }
            })
            .collect()
    }

    fn nearest(&self, graph: &Projection, starts: &[usize]) -> Forest {
        let (_, adjacency) = adjacency(graph);
        let mut parent: Vec<Option<usize>> = vec![None; adjacency.len()];
        let mut queue = VecDeque::new();
        for &start in starts {
            if parent[start].is_none() {
                parent[start] = Some(start);
                queue.push_back(start);
            }
        }
        while let Some(v) = queue.pop_front() {
            for &w in &adjacency[v] {
                if parent[w].is_none() {
                    parent[w] = Some(v);
                    queue.push_back(w);
                }
            }
        }
        Forest { parent }
    }

    fn layer_violations(
        &self,
        graph: &Projection,
        layers: &BTreeMap<String, String>,
        matrix: &BTreeMap<String, BTreeSet<String>>,
    ) -> Vec<(String, String)> {
        graph
            .edges()
            .filter(|(source, target)| {
                let (Some(from), Some(to)) = (layers.get(*source), layers.get(*target)) else {
                    return false;
                };
                matrix.get(from).is_some_and(|row| !row.contains(to))
            })
            .map(|(source, target)| (source.to_string(), target.to_string()))
            .collect()
    }

    fn diff(&self, before: &Projection, after: &Projection) -> GraphDiff {
        GraphDiff {
            added: after.edges.difference(&before.edges).cloned().collect(),
            removed: before.edges.difference(&after.edges).cloned().collect(),
        }
    }
}

/// The strongly connected components of the graph `adjacency` (Tarjan's algorithm, with an
/// explicit stack so that a long path does not exhaust the thread's stack).
fn strongly_connected(adjacency: &[Vec<usize>]) -> Vec<Vec<usize>> {
    const UNSEEN: usize = usize::MAX;
    let n = adjacency.len();
    let mut index = vec![UNSEEN; n];
    let mut low = vec![0; n];
    let mut on_stack = vec![false; n];
    let mut stack: Vec<usize> = Vec::new();
    let mut next = 0;
    let mut components = Vec::new();
    for root in 0..n {
        if index[root] != UNSEEN {
            continue;
        }
        index[root] = next;
        low[root] = next;
        next += 1;
        stack.push(root);
        on_stack[root] = true;
        let mut calls: Vec<(usize, usize)> = vec![(root, 0)];
        while let Some(frame) = calls.last_mut() {
            let v = frame.0;
            if let Some(&w) = adjacency[v].get(frame.1) {
                frame.1 += 1;
                if index[w] == UNSEEN {
                    index[w] = next;
                    low[w] = next;
                    next += 1;
                    stack.push(w);
                    on_stack[w] = true;
                    calls.push((w, 0));
                } else if on_stack[w] {
                    low[v] = low[v].min(index[w]);
                }
                continue;
            }
            calls.pop();
            if let Some(&(parent, _)) = calls.last() {
                low[parent] = low[parent].min(low[v]);
            }
            if low[v] == index[v] {
                let mut component = Vec::new();
                loop {
                    let w = stack.pop().expect("v is on the stack");
                    on_stack[w] = false;
                    component.push(w);
                    if w == v {
                        break;
                    }
                }
                components.push(component);
            }
        }
    }
    components
}

/// One TS003 finding (design § 9.2): a cycle of the build projection, as its sorted member labels
/// (a system's ID, `<kind> <id>` for any other node). It prints as one line,
/// `TS003 $.relationships: a cycle in the build projection: <a>, <b>`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct BuildCycle {
    pub members: Vec<String>,
}

impl BuildCycle {
    /// The code of the finding.
    pub const CODE: &str = "TS003";
}

impl fmt::Display for BuildCycle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} $.relationships: a cycle in the build projection: {}",
            Self::CODE,
            self.members.join(", ")
        )
    }
}

/// TS003: every cycle of the build projection of `resolved`, each once, sorted, found through
/// `predicates`. A self-loop is a cycle of one.
pub fn build_cycles(resolved: &Resolved, predicates: &dyn GraphPredicates) -> Vec<BuildCycle> {
    predicates
        .cycles(&Projection::view(resolved, View::Build))
        .into_iter()
        .map(|members| BuildCycle { members })
        .collect()
}
