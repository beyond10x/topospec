//! Architecture change proposals: a change applied in memory at its base revision, and the diff
//! of the topology before and after it (design § 11.2, `docs/change.md`).
//!
//! A change names the digest of the topology it was written against; another digest is stale
//! (`TS-STALE-BASE`) and nothing is applied. Its operations apply in order, the post-state is
//! resolved again, and the diff names the bindings, systems and edges that changed. The
//! operations of this release are `relocate` (§ 11.2 Relocate) and `transition` (§ 11.1, design
//! § 22 R30). A relocation moves the bindings of a system from one locator to another and changes
//! nothing else, so the system IDs and the edges are the same before and after (§ 17). A
//! relationship that names the artifact at a relocated locator is a consumer reference
//! (`TS-CONSUMER-REFERENCE`, § 11.2 Relocate). A transition moves a system to another lifecycle
//! state; one its ecosystem's lifecycle does not list is `TS-LIFECYCLE-TRANSITION`
//! (`crate::lifecycle`). An operation that lacks the approval the ecosystem's rule for its kind
//! requires is TS013 (`crate::approval`, design § 22 R31).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;

use crate::graph::{GraphPredicates, Projection};
use crate::lifecycle;
use crate::model::{
    Approval, Binding, Code, Diagnostic, EdgeType, EndpointKind, System, Topology, canonical_order,
    write_escaped,
};
use crate::resolve::{Resolved, resolve};

/// The code of a change written against another revision than the topology's (§ 11.2).
pub const STALE_BASE: &str = "TS-STALE-BASE";

/// A proposed transition from one topology revision to another (§ 6.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub id: String,
    /// The digest of the topology the change was written against (`topospec validate --digest`).
    pub base_revision: String,
    pub actor: String,
    pub operations: Vec<Operation>,
    /// The approvals of the change, held in its change file (design § 22 R31): each of the
    /// change's ID, of its transitions or its other operations, at its base revision.
    pub approvals: Vec<Approval>,
}

/// One operation of a change (§ 11.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operation {
    Relocate(Relocation),
    Transition(Transition),
}

/// A lifecycle transition (§ 11.1, design § 22 R30): `system` moves from the state it is in to
/// `to`. A transition its ecosystem's lifecycle does not list is TS-LIFECYCLE-TRANSITION.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transition {
    /// The system's ID, or an alias of it.
    pub system: String,
    pub to: String,
}

/// § 11.2 Relocate: every binding of `system` at the locator `from` moves to `to`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relocation {
    /// The system's ID, or an alias of it.
    pub system: String,
    pub from: String,
    pub to: String,
}

/// Reads a change file's text, or the loader's diagnostics that refuse it, sorted.
pub fn load_str(text: &str) -> Result<Change, Vec<Diagnostic>> {
    crate::load::change_str(text)
}

/// Reads a change file from disk, or the loader's diagnostics that refuse it, sorted.
pub fn load_file(path: &Path) -> Result<Change, Vec<Diagnostic>> {
    crate::load::change_file(path)
}

/// Why a change is not applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// A finding with a code of the loader or the resolver, about the change or the post-state.
    Diagnostic(Diagnostic),
    /// The change's base revision is not the topology's digest.
    StaleBase { base: String, current: String },
}

impl Refusal {
    /// The code of the refusal.
    pub fn code(&self) -> &str {
        match self {
            Refusal::Diagnostic(d) => d.code.as_str(),
            Refusal::StaleBase { .. } => STALE_BASE,
        }
    }
}

impl fmt::Display for Refusal {
    /// One line, `<code> <path>: <message>`, escaped as a diagnostic is.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::Diagnostic(d) => d.fmt(f),
            Refusal::StaleBase { base, current } => {
                write!(
                    f,
                    "{STALE_BASE} $.change.base_revision: the change is based on `"
                )?;
                write_escaped(f, base)?;
                write!(
                    f,
                    "`, and the topology is at `{current}`; nothing was applied"
                )
            }
        }
    }
}

/// The code of a relationship that still names a locator the change relocates (§ 11.2 Relocate:
/// "verify redirects and consumer references"); an enforced violation, exit 1 (§ 12.2).
pub const CONSUMER_REFERENCE: &str = "TS-CONSUMER-REFERENCE";

/// An end of a relationship.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Side {
    Source,
    Target,
}

impl Side {
    /// The field of the relationship that holds the end.
    pub fn as_str(self) -> &'static str {
        match self {
            Side::Source => "source",
            Side::Target => "target",
        }
    }
}

/// A consumer reference: the `side` of `relationship` names the artifact at `locator`, a locator
/// the change relocates to `to`, so the reference names where the binding no longer is. It prints
/// as one line, `TS-CONSUMER-REFERENCE $.relationships[<id>].<side>: <message>`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ConsumerReference {
    pub relationship: String,
    pub side: Side,
    pub locator: String,
    pub to: String,
}

impl ConsumerReference {
    /// The code of the finding.
    pub fn code(&self) -> &'static str {
        CONSUMER_REFERENCE
    }
}

impl fmt::Display for ConsumerReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{CONSUMER_REFERENCE} $.relationships[")?;
        write_escaped(f, &self.relationship)?;
        write!(f, "].{}: relationship `", self.side.as_str())?;
        write_escaped(f, &self.relationship)?;
        f.write_str("` names the artifact `")?;
        write_escaped(f, &self.locator)?;
        f.write_str("`, which the change relocates to `")?;
        write_escaped(f, &self.to)?;
        f.write_str("`")
    }
}

/// A change applied: the post-state, its diff from the pre-state, the consumer references of the
/// locators it relocated, in order of relationship, side and locator, each transition the
/// ecosystem's lifecycle does not list (TS-LIFECYCLE-TRANSITION), in order of operation, and each
/// operation that lacks an approval the ecosystem's rule requires (TS013).
#[derive(Debug, Clone)]
pub struct Applied {
    pub resolved: Resolved,
    pub diff: Diff,
    pub references: Vec<ConsumerReference>,
    pub transitions: Vec<lifecycle::Finding>,
    /// Each operation that lacks an approval its rule requires (TS013, `crate::approval::change`),
    /// in order of operation.
    pub approvals: Vec<lifecycle::Finding>,
}

/// The bindings, systems and edges that differ between two topologies, each list sorted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Diff {
    pub bindings: Vec<BindingChange>,
    pub systems: Vec<SystemChange>,
    pub edges: Vec<EdgeChange>,
}

/// A binding added, removed or changed, by ID; `before` and `after` are absent where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BindingChange {
    pub id: String,
    pub before: Option<Binding>,
    pub after: Option<Binding>,
}

/// How a system differs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SystemDifference {
    Added,
    Removed,
    /// A field other than its bindings differs.
    Changed,
}

/// A system that differs, by ID.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SystemChange {
    pub id: String,
    pub difference: SystemDifference,
}

/// An edge one side holds and the other does not: a `(source, type, target)` of a relationship,
/// the endpoints named as `docs/graph.md` names a node.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct EdgeChange {
    pub added: bool,
    pub source: String,
    pub edge_type: EdgeType,
    pub target: String,
}

/// Text from the input, escaped as in a finding, so a diff entry is one line.
struct Escaped<'a>(&'a str);

impl fmt::Display for Escaped<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_escaped(f, self.0)
    }
}

impl fmt::Display for Diff {
    /// `bindings changed: <n>`, `systems changed: <n>` and `edges changed: <n>`, each followed by
    /// one indented line per entry (`docs/change.md`).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let lines: Vec<String> = self.bindings.iter().flat_map(binding_lines).collect();
        writeln!(f, "bindings changed: {}", self.bindings.len())?;
        for line in lines {
            writeln!(f, "  {line}")?;
        }
        writeln!(f, "systems changed: {}", self.systems.len())?;
        for system in &self.systems {
            let what = match system.difference {
                SystemDifference::Added => "added",
                SystemDifference::Removed => "removed",
                SystemDifference::Changed => "changed",
            };
            writeln!(f, "  {} {what}", Escaped(&system.id))?;
        }
        writeln!(f, "edges changed: {}", self.edges.len())?;
        for edge in &self.edges {
            writeln!(
                f,
                "  {} {} {} {}",
                if edge.added { "added" } else { "removed" },
                Escaped(&edge.source),
                edge.edge_type,
                Escaped(&edge.target)
            )?;
        }
        Ok(())
    }
}

/// The lines of one binding change: `added`, `removed`, or one line per field that differs.
fn binding_lines(change: &BindingChange) -> Vec<String> {
    let id = Escaped(&change.id).to_string();
    match (&change.before, &change.after) {
        (None, _) => vec![format!("{id} added")],
        (_, None) => vec![format!("{id} removed")],
        (Some(before), Some(after)) => {
            let mut lines = Vec::new();
            if before.kind != after.kind {
                lines.push(format!("{id} kind {} -> {}", before.kind, after.kind));
            }
            if before.locator != after.locator {
                lines.push(format!(
                    "{id} locator {} -> {}",
                    Escaped(&before.locator),
                    Escaped(&after.locator)
                ));
            }
            lines
        }
    }
}

/// Applies `change` to `resolved` in memory: refused as stale when its base revision is not the
/// digest of `resolved`, else each operation in order, then the post-state is resolved again.
/// The edge diff is found through `predicates` (design § 22 R7).
pub fn apply(
    resolved: &Resolved,
    change: &Change,
    predicates: &dyn GraphPredicates,
) -> Result<Applied, Vec<Refusal>> {
    let current = resolved.topology.digest();
    if change.base_revision != current {
        return Err(vec![Refusal::StaleBase {
            base: change.base_revision.clone(),
            current,
        }]);
    }
    let mut topology = resolved.topology.clone();
    let mut diagnostics = Vec::new();
    let mut transitions = Vec::new();
    for (index, operation) in change.operations.iter().enumerate() {
        let path = format!("$.change.operations[{index}]");
        let applied = match operation {
            Operation::Relocate(relocation) => relocate(&mut topology, resolved, relocation, &path),
            Operation::Transition(transition) => {
                move_state(&mut topology, resolved, transition, &path).map(|finding| {
                    transitions.extend(finding);
                })
            }
        };
        if let Err(diagnostic) = applied {
            diagnostics.push(diagnostic);
        }
    }
    let refused = |diagnostics: Vec<Diagnostic>| -> Vec<Refusal> {
        canonical_order(diagnostics)
            .into_iter()
            .map(Refusal::Diagnostic)
            .collect()
    };
    if !diagnostics.is_empty() {
        return Err(refused(diagnostics));
    }
    let mut after = resolve(&topology).map_err(refused)?;
    after.system_files = resolved.system_files.clone();
    let diff = diff(resolved, &after, predicates);
    let references = consumer_references(&after.topology, change);
    let approvals = crate::approval::change(resolved, change);
    Ok(Applied {
        resolved: after,
        diff,
        references,
        transitions,
        approvals,
    })
}

/// Moves the system `transition` names to the state `to`: the finding when its ecosystem's
/// lifecycle lists no transition from the state it was in, none when it does.
fn move_state(
    topology: &mut Topology,
    resolved: &Resolved,
    transition: &Transition,
    path: &str,
) -> Result<Option<lifecycle::Finding>, Diagnostic> {
    let id = resolved
        .aliases
        .get(&transition.system)
        .unwrap_or(&transition.system);
    let Some(system) = topology.systems.iter_mut().find(|s| &s.id == id) else {
        return Err(Diagnostic::new(
            Code::Unresolved,
            format!("{path}.system"),
            format!("system `{}` is not declared", transition.system),
        ));
    };
    let from = std::mem::replace(&mut system.lifecycle, transition.to.clone());
    Ok(lifecycle::undeclared_transition(
        &topology.ecosystem,
        path,
        id,
        &from,
        &transition.to,
    ))
}

/// Every end of a relationship of `topology` that names the artifact at a locator an operation
/// of `change` relocates, once, in order of relationship, side and locator.
fn consumer_references(topology: &Topology, change: &Change) -> Vec<ConsumerReference> {
    let mut references = BTreeSet::new();
    for operation in &change.operations {
        let Operation::Relocate(relocation) = operation else {
            continue;
        };
        for r in &topology.relationships {
            for (end, side) in [(&r.source, Side::Source), (&r.target, Side::Target)] {
                if end.kind == EndpointKind::Artifact && end.id == relocation.from {
                    references.insert(ConsumerReference {
                        relationship: r.id.clone(),
                        side,
                        locator: relocation.from.clone(),
                        to: relocation.to.clone(),
                    });
                }
            }
        }
    }
    references.into_iter().collect()
}

/// Moves every binding of the system `relocation` names at its `from` locator to `to`.
fn relocate(
    topology: &mut Topology,
    resolved: &Resolved,
    relocation: &Relocation,
    path: &str,
) -> Result<(), Diagnostic> {
    let id = resolved
        .aliases
        .get(&relocation.system)
        .unwrap_or(&relocation.system);
    let Some(system) = topology.systems.iter_mut().find(|s| &s.id == id) else {
        return Err(Diagnostic::new(
            Code::Unresolved,
            format!("{path}.system"),
            format!("system `{}` is not declared", relocation.system),
        ));
    };
    let mut moved = 0;
    for binding in system
        .bindings
        .iter_mut()
        .filter(|b| b.locator == relocation.from)
    {
        binding.locator = relocation.to.clone();
        moved += 1;
    }
    if moved == 0 {
        return Err(Diagnostic::new(
            Code::Unresolved,
            format!("{path}.from"),
            format!("no binding of system `{id}` is at `{}`", relocation.from),
        ));
    }
    Ok(())
}

/// The diff of `before` and `after`: bindings by ID, systems by ID and every field but their
/// bindings, and edges per edge type through [`GraphPredicates::diff`].
pub fn diff(before: &Resolved, after: &Resolved, predicates: &dyn GraphPredicates) -> Diff {
    let bindings_of = |topology: &Topology| -> BTreeMap<String, Binding> {
        topology
            .systems
            .iter()
            .flat_map(|s| s.bindings.iter())
            .map(|b| (b.id.clone(), b.clone()))
            .collect()
    };
    let (old, new) = (bindings_of(&before.topology), bindings_of(&after.topology));
    let ids: BTreeSet<&String> = old.keys().chain(new.keys()).collect();
    let bindings = ids
        .into_iter()
        .filter(|id| old.get(*id) != new.get(*id))
        .map(|id| BindingChange {
            id: id.clone(),
            before: old.get(id).cloned(),
            after: new.get(id).cloned(),
        })
        .collect();

    let systems_of = |topology: &Topology| -> BTreeMap<String, System> {
        topology
            .systems
            .iter()
            .map(|s| {
                let mut s = s.clone();
                s.bindings.clear();
                (s.id.clone(), s)
            })
            .collect()
    };
    let (old, new) = (systems_of(&before.topology), systems_of(&after.topology));
    let ids: BTreeSet<&String> = old.keys().chain(new.keys()).collect();
    let systems = ids
        .into_iter()
        .filter_map(|id| {
            let difference = match (old.get(id), new.get(id)) {
                (None, _) => SystemDifference::Added,
                (_, None) => SystemDifference::Removed,
                (Some(a), Some(b)) if a != b => SystemDifference::Changed,
                _ => return None,
            };
            Some(SystemChange {
                id: id.clone(),
                difference,
            })
        })
        .collect();

    let mut edges = Vec::new();
    for &edge_type in EdgeType::ALL {
        let graph = predicates.diff(
            &Projection::select(before, &[edge_type]),
            &Projection::select(after, &[edge_type]),
        );
        for (added, list) in [(true, graph.added), (false, graph.removed)] {
            for (source, target) in list {
                edges.push(EdgeChange {
                    added,
                    source,
                    edge_type,
                    target,
                });
            }
        }
    }
    edges.sort();
    Diff {
        bindings,
        systems,
        edges,
    }
}
