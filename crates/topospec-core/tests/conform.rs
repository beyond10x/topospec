//! Tests of `topospec_core::conform`: the comparison of declared and observed dependencies, the
//! verdicts of design § 10.5, the fingerprints of § 10.4 and the KPIs `topospec check` computes
//! (`docs/conformance.md`).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_yaml_ng::Value as Yaml;
use topospec_core::conform::{COMPUTED_KPIS, Coverage, Evidence, Report, Verdict, check};
use topospec_core::graph::LocalPredicates;
use topospec_core::load::load_str;
use topospec_core::observe::{Observation, ObservationSet};
use topospec_core::resolve::{Resolved, resolve};

const HEAD_ALPHA: &str = "a000000000000000000000000000000000000001";
const OLD_ALPHA: &str = "a000000000000000000000000000000000000000";
const HEAD_BETA: &str = "b000000000000000000000000000000000000001";
const HEAD_GAMMA: &str = "c000000000000000000000000000000000000001";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Three systems, each bound to its repository, and the relationships `(id, type, source,
/// target, status)`.
fn resolved(relationships: &[(&str, &str, &str, &str, Option<&str>)]) -> Resolved {
    let mut text = String::from("schema: topospec/0.1\necosystem:\n  id: demo\nsystems:\n");
    for name in ["alpha", "beta", "gamma"] {
        text.push_str(&format!(
            "  - {{id: demo:{name}, kind: library, domain: systems, lifecycle: experimental, owner: demo:o, purpose: Work, bindings: [{{id: demo:{name}/repository, kind: repository, locator: https://github.com/example-org/{name}}}]}}\n"
        ));
    }
    if !relationships.is_empty() {
        text.push_str("relationships:\n");
        for (id, edge_type, source, target, status) in relationships {
            let status = status.map(|s| format!(", status: {s}")).unwrap_or_default();
            text.push_str(&format!(
                "  - {{id: {id}, type: {edge_type}, source: {{kind: system, id: {source}}}, target: {{kind: system, id: {target}}}{status}}}\n"
            ));
        }
    }
    let topology = load_str(&text).unwrap_or_else(|d| panic!("does not load: {d:?}\n{text}"));
    resolve(&topology).unwrap_or_else(|d| panic!("does not resolve: {d:?}\n{text}"))
}

fn repository(name: &str, revision: &str, observed_at: &str) -> String {
    format!(
        r#"{{"id": "github:demo:{name}/repository", "subject": {{"kind": "system", "id": "demo:{name}"}},
  "assertion": {{"type": "repository", "binding": "demo:{name}/repository", "locator": "https://github.com/example-org/{name}",
    "repository": "example-org/{name}", "visibility": "public", "archived": false, "default_branch": "main"}},
  "source": "https://github.com/example-org/{name}", "revision": "{revision}", "collector": "topospec-github@0.1.0",
  "observed_at": "{observed_at}", "confidence": "exact-api", "attribution": "exact"}}"#
    )
}

fn dependency(from: &str, to: &str, revision: &str, observed_at: &str) -> String {
    format!(
        r#"{{"id": "cargo:demo:{from}/Cargo.toml/dependencies.{to}", "subject": {{"kind": "system", "id": "demo:{from}"}},
  "assertion": {{"type": "build_depends_on", "target": "demo:{to}", "path": "Cargo.toml", "locator": "dependencies.{to}",
    "package": "{from}", "dependency": "{to}", "source": {{"git": "https://github.com/example-org/{to}"}}, "conditions": []}},
  "source": "https://github.com/example-org/{from}", "revision": "{revision}", "collector": "topospec-cargo@0.1.0",
  "observed_at": "{observed_at}", "confidence": "exact-manifest", "attribution": "exact"}}"#
    )
}

fn observations(records: &[String]) -> Vec<Observation> {
    let text = format!(
        r#"{{"schema": "topospec-observations/0.1", "observations": [{}]}}"#,
        records.join(",")
    );
    ObservationSet::from_json(&text)
        .unwrap_or_else(|refusal| panic!("{refusal}\n{text}"))
        .observations()
        .to_vec()
}

/// The time of a run, 2026-11-30T12:00:00Z; these topologies declare no exception.
const NOW: i64 = 1_796_040_000;
const T1: &str = "2026-11-30T12:00:00Z";
const T2: &str = "2026-11-30T13:00:00Z";

/// Every system observed at its head.
fn heads() -> Vec<String> {
    vec![
        repository("alpha", HEAD_ALPHA, T1),
        repository("beta", HEAD_BETA, T1),
        repository("gamma", HEAD_GAMMA, T1),
    ]
}

fn run(resolved: &Resolved, records: &[String], coverage: Vec<Coverage>, strict: bool) -> Report {
    let evidence = Evidence {
        observations: observations(records),
        coverage,
    };
    check(resolved, Some(&evidence), strict, &LocalPredicates, NOW)
}

fn types(findings: &[topospec_core::conform::Finding]) -> Vec<String> {
    findings
        .iter()
        .map(|f| f.finding_type.as_str().to_string())
        .collect()
}

fn subjects(findings: &[topospec_core::conform::Finding]) -> Vec<&str> {
    findings.iter().map(|f| f.subject.as_str()).collect()
}

/// Every system's manifests read whole at its head.
fn all_complete() -> Vec<Coverage> {
    vec![
        complete("demo:alpha", "alpha", HEAD_ALPHA),
        complete("demo:beta", "beta", HEAD_BETA),
        complete("demo:gamma", "gamma", HEAD_GAMMA),
    ]
}

/// The coverage of a system's manifests, read whole at `revision`.
fn complete(system: &str, name: &str, revision: &str) -> Coverage {
    Coverage {
        system: system.to_string(),
        source: Some(format!("https://github.com/example-org/{name}")),
        revision: Some(revision.to_string()),
        complete: true,
        gaps: Default::default(),
    }
}

#[test]
fn every_computed_kpi_is_answered() {
    let named: BTreeSet<&str> = [
        "duplicate_identity_count",
        "unresolved_reference_count",
        "build_cycle_count",
        "layer_violation_count",
    ]
    .into_iter()
    .collect();
    let computed_in_code: BTreeSet<&str> = COMPUTED_KPIS.iter().copied().collect();
    assert!(
        named.is_subset(&computed_in_code),
        "check computes {computed_in_code:?}, the story names {named:?}"
    );

    let path = repo().join("kpis/catalogue.yaml");
    let text = std::fs::read_to_string(&path).expect("kpis/catalogue.yaml reads");
    let catalogue: Yaml = serde_yaml_ng::from_str(&text).expect("the catalogue parses");
    let rows = catalogue["kpis"].as_sequence().expect("kpis is a list");
    let computed_in_catalogue: BTreeSet<&str> = rows
        .iter()
        .filter(|row| row["status"].as_str() == Some("computed"))
        .filter_map(|row| row["id"].as_str())
        .collect();
    assert_eq!(
        computed_in_catalogue, computed_in_code,
        "the KPIs with `status: computed` are the KPIs check computes"
    );

    let mut answers = Vec::new();
    let mut dirs = vec![repo().join("fixtures/conform")];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).expect("fixtures/conform/ lists") {
            let path = entry.expect("entry").path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if path.is_dir() {
                if !name.starts_with("error-") {
                    dirs.push(path);
                }
            } else if name == "expected.json" {
                answers.push(path);
            }
        }
    }
    assert!(answers.len() >= 5, "expected.json files: {answers:?}");
    for path in answers {
        let text = std::fs::read_to_string(&path).expect("expected.json reads");
        let answer: serde_json::Value = serde_json::from_str(&text).expect("expected.json parses");
        for kpi in &computed_in_catalogue {
            assert!(
                answer["kpis"][kpi].is_number(),
                "{}: kpis has no {kpi}",
                path.display()
            );
        }
    }
}

#[test]
fn a_fail_outranks_unknown_whatever_the_coverage() {
    let topology = resolved(&[]);
    let mut records = vec![
        repository("alpha", HEAD_ALPHA, T1),
        repository("beta", HEAD_BETA, T1),
    ];
    records.push(dependency("alpha", "beta", HEAD_ALPHA, T1));
    let report = run(&topology, &records, Vec::new(), true);
    assert_eq!(types(&report.violations), ["unexpected-edge"]);
    assert_eq!(
        types(&report.warnings),
        [
            "incomplete-coverage",
            "missing-observation",
            "missing-observation"
        ]
    );
    assert_eq!(
        subjects(&report.warnings),
        ["demo:alpha", "demo:beta", "demo:gamma"]
    );
    assert_eq!(report.verdict, Verdict::Fail);
    assert!(!report.valid);
    assert_eq!(report.exit_code(), 1);
}

#[test]
fn a_fingerprint_holds_no_time_and_no_input_order() {
    let topology = resolved(&[]);
    let mut first = heads();
    first.push(dependency("alpha", "beta", HEAD_ALPHA, T1));
    let mut second: Vec<String> = vec![
        repository("alpha", HEAD_ALPHA, T2),
        repository("beta", HEAD_BETA, T2),
        repository("gamma", HEAD_GAMMA, T2),
        dependency("alpha", "beta", HEAD_ALPHA, T2),
    ];
    second.reverse();
    let a = run(&topology, &first, Vec::new(), true);
    let b = run(&topology, &second, Vec::new(), true);
    assert_eq!(a.violations.len(), 1);
    assert_eq!(a.violations, b.violations);
    assert!(a.violations[0].fingerprint.starts_with("sha256:"));
    assert_eq!(a.to_json(), b.to_json());
}

#[test]
fn a_proposed_edge_authorizes_a_dependency_only_without_strict() {
    let topology = resolved(&[(
        "demo:alpha-builds-on-beta",
        "build_depends_on",
        "demo:alpha",
        "demo:beta",
        Some("proposed"),
    )]);
    let mut records = heads();
    records.push(dependency("alpha", "beta", HEAD_ALPHA, T1));

    // Without coverage the dependency is authorized, and the run is UNKNOWN for want of it.
    let lenient = run(&topology, &records, Vec::new(), false);
    assert!(lenient.violations.is_empty(), "{}", lenient.to_json());
    assert_eq!(
        types(&lenient.warnings),
        [
            "incomplete-coverage",
            "missing-observation",
            "missing-observation"
        ]
    );
    assert_eq!(lenient.verdict, Verdict::Unknown, "{}", lenient.to_json());
    assert_eq!(lenient.exit_code(), 3);
    let strict = run(&topology, &records, Vec::new(), true);
    assert_eq!(types(&strict.violations), ["unexpected-edge"]);
    assert_eq!(strict.exit_code(), 1);

    // Under whole coverage the authorized dependency passes.
    let lenient = run(&topology, &records, all_complete(), false);
    assert_eq!(lenient.verdict, Verdict::Pass, "{}", lenient.to_json());
    assert_eq!(lenient.exit_code(), 0);
    let strict = run(&topology, &records, all_complete(), true);
    assert_eq!(types(&strict.violations), ["unexpected-edge"]);
    assert_eq!(strict.exit_code(), 1);
}

#[test]
fn a_build_cycle_names_its_smallest_link_id_as_its_subject() {
    let topology = resolved(&[
        (
            "demo:z-alpha-builds-on-beta",
            "build_depends_on",
            "demo:alpha",
            "demo:beta",
            None,
        ),
        (
            "demo:a-beta-builds-on-alpha",
            "build_depends_on",
            "demo:beta",
            "demo:alpha",
            None,
        ),
    ]);
    let mut records = heads();
    records.push(dependency("alpha", "beta", HEAD_ALPHA, T1));
    records.push(dependency("beta", "alpha", HEAD_BETA, T1));
    let report = run(&topology, &records, Vec::new(), false);
    assert_eq!(types(&report.violations), ["build-cycle"]);
    let cycle = &report.violations[0];
    assert_eq!(cycle.rule, "TS003");
    assert_eq!(cycle.code, "TS003");
    assert!(cycle.gate);
    assert_eq!(cycle.subject, "demo:alpha->demo:beta:build_depends_on");
    assert_eq!(report.kpis["build_cycle_count"], 1);
    assert_eq!(report.exit_code(), 1);
}

#[test]
fn without_observations_the_comparison_does_not_run_and_the_verdict_is_unknown() {
    let topology = resolved(&[]);
    let report = check(&topology, None, true, &LocalPredicates, NOW);
    assert_eq!(report.not_run, ["TS006", "TS017"]);
    assert!(report.violations.is_empty() && report.warnings.is_empty());
    assert!(report.valid);
    assert_eq!(report.verdict, Verdict::Unknown);
    assert_eq!(report.exit_code(), 3);
    assert!(!report.counts.contains_key("TS006"));
    assert_eq!(report.counts["TS003"], 0);
}

#[test]
fn a_declared_edge_is_missing_only_under_complete_coverage_of_its_source() {
    let topology = resolved(&[(
        "demo:alpha-builds-on-beta",
        "build_depends_on",
        "demo:alpha",
        "demo:beta",
        None,
    )]);
    // Repository metadata alone observes no system.
    let unobserved = run(&topology, &heads(), Vec::new(), true);
    assert!(unobserved.violations.is_empty(), "{}", unobserved.to_json());
    assert_eq!(
        types(&unobserved.warnings),
        [
            "missing-observation",
            "missing-observation",
            "missing-observation"
        ]
    );
    assert_eq!(
        subjects(&unobserved.warnings),
        ["demo:alpha", "demo:beta", "demo:gamma"]
    );
    assert_eq!(unobserved.exit_code(), 3);

    // alpha read at its head, not whole: the edge's absence is not known.
    let mut partial = all_complete();
    partial[0].complete = false;
    let unproven = run(&topology, &heads(), partial, true);
    assert!(unproven.violations.is_empty(), "{}", unproven.to_json());
    assert_eq!(
        types(&unproven.warnings),
        ["incomplete-coverage", "missing-observation"]
    );
    assert_eq!(
        subjects(&unproven.warnings),
        ["demo:alpha", "demo:alpha->demo:beta:build_depends_on"]
    );
    assert_eq!(unproven.exit_code(), 3);

    let covered = vec![complete("demo:alpha", "alpha", HEAD_ALPHA)];
    let missing = run(&topology, &heads(), covered, true);
    assert_eq!(types(&missing.violations), ["missing-required-edge"]);
    assert_eq!(missing.exit_code(), 1);

    let stale = vec![complete("demo:alpha", "alpha", OLD_ALPHA)];
    let old = run(&topology, &heads(), stale, true);
    assert!(old.violations.is_empty(), "{}", old.to_json());
    assert!(types(&old.warnings).contains(&"stale-evidence".to_string()));
    assert_eq!(old.exit_code(), 3);

    let mut observed = heads();
    observed.push(dependency("alpha", "beta", HEAD_ALPHA, T1));
    let pass = run(&topology, &observed, all_complete(), true);
    assert_eq!(pass.verdict, Verdict::Pass, "{}", pass.to_json());
    assert_eq!(pass.exit_code(), 0);
}

#[test]
fn stale_evidence_is_unknown_and_proves_no_edge() {
    let topology = resolved(&[]);
    let mut records = heads();
    records.push(dependency("alpha", "beta", OLD_ALPHA, T1));
    let others = all_complete().split_off(1);
    let report = run(&topology, &records, others, true);
    assert!(report.violations.is_empty(), "{}", report.to_json());
    assert_eq!(
        types(&report.warnings),
        ["missing-observation", "stale-evidence"]
    );
    assert_eq!(subjects(&report.warnings), ["demo:alpha", "demo:alpha"]);
    assert_eq!(report.verdict, Verdict::Unknown);
    assert_eq!(report.exit_code(), 3);
}

/// Cargo evidence whose repository has no repository observation has no head to be judged
/// against: TS017 `freshness-unknown` for its system, one finding per system, repository and
/// revision; it proves nothing, so the run is UNKNOWN and never FAIL (R23 (12)).
#[test]
fn evidence_without_a_repository_observation_has_unknown_freshness_and_never_fails() {
    let undeclared = resolved(&[]);
    let records = vec![dependency("alpha", "beta", HEAD_ALPHA, T1)];
    let report = run(&undeclared, &records, all_complete(), true);
    assert!(report.violations.is_empty(), "{}", report.to_json());
    let unknown: Vec<_> = report
        .warnings
        .iter()
        .filter(|f| f.finding_type.as_str() == "freshness-unknown")
        .collect();
    assert_eq!(
        unknown
            .iter()
            .map(|f| f.subject.as_str())
            .collect::<Vec<_>>(),
        ["demo:alpha", "demo:beta", "demo:gamma"],
        "{}",
        report.to_json()
    );
    assert_eq!(
        unknown[0].evidence,
        ["cargo:demo:alpha/Cargo.toml/dependencies.beta"]
    );
    assert!(unknown.iter().all(|f| f.code == "TS017" && !f.gate));
    assert_eq!(report.verdict, Verdict::Unknown);
    assert_eq!(report.exit_code(), 3);

    let declared = resolved(&[(
        "demo:alpha-builds-on-beta",
        "build_depends_on",
        "demo:alpha",
        "demo:beta",
        None,
    )]);
    let unjudged = run(&declared, &[], all_complete(), true);
    assert!(unjudged.violations.is_empty(), "{}", unjudged.to_json());
    assert_eq!(unjudged.exit_code(), 3);
}

/// A system read at its head but not whole gets one TS017 `incomplete-coverage` finding naming
/// the counts that make it so, and the run is at best UNKNOWN (R23 (10)).
#[test]
fn incomplete_coverage_names_the_counts_that_make_it_so() {
    let topology = resolved(&[(
        "demo:alpha-builds-on-beta",
        "build_depends_on",
        "demo:alpha",
        "demo:beta",
        None,
    )]);
    let mut records = heads();
    records.push(dependency("alpha", "beta", HEAD_ALPHA, T1));
    let mut coverage = all_complete();
    coverage[0].complete = false;
    coverage[0].gaps = [("unexamined".to_string(), 3), ("unresolved".to_string(), 1)]
        .into_iter()
        .collect();
    let report = run(&topology, &records, coverage, true);
    assert!(report.violations.is_empty(), "{}", report.to_json());
    assert_eq!(types(&report.warnings), ["incomplete-coverage"]);
    let finding = &report.warnings[0];
    assert_eq!(finding.subject, "demo:alpha");
    assert_eq!(finding.code, "TS017");
    assert_eq!(finding.observed, "unexamined 3, unresolved 1");
    assert!(
        finding.message.contains("unexamined 3, unresolved 1"),
        "{}",
        finding.message
    );
    assert_eq!(report.verdict, Verdict::Unknown);
    assert_eq!(report.exit_code(), 3);
}
