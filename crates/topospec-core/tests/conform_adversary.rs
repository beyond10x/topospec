//! Adversarial cases of `topospec_core::conform` against design § 10.5 (PASS needs sufficient
//! evidence and coverage), § 18.2 (zero violations under incomplete coverage is no success),
//! § 9.2 TS006 (manifest, lockfile or import evidence) and the KPI catalogue's
//! `build_cycle_count` (findings of TS003).

use topospec_core::conform::{Coverage, Evidence, Report, Verdict, check};
use topospec_core::graph::LocalPredicates;
use topospec_core::load::load_str;
use topospec_core::observe::{Observation, ObservationSet};
use topospec_core::resolve::{Resolved, resolve};

const HEAD_ALPHA: &str = "a000000000000000000000000000000000000001";
const HEAD_BETA: &str = "b000000000000000000000000000000000000001";
const HEAD_GAMMA: &str = "c000000000000000000000000000000000000001";
/// The time of a run, 2026-11-30T12:00:00Z; these topologies declare no exception.
const NOW: i64 = 1_796_040_000;
const T1: &str = "2026-11-30T12:00:00Z";

/// Three systems bound to their repositories, the relationships `(id, type, source, target)`
/// and the policies given as YAML flow mappings.
fn resolved(relationships: &[(&str, &str, &str, &str)], policies: &[&str]) -> Resolved {
    let mut text = String::from("schema: topospec/0.1\necosystem:\n  id: demo\nsystems:\n");
    for name in ["alpha", "beta", "gamma"] {
        text.push_str(&format!(
            "  - {{id: demo:{name}, kind: library, domain: systems, lifecycle: experimental, owner: demo:o, purpose: Work, bindings: [{{id: demo:{name}/repository, kind: repository, locator: https://github.com/example-org/{name}}}]}}\n"
        ));
    }
    if !relationships.is_empty() {
        text.push_str("relationships:\n");
        for (id, edge_type, source, target) in relationships {
            text.push_str(&format!(
                "  - {{id: {id}, type: {edge_type}, source: {{kind: system, id: {source}}}, target: {{kind: system, id: {target}}}}}\n"
            ));
        }
    }
    if !policies.is_empty() {
        text.push_str("policies:\n");
        for policy in policies {
            text.push_str(&format!("  - {policy}\n"));
        }
    }
    let topology = load_str(&text).unwrap_or_else(|d| panic!("does not load: {d:?}\n{text}"));
    resolve(&topology).unwrap_or_else(|d| panic!("does not resolve: {d:?}\n{text}"))
}

fn repository(name: &str, revision: &str) -> String {
    format!(
        r#"{{"id": "github:demo:{name}/repository", "subject": {{"kind": "system", "id": "demo:{name}"}},
  "assertion": {{"type": "repository", "binding": "demo:{name}/repository", "locator": "https://github.com/example-org/{name}",
    "repository": "example-org/{name}", "visibility": "public", "archived": false, "default_branch": "main"}},
  "source": "https://github.com/example-org/{name}", "revision": "{revision}", "collector": "topospec-github@0.1.0",
  "observed_at": "{T1}", "confidence": "exact-api", "attribution": "exact"}}"#
    )
}

fn dependency(from: &str, to: &str, revision: &str) -> String {
    format!(
        r#"{{"id": "cargo:demo:{from}/Cargo.toml/dependencies.{to}", "subject": {{"kind": "system", "id": "demo:{from}"}},
  "assertion": {{"type": "build_depends_on", "target": "demo:{to}", "path": "Cargo.toml", "locator": "dependencies.{to}",
    "package": "{from}", "dependency": "{to}", "source": {{"git": "https://github.com/example-org/{to}"}}, "conditions": []}},
  "source": "https://github.com/example-org/{from}", "revision": "{revision}", "collector": "topospec-cargo@0.1.0",
  "observed_at": "{T1}", "confidence": "exact-manifest", "attribution": "exact"}}"#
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

fn heads() -> Vec<String> {
    vec![
        repository("alpha", HEAD_ALPHA),
        repository("beta", HEAD_BETA),
        repository("gamma", HEAD_GAMMA),
    ]
}

fn coverage(name: &str, revision: &str, complete: bool) -> Coverage {
    Coverage {
        system: format!("demo:{name}"),
        source: Some(format!("https://github.com/example-org/{name}")),
        revision: Some(revision.to_string()),
        complete,
        gaps: Default::default(),
    }
}

fn run(resolved: &Resolved, records: &[String], coverage: Vec<Coverage>, strict: bool) -> Report {
    let evidence = Evidence {
        observations: observations(records),
        coverage,
    };
    check(resolved, Some(&evidence), strict, &LocalPredicates, NOW)
}

/// A repository observation of the GitHub adapter says nothing about a system's dependencies, so
/// TS006 has no manifest evidence to judge (§ 9.2) and the run has no sufficient evidence for PASS
/// (§ 10.5). Without any observation the same comparison is `not_run` and UNKNOWN (R23 (5)).
#[test]
fn repository_metadata_alone_is_no_evidence_of_dependencies() {
    let topology = resolved(&[], &[]);
    let report = run(&topology, &heads(), Vec::new(), true);
    assert_ne!(
        report.verdict,
        Verdict::Pass,
        "no manifest of any system was read, yet: {}",
        report.to_json()
    );
    assert_eq!(report.exit_code(), 3, "{}", report.to_json());
}

/// Every system's manifests read at its head, every declared dependency observed, but alpha's
/// read left dependencies `unexamined`, `unresolved` or `ambiguous` (`complete: false`): an
/// undeclared dependency behind one of them is not seen, so zero unexpected edges is a zero
/// under incomplete coverage, which § 18.2 says is no success and § 10.5 says is no PASS.
#[test]
fn zero_violations_under_incomplete_coverage_is_not_pass() {
    let topology = resolved(
        &[(
            "demo:alpha-builds-on-beta",
            "build_depends_on",
            "demo:alpha",
            "demo:beta",
        )],
        &[],
    );
    let mut records = heads();
    records.push(dependency("alpha", "beta", HEAD_ALPHA));
    let covered = vec![
        coverage("alpha", HEAD_ALPHA, false),
        coverage("beta", HEAD_BETA, true),
        coverage("gamma", HEAD_GAMMA, true),
    ];
    let report = run(&topology, &records, covered, true);
    assert!(report.violations.is_empty(), "{}", report.to_json());
    assert_eq!(
        report.verdict,
        Verdict::Unknown,
        "alpha's evidence is not whole: {}",
        report.to_json()
    );
    assert_eq!(report.exit_code(), 3);
}

/// `build_cycle_count` is "Findings of TS003" (`kpis/catalogue.yaml`). A `graph: acyclic` policy
/// over the build edges and `generated_from`, as the b10x fixture's `b10x:acyclic-build` (R15
/// (6)), reports a finding with `code: TS003` in the same answer whose KPI says 0.
#[test]
fn build_cycle_count_counts_every_ts003_finding_of_the_answer() {
    let topology = resolved(
        &[
            (
                "demo:alpha-builds-on-beta",
                "build_depends_on",
                "demo:alpha",
                "demo:beta",
            ),
            (
                "demo:beta-generated-from-alpha",
                "generated_from",
                "demo:beta",
                "demo:alpha",
            ),
        ],
        &[
            "{id: demo:acyclic-build, select: {edge_types: [build_depends_on, generated_from]}, assert: {graph: acyclic}, severity: error, mode: report, explanation: No build cycle.}",
        ],
    );
    let report = check(&topology, None, false, &LocalPredicates, NOW);
    let ts003 = report
        .violations
        .iter()
        .chain(&report.warnings)
        .filter(|f| f.code == "TS003")
        .count();
    assert_eq!(ts003, 1, "{}", report.to_json());
    assert_eq!(
        report.kpis["build_cycle_count"],
        ts003 as u64,
        "{}",
        report.to_json()
    );
}
