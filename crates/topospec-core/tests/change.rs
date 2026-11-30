//! Tests of `topospec_core::change`: a change file is read, applied in memory at its base
//! revision, and the bindings, systems and edges it changed are its diff (design § 11.2, § 17).

use std::collections::BTreeSet;
use std::path::PathBuf;

use proptest::prelude::*;
use topospec_core::change::{self, Change, Operation, Refusal, Relocation, apply};
use topospec_core::graph::LocalPredicates;
use topospec_core::load::load_and_resolve_file;
use topospec_core::model::{
    Binding, BindingKind, Ecosystem, EdgeType, EndpointKind, EndpointRef, Lifecycle, Relationship,
    SCHEMA, System, SystemKind, Topology,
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
            lifecycle: Lifecycle::Experimental,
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
        },
        systems,
        aliases: Vec::new(),
        relationships,
        policies: Vec::new(),
    }
}

fn system_ids(topology: &Topology) -> BTreeSet<String> {
    topology.systems.iter().map(|s| s.id.clone()).collect()
}

fn edges(topology: &Topology) -> BTreeSet<(String, EdgeType, String)> {
    topology
        .relationships
        .iter()
        .map(|r| (r.source.id.clone(), r.edge_type, r.target.id.clone()))
        .collect()
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 256, ..ProptestConfig::default() })]

    /// Design § 17: relocation does not alter dependency identity. For generated topologies and
    /// relocations, the set of system IDs and the set of (source, type, target) edges are the
    /// same before and after, and exactly the relocated binding changed.
    #[test]
    fn relocation_preserves_identity(
        n in 1usize..8,
        raw in proptest::collection::vec(
            (0usize..8, proptest::collection::vec(0usize..8, 0..4)),
            0..10,
        ),
        kinds in proptest::collection::vec(0usize..14, 0..4),
        pick in 0usize..64,
        to in "[a-z]{1,12}",
    ) {
        let topology = topology_of(n, &raw, &kinds);
        let resolved = resolve(&topology).expect("a generated topology resolves");
        let system = &resolved.topology.systems[pick % n];
        let binding = &system.bindings[pick % system.bindings.len()];
        let change = relocation(
            &resolved.topology.digest(),
            &system.id,
            &binding.locator,
            &format!("https://moved.example/{to}"),
        );
        let applied = apply(&resolved, &change, &LocalPredicates).expect("the relocation applies");
        let after = &applied.resolved.topology;
        prop_assert_eq!(system_ids(after), system_ids(&resolved.topology));
        prop_assert_eq!(edges(after), edges(&resolved.topology));
        prop_assert_eq!(applied.diff.systems.len(), 0);
        prop_assert_eq!(applied.diff.edges.len(), 0);
        prop_assert_eq!(applied.diff.bindings.len(), 1);
        prop_assert_eq!(&applied.diff.bindings[0].id, &binding.id);
    }
}
