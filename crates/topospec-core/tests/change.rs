//! Tests of `topospec_core::change`: a change file is read, applied in memory at its base
//! revision, and the bindings, systems and edges it changed are its diff (design § 11.2, § 17).

use std::collections::BTreeSet;
use std::path::PathBuf;

use proptest::prelude::*;
use topospec_core::change::{
    self, CONSUMER_REFERENCE, Change, Operation, Refusal, Relocation, Side, SystemDifference, apply,
};
use topospec_core::graph::{GraphDiff, GraphPredicates, LocalPredicates, Projection};
use topospec_core::load::load_and_resolve_file;
use topospec_core::model::{
    Alias, Binding, BindingKind, Capability, Contract, ContractKind, Ecosystem, EdgeType,
    EndpointKind, EndpointRef, Layer, Lifecycle, Relationship, SCHEMA, Stability, System,
    SystemKind, Topology,
};
use topospec_core::policy::{
    GraphProperty, Mode, Policy, Predicate, Selector, Severity, TargetLayers,
};
use topospec_core::resolve::{Resolved, resolve};

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

fn b10x() -> Resolved {
    load_and_resolve_file(&fixtures().join("b10x/ecosystem.yaml")).expect("the b10x fixture")
}

fn relocation(base: &str, system: &str, from: &str, to: &str) -> Change {
    Change {
        id: "demo:relocate".to_string(),
        base_revision: base.to_string(),
        actor: "demo:maintainers".to_string(),
        operations: vec![Operation::Relocate(Relocation {
            system: system.to_string(),
            from: from.to_string(),
            to: to.to_string(),
        })],
        approvals: Vec::new(),
    }
}

fn codes(refusals: &[Refusal]) -> Vec<String> {
    refusals.iter().map(|r| r.code().to_string()).collect()
}

/// The change file of the acceptance reads, and relocating Weft's repository moves one binding,
/// changes no system and no edge, and gives a post-state of another digest.
#[test]
fn the_weft_relocation_moves_one_binding_and_nothing_else() {
    let resolved = b10x();
    let change = change::load_file(&fixtures().join("change/pass-relocate-weft.yaml"))
        .expect("the pass fixture reads");
    assert_eq!(
        change.base_revision,
        resolved.topology.digest(),
        "fixtures/change/ pins the digest of fixtures/b10x/: a change to the b10x fixture updates the base_revision of its pass and TS002 files"
    );
    let applied = apply(&resolved, &change, &LocalPredicates).expect("the relocation applies");
    let diff = &applied.diff;
    assert_eq!(diff.bindings.len(), 1, "{diff}");
    assert_eq!(diff.bindings[0].id, "b10x:weft/repository");
    assert_eq!(diff.systems.len(), 0, "{diff}");
    assert_eq!(diff.edges.len(), 0, "{diff}");
    assert_ne!(
        applied.resolved.topology.digest(),
        resolved.topology.digest()
    );
    let weft = applied
        .resolved
        .topology
        .systems
        .iter()
        .find(|s| s.id == "b10x:weft")
        .expect("Weft is still declared");
    assert_eq!(
        weft.bindings[0].locator,
        "https://github.com/weft-systems/weft"
    );
    assert_eq!(
        diff.to_string(),
        "bindings changed: 1\n  b10x:weft/repository locator https://github.com/beyond10x/weft -> https://github.com/weft-systems/weft\nsystems changed: 0\nedges changed: 0\n"
    );
}

/// § 11.2: a change applies at an explicit base revision; another one is stale and nothing is
/// applied.
#[test]
fn a_change_at_another_base_revision_is_stale() {
    let resolved = b10x();
    let change = relocation(
        "sha256:0000000000000000000000000000000000000000000000000000000000000000",
        "b10x:weft",
        "https://github.com/beyond10x/weft",
        "https://github.com/weft-systems/weft",
    );
    let refusals = apply(&resolved, &change, &LocalPredicates).expect_err("a stale base");
    assert_eq!(codes(&refusals), ["TS-STALE-BASE"]);
    assert!(
        refusals[0]
            .to_string()
            .starts_with("TS-STALE-BASE $.change.base_revision: "),
        "{}",
        refusals[0]
    );
}

#[test]
fn a_relocation_of_an_undeclared_system_is_ts002() {
    let resolved = b10x();
    let base = resolved.topology.digest();
    let change = relocation(&base, "b10x:loom", "https://a.example", "https://b.example");
    let refusals = apply(&resolved, &change, &LocalPredicates).expect_err("an unknown system");
    assert_eq!(codes(&refusals), ["TS002"]);
    assert!(
        refusals[0]
            .to_string()
            .starts_with("TS002 $.change.operations[0].system: "),
        "{}",
        refusals[0]
    );
}

#[test]
fn a_relocation_from_a_locator_no_binding_of_the_system_holds_is_ts002() {
    let resolved = b10x();
    let base = resolved.topology.digest();
    let change = relocation(
        &base,
        "b10x:weft",
        "https://github.com/beyond10x/substrate",
        "https://github.com/weft-systems/weft",
    );
    let refusals = apply(&resolved, &change, &LocalPredicates).expect_err("no such binding");
    assert_eq!(codes(&refusals), ["TS002"]);
    assert!(
        refusals[0]
            .to_string()
            .starts_with("TS002 $.change.operations[0].from: "),
        "{}",
        refusals[0]
    );
}

/// § 6.2: a short name resolves locally, so a relocation may name a system by its alias.
#[test]
fn a_relocation_may_name_its_system_by_an_alias() {
    let mut topology = topology_of(2, &[(0, vec![1])], &[]);
    topology.aliases.push(topospec_core::model::Alias {
        name: "s0".to_string(),
        target: "demo:s0".to_string(),
    });
    let resolved = resolve(&topology).expect("the topology resolves");
    let change = relocation(
        &resolved.topology.digest(),
        "s0",
        "https://example.org/s0/0",
        "https://example.org/moved",
    );
    let applied = apply(&resolved, &change, &LocalPredicates).expect("the alias resolves");
    assert_eq!(applied.diff.bindings.len(), 1, "{}", applied.diff);
}

/// A change file is read with the loader's rules: a key given twice, an unknown field and an
/// operation other than `relocate` are refused.
#[test]
fn a_change_file_is_read_with_the_loaders_rules() {
    let base = "schema: topospec/0.1\nchange:\n  id: demo:c\n  base_revision: sha256:00\n  actor: demo:maintainers\n";
    let ok = format!(
        "{base}  operations:\n    - op: relocate\n      system: demo:a\n      from: https://a.example\n      to: https://b.example\n"
    );
    let change = change::load_str(&ok).expect("a change reads");
    assert_eq!(change.operations.len(), 1);

    let refused = |text: &str| -> Vec<String> {
        change::load_str(text)
            .expect_err("refused")
            .iter()
            .map(ToString::to_string)
            .collect()
    };
    let twice = format!("{ok}  id: demo:d\n");
    assert!(refused(&twice)[0].starts_with("TS-DUPLICATE-KEY $.change: "));
    let unknown = format!("{ok}      colour: red\n");
    assert_eq!(
        refused(&unknown),
        ["TS-SCHEMA $.change.operations[0].colour: unknown field"]
    );
    let graduate = format!("{base}  operations:\n    - op: graduate\n      system: demo:a\n");
    assert!(
        refused(&graduate)[0].starts_with("TS-SCHEMA $.change.operations[0].op: "),
        "{:?}",
        refused(&graduate)
    );
    let same = format!(
        "{base}  operations:\n    - op: relocate\n      system: demo:a\n      from: https://a.example\n      to: https://a.example\n"
    );
    assert!(
        refused(&same)[0].starts_with("TS-SCHEMA $.change.operations[0].to: "),
        "{:?}",
        refused(&same)
    );
    let chars = ok.replace("system: demo:a", "system: \"demo a\"");
    assert!(
        refused(&chars)[0].starts_with("TS-ID-CHARS $.change.operations[0].system: "),
        "{:?}",
        refused(&chars)
    );
}

/// A topology of `n` systems `demo:s<i>`, each with `bindings[i]` repository bindings (one when
/// the list is shorter), and one edge of each listed type from each source to each target.
fn topology_of(n: usize, edges: &[(usize, Vec<usize>)], kinds: &[usize]) -> Topology {
    let systems = (0..n)
        .map(|i| System {
            id: format!("demo:s{i}"),
            name: None,
            kind: SystemKind::Library,
            domain: "systems".to_string(),
            layer: None,
            lifecycle: Lifecycle::Experimental.as_str().to_string(),
            assessments: Vec::new(),
            owner: "demo:maintainers".to_string(),
            purpose: format!("System {i}"),
            bindings: (0..=i % 3)
                .map(|b| Binding {
                    id: format!("demo:s{i}/b{b}"),
                    kind: BindingKind::Repository,
                    locator: format!("https://example.org/s{i}/{b}"),
                })
                .collect(),
            capabilities: Vec::new(),
            contracts: Vec::new(),
        })
        .collect();
    let mut relationships = Vec::new();
    for (source, targets) in edges {
        for (k, target) in targets.iter().enumerate() {
            let edge_type = EdgeType::ALL[kinds.get(k).copied().unwrap_or(k) % EdgeType::ALL.len()];
            relationships.push(Relationship {
                id: format!("demo:r{source}-{target}-{k}"),
                edge_type,
                source: EndpointRef {
                    kind: EndpointKind::System,
                    id: format!("demo:s{}", source % n),
                },
                target: EndpointRef {
                    kind: EndpointKind::System,
                    id: format!("demo:s{}", target % n),
                },
                status: None,
                justification: None,
            });
        }
    }
    relationships.sort_by(|a, b| a.id.cmp(&b.id));
    relationships.dedup_by(|a, b| a.id == b.id);
    Topology {
        schema: SCHEMA.to_string(),
        ecosystem: Ecosystem {
            id: "demo".to_string(),
            name: None,
            purpose: None,
            system_lifecycle: None,
            assessments: Vec::new(),
            approval_rules: Vec::new(),
        },
        systems,
        aliases: Vec::new(),
        relationships,
        policies: Vec::new(),
        exceptions: Vec::new(),
        approvals: Vec::new(),
    }
}

fn system_ids(topology: &Topology) -> BTreeSet<String> {
    topology.systems.iter().map(|s| s.id.clone()).collect()
}

/// The edges of `resolved` per edge type, read through the projection (design § 22 R7): each
/// endpoint named by the node it resolves to, so an alias and the system it names are one node.
fn projected_edges(resolved: &Resolved) -> BTreeSet<(EdgeType, String, String)> {
    let mut edges = BTreeSet::new();
    for &edge_type in EdgeType::ALL {
        for (source, target) in Projection::select(resolved, &[edge_type]).edges() {
            edges.insert((edge_type, source.to_string(), target.to_string()));
        }
    }
    edges
}

/// One generated system: its bindings, each a package binding (`true`) or a repository binding at
/// one of the [`LOCATORS`] locators every system shares; whether it provides a capability and a
/// contract; whether it has an alias; and its layer.
type SystemGen = (Vec<(bool, usize)>, bool, bool, bool, Option<usize>);

/// One generated relationship: the source system and the form of its endpoint, the target system
/// and the form of its endpoint, and the edge type.
type EdgeGen = (usize, usize, usize, usize, usize);

/// The number of locators the generated bindings share.
const LOCATORS: usize = 3;

fn locator(k: usize) -> String {
    format!("https://example.org/l{}", k % LOCATORS)
}

/// A topology of the systems `demo:s<i>` of `systems`, the relationships `demo:r<i>` of `edges`
/// and the policies `demo:p<i>` of `policies` (an acyclic policy, `true`, or a layer list, each
/// over one edge type). An endpoint form names the system by its ID (0), by its alias (1), by its
/// capability (2) or its contract (3), each falling back to the ID where the system has none, or
/// names the artifact at the shared locator of the system's index (4), a consumer reference of
/// design § 11.2.
fn generated(systems: &[SystemGen], edges: &[EdgeGen], policies: &[(bool, usize)]) -> Topology {
    let n = systems.len();
    let declared = systems
        .iter()
        .enumerate()
        .map(|(i, (bindings, capability, contract, _, layer))| System {
            id: format!("demo:s{i}"),
            name: None,
            kind: SystemKind::Library,
            domain: "systems".to_string(),
            layer: layer.map(|l| Layer::ALL[l % Layer::ALL.len()]),
            lifecycle: Lifecycle::Experimental.as_str().to_string(),
            assessments: Vec::new(),
            owner: "demo:maintainers".to_string(),
            purpose: format!("System {i}"),
            bindings: bindings
                .iter()
                .enumerate()
                .map(|(b, (package, k))| Binding {
                    id: format!("demo:s{i}/b{b}"),
                    kind: if *package {
                        BindingKind::Package
                    } else {
                        BindingKind::Repository
                    },
                    locator: locator(*k),
                })
                .collect(),
            capabilities: capability
                .then(|| Capability {
                    id: format!("demo:s{i}/cap"),
                    context: "systems".to_string(),
                })
                .into_iter()
                .collect(),
            contracts: contract
                .then(|| Contract {
                    id: format!("demo:s{i}/api"),
                    kind: ContractKind::PackageApi,
                    stability: Stability::Stable,
                    reference: format!("https://example.org/s{i}/api"),
                })
                .into_iter()
                .collect(),
        })
        .collect();
    let aliases = systems
        .iter()
        .enumerate()
        .filter(|(_, s)| s.3)
        .map(|(i, _)| Alias {
            name: format!("a{i}"),
            target: format!("demo:s{i}"),
        })
        .collect();
    let end = |i: usize, form: usize| -> EndpointRef {
        let i = i % n;
        let (_, capability, contract, alias, _) = &systems[i];
        let (kind, id) = match form % 5 {
            1 if *alias => (EndpointKind::System, format!("a{i}")),
            2 if *capability => (EndpointKind::Capability, format!("demo:s{i}/cap")),
            3 if *contract => (EndpointKind::Contract, format!("demo:s{i}/api")),
            4 => (EndpointKind::Artifact, locator(i)),
            _ => (EndpointKind::System, format!("demo:s{i}")),
        };
        EndpointRef { kind, id }
    };
    let relationships = edges
        .iter()
        .enumerate()
        .map(|(r, (s, sf, t, tf, ty))| Relationship {
            id: format!("demo:r{r}"),
            edge_type: EdgeType::ALL[ty % EdgeType::ALL.len()],
            source: end(*s, *sf),
            target: end(*t, *tf),
            status: None,
            justification: None,
        })
        .collect();
    let policies = policies
        .iter()
        .enumerate()
        .map(|(p, (acyclic, ty))| Policy {
            id: format!("demo:p{p}"),
            select: Selector {
                edge_types: vec![EdgeType::ALL[ty % EdgeType::ALL.len()]],
                source_layers: None,
            },
            predicate: if *acyclic {
                Predicate::Graph(GraphProperty::Acyclic)
            } else {
                Predicate::TargetLayers(TargetLayers::List(vec![Layer::Primitives]))
            },
            severity: Severity::Error,
            mode: Mode::Report,
            explanation: "E".to_string(),
        })
        .collect();
    Topology {
        schema: SCHEMA.to_string(),
        ecosystem: Ecosystem {
            id: "demo".to_string(),
            name: None,
            purpose: None,
            system_lifecycle: None,
            assessments: Vec::new(),
            approval_rules: Vec::new(),
        },
        systems: declared,
        aliases,
        relationships,
        policies,
        exceptions: Vec::new(),
        approvals: Vec::new(),
    }
}

/// The consumer references a relocation from `from` finds in `topology`: each relationship end
/// that names the artifact at `from`, as `(relationship, side)`.
fn references_at(topology: &Topology, from: &str) -> BTreeSet<(String, Side)> {
    let mut found = BTreeSet::new();
    for r in &topology.relationships {
        for (end, side) in [(&r.source, Side::Source), (&r.target, Side::Target)] {
            if end.kind == EndpointKind::Artifact && end.id == from {
                found.insert((r.id.clone(), side));
            }
        }
    }
    found
}

/// Decision 2 of the fixes of story `relocation-change` (design § 22 R18 (4)): a diff that is not
/// empty, checked entry by entry, so a graph diff that returns nothing, swaps its sides or drops
/// an entry is caught. One system is changed, one removed and one added; three edges are removed
/// and three added, two of each of one edge type, since the graph diff is asked per edge type.
#[test]
fn the_diff_names_each_changed_binding_system_and_edge_on_its_side() {
    let edge = |id: &str, edge_type: EdgeType, source: &str, target: &str| Relationship {
        id: id.to_string(),
        edge_type,
        source: EndpointRef {
            kind: EndpointKind::System,
            id: source.to_string(),
        },
        target: EndpointRef {
            kind: EndpointKind::System,
            id: target.to_string(),
        },
        status: None,
        justification: None,
    };
    let mut before = topology_of(3, &[], &[]);
    before.relationships = vec![
        edge("demo:r1", EdgeType::BuildDependsOn, "demo:s0", "demo:s1"),
        edge("demo:r2", EdgeType::BuildDependsOn, "demo:s0", "demo:s2"),
        edge("demo:r3", EdgeType::RuntimeCalls, "demo:s1", "demo:s2"),
        edge("demo:r6", EdgeType::BuildDependsOn, "demo:s1", "demo:s2"),
    ];
    let mut after = before.clone();
    after.systems.retain(|s| s.id != "demo:s2");
    after.systems[1].purpose = "Another purpose".to_string();
    after.systems[0].bindings[0].locator = "https://example.org/moved".to_string();
    let mut added = after.systems[0].clone();
    added.id = "demo:s3".to_string();
    added.bindings[0].id = "demo:s3/b0".to_string();
    after.systems.push(added);
    after.relationships = vec![
        edge("demo:r1", EdgeType::BuildDependsOn, "demo:s0", "demo:s1"),
        edge("demo:r4", EdgeType::BuildDependsOn, "demo:s0", "demo:s3"),
        edge("demo:r5", EdgeType::RuntimeCalls, "demo:s3", "demo:s1"),
        edge("demo:r7", EdgeType::BuildDependsOn, "demo:s1", "demo:s3"),
    ];
    let before = resolve(&before).expect("the pre-state resolves");
    let after = resolve(&after).expect("the post-state resolves");

    let diff = change::diff(&before, &after, &LocalPredicates);
    let systems: Vec<(&str, SystemDifference)> = diff
        .systems
        .iter()
        .map(|s| (s.id.as_str(), s.difference))
        .collect();
    assert_eq!(
        systems,
        [
            ("demo:s1", SystemDifference::Changed),
            ("demo:s2", SystemDifference::Removed),
            ("demo:s3", SystemDifference::Added),
        ],
        "{diff}"
    );
    let edges: Vec<(bool, &str, EdgeType, &str)> = diff
        .edges
        .iter()
        .map(|e| (e.added, e.source.as_str(), e.edge_type, e.target.as_str()))
        .collect();
    assert_eq!(
        edges,
        [
            (false, "demo:s0", EdgeType::BuildDependsOn, "demo:s2"),
            (false, "demo:s1", EdgeType::BuildDependsOn, "demo:s2"),
            (false, "demo:s1", EdgeType::RuntimeCalls, "demo:s2"),
            (true, "demo:s0", EdgeType::BuildDependsOn, "demo:s3"),
            (true, "demo:s1", EdgeType::BuildDependsOn, "demo:s3"),
            (true, "demo:s3", EdgeType::RuntimeCalls, "demo:s1"),
        ],
        "{diff}"
    );
    assert_eq!(
        diff.to_string(),
        "bindings changed: 5\n  \
         demo:s0/b0 locator https://example.org/s0/0 -> https://example.org/moved\n  \
         demo:s2/b0 removed\n  \
         demo:s2/b1 removed\n  \
         demo:s2/b2 removed\n  \
         demo:s3/b0 added\n\
         systems changed: 3\n  \
         demo:s1 changed\n  \
         demo:s2 removed\n  \
         demo:s3 added\n\
         edges changed: 6\n  \
         removed demo:s0 build_depends_on demo:s2\n  \
         removed demo:s1 build_depends_on demo:s2\n  \
         removed demo:s1 runtime_calls demo:s2\n  \
         added demo:s0 build_depends_on demo:s3\n  \
         added demo:s1 build_depends_on demo:s3\n  \
         added demo:s3 runtime_calls demo:s1\n"
    );
}

/// Decision 3 of the fixes (design § 22 R18 (1)): every binding of the relocated system whose
/// locator is exactly `from` moves, of any kind, and no binding of another system at the same
/// locator, and no binding of the system at another locator, moves.
#[test]
fn every_binding_of_the_system_at_from_moves_and_no_other() {
    let topology = generated(
        &[
            (
                vec![(false, 0), (true, 0), (false, 1)],
                false,
                false,
                false,
                None,
            ),
            (vec![(false, 0)], false, false, false, None),
        ],
        &[],
        &[],
    );
    let resolved = resolve(&topology).expect("the topology resolves");
    let to = "https://moved.example/s0";
    let change = relocation(&resolved.topology.digest(), "demo:s0", &locator(0), to);
    let applied = apply(&resolved, &change, &LocalPredicates).expect("the relocation applies");
    let moved: Vec<(&str, BindingKind, &str, &str)> = applied
        .diff
        .bindings
        .iter()
        .map(|b| {
            let before = b.before.as_ref().expect("a moved binding existed");
            let after = b.after.as_ref().expect("a moved binding still exists");
            assert_eq!(before.kind, after.kind, "{}", applied.diff);
            (
                b.id.as_str(),
                after.kind,
                before.locator.as_str(),
                after.locator.as_str(),
            )
        })
        .collect();
    let from = locator(0);
    assert_eq!(
        moved,
        [
            ("demo:s0/b0", BindingKind::Repository, from.as_str(), to),
            ("demo:s0/b1", BindingKind::Package, from.as_str(), to),
        ],
        "{}",
        applied.diff
    );
}

/// Decision 6 of the fixes (design § 11.2 Relocate: "verify redirects and consumer references";
/// § 22 R18): a relationship whose endpoint is the artifact at the relocated locator is a
/// `TS-CONSUMER-REFERENCE` finding naming the relationship and the old locator; an artifact at
/// another locator is not.
#[test]
fn a_relationship_naming_the_relocated_locator_is_a_consumer_reference() {
    let topology = generated(
        &[
            (vec![(false, 0)], false, false, false, None),
            (vec![(false, 1)], false, false, false, None),
        ],
        &[(1, 0, 0, 4, 0), (1, 4, 0, 0, 6), (0, 0, 1, 4, 6)],
        &[],
    );
    let resolved = resolve(&topology).expect("the topology resolves");
    let to = "https://moved.example/s0";
    let change = relocation(&resolved.topology.digest(), "demo:s0", &locator(0), to);
    let applied = apply(&resolved, &change, &LocalPredicates).expect("the relocation applies");
    let lines: Vec<String> = applied.references.iter().map(ToString::to_string).collect();
    assert_eq!(
        lines,
        [
            "TS-CONSUMER-REFERENCE $.relationships[demo:r0].target: relationship `demo:r0` names the artifact `https://example.org/l0`, which the change relocates to `https://moved.example/s0`"
        ],
        "demo:r1 names the artifact at l1, and demo:r2 the one at l1 too"
    );
    assert_eq!(applied.references[0].code(), CONSUMER_REFERENCE);
    assert_eq!(applied.diff.edges.len(), 0, "{}", applied.diff);
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 256, ..ProptestConfig::default() })]

    /// Design § 17: relocation does not alter dependency identity. For generated topologies (several
    /// bindings on one locator, package and repository bindings, aliases, policies, capability and
    /// contract endpoints and artifact endpoints) and relocations (by ID or by alias), the set of
    /// system IDs and the edges of every edge type, read through the projection and
    /// `GraphPredicates::diff`, are the same before and after; exactly the bindings of the system
    /// at `from` moved, each to `to`; and each relationship end at the artifact `from` is a
    /// consumer reference.
    #[test]
    fn relocation_preserves_identity(
        systems in proptest::collection::vec(
            (
                proptest::collection::vec((any::<bool>(), 0usize..LOCATORS), 1..4),
                any::<bool>(),
                any::<bool>(),
                any::<bool>(),
                proptest::option::of(0usize..8),
            ),
            1..6,
        ),
        edges in proptest::collection::vec((0usize..6, 0usize..5, 0usize..6, 0usize..5, 0usize..14), 0..10),
        policies in proptest::collection::vec((any::<bool>(), 0usize..14), 0..3),
        pick in (0usize..6, 0usize..4, any::<bool>()),
        to in "[a-z]{1,12}",
    ) {
        let topology = generated(&systems, &edges, &policies);
        let resolved = resolve(&topology).expect("a generated topology resolves");
        let index = pick.0 % systems.len();
        let system = &resolved.topology.systems[index];
        let from = system.bindings[pick.1 % system.bindings.len()].locator.clone();
        let named = if pick.2 && systems[index].3 { format!("a{index}") } else { system.id.clone() };
        let to = format!("https://moved.example/{to}");
        let change = relocation(&resolved.topology.digest(), &named, &from, &to);
        let applied = apply(&resolved, &change, &LocalPredicates).expect("the relocation applies");
        let after = &applied.resolved;

        prop_assert_eq!(system_ids(&after.topology), system_ids(&resolved.topology));
        prop_assert_eq!(projected_edges(after), projected_edges(&resolved));
        for &edge_type in EdgeType::ALL {
            let graph = LocalPredicates.diff(
                &Projection::select(&resolved, &[edge_type]),
                &Projection::select(after, &[edge_type]),
            );
            prop_assert_eq!(graph, GraphDiff::default(), "{}", edge_type);
        }
        prop_assert_eq!(applied.diff.systems.len(), 0);
        prop_assert_eq!(applied.diff.edges.len(), 0);

        let expected: BTreeSet<&str> = system
            .bindings
            .iter()
            .filter(|b| b.locator == from)
            .map(|b| b.id.as_str())
            .collect();
        let moved: BTreeSet<&str> = applied.diff.bindings.iter().map(|b| b.id.as_str()).collect();
        prop_assert_eq!(moved, expected);
        for binding in &applied.diff.bindings {
            let (Some(before), Some(now)) = (&binding.before, &binding.after) else {
                return Err(TestCaseError::fail(format!("{} was added or removed", binding.id)));
            };
            prop_assert_eq!(&before.locator, &from);
            prop_assert_eq!(&now.locator, &to);
            prop_assert_eq!(before.kind, now.kind);
        }

        let references: BTreeSet<(String, Side)> = applied
            .references
            .iter()
            .map(|r| (r.relationship.clone(), r.side))
            .collect();
        prop_assert_eq!(references, references_at(&resolved.topology, &from));
    }
}
