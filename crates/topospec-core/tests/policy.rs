//! Tests of `topospec_core::policy`: policy documents (design § 9.1) read by the loader, and their
//! evaluation through the `GraphPredicates` trait (design § 22 R7): `graph: acyclic` (TS003),
//! `target_layers`, the layer matrix of § 9.3 (TS004), and `reachable_layers`, foundation
//! independence over the configured reachability (TS005).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use topospec_core::graph::{GraphPredicates, LocalPredicates, Projection};
use topospec_core::load::{load_and_resolve_file, load_file, load_str};
use topospec_core::model::{Diagnostic, EdgeType};
use topospec_core::policy::{Mode, Severity, evaluate};
use topospec_core::resolve::{Resolved, resolve};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

fn resolved_file(path: &Path) -> Resolved {
    load_and_resolve_file(path).unwrap_or_else(|d| panic!("{}: {d:?}", path.display()))
}

fn findings(resolved: &Resolved) -> Vec<String> {
    evaluate(resolved, &LocalPredicates)
        .iter()
        .map(ToString::to_string)
        .collect()
}

const SYSTEMS: &str = "schema: topospec/0.1
ecosystem:
  id: demo
systems:
  - {id: demo:nouns, kind: specification, domain: systems, layer: semantics, lifecycle: experimental, owner: demo:o, purpose: Name}
  - {id: demo:kernel, kind: runtime, domain: systems, layer: primitives, lifecycle: experimental, owner: demo:o, purpose: Run}
  - {id: demo:engine, kind: runtime, domain: systems, layer: execution, lifecycle: experimental, owner: demo:o, purpose: Schedule}
  - {id: demo:portal, kind: application, domain: systems, layer: experience, lifecycle: experimental, owner: demo:o, purpose: Show}
  - {id: demo:tool, kind: tool, domain: engineering, lifecycle: experimental, owner: demo:o, purpose: Check}
";

/// The systems above, one relationship per `(type, source, target)` and the policy documents of
/// `policies` (YAML list items).
fn document(edges: &[(&str, &str, &str)], policies: &str) -> String {
    let mut text = SYSTEMS.to_string();
    if !edges.is_empty() {
        text.push_str("relationships:\n");
        for (i, (edge_type, source, target)) in edges.iter().enumerate() {
            text.push_str(&format!(
                "  - {{id: demo:edge-{i}, type: {edge_type}, source: {{kind: system, id: demo:{source}}}, target: {{kind: system, id: demo:{target}}}}}\n"
            ));
        }
    }
    if !policies.is_empty() {
        text.push_str("policies:\n");
        text.push_str(policies);
    }
    text
}

fn resolved(text: &str) -> Resolved {
    let topology = load_str(text).unwrap_or_else(|d| panic!("does not load: {d:?}\n{text}"));
    resolve(&topology).unwrap_or_else(|d| panic!("does not resolve: {d:?}\n{text}"))
}

/// The rendered findings of loading and resolving `text`, which must be refused.
fn refused(text: &str) -> Vec<String> {
    let found = match load_str(text) {
        Ok(topology) => match resolve(&topology) {
            Ok(_) => panic!("accepted:\n{text}"),
            Err(d) => d,
        },
        Err(d) => d,
    };
    found.iter().map(Diagnostic::to_string).collect()
}

const MATRIX: &str = "  - id: demo:layer-matrix
    select: {edge_types: [build_depends_on]}
    assert:
      target_layers:
        semantics: [semantics]
        primitives: [semantics, primitives]
        execution: [semantics, primitives, execution]
        composition: [semantics, primitives, execution, composition]
        experience: [semantics, primitives, execution, composition, experience]
    severity: error
    mode: report
    explanation: Down or across only.
";

const FOUNDATION: &str = "  - id: demo:foundation
    select: {source_layers: [semantics, primitives], edge_types: [build_depends_on]}
    assert: {reachable_layers: [semantics, primitives]}
    severity: error
    mode: report
    explanation: Foundations reach no consumer.
";

/// The code of the fixture `fail-<code>-<case>.yaml`: the parts of `<code>-<case>` up to the
/// first one with a lower-case letter, so `TS004` and `TS-SCHEMA`.
fn fixture_code(name: &str) -> String {
    name.strip_prefix("fail-")
        .expect("a fail- fixture")
        .split('-')
        .take_while(|part| !part.chars().any(|c| c.is_ascii_lowercase()))
        .collect::<Vec<_>>()
        .join("-")
}

/// The acceptance of story `boundary-policies`, in the core: each `fixtures/policy/pass-*.yaml`
/// has no finding, each `fail-<code>-*.yaml` of a policy code has findings of `<code>` only, and
/// each `fail-TS-SCHEMA-*.yaml`, a policy that can never report, is refused at load with
/// `TS-SCHEMA` findings only.
#[test]
fn every_policy_fixture_passes_or_fails_with_its_code() {
    let dir = fixtures().join("policy");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .expect("fixtures/policy/")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "fail-TS-SCHEMA-empty-matrix.yaml",
            "fail-TS-SCHEMA-empty-source-layers.yaml",
            "fail-TS-SCHEMA-every-reachable-layer.yaml",
            "fail-TS-SCHEMA-every-target-layer.yaml",
            "fail-TS-SCHEMA-no-selected-row.yaml",
            "fail-TS004-upward.yaml",
            "fail-TS005-foundation.yaml",
            "pass-layers.yaml",
            "pass-realizes-then-runtime.yaml",
        ]
    );
    for name in names {
        let path = dir.join(&name);
        if name.starts_with("fail-TS-") {
            let code = fixture_code(&name);
            let lines: Vec<String> = match load_and_resolve_file(&path) {
                Ok(_) => panic!("{name} is accepted"),
                Err(found) => found.iter().map(Diagnostic::to_string).collect(),
            };
            assert_eq!(lines.len(), 1, "{name}: {lines:?}");
            assert!(
                lines[0].starts_with(&format!("{code} ")),
                "{name}: {lines:?}"
            );
            continue;
        }
        let resolved = resolved_file(&path);
        assert!(
            !resolved.topology.policies.is_empty(),
            "{name} holds no policy"
        );
        let lines = findings(&resolved);
        if name.starts_with("pass-") {
            assert!(lines.is_empty(), "{name}: {lines:?}");
        } else {
            let code = fixture_code(&name);
            assert!(!lines.is_empty(), "{name} has no finding");
            for line in &lines {
                assert!(line.starts_with(&format!("{code} ")), "{name}: {line}");
            }
        }
    }
}

#[test]
fn an_upward_build_edge_through_a_contract_is_ts004_naming_both_layers() {
    let resolved = resolved_file(&fixtures().join("policy/fail-TS004-upward.yaml"));
    assert_eq!(
        findings(&resolved),
        [
            "TS004 $.policies[demo:layer-matrix]: demo:kernel (primitives) depends on demo:engine (execution) in the projection of build_depends_on; primitives may depend on semantics, primitives"
        ]
    );
}

#[test]
fn a_foundation_reaching_a_consumer_through_an_unlayered_system_is_ts005_with_its_path() {
    let resolved = resolved_file(&fixtures().join("policy/fail-TS005-foundation.yaml"));
    assert_eq!(
        findings(&resolved),
        [
            "TS005 $.policies[demo:foundation-independence]: demo:tool -> demo:studio (composition) in the projection of build_depends_on is reached from 1 selected system; the nearest, demo:kernel (primitives), reaches demo:studio through demo:kernel -> demo:tool -> demo:studio; primitives may reach semantics, primitives"
        ]
    );
}

#[test]
fn realizes_then_runtime_calls_is_a_path_only_where_the_policy_selects_both_types() {
    let path = fixtures().join("policy/pass-realizes-then-runtime.yaml");
    assert!(findings(&resolved_file(&path)).is_empty());
    let text = std::fs::read_to_string(&path).unwrap().replace(
        "select: {source_layers: [semantics, primitives], edge_types: [build_depends_on]}",
        "select: {source_layers: [semantics, primitives], edge_types: [realizes, runtime_calls]}",
    );
    assert_eq!(
        findings(&resolved(&text)),
        [
            "TS005 $.policies[demo:foundation-independence]: demo:protocol -> demo:portal (experience) in the projection of realizes, runtime_calls is reached from 1 selected system; the nearest, demo:kernel (primitives), reaches demo:portal through demo:kernel -> demo:protocol -> demo:portal; primitives may reach semantics, primitives"
        ]
    );
}

#[test]
fn graph_acyclic_reports_each_cycle_of_the_selected_projection_as_ts003() {
    let policy = "  - id: demo:lineage
    select: {edge_types: [supersedes]}
    assert: {graph: acyclic}
    severity: error
    mode: report
    explanation: Lineage has no cycle.
";
    let text = document(
        &[
            ("supersedes", "kernel", "engine"),
            ("supersedes", "engine", "kernel"),
            ("runtime_calls", "portal", "portal"),
        ],
        policy,
    );
    assert_eq!(
        findings(&resolved(&text)),
        [
            "TS003 $.policies[demo:lineage]: a cycle in the projection of supersedes: demo:engine, demo:kernel"
        ]
    );
}

#[test]
fn the_list_form_of_target_layers_judges_the_selected_source_layers_only() {
    // The § 9.1 example: primitives systems build on semantics and primitives only.
    let policy = "  - id: demo:primitives-down
    select: {source_layer: primitives, edge_types: [build_depends_on]}
    assert: {target_layers: [semantics, primitives]}
    severity: error
    mode: report
    explanation: Primitives build down.
";
    let text = document(
        &[
            ("build_depends_on", "kernel", "engine"),
            ("build_depends_on", "kernel", "nouns"),
            ("build_depends_on", "engine", "portal"),
            ("build_depends_on", "kernel", "tool"),
        ],
        policy,
    );
    assert_eq!(
        findings(&resolved(&text)),
        [
            "TS004 $.policies[demo:primitives-down]: demo:kernel (primitives) depends on demo:engine (execution) in the projection of build_depends_on; primitives may depend on semantics, primitives"
        ]
    );
}

#[test]
fn a_matrix_row_judges_only_systems_of_its_layer_and_an_unlayered_end_is_not_judged() {
    let text = document(
        &[
            ("build_depends_on", "engine", "portal"),
            ("build_depends_on", "tool", "portal"),
            ("build_depends_on", "engine", "tool"),
            ("build_depends_on", "portal", "nouns"),
            ("runtime_calls", "nouns", "portal"),
        ],
        MATRIX,
    );
    assert_eq!(
        findings(&resolved(&text)),
        [
            "TS004 $.policies[demo:layer-matrix]: demo:engine (execution) depends on demo:portal (experience) in the projection of build_depends_on; execution may depend on semantics, primitives, execution"
        ]
    );
}

/// Design § 22 R15 (8): one TS005 finding per edge that leaves the allowed layers, from a selected
/// system or from a system of an allowed layer or of none that a selected system reaches, to a
/// system of a refused layer. It names the edge, the number of selected systems whose reach
/// takes it and one shortest witness path from the nearest of them. An edge from a system of a
/// refused layer is no finding: every system behind it is reached through an edge that is one.
#[test]
fn reachable_layers_names_each_edge_out_of_the_allowed_layers_once() {
    let text = document(
        &[
            ("build_depends_on", "nouns", "kernel"),
            ("build_depends_on", "kernel", "tool"),
            ("build_depends_on", "tool", "engine"),
            ("build_depends_on", "engine", "portal"),
            ("build_depends_on", "nouns", "portal"),
        ],
        FOUNDATION,
    );
    assert_eq!(
        findings(&resolved(&text)),
        [
            "TS005 $.policies[demo:foundation]: demo:nouns -> demo:portal (experience) in the projection of build_depends_on is reached from 1 selected system; the nearest, demo:nouns (semantics), reaches demo:portal through demo:nouns -> demo:portal; semantics may reach semantics, primitives",
            "TS005 $.policies[demo:foundation]: demo:tool -> demo:engine (execution) in the projection of build_depends_on is reached from 2 selected systems; the nearest, demo:kernel (primitives), reaches demo:engine through demo:kernel -> demo:tool -> demo:engine; primitives may reach semantics, primitives",
        ]
    );
    let found = evaluate(&resolved(&text), &LocalPredicates);
    assert_eq!(found[1].nodes, ["demo:kernel", "demo:tool", "demo:engine"]);
    assert_eq!(found[1].omitted, 0);
}

/// Reach starts only at a selected system: an edge out of the allowed layers from a system no
/// selected system reaches is no finding, and becomes one once a selected system reaches it.
#[test]
fn reachable_layers_starts_only_at_selected_systems() {
    let semantics = FOUNDATION.replace(
        "source_layers: [semantics, primitives]",
        "source_layers: [semantics]",
    );
    let unreached = [
        ("build_depends_on", "kernel", "engine"),
        ("build_depends_on", "tool", "portal"),
    ];
    assert!(findings(&resolved(&document(&unreached, &semantics))).is_empty());
    let mut reached = unreached.to_vec();
    reached.push(("build_depends_on", "nouns", "kernel"));
    assert_eq!(
        findings(&resolved(&document(&reached, &semantics))),
        [
            "TS005 $.policies[demo:foundation]: demo:kernel -> demo:engine (execution) in the projection of build_depends_on is reached from 1 selected system; the nearest, demo:nouns (semantics), reaches demo:engine through demo:nouns -> demo:kernel -> demo:engine; semantics may reach semantics, primitives",
        ]
    );
}

/// `n` semantics systems `demo:a<i>` (the selected ones of a TS005 policy that allows semantics
/// and primitives), a chain of `n` primitives systems `demo:p<i>` that the first semantics system
/// starts, each with an edge to its own experience system `demo:x<i>`, and an edge from the last
/// primitives system back to the first semantics system; with a TS003, a TS004 and a TS005
/// policy. Each primitives system is reached at a distance that grows with `i`, so a witness path
/// per finding written in full grows with the square of `n`. `reverse` declares every list in the
/// opposite order.
fn ladder(n: usize, reverse: bool) -> String {
    let mut systems = Vec::new();
    let mut edges = Vec::new();
    for i in 0..n {
        let system = |prefix: &str, layer: &str| {
            format!(
                "  - {{id: demo:{prefix}{i:04}, kind: library, domain: d, layer: {layer}, lifecycle: experimental, owner: demo:o, purpose: P}}\n"
            )
        };
        systems.push(system("a", "semantics"));
        systems.push(system("p", "primitives"));
        systems.push(system("x", "experience"));
        let edge = |name: &str, source: String, target: String| {
            format!(
                "  - {{id: demo:{name}{i:04}, type: build_depends_on, source: {{kind: system, id: demo:{source}}}, target: {{kind: system, id: demo:{target}}}}}\n"
            )
        };
        let previous = if i == 0 {
            "a0000".to_string()
        } else {
            format!("p{:04}", i - 1)
        };
        edges.push(edge("chain", previous, format!("p{i:04}")));
        edges.push(edge("leaf", format!("p{i:04}"), format!("x{i:04}")));
    }
    edges.push(format!(
        "  - {{id: demo:back, type: build_depends_on, source: {{kind: system, id: demo:p{:04}}}, target: {{kind: system, id: demo:a0000}}}}\n",
        n - 1
    ));
    if reverse {
        systems.reverse();
        edges.reverse();
    }
    let semantics = FOUNDATION.replace(
        "source_layers: [semantics, primitives]",
        "source_layers: [semantics]",
    );
    format!(
        "schema: topospec/0.1\necosystem: {{id: demo}}\nsystems:\n{}relationships:\n{}policies:\n{MATRIX}{semantics}  - id: demo:acyclic\n    select: {{edge_types: [build_depends_on]}}\n    assert: {{graph: acyclic}}\n    severity: error\n    mode: report\n    explanation: No cycle.\n",
        systems.concat(),
        edges.concat()
    )
}

/// Design § 22 R15 (8), the coordinator's decision on the adversary findings of story
/// `load-speed`: the findings and the output of every policy grow at most linearly in the number
/// of relationships. A TS005 witness path of more than eight nodes names its first four and last
/// four and the number left out. Over [`ladder`], twice the relationships give at most about
/// twice the bytes of lines, for TS003, TS004 and TS005 together.
#[test]
fn the_findings_of_every_policy_grow_at_most_linearly_with_the_relationships() {
    let bytes = |n: usize| -> (usize, usize) {
        let found = evaluate(&resolved(&ladder(n, false)), &LocalPredicates);
        let codes: BTreeSet<&str> = found.iter().map(|f| f.code).collect();
        assert_eq!(codes, BTreeSet::from(["TS003", "TS004", "TS005"]));
        (
            found.len(),
            found.iter().map(|f| f.to_string().len() + 1).sum(),
        )
    };
    let (small_findings, small) = bytes(100);
    let (large_findings, large) = bytes(200);
    assert_eq!(
        small_findings,
        1 + 101 + 100,
        "one cycle, one TS004 per upward edge, one TS005 per leaf edge"
    );
    assert_eq!(large_findings, 1 + 201 + 200);
    assert!(
        large * 100 <= small * 2 * 105,
        "200 rungs give {large} bytes, 100 give {small}: more than twice"
    );

    let found = evaluate(&resolved(&ladder(12, false)), &LocalPredicates);
    let last = found
        .iter()
        .rfind(|f| f.code == "TS005")
        .expect("a TS005 finding");
    assert_eq!(
        last.to_string(),
        "TS005 $.policies[demo:foundation]: demo:p0011 -> demo:x0011 (experience) in the projection of build_depends_on is reached from 1 selected system; the nearest, demo:a0000 (semantics), reaches demo:x0011 through demo:a0000 -> demo:p0000 -> demo:p0001 -> demo:p0002 -> (6 more) -> demo:p0009 -> demo:p0010 -> demo:p0011 -> demo:x0011; semantics may reach semantics, primitives"
    );
    assert_eq!(
        last.nodes,
        [
            "demo:a0000",
            "demo:p0000",
            "demo:p0001",
            "demo:p0002",
            "demo:p0009",
            "demo:p0010",
            "demo:p0011",
            "demo:x0011"
        ]
    );
    assert_eq!(last.omitted, 6);
    let short = found
        .iter()
        .find(|f| f.code == "TS005" && f.message.starts_with("demo:p0005 "))
        .expect("the finding of the sixth rung");
    assert_eq!(short.omitted, 0, "a witness path of eight nodes is whole");
    assert_eq!(short.nodes.len(), 8);
}

/// The findings, their order and their nodes do not depend on the order of the declarations.
#[test]
fn ts005_findings_do_not_depend_on_the_order_of_declarations() {
    let given = evaluate(&resolved(&ladder(12, false)), &LocalPredicates);
    let reversed = evaluate(&resolved(&ladder(12, true)), &LocalPredicates);
    assert_eq!(given, reversed);
}

#[test]
fn a_finding_exits_only_when_enforced_or_strict() {
    let text = document(&[("build_depends_on", "kernel", "engine")], MATRIX);
    let report = evaluate(&resolved(&text), &LocalPredicates);
    assert_eq!(report.len(), 1);
    assert_eq!(report[0].mode, Mode::Report);
    assert_eq!(report[0].severity, Severity::Error);
    assert!(!report[0].enforced(false));
    assert!(report[0].enforced(true));
    let enforce = evaluate(
        &resolved(&text.replace("mode: report", "mode: enforce")),
        &LocalPredicates,
    );
    assert_eq!(enforce[0].mode, Mode::Enforce);
    assert!(enforce[0].enforced(false));
    assert!(enforce[0].enforced(true));
}

#[test]
fn the_b10x_fixture_holds_three_reviewed_policies_in_report_mode_and_meets_them() {
    let path = fixtures().join("b10x/ecosystem.yaml");
    let resolved = resolved_file(&path);
    let ids: Vec<&str> = resolved
        .topology
        .policies
        .iter()
        .map(|p| p.id.as_str())
        .collect();
    assert_eq!(
        ids,
        [
            "b10x:acyclic-build",
            "b10x:foundation-independence",
            "b10x:layer-matrix"
        ]
    );
    for policy in &resolved.topology.policies {
        assert_eq!(policy.mode, Mode::Report, "{}", policy.id);
        assert_eq!(policy.severity, Severity::Error, "{}", policy.id);
        assert!(policy.explanation.len() > 80, "{}", policy.id);
    }
    assert_eq!(findings(&resolved), Vec::<String>::new());
}

#[test]
fn policies_join_the_canonical_form_and_a_topology_without_them_keeps_its_own() {
    let bare = load_str(&document(&[], "")).unwrap();
    assert!(!bare.canonical_json().contains("policies"));
    let with = load_str(&document(&[], &format!("{FOUNDATION}{MATRIX}"))).unwrap();
    let json = with.canonical_json();
    assert!(
        json.contains(r#""policies":[{"assert":{"reachable_layers":["semantics","primitives"]},"explanation":"Foundations reach no consumer.","id":"demo:foundation","mode":"report","select":{"edge_types":["build_depends_on"],"source_layers":["semantics","primitives"]},"severity":"error"},{"assert":{"target_layers":{"composition":"#),
        "{json}"
    );
    let reordered = load_str(&document(
        &[],
        &format!("{MATRIX}{FOUNDATION}").replace(
            "source_layers: [semantics, primitives]",
            "source_layers: [primitives, semantics]",
        ),
    ))
    .unwrap();
    assert_eq!(with.digest(), reordered.digest());
    assert_ne!(with.digest(), bare.digest());
    let single = load_str(&document(
        &[],
        "  - {id: demo:p, select: {source_layer: primitives, edge_types: [build_depends_on]}, assert: {target_layers: [primitives]}, severity: error, mode: report, explanation: E}\n",
    ))
    .unwrap();
    assert!(
        single.canonical_json().contains(
            r#""select":{"edge_types":["build_depends_on"],"source_layers":["primitives"]}"#
        ),
        "{}",
        single.canonical_json()
    );
}

#[test]
fn a_malformed_policy_is_ts_schema() {
    let head = "  - id: demo:p\n";
    let rest = "    severity: error\n    mode: report\n    explanation: E\n";
    let select = "    select: {edge_types: [build_depends_on]}\n";
    let cases: Vec<(String, Vec<&str>)> = vec![
        (
            format!(
                "{head}{select}    assert: {{graph: acyclic, reachable_layers: [semantics]}}\n{rest}"
            ),
            vec![
                "TS-SCHEMA $.policies[demo:p].assert: exactly one predicate is required: graph, target_layers or reachable_layers",
            ],
        ),
        (
            format!("{head}{select}    assert: {{reaches: [semantics]}}\n{rest}"),
            vec![
                "TS-SCHEMA $.policies[demo:p].assert: exactly one predicate is required: graph, target_layers or reachable_layers",
                "TS-SCHEMA $.policies[demo:p].assert.reaches: unknown field",
            ],
        ),
        (
            format!("{head}{select}    assert: {{graph: cyclic}}\n{rest}"),
            vec!["TS-SCHEMA $.policies[demo:p].assert.graph: `cyclic` is not one of: acyclic"],
        ),
        (
            format!(
                "{head}    select: {{source_layers: [primitives], edge_types: [build_depends_on]}}\n    assert: {{graph: acyclic}}\n{rest}"
            ),
            vec![
                "TS-SCHEMA $.policies[demo:p].select: `graph: acyclic` judges the whole projection and takes no source layers",
            ],
        ),
        (
            format!(
                "{head}    select: {{source_layer: primitives, source_layers: [primitives], edge_types: [build_depends_on]}}\n    assert: {{reachable_layers: [primitives]}}\n{rest}"
            ),
            vec![
                "TS-SCHEMA $.policies[demo:p].select: `source_layer` and `source_layers` exclude each other",
            ],
        ),
        (
            format!("{head}    select: {{edge_types: []}}\n    assert: {{graph: acyclic}}\n{rest}"),
            vec!["TS-SCHEMA $.policies[demo:p].select.edge_types: must not be empty"],
        ),
        (
            format!(
                "{head}    select: {{edge_types: [build_on]}}\n    assert: {{reachable_layers: [middle]}}\n{rest}"
            ),
            vec![
                "TS-SCHEMA $.policies[demo:p].assert.reachable_layers[0]: `middle` is not one of: semantics, primitives, execution, composition, experience",
                "TS-SCHEMA $.policies[demo:p].select.edge_types[0]: `build_on` is not one of: build_depends_on, test_depends_on, uses_contract, requires_capability, provides_capability, realizes, runtime_calls, publishes_event, subscribes_event, deploys_on, contains, governed_by, supersedes, generated_from",
            ],
        ),
        (
            format!("{head}{select}    assert: {{target_layers: {{middle: [semantics]}}}}\n{rest}"),
            vec!["TS-SCHEMA $.policies[demo:p].assert.target_layers.middle: unknown field"],
        ),
        (
            format!("{head}{select}    assert: {{target_layers: semantics}}\n{rest}"),
            vec![
                "TS-SCHEMA $.policies[demo:p].assert.target_layers: expected a list of layers or a mapping from a layer to a list of layers",
            ],
        ),
        (
            format!(
                "{head}{select}    assert: {{graph: acyclic}}\n    severity: warning\n    mode: block\n    colour: red\n"
            ),
            vec![
                "TS-SCHEMA $.policies[demo:p].colour: unknown field",
                "TS-SCHEMA $.policies[demo:p].explanation: required field is missing",
                "TS-SCHEMA $.policies[demo:p].mode: `block` is not one of: report, enforce",
                "TS-SCHEMA $.policies[demo:p].severity: `warning` is not one of: error",
            ],
        ),
        (
            format!("{head}{rest}"),
            vec![
                "TS-SCHEMA $.policies[demo:p].assert: required field is missing",
                "TS-SCHEMA $.policies[demo:p].select: required field is missing",
            ],
        ),
    ];
    for (policy, expected) in cases {
        assert_eq!(refused(&document(&[], &policy)), expected, "{policy}");
    }
}

/// A policy that its declaration alone keeps from ever reporting is refused at load, `TS-SCHEMA`
/// (`docs/policy.md` § A policy that can never report): it selects no system, judges no selected
/// layer, or allows every layer to every system it judges.
#[test]
fn a_policy_that_can_never_report_is_ts_schema() {
    let all = "[semantics, primitives, execution, composition, experience]";
    let policy = |select: &str, assert: &str| {
        format!(
            "  - {{id: demo:p, select: {{{select}edge_types: [build_depends_on]}}, assert: {{{assert}}}, severity: error, mode: report, explanation: E}}\n"
        )
    };
    let never = "so the policy can never report";
    let cases: Vec<(String, String)> = vec![
        (
            policy("source_layers: [], ", "reachable_layers: [semantics]"),
            "TS-SCHEMA $.policies[demo:p].select.source_layers: must not be empty".into(),
        ),
        (
            policy("source_layers: [], ", "target_layers: [semantics]"),
            "TS-SCHEMA $.policies[demo:p].select.source_layers: must not be empty".into(),
        ),
        (
            policy("", "target_layers: {}"),
            "TS-SCHEMA $.policies[demo:p].assert.target_layers: must not be empty".into(),
        ),
        (
            policy("source_layers: [primitives], ", "target_layers: {}"),
            "TS-SCHEMA $.policies[demo:p].assert.target_layers: must not be empty".into(),
        ),
        (
            policy(
                "source_layers: [semantics, primitives], ",
                "target_layers: {execution: [semantics], experience: [semantics]}",
            ),
            format!(
                "TS-SCHEMA $.policies[demo:p].assert.target_layers: has no row for a selected layer (semantics, primitives), {never}"
            ),
        ),
        (
            policy("", &format!("target_layers: {all}")),
            format!(
                "TS-SCHEMA $.policies[demo:p].assert.target_layers: allows every layer to each selected layer, {never}"
            ),
        ),
        (
            policy(
                "source_layer: execution, ",
                &format!("target_layers: {{execution: {all}, semantics: [semantics]}}"),
            ),
            format!(
                "TS-SCHEMA $.policies[demo:p].assert.target_layers: allows every layer to each selected layer, {never}"
            ),
        ),
        (
            policy("", &format!("reachable_layers: {all}")),
            format!(
                "TS-SCHEMA $.policies[demo:p].assert.reachable_layers: allows every layer to each selected layer, {never}"
            ),
        ),
    ];
    for (policy, expected) in cases {
        assert_eq!(refused(&document(&[], &policy)), [expected], "{policy}");
    }
    let reports = [
        policy("", "target_layers: []"),
        policy("", "reachable_layers: []"),
        policy(
            "source_layers: [semantics, execution], ",
            &format!("target_layers: {{semantics: {all}, execution: [semantics]}}"),
        ),
        policy(
            "",
            "target_layers: [semantics, primitives, execution, composition]",
        ),
        policy("", "graph: acyclic"),
    ];
    for policy in reports {
        load_str(&document(&[], &policy)).unwrap_or_else(|d| panic!("{policy}: {d:?}"));
    }
}

#[test]
fn a_policy_id_is_an_id_of_the_one_namespace() {
    let policy = |id: &str| {
        format!(
            "  - {{id: {id}, select: {{edge_types: [build_depends_on]}}, assert: {{graph: acyclic}}, severity: error, mode: report, explanation: E}}\n"
        )
    };
    assert_eq!(
        refused(&document(
            &[],
            &format!("{}{}", policy("demo:p"), policy("demo:p"))
        )),
        ["TS001 $.policies[demo:p]: ID `demo:p` is declared 2 times"]
    );
    assert_eq!(
        refused(&document(&[], &policy("demo:kernel"))),
        ["TS001 $.policies[demo:kernel]: ID `demo:kernel` is declared 2 times"]
    );
    assert_eq!(
        refused(&document(&[], &policy("'demo:p#1'"))),
        [
            "TS-ID-CHARS $.policies[demo:p#1].id: ID `demo:p#1` is not an ID: an ASCII letter or digit, then ASCII letters, digits, `.`, `_`, `:`, `/` or `-`"
        ]
    );
}

/// A fresh directory under the target's scratch directory holding `files` (path, text).
fn tree(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("policy-files")
        .join(name);
    if root.exists() {
        std::fs::remove_dir_all(&root).expect("removes the old tree");
    }
    for (path, text) in files {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).expect("creates the directory");
        std::fs::write(&path, text).expect("writes");
    }
    root
}

#[test]
fn policy_files_are_read_like_system_files_and_their_findings_name_the_file() {
    let ecosystem = |files: &[&str]| {
        let mut text = format!("{SYSTEMS}policy_files:\n");
        for f in files {
            text.push_str(&format!("  - {f}\n"));
        }
        text
    };
    let good = format!("schema: topospec/0.1\npolicies:\n{MATRIX}");
    let root = tree(
        "reads",
        &[
            ("ecosystem.yaml", &ecosystem(&["policies/matrix.yaml"])),
            ("policies/matrix.yaml", &good),
        ],
    );
    let topology = load_file(&root.join("ecosystem.yaml")).expect("loads");
    assert_eq!(topology.policies.len(), 1);
    assert_eq!(topology.policies[0].id, "demo:layer-matrix");

    let bad = format!("schema: topospec/0.1\nsystems: []\npolicies:\n{MATRIX}")
        .replace("mode: report", "mode: block");
    let root = tree(
        "refused",
        &[
            (
                "ecosystem.yaml",
                &ecosystem(&["policies/bad.yaml", "../outside.yaml", "policies/bad.yaml"]),
            ),
            ("policies/bad.yaml", &bad),
        ],
    );
    let refused: Vec<String> = load_file(&root.join("ecosystem.yaml"))
        .expect_err("refused")
        .iter()
        .map(Diagnostic::to_string)
        .collect();
    assert_eq!(
        refused,
        [
            "TS-FILE $.policy_files[../outside.yaml]: a policy file is a relative path of plain names under the ecosystem file's directory; `..` and `.` are refused",
            "TS-FILE $.policy_files[policies/bad.yaml]: the file is named 2 times",
            "TS-SCHEMA $.policy_files[policies/bad.yaml].policies[demo:layer-matrix].mode: `block` is not one of: report, enforce",
            "TS-SCHEMA $.policy_files[policies/bad.yaml].systems: unknown field",
        ]
    );

    let twice = format!("schema: topospec/0.1\npolicies:\n{FOUNDATION}");
    let root = tree(
        "twice",
        &[
            (
                "ecosystem.yaml",
                &format!(
                    "{}policies:\n{FOUNDATION}",
                    ecosystem(&["policies/foundation.yaml"])
                ),
            ),
            ("policies/foundation.yaml", &twice),
        ],
    );
    let refused: Vec<String> = load_and_resolve_file(&root.join("ecosystem.yaml"))
        .expect_err("refused")
        .iter()
        .map(Diagnostic::to_string)
        .collect();
    assert_eq!(
        refused,
        [
            "TS001 $.policy_files[policies/foundation.yaml].policies[demo:foundation]: ID `demo:foundation` is declared 2 times"
        ]
    );
}

#[test]
fn text_that_is_not_a_file_names_no_policy_files() {
    let text = format!("{SYSTEMS}policy_files: [policies/a.yaml]\n");
    assert_eq!(
        refused(&text),
        ["TS-FILE $.policy_files: policy files are read only from a file on disk"]
    );
}

fn projection(edges: &[(&str, &str)]) -> Projection {
    let edges: Vec<(&str, &str, &str)> = edges
        .iter()
        .map(|(s, t)| ("build_depends_on", *s, *t))
        .collect();
    Projection::select(
        &resolved(&document(&edges, "")),
        &[EdgeType::BuildDependsOn],
    )
}

#[test]
fn reachable_gives_each_reached_node_once_with_a_shortest_witness_path_in_byte_order() {
    let graph = projection(&[
        ("kernel", "tool"),
        ("kernel", "engine"),
        ("engine", "portal"),
        ("tool", "portal"),
        ("portal", "kernel"),
    ]);
    let at = |label: &str| graph.position(label).expect("a node");
    let (kernel, nouns, portal) = (at("demo:kernel"), at("demo:nouns"), at("demo:portal"));
    let trees = LocalPredicates.reachable(&graph, &[kernel, nouns, kernel]);
    assert_eq!(trees.len(), 3, "one tree per start, in the order given");
    assert_eq!(trees[0], trees[2]);
    assert_eq!(trees[0].start, kernel);
    let reached: Vec<&str> = trees[0]
        .reached
        .iter()
        .map(|&(node, _)| graph.label(node))
        .collect();
    assert_eq!(
        reached,
        ["demo:engine", "demo:kernel", "demo:portal", "demo:tool"]
    );
    let paths: Vec<Vec<String>> = trees[0]
        .reached
        .iter()
        .map(|&(node, _)| trees[0].path(&graph, node).expect("reached"))
        .collect();
    assert_eq!(
        paths,
        [
            vec!["demo:kernel", "demo:engine"],
            vec!["demo:kernel", "demo:engine", "demo:portal", "demo:kernel"],
            vec!["demo:kernel", "demo:engine", "demo:portal"],
            vec!["demo:kernel", "demo:tool"],
        ]
    );
    assert_eq!(trees[1].start, nouns);
    assert!(trees[1].reached.is_empty());
    assert_eq!(trees[1].path(&graph, portal), None);
    assert_eq!(graph.position("demo:absent"), None);
    assert!(LocalPredicates.reachable(&graph, &[]).is_empty());
}

#[test]
fn nearest_gives_each_reached_node_a_shortest_path_from_the_nearest_start() {
    let graph = projection(&[
        ("kernel", "tool"),
        ("kernel", "engine"),
        ("engine", "portal"),
        ("tool", "portal"),
        ("portal", "kernel"),
        ("nouns", "tool"),
    ]);
    let at = |label: &str| graph.position(label).expect("a node");
    let labels = |path: Option<Vec<usize>>| -> Option<Vec<&str>> {
        path.map(|p| p.into_iter().map(|n| graph.label(n)).collect())
    };
    let forest = LocalPredicates.nearest(&graph, &[at("demo:kernel"), at("demo:nouns")]);
    assert_eq!(
        labels(forest.path(at("demo:kernel"))),
        Some(vec!["demo:kernel"])
    );
    assert_eq!(
        labels(forest.path(at("demo:nouns"))),
        Some(vec!["demo:nouns"])
    );
    assert_eq!(
        labels(forest.path(at("demo:portal"))),
        Some(vec!["demo:kernel", "demo:engine", "demo:portal"])
    );
    assert_eq!(
        labels(forest.path(at("demo:tool"))),
        Some(vec!["demo:kernel", "demo:tool"]),
        "at the same distance from two starts, the first start's frontier comes first"
    );
    let forest = LocalPredicates.nearest(&graph, &[at("demo:engine")]);
    assert_eq!(labels(forest.path(at("demo:nouns"))), None);
    assert_eq!(
        labels(forest.path(at("demo:tool"))),
        Some(vec![
            "demo:engine",
            "demo:portal",
            "demo:kernel",
            "demo:tool"
        ])
    );
    assert!(
        LocalPredicates
            .nearest(&graph, &[])
            .parent
            .iter()
            .all(Option::is_none)
    );
}

/// 1,000 primitives systems and 20,000 distinct edges, each from a system to one declared after
/// it (no cycle), and one TS005 policy they all meet: the dense case of design § 16 ("1,000
/// systems and 20,000 edges in under five seconds"). Each selected system reaches most of the
/// systems after it, so a witness path per reached node, not per finding, costs about n^3 / 6
/// labels. `evaluate` is bounded at the five seconds of § 16 in the test profile.
#[test]
fn ts005_over_1000_systems_and_20000_downward_edges_with_no_finding_ends_within_the_design_bound() {
    const SYSTEMS: usize = 1000;
    const EDGES: usize = 20_000;
    let mut text = String::from("schema: topospec/0.1\necosystem:\n  id: demo\nsystems:\n");
    for i in 0..SYSTEMS {
        text.push_str(&format!(
            "  - {{id: demo:s{i:04}, kind: library, domain: systems, layer: primitives, lifecycle: experimental, owner: demo:o, purpose: Link}}\n"
        ));
    }
    text.push_str("relationships:\n");
    let mut edges = BTreeSet::new();
    let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
    while edges.len() < EDGES {
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % SYSTEMS as u64) as usize
        };
        let (a, b) = (next(), next());
        if a != b {
            edges.insert((a.min(b), a.max(b)));
        }
    }
    for (i, (source, target)) in edges.iter().enumerate() {
        text.push_str(&format!(
            "  - {{id: demo:e{i:05}, type: build_depends_on, source: {{kind: system, id: demo:s{source:04}}}, target: {{kind: system, id: demo:s{target:04}}}}}\n"
        ));
    }
    text.push_str("policies:\n");
    text.push_str(FOUNDATION);
    let resolved = resolved(&text);
    let (send, receive) = std::sync::mpsc::channel();
    let started = std::time::Instant::now();
    std::thread::spawn(move || {
        let _ = send.send(evaluate(&resolved, &LocalPredicates).len());
    });
    match receive.recv_timeout(std::time::Duration::from_secs(5)) {
        Ok(found) => {
            assert_eq!(found, 0, "every system is primitives");
            eprintln!("evaluate: {:?}", started.elapsed());
        }
        Err(_) => panic!(
            "evaluate of one TS005 policy over 1,000 systems and 20,000 edges ran over 5 s (design § 16)"
        ),
    }
}

#[test]
fn layer_violations_are_the_edges_a_row_of_the_matrix_refuses() {
    let graph = projection(&[
        ("kernel", "engine"),
        ("kernel", "nouns"),
        ("kernel", "tool"),
        ("engine", "portal"),
        ("portal", "engine"),
    ]);
    let layers: BTreeMap<String, String> = [
        ("demo:nouns", "semantics"),
        ("demo:kernel", "primitives"),
        ("demo:engine", "execution"),
        ("demo:portal", "experience"),
    ]
    .into_iter()
    .map(|(a, b)| (a.to_string(), b.to_string()))
    .collect();
    let row = |allowed: &[&str]| -> BTreeSet<String> {
        allowed.iter().map(ToString::to_string).collect()
    };
    let matrix: BTreeMap<String, BTreeSet<String>> = [
        ("primitives".to_string(), row(&["semantics", "primitives"])),
        (
            "execution".to_string(),
            row(&["semantics", "primitives", "execution"]),
        ),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        LocalPredicates.layer_violations(&graph, &layers, &matrix),
        [
            ("demo:engine".to_string(), "demo:portal".to_string()),
            ("demo:kernel".to_string(), "demo:engine".to_string()),
        ]
    );
}
