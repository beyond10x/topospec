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

/// The acceptance of story `boundary-policies`, in the core: each `fixtures/policy/pass-*.yaml`
/// has no finding and each `fail-<code>-*.yaml` has findings of `<code>` only.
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
            "fail-TS004-upward.yaml",
            "fail-TS005-foundation.yaml",
            "pass-layers.yaml",
            "pass-realizes-then-runtime.yaml",
        ]
    );
    for name in names {
        let resolved = resolved_file(&dir.join(&name));
        assert!(
            !resolved.topology.policies.is_empty(),
            "{name} holds no policy"
        );
        let lines = findings(&resolved);
        if name.starts_with("pass-") {
            assert!(lines.is_empty(), "{name}: {lines:?}");
        } else {
            let code = name
                .strip_prefix("fail-")
                .unwrap()
                .split('-')
                .next()
                .unwrap();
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
            "TS005 $.policies[demo:foundation-independence]: demo:kernel (primitives) reaches demo:studio (composition) in the projection of build_depends_on through demo:kernel -> demo:tool -> demo:studio; primitives may reach semantics, primitives"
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
            "TS005 $.policies[demo:foundation-independence]: demo:kernel (primitives) reaches demo:portal (experience) in the projection of realizes, runtime_calls through demo:kernel -> demo:protocol -> demo:portal; primitives may reach semantics, primitives"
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

#[test]
fn reachable_layers_starts_only_at_selected_systems_and_names_each_reached_system() {
    let text = document(
        &[
            ("build_depends_on", "nouns", "kernel"),
            ("build_depends_on", "kernel", "tool"),
            ("build_depends_on", "tool", "engine"),
            ("build_depends_on", "engine", "portal"),
        ],
        FOUNDATION,
    );
    assert_eq!(
        findings(&resolved(&text)),
        [
            "TS005 $.policies[demo:foundation]: demo:kernel (primitives) reaches demo:engine (execution) in the projection of build_depends_on through demo:kernel -> demo:tool -> demo:engine; primitives may reach semantics, primitives",
            "TS005 $.policies[demo:foundation]: demo:kernel (primitives) reaches demo:portal (experience) in the projection of build_depends_on through demo:kernel -> demo:tool -> demo:engine -> demo:portal; primitives may reach semantics, primitives",
            "TS005 $.policies[demo:foundation]: demo:nouns (semantics) reaches demo:engine (execution) in the projection of build_depends_on through demo:nouns -> demo:kernel -> demo:tool -> demo:engine; semantics may reach semantics, primitives",
            "TS005 $.policies[demo:foundation]: demo:nouns (semantics) reaches demo:portal (experience) in the projection of build_depends_on through demo:nouns -> demo:kernel -> demo:tool -> demo:engine -> demo:portal; semantics may reach semantics, primitives",
        ]
    );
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
    let paths = LocalPredicates.reachable(&graph, "demo:kernel");
    assert_eq!(
        paths,
        [
            vec!["demo:kernel", "demo:engine"],
            vec!["demo:kernel", "demo:engine", "demo:portal", "demo:kernel"],
            vec!["demo:kernel", "demo:engine", "demo:portal"],
            vec!["demo:kernel", "demo:tool"],
        ]
    );
    assert!(LocalPredicates.reachable(&graph, "demo:nouns").is_empty());
    assert!(LocalPredicates.reachable(&graph, "demo:absent").is_empty());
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
