//! Tests of `topospec_core::approval` and of the exceptions, approvals and approval rules the
//! loader reads (design § 22 R31, `docs/policy.md` "Exceptions and approvals", `docs/change.md`
//! "Approvals"): the defects of each record are TS-SCHEMA, TS-ID-CHARS, TS001 or TS002; an
//! exception needs the approvals its ecosystem's rule names and an expiry after now (TS015); an
//! operation of a change needs the approvals the rule for its kind names (TS013); an approval
//! counts at the digest of its subject and when given by the time of the run (and the expiry);
//! `topospec check --strict` fails on each TS015 finding (R31 (11)).

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use serde_json::Value;
use sha2::{Digest, Sha256};
use topospec_core::approval::{self, TS013, TS015, parse_time};
use topospec_core::change::{self, apply};
use topospec_core::conform::{self, Verdict};
use topospec_core::graph::LocalPredicates;
use topospec_core::lifecycle::Finding;
use topospec_core::load::load_str;
use topospec_core::project::GraphDocument;
use topospec_core::resolve::{Resolved, resolve};

/// 2026-11-30T12:00:00Z.
const NOW: i64 = 1_796_040_000;

/// Two systems of two owners, an edge from one to the other's contract and one to its capability,
/// an alias and a policy; `rules` is indented under `ecosystem:`, `rest` follows the policies at the
/// top level.
fn topology(rules: &str, rest: &str) -> String {
    format!(
        "schema: topospec/0.1
ecosystem:
  id: demo
{rules}systems:
  - id: demo:alpha
    kind: library
    domain: systems
    lifecycle: validated
    owner: demo:maintainers
    purpose: Hold the parts
    bindings:
      - {{id: demo:alpha/repository, kind: repository, locator: https://example.org/alpha}}
  - id: demo:beta
    kind: runtime
    domain: systems
    lifecycle: incubating
    owner: demo:stewards
    purpose: Run the parts
    contracts:
      - {{id: demo:beta/api, kind: package_api, stability: stable, reference: beta@1}}
    capabilities:
      - {{id: demo:beta/run, context: execution}}
aliases:
  - {{name: alpha, target: demo:alpha}}
relationships:
  - id: demo:alpha-uses-beta
    type: uses_contract
    source: {{kind: system, id: demo:alpha}}
    target: {{kind: contract, id: demo:beta/api}}
  - id: demo:alpha-needs-run
    type: requires_capability
    source: {{kind: system, id: demo:alpha}}
    target: {{kind: capability, id: demo:beta/run}}
policies:
  - id: demo:acyclic
    select: {{edge_types: [build_depends_on]}}
    assert: {{graph: acyclic}}
    severity: error
    mode: report
    explanation: No build cycle
{rest}"
    )
}

const OWNERS: &str = "  approval_rules:
    - {subject: exception, approvers: [{role: owner_of_each_affected_system}]}
    - {subject: transition, approvers: [{role: owner_of_each_affected_system}]}
    - {subject: change, approvers: [{role: owner_of_each_affected_system}]}
";

/// One exception of `scope`, expiring at `expiry`, referencing `refs`, and the approvals
/// `approvals` (each `(id, approver, subject id, revision)`; the revision `DIGEST` stands for the
/// digest of the subject, filled in by [`digested`]), each given at 2026-11-30T00:00:00Z.
fn exception(
    scope: &str,
    expiry: &str,
    refs: &str,
    approvals: &[(&str, &str, &str, &str)],
) -> String {
    let mut text = format!(
        "exceptions:
  - id: demo:x
    policy_id: demo:acyclic
    scope: {scope}
    rationale: Planned
    approval: [{refs}]
    created_revision: r1
    expiry: {expiry}
"
    );
    if !approvals.is_empty() {
        text.push_str("approvals:\n");
        for (id, approver, subject, revision) in approvals {
            text.push_str(&format!(
                "  - {{id: {id}, approver: {approver}, subject: {{kind: exception, id: {subject}}}, revision: {revision}, approved_at: 2026-11-30T00:00:00Z}}\n"
            ));
        }
    }
    text
}

/// `text` with each approval revision `DIGEST` replaced by the digest of the exception its subject
/// names, as `approval::exception_digest` computes it over the exception `text` declares.
fn digested(text: &str) -> String {
    let topology = load_str(text).unwrap_or_else(|d| panic!("the topology loads: {d:?}"));
    let mut out = text.to_string();
    for e in &topology.exceptions {
        out = out.replace(
            &format!("id: {}}}, revision: DIGEST", e.id),
            &format!(
                "id: {}}}, revision: {}",
                e.id,
                approval::exception_digest(e)
            ),
        );
    }
    out
}

/// `text`, its approval revisions [`digested`], loaded and resolved.
fn resolved(text: &str) -> Resolved {
    let text = digested(text);
    resolve(&load_str(&text).unwrap_or_else(|d| panic!("the topology loads: {d:?}")))
        .unwrap_or_else(|d| panic!("the topology resolves: {d:?}"))
}

fn lines(findings: &[Finding]) -> Vec<String> {
    findings.iter().map(ToString::to_string).collect()
}

/// The loader's and the resolver's findings for `text`, each line.
fn refused(text: &str) -> Vec<String> {
    let found = match load_str(text) {
        Ok(topology) => match resolve(&topology) {
            Ok(_) => panic!("loaded and resolved: {text}"),
            Err(found) => found,
        },
        Err(found) => found,
    };
    found.iter().map(ToString::to_string).collect()
}

fn starts(found: &[String], prefix: &str) -> bool {
    found.iter().any(|line| line.starts_with(prefix))
}

#[test]
fn a_utc_time_is_read_to_the_second_and_anything_else_is_not() {
    assert_eq!(parse_time("1970-01-01T00:00:00Z"), Some(0));
    assert_eq!(parse_time("2026-11-30T12:00:00Z"), Some(NOW));
    assert_eq!(parse_time("2000-02-29T23:59:59Z"), Some(951_868_799));
    assert_eq!(parse_time("1969-12-31T23:59:59Z"), Some(-1));
    for text in [
        "2026-11-30",
        "2026-11-30T12:00:00",
        "2026-11-30T12:00:00+01:00",
        "2026-11-30T12:00:00.5Z",
        "2026-13-01T00:00:00Z",
        "2026-11-31T00:00:00Z",
        "2100-02-29T00:00:00Z",
        "2026-11-30T24:00:00Z",
        "2026-11-30T12:60:00Z",
        "2026-11-30T12:00:60Z",
        "2026-1x-30T12:00:00Z",
        "+026-11-30T12:00:00Z",
    ] {
        assert_eq!(parse_time(text), None, "{text}");
    }
}

#[test]
fn a_topology_without_rules_exceptions_or_approvals_keeps_its_canonical_form() {
    let topology = load_str(&topology("", "")).expect("loads");
    let json = topology.canonical_json();
    for key in ["approval_rules", "exceptions", "approvals"] {
        assert!(!json.contains(&format!("\"{key}\"")), "{key} in {json}");
    }
}

#[test]
fn the_canonical_form_does_not_depend_on_the_order_of_rules_approvers_and_records() {
    let a = topology(
        "  approval_rules:\n    - {subject: change, approvers: [{owner: demo:board}, {role: owner_of_each_affected_system}]}\n    - {subject: exception, approvers: [{role: owner_of_each_affected_system}]}\n",
        &exception(
            "{kind: system, id: demo:alpha}",
            "2099-01-01T00:00:00Z",
            "demo:b, demo:a",
            &[
                ("demo:b", "demo:board", "demo:x", "r1"),
                ("demo:a", "demo:maintainers", "demo:x", "r1"),
            ],
        ),
    );
    let b = topology(
        "  approval_rules:\n    - {subject: exception, approvers: [{role: owner_of_each_affected_system}]}\n    - {subject: change, approvers: [{role: owner_of_each_affected_system}, {owner: demo:board}]}\n",
        &exception(
            "{kind: system, id: demo:alpha}",
            "2099-01-01T00:00:00Z",
            "demo:a, demo:b",
            &[
                ("demo:a", "demo:maintainers", "demo:x", "r1"),
                ("demo:b", "demo:board", "demo:x", "r1"),
            ],
        ),
    );
    let (a, b) = (
        load_str(&a).expect("a loads"),
        load_str(&b).expect("b loads"),
    );
    assert_eq!(a.digest(), b.digest());
    assert_ne!(
        a.digest(),
        load_str(&topology("", "")).expect("loads").digest()
    );
}

#[test]
fn an_approved_unexpired_exception_has_no_finding() {
    let text = topology(
        OWNERS,
        &exception(
            "{kind: system, id: alpha}",
            "2026-11-30T12:00:01Z",
            "demo:a",
            &[("demo:a", "demo:maintainers", "demo:x", "DIGEST")],
        ),
    );
    assert_eq!(
        lines(&approval::exceptions(&resolved(&text), NOW)),
        Vec::<String>::new()
    );
}

#[test]
fn an_exception_expires_at_its_expiry_and_needs_no_approval_without_a_rule() {
    let text = topology(
        "",
        &exception(
            "{kind: system, id: demo:alpha}",
            "2026-11-30T12:00:00Z",
            "",
            &[],
        ),
    );
    let found = lines(&approval::exceptions(&resolved(&text), NOW));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].starts_with(
            "TS015 $.exceptions[demo:x].expiry: exception `demo:x` expired at 2026-11-30T12:00:00Z"
        ),
        "{found:?}"
    );
    assert!(approval::exceptions(&resolved(&text), NOW - 1).is_empty());
}

/// The topology of the cases below: the exception `demo:x` of `demo:alpha` and a second one,
/// `demo:y` of `demo:beta`, with the approvals `approvals`.
fn two_exceptions(refs: &str, approvals: &[(&str, &str, &str, &str)]) -> String {
    let text = exception(
        "{kind: system, id: demo:alpha}",
        "2099-01-01T00:00:00Z",
        refs,
        approvals,
    )
    .replacen(
        "approvals:\n",
        "  - {id: demo:y, policy_id: demo:acyclic, scope: {kind: system, id: demo:beta}, rationale: Other, approval: [], created_revision: r1, expiry: 2099-01-01T00:00:00Z}\napprovals:\n",
        1,
    );
    topology(OWNERS, &text)
}

/// Only an approval the exception references, of this exception, at its digest, by the owner
/// counts. Its created revision, the revision the author wrote, is not its digest.
#[test]
fn only_the_owners_approval_of_the_exception_at_its_digest_counts() {
    let digest = {
        let text = digested(&two_exceptions(
            "demo:a",
            &[("demo:a", "demo:maintainers", "demo:x", "r1")],
        ));
        let topology = load_str(&text).expect("loads");
        approval::exception_digest(&topology.exceptions[0])
    };
    let cases = [
        (
            "nothing referenced",
            two_exceptions("", &[("demo:a", "demo:maintainers", "demo:x", "DIGEST")]),
        ),
        (
            "another owner",
            two_exceptions("demo:a", &[("demo:a", "demo:stewards", "demo:x", "DIGEST")]),
        ),
        (
            "another revision",
            two_exceptions("demo:a", &[("demo:a", "demo:maintainers", "demo:x", "r0")]),
        ),
        (
            "its created revision",
            two_exceptions("demo:a", &[("demo:a", "demo:maintainers", "demo:x", "r1")]),
        ),
        (
            "another exception",
            two_exceptions(
                "demo:a",
                &[("demo:a", "demo:maintainers", "demo:y", "DIGEST")],
            ),
        ),
    ];
    let approved = lines(&approval::exceptions(
        &resolved(&two_exceptions(
            "demo:a",
            &[("demo:a", "demo:maintainers", "demo:x", "DIGEST")],
        )),
        NOW,
    ));
    assert!(
        !approved
            .iter()
            .any(|l| l.starts_with("TS015 $.exceptions[demo:x]")),
        "{approved:?}"
    );
    for (name, text) in cases {
        let found = lines(&approval::exceptions(&resolved(&text), NOW));
        let wanted: Vec<&String> = found
            .iter()
            .filter(|l| l.starts_with("TS015 $.exceptions[demo:x].approval: "))
            .collect();
        assert_eq!(wanted.len(), 1, "{name}: {found:?}");
        assert!(
            wanted[0].contains(&format!("no approval by `demo:maintainers`, the owner of `demo:alpha`, whose subject is `{{kind: exception, id: demo:x}}` and revision the exception's digest `{digest}`, given by the time of the run and by its expiry")),
            "{name}: {found:?}"
        );
    }
}

/// The digest of an exception is `sha256:` and the hex SHA-256 of its canonical JSON without its
/// `approval` list: keys in byte order, no white space, each value as written.
#[test]
fn the_digest_of_an_exception_is_that_of_its_fields_without_its_approvals() {
    let text = topology(
        OWNERS,
        &exception(
            "{kind: system, id: alpha}",
            "2099-01-01T00:00:00Z",
            "demo:a",
            &[("demo:a", "demo:maintainers", "demo:x", "r1")],
        ),
    );
    let loaded = load_str(&text).expect("loads");
    let canonical = r#"{"created_revision":"r1","expiry":"2099-01-01T00:00:00Z","id":"demo:x","policy_id":"demo:acyclic","rationale":"Planned","scope":{"id":"alpha","kind":"system"}}"#;
    let mut expected = String::from("sha256:");
    for byte in Sha256::digest(canonical.as_bytes()) {
        expected.push_str(&format!("{byte:02x}"));
    }
    assert_eq!(approval::exception_digest(&loaded.exceptions[0]), expected);
}

/// Editing any field of an exception but its approval list takes the approval given at its digest
/// away; adding an approval to the list keeps it.
#[test]
fn editing_an_exception_invalidates_its_approval() {
    let approved = digested(&topology(
        OWNERS,
        &exception(
            "{kind: system, id: demo:alpha}",
            "2099-01-01T00:00:00Z",
            "demo:a",
            &[("demo:a", "demo:maintainers", "demo:x", "DIGEST")],
        ),
    ));
    assert!(approval::exceptions(&resolved(&approved), NOW).is_empty());
    for (name, from, to) in [
        (
            "expiry",
            "expiry: 2099-01-01T00:00:00Z",
            "expiry: 2099-06-01T00:00:00Z",
        ),
        ("rationale", "rationale: Planned", "rationale: Planned long"),
        (
            "created revision",
            "created_revision: r1",
            "created_revision: r2",
        ),
        (
            "scope",
            "scope: {kind: system, id: demo:alpha}",
            "scope: {kind: system, id: alpha}",
        ),
    ] {
        assert_eq!(approved.matches(from).count(), 1, "{name}");
        let edited = approved.replacen(from, to, 1);
        let found = lines(&approval::exceptions(&resolved(&edited), NOW));
        assert!(
            found.len() == 1 && found[0].starts_with("TS015 $.exceptions[demo:x].approval: "),
            "{name}: {found:?}"
        );
    }
    let more = approved
        .replacen("approval: [demo:a]", "approval: [demo:a, demo:b]", 1)
        .replacen(
            "approvals:\n",
            "approvals:\n  - {id: demo:b, approver: demo:stewards, subject: {kind: exception, id: demo:x}, revision: r0, approved_at: 2026-11-30T00:00:00Z}\n",
            1,
        );
    assert!(approval::exceptions(&resolved(&more), NOW).is_empty());
}

/// An approval given after the time of the run, or after the exception's expiry, does not count;
/// one given at the time of the run does.
#[test]
fn an_approval_given_after_the_run_or_after_the_expiry_does_not_count() {
    let at = |expiry: &str, approved_at: &str| {
        topology(
            OWNERS,
            &exception(
                "{kind: system, id: demo:alpha}",
                expiry,
                "demo:a",
                &[("demo:a", "demo:maintainers", "demo:x", "DIGEST")],
            )
            .replace(
                "approved_at: 2026-11-30T00:00:00Z",
                &format!("approved_at: {approved_at}"),
            ),
        )
    };
    let paths = |text: &str| -> Vec<String> {
        approval::exceptions(&resolved(text), NOW)
            .iter()
            .map(|f| f.path.clone())
            .collect()
    };
    let approval = "$.exceptions[demo:x].approval".to_string();
    let expiry = "$.exceptions[demo:x].expiry".to_string();
    assert_eq!(
        paths(&at("2099-01-01T00:00:00Z", "2026-11-30T12:00:00Z")),
        Vec::<String>::new(),
        "at the time of the run"
    );
    assert_eq!(
        paths(&at("2099-01-01T00:00:00Z", "2026-11-30T12:00:01Z")),
        std::slice::from_ref(&approval),
        "a second after the time of the run"
    );
    assert_eq!(
        paths(&at("2026-06-01T00:00:00Z", "2026-06-01T00:00:00Z")),
        std::slice::from_ref(&expiry),
        "at the expiry, which has passed"
    );
    assert_eq!(
        paths(&at("2026-06-01T00:00:00Z", "2026-06-01T00:00:01Z")),
        [approval, expiry],
        "after the expiry, which has passed"
    );
}

/// An exception both expired and without its approval has two findings: the approval's, then the
/// expiry's, sorted by code, path and message as the validate command prints them.
#[test]
fn an_expired_unapproved_exception_reports_its_approval_then_its_expiry() {
    let text = topology(
        OWNERS,
        &exception(
            "{kind: system, id: demo:alpha}",
            "2026-01-01T00:00:00Z",
            "",
            &[],
        ),
    );
    let found = lines(&approval::exceptions(&resolved(&text), NOW));
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        found[0].starts_with("TS015 $.exceptions[demo:x].approval: exception `demo:x` has no approval by `demo:maintainers`"),
        "{found:?}"
    );
    assert!(
        found[1].starts_with(
            "TS015 $.exceptions[demo:x].expiry: exception `demo:x` expired at 2026-01-01T00:00:00Z"
        ),
        "{found:?}"
    );
}

/// The approvers a list of findings names, in order.
fn approvers_of(found: &[String]) -> Vec<&str> {
    found
        .iter()
        .map(|l| {
            l.split("no approval by ")
                .nth(1)
                .expect("an approver")
                .split(" whose")
                .next()
                .expect("a who")
        })
        .collect()
}

/// An exception for an edge affects the systems at both ends, a contract standing for its
/// provider; a named owner is required beside them.
#[test]
fn an_edge_exception_needs_the_owners_of_both_ends_and_a_named_owner() {
    let rules = "  approval_rules:\n    - {subject: exception, approvers: [{role: owner_of_each_affected_system}, {owner: demo:board}]}\n";
    let text = topology(
        rules,
        &exception(
            "{kind: relationship, id: demo:alpha-uses-beta}",
            "2099-01-01T00:00:00Z",
            "",
            &[],
        ),
    );
    let found = lines(&approval::exceptions(&resolved(&text), NOW));
    assert_eq!(
        approvers_of(&found),
        [
            "`demo:board`, whom the rule names,",
            "`demo:maintainers`, the owner of `demo:alpha`,",
            "`demo:stewards`, the owner of `demo:beta`,",
        ],
        "{found:?}"
    );
    let approved = topology(
        rules,
        &exception(
            "{kind: relationship, id: demo:alpha-uses-beta}",
            "2099-01-01T00:00:00Z",
            "demo:a, demo:b, demo:c",
            &[
                ("demo:a", "demo:board", "demo:x", "DIGEST"),
                ("demo:b", "demo:maintainers", "demo:x", "DIGEST"),
                ("demo:c", "demo:stewards", "demo:x", "DIGEST"),
            ],
        ),
    );
    assert!(approval::exceptions(&resolved(&approved), NOW).is_empty());
}

/// A capability end of an edge stands for the system that provides it: an exception for an edge
/// to `demo:beta`'s capability needs `demo:beta`'s owner beside the source's.
#[test]
fn a_capability_end_stands_for_its_provider() {
    let text = topology(
        OWNERS,
        &exception(
            "{kind: relationship, id: demo:alpha-needs-run}",
            "2099-01-01T00:00:00Z",
            "demo:b",
            &[("demo:b", "demo:maintainers", "demo:x", "DIGEST")],
        ),
    );
    let found = lines(&approval::exceptions(&resolved(&text), NOW));
    assert_eq!(
        approvers_of(&found),
        ["`demo:stewards`, the owner of `demo:beta`,"],
        "{found:?}"
    );
    let approved = topology(
        OWNERS,
        &exception(
            "{kind: relationship, id: demo:alpha-needs-run}",
            "2099-01-01T00:00:00Z",
            "demo:b, demo:c",
            &[
                ("demo:b", "demo:maintainers", "demo:x", "DIGEST"),
                ("demo:c", "demo:stewards", "demo:x", "DIGEST"),
            ],
        ),
    );
    assert!(approval::exceptions(&resolved(&approved), NOW).is_empty());
}

#[test]
fn each_defect_of_a_rule_an_exception_or_an_approval_is_refused_where_it_is() {
    let ok_exception = exception(
        "{kind: system, id: demo:alpha}",
        "2099-01-01T00:00:00Z",
        "demo:a",
        &[("demo:a", "demo:maintainers", "demo:x", "r1")],
    );
    let cases: Vec<(&str, String, &str)> = vec![
        (
            "unknown subject kind",
            topology(
                "  approval_rules:\n    - {subject: graduation, approvers: [{role: owner_of_each_affected_system}]}\n",
                "",
            ),
            "TS-SCHEMA $.ecosystem.approval_rules[0].subject: `graduation` is not one of: exception, transition, change",
        ),
        (
            "a kind twice",
            topology(
                "  approval_rules:\n    - {subject: change, approvers: [{owner: demo:a}]}\n    - {subject: change, approvers: [{owner: demo:b}]}\n",
                "",
            ),
            "TS-SCHEMA $.ecosystem.approval_rules[change]: approval rule for `change` is declared 2 times",
        ),
        (
            "no approver",
            topology(
                "  approval_rules:\n    - {subject: change, approvers: []}\n",
                "",
            ),
            "TS-SCHEMA $.ecosystem.approval_rules[0].approvers: must not be empty",
        ),
        (
            "role and owner",
            topology(
                "  approval_rules:\n    - {subject: change, approvers: [{role: owner_of_each_affected_system, owner: demo:a}]}\n",
                "",
            ),
            "TS-SCHEMA $.ecosystem.approval_rules[0].approvers[0]: exactly one of `role` and `owner` is required",
        ),
        (
            "unknown role",
            topology(
                "  approval_rules:\n    - {subject: change, approvers: [{role: owner_of_the_ecosystem}]}\n",
                "",
            ),
            "TS-SCHEMA $.ecosystem.approval_rules[0].approvers[0].role: `owner_of_the_ecosystem` is not one of: owner_of_each_affected_system",
        ),
        (
            "owner not an ID",
            topology(
                "  approval_rules:\n    - {subject: change, approvers: [{owner: demo board}]}\n",
                "",
            ),
            "TS-ID-CHARS $.ecosystem.approval_rules[0].approvers[0].owner: ",
        ),
        (
            "expiry not a time",
            topology(
                OWNERS,
                &ok_exception.replace("2099-01-01T00:00:00Z", "2099-01-01"),
            ),
            "TS-SCHEMA $.exceptions[demo:x].expiry: `2099-01-01` is not a UTC time `YYYY-MM-DDTHH:MM:SSZ`",
        ),
        (
            "approved_at not a time",
            topology(
                OWNERS,
                &ok_exception.replace("2026-11-30T00:00:00Z", "yesterday"),
            ),
            "TS-SCHEMA $.approvals[demo:a].approved_at: `yesterday` is not a UTC time",
        ),
        (
            "scope of a binding",
            topology(
                OWNERS,
                &ok_exception.replace(
                    "{kind: system, id: demo:alpha}",
                    "{kind: binding, id: demo:alpha/repository}",
                ),
            ),
            "TS-SCHEMA $.exceptions[demo:x].scope.kind: `binding` is not one of: system, relationship",
        ),
        (
            "an approval of a change in the topology",
            topology(
                OWNERS,
                &ok_exception.replace(
                    "{kind: exception, id: demo:x}",
                    "{kind: change, id: demo:c}",
                ),
            ),
            "TS-SCHEMA $.approvals[demo:a].subject.kind: `change` is not one of: exception",
        ),
        (
            "unknown policy",
            topology(
                OWNERS,
                &ok_exception.replace("policy_id: demo:acyclic", "policy_id: demo:none"),
            ),
            "TS002 $.exceptions[demo:x].policy_id: policy `demo:none` is not declared",
        ),
        (
            "unknown scope system",
            topology(
                OWNERS,
                &ok_exception.replace("id: demo:alpha}", "id: demo:gamma}"),
            ),
            "TS002 $.exceptions[demo:x].scope: system `demo:gamma` is not declared",
        ),
        (
            "unknown scope relationship",
            topology(
                OWNERS,
                &ok_exception.replace(
                    "{kind: system, id: demo:alpha}",
                    "{kind: relationship, id: demo:none}",
                ),
            ),
            "TS002 $.exceptions[demo:x].scope: relationship `demo:none` is not declared",
        ),
        (
            "unknown approval",
            topology(
                OWNERS,
                &ok_exception.replace("approval: [demo:a]", "approval: [demo:a, demo:z]"),
            ),
            "TS002 $.exceptions[demo:x].approval[demo:z]: approval `demo:z` is not declared",
        ),
        (
            "approval of an unknown exception",
            topology(
                OWNERS,
                &ok_exception.replace(
                    "{kind: exception, id: demo:x}",
                    "{kind: exception, id: demo:w}",
                ),
            ),
            "TS002 $.approvals[demo:a].subject: exception `demo:w` is not declared",
        ),
        (
            "an approval ID that is a system ID",
            topology(
                OWNERS,
                &ok_exception
                    .replace("approval: [demo:a]", "approval: [demo:alpha]")
                    .replace("{id: demo:a,", "{id: demo:alpha,"),
            ),
            "TS001 ",
        ),
        (
            "an exception ID outside the ID characters",
            topology(
                OWNERS,
                &ok_exception.replace("id: demo:x\n", "id: demo x\n"),
            ),
            "TS-ID-CHARS $.exceptions[demo x].id: ",
        ),
    ];
    for (name, text, prefix) in cases {
        let found = refused(&text);
        assert!(
            starts(&found, prefix),
            "{name}: expected `{prefix}`, found {found:?}"
        );
    }
}

/// The change cases: one relocation or transition of `demo:alpha` at the base revision of the
/// topology, with `approvals` (each `(kind, approver, revision)`; `DIGEST` stands for the digest
/// of the change, `BASE` for its base revision), each given at `approved_at`.
fn change_text(
    base: &str,
    operation: &str,
    approvals: &[(&str, &str, &str)],
    approved_at: &str,
) -> String {
    let head = format!(
        "schema: topospec/0.1\nchange:\n  id: demo:c\n  base_revision: {base}\n  actor: demo:maintainers\n  operations:\n{operation}"
    );
    let digest = approval::change_digest(
        &change::load_str(&head).unwrap_or_else(|d| panic!("the change loads: {d:?}")),
    );
    let mut text = head;
    if !approvals.is_empty() {
        text.push_str("  approvals:\n");
        for (index, (kind, approver, revision)) in approvals.iter().enumerate() {
            let revision = match *revision {
                "DIGEST" => digest.as_str(),
                "BASE" => base,
                other => other,
            };
            text.push_str(&format!(
                "    - {{id: demo:c/{index}, approver: {approver}, subject: {{kind: {kind}, id: demo:c}}, revision: {revision}, approved_at: {approved_at}}}\n"
            ));
        }
    }
    text
}

const RELOCATE: &str = "    - {op: relocate, system: alpha, from: https://example.org/alpha, to: https://example.org/moved}\n";
const GRADUATE: &str = "    - {op: transition, system: alpha, to: graduated}\n";

/// The TS013 lines of a change of `operation` with `approvals` given at 2026-11-30T00:00:00Z, at
/// the time `NOW`.
fn change_findings(rules: &str, operation: &str, approvals: &[(&str, &str, &str)]) -> Vec<String> {
    change_findings_at(rules, operation, approvals, "2026-11-30T00:00:00Z")
}

fn change_findings_at(
    rules: &str,
    operation: &str,
    approvals: &[(&str, &str, &str)],
    approved_at: &str,
) -> Vec<String> {
    let resolved = resolved(&topology(rules, ""));
    let base = resolved.topology.digest();
    let change = change::load_str(&change_text(&base, operation, approvals, approved_at))
        .unwrap_or_else(|d| panic!("the change loads: {d:?}"));
    apply(&resolved, &change, &LocalPredicates).expect("the change applies");
    lines(&approval::change(&resolved, &change, NOW))
}

#[test]
fn a_change_needs_the_approval_its_kind_names_at_its_digest() {
    for (operation, kind, other) in [
        (RELOCATE, "change", "transition"),
        (GRADUATE, "transition", "change"),
    ] {
        assert_eq!(
            change_findings(OWNERS, operation, &[(kind, "demo:maintainers", "DIGEST")]),
            Vec::<String>::new()
        );
        assert_eq!(
            change_findings("", operation, &[]),
            Vec::<String>::new(),
            "no rule, no approval"
        );
        for (name, approvals) in [
            ("none", vec![]),
            ("another owner", vec![(kind, "demo:stewards", "DIGEST")]),
            (
                "another revision",
                vec![(kind, "demo:maintainers", "sha256:0")],
            ),
            (
                "its base revision",
                vec![(kind, "demo:maintainers", "BASE")],
            ),
            ("another kind", vec![(other, "demo:maintainers", "DIGEST")]),
        ] {
            let found = change_findings(OWNERS, operation, &approvals);
            assert_eq!(found.len(), 1, "{kind} {name}: {found:?}");
            assert!(
                found[0].starts_with(&format!("{TS013} $.change.operations[0]: the "))
                    && found[0].contains(&format!(" of system `demo:alpha` has no approval by `demo:maintainers`, the owner of `demo:alpha`, whose subject is `{{kind: {kind}, id: demo:c}}` and revision the change's digest `sha256:")),
                "{kind} {name}: {found:?}"
            );
        }
    }
}

/// The digest of a change is `sha256:` and the hex SHA-256 of the canonical JSON of the change
/// without its approvals: `id`, `base_revision`, `actor` and `operations` in their order, each
/// operation with its `op` and its fields as written.
#[test]
fn the_digest_of_a_change_is_that_of_the_change_without_its_approvals() {
    let text = change_text(
        "sha256:b",
        &format!("{RELOCATE}{GRADUATE}"),
        &[("change", "demo:maintainers", "r")],
        "2026-11-30T00:00:00Z",
    );
    let loaded = change::load_str(&text).expect("loads");
    let canonical = r#"{"actor":"demo:maintainers","base_revision":"sha256:b","id":"demo:c","operations":[{"from":"https://example.org/alpha","op":"relocate","system":"alpha","to":"https://example.org/moved"},{"op":"transition","system":"alpha","to":"graduated"}]}"#;
    let mut expected = String::from("sha256:");
    for byte in Sha256::digest(canonical.as_bytes()) {
        expected.push_str(&format!("{byte:02x}"));
    }
    assert_eq!(approval::change_digest(&loaded), expected);
}

/// An approval at the digest of one change does not approve an edited one: another target, the
/// operations in another order, or another actor.
#[test]
fn editing_a_change_invalidates_its_approvals() {
    let resolved = resolved(&topology(OWNERS, ""));
    let base = resolved.topology.digest();
    let both = format!("{RELOCATE}{GRADUATE}");
    let approved = change_text(
        &base,
        &both,
        &[
            ("change", "demo:maintainers", "DIGEST"),
            ("transition", "demo:maintainers", "DIGEST"),
        ],
        "2026-11-30T00:00:00Z",
    );
    let findings = |text: &str| {
        let change = change::load_str(text).unwrap_or_else(|d| panic!("loads: {d:?}"));
        lines(&approval::change(&resolved, &change, NOW))
    };
    assert_eq!(findings(&approved), Vec::<String>::new());
    let reordered = approved.replacen(&both, &format!("{GRADUATE}{RELOCATE}"), 1);
    for (name, edited) in [
        (
            "target",
            approved.replacen(
                "to: https://example.org/moved",
                "to: https://example.org/elsewhere",
                1,
            ),
        ),
        ("order", reordered),
        (
            "actor",
            approved.replacen("actor: demo:maintainers", "actor: demo:stewards", 1),
        ),
    ] {
        assert_ne!(edited, approved, "{name}");
        assert_eq!(
            findings(&edited).len(),
            2,
            "{name}: {:?}",
            findings(&edited)
        );
    }
}

/// An approval of a change given after the time of the run does not count.
#[test]
fn a_change_approval_given_after_the_run_does_not_count() {
    let approvals = [("transition", "demo:maintainers", "DIGEST")];
    assert_eq!(
        change_findings_at(OWNERS, GRADUATE, &approvals, "2026-11-30T12:00:00Z"),
        Vec::<String>::new()
    );
    let found = change_findings_at(OWNERS, GRADUATE, &approvals, "2026-11-30T12:00:01Z");
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].starts_with("TS013 $.change.operations[0]: "),
        "{found:?}"
    );
}

/// Each operation is judged on its own, by the owner at the base: a transition and a relocation
/// in one change need one approval of each kind.
#[test]
fn each_operation_of_a_change_needs_its_own_kind_of_approval() {
    let both = format!("{RELOCATE}{GRADUATE}");
    let found = change_findings(OWNERS, &both, &[("change", "demo:maintainers", "DIGEST")]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].starts_with("TS013 $.change.operations[1]: the transition"),
        "{found:?}"
    );
    let named =
        "  approval_rules:\n    - {subject: transition, approvers: [{owner: demo:board}]}\n";
    let found = change_findings(
        named,
        GRADUATE,
        &[("transition", "demo:maintainers", "DIGEST")],
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("`demo:board`, whom the rule names,"),
        "{found:?}"
    );
}

#[test]
fn each_defect_of_a_change_files_approvals_is_refused() {
    let approval = |subject: &str, id: &str| {
        format!(
            "    - {{id: {id}, approver: demo:maintainers, subject: {subject}, revision: r, approved_at: 2026-11-30T00:00:00Z}}\n"
        )
    };
    let head = format!(
        "schema: topospec/0.1\nchange:\n  id: demo:c\n  base_revision: r\n  actor: demo:maintainers\n  operations:\n{GRADUATE}  approvals:\n"
    );
    for (name, text, prefix) in [
        (
            "an exception's approval",
            format!(
                "{head}{}",
                approval("{kind: exception, id: demo:x}", "demo:a")
            ),
            "TS-SCHEMA $.change.approvals[demo:a].subject.kind: `exception` is not one of: transition, change",
        ),
        (
            "an ID twice",
            format!(
                "{head}{}{}",
                approval("{kind: change, id: demo:c}", "demo:a"),
                approval("{kind: transition, id: demo:c}", "demo:a")
            ),
            "TS001 $.change.approvals[demo:a]: ID `demo:a` is declared 2 times",
        ),
        (
            "an approver outside the ID characters",
            format!(
                "{head}{}",
                approval("{kind: change, id: demo:c}", "demo:a")
                    .replace("demo:maintainers", "demo maintainers")
            ),
            "TS-ID-CHARS $.change.approvals[demo:a].approver: ",
        ),
    ] {
        let found: Vec<String> = match change::load_str(&text) {
            Ok(change) => panic!("{name}: loaded {change:?}"),
            Err(found) => found.iter().map(ToString::to_string).collect(),
        };
        assert!(
            starts(&found, prefix),
            "{name}: expected `{prefix}`, found {found:?}"
        );
    }
}

/// Every TS013 and TS015 finding names its code; the codes are those of design § 9.2.
#[test]
fn the_codes_are_those_of_the_invariant_catalog() {
    let design = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/design/topospec-v0.1.md"),
    )
    .expect("the design reads");
    assert!(design.contains("| TS013 | Lifecycle transitions authorized |"));
    assert!(design.contains("| TS015 | Exceptions authorized and unexpired |"));
    assert_eq!((TS013, TS015), ("TS013", "TS015"));
}

/// The fields the loader reads of an exception, an approval and an approval rule are the fields
/// of the ESS model (design § 22 R14 (14)), `id` being the identity.
#[test]
fn every_field_the_loader_reads_of_the_records_is_a_field_of_the_model() {
    let text = topology(
        "  approval_rules:\n    - {subject: exception, approvers: [{role: owner_of_each_affected_system}]}\n",
        &exception(
            "{kind: system, id: demo:alpha}",
            "2099-01-01T00:00:00Z",
            "demo:a",
            &[("demo:a", "demo:maintainers", "demo:x", "r1")],
        ),
    );
    let topology = serde_json::to_value(load_str(&text).expect("loads")).expect("serializes");
    let keys = |value: &Value| -> BTreeSet<String> {
        value
            .as_object()
            .expect("an object")
            .keys()
            .filter(|k| k.as_str() != "id")
            .cloned()
            .collect()
    };
    let inspect = |name: &str| -> Value {
        let output = Command::new("ess")
            .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec"))
            .args([
                "specify",
                "inspect",
                "--path",
                ".",
                "--format",
                "json",
                "--strict-requires",
                name,
            ])
            .output()
            .expect("the `ess` CLI runs");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&output.stdout).expect("JSON")
    };
    for (entity, read, identity) in [
        (
            "topospec.policy.Exception",
            &topology["exceptions"][0],
            "exception_id",
        ),
        (
            "topospec.policy.Approval",
            &topology["approvals"][0],
            "approval_id",
        ),
    ] {
        let ir = inspect(entity);
        let model: BTreeSet<String> = ir["entities"]["fields"]
            .as_array()
            .expect("fields")
            .iter()
            .map(|f| f["name"].as_str().expect("a name").to_string())
            .collect();
        assert_eq!(keys(read), model, "{entity}");
        assert_eq!(ir["entities"]["identity"]["name"], identity, "{entity}");
    }
    let ir = inspect("topospec.policy.ApprovalRule");
    let model: BTreeSet<String> = ir["types"]["body"]["fields"]
        .as_array()
        .expect("fields")
        .iter()
        .map(|f| f["name"].as_str().expect("a name").to_string())
        .collect();
    assert_eq!(keys(&topology["ecosystem"]["approval_rules"][0]), model);
    let ir = inspect("topospec.policy.ApprovalSubjectKind");
    let values: Vec<&str> = ir["types"]["body"]["variants"]
        .as_array()
        .expect("variants")
        .iter()
        .map(|v| {
            v.as_str()
                .or_else(|| v["name"].as_str())
                .expect("a variant")
        })
        .collect();
    assert_eq!(values, ["exception", "transition", "change"], "{ir}");
}

/// `topospec check --strict` runs the exception checks of `topospec validate --strict`: each TS015
/// finding is a violation of the rule `TS015`, `expired-exception` or `unapproved-exception`,
/// drawn on the system of the exception's scope or the link of its relationship, and the verdict
/// is FAIL. Without `--strict` the answer has no TS015 and no count of it.
#[test]
fn a_strict_check_fails_on_each_ts015_finding_and_a_lenient_one_does_not_run_it() {
    let system = topology(
        OWNERS,
        &exception("{kind: system, id: alpha}", "2026-01-01T00:00:00Z", "", &[]),
    );
    let report = conform::check(&resolved(&system), None, true, &LocalPredicates, NOW);
    let found: Vec<(&str, &str, &str, &str)> = report
        .violations
        .iter()
        .map(|f| {
            (
                f.rule.as_str(),
                f.code,
                f.finding_type.as_str(),
                f.subject.as_str(),
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            ("TS015", "TS015", "unapproved-exception", "demo:alpha"),
            ("TS015", "TS015", "expired-exception", "demo:alpha"),
        ],
        "{}",
        report.to_json()
    );
    assert!(report.violations.iter().all(|f| f.gate));
    assert_eq!(report.verdict, Verdict::Fail);
    assert_eq!(report.exit_code(), 1);
    assert_eq!(report.counts["TS015"], 2);
    let validate = lines(&approval::exceptions(&resolved(&system), NOW));
    let messages: Vec<String> = report
        .violations
        .iter()
        .map(|f| format!("TS015 {}", f.message))
        .collect();
    assert_eq!(messages.len(), validate.len(), "{messages:?} {validate:?}");
    for (message, line) in messages.iter().zip(&validate) {
        let text = line.split_once(": ").expect("a path").1;
        assert_eq!(message, &format!("TS015 {text}"));
    }

    let lenient = conform::check(&resolved(&system), None, false, &LocalPredicates, NOW);
    assert!(lenient.violations.is_empty() && lenient.warnings.is_empty());
    assert!(!lenient.counts.contains_key("TS015"));
    assert_eq!(lenient.verdict, Verdict::Unknown);

    let edge = resolved(&topology(
        OWNERS,
        &exception(
            "{kind: relationship, id: demo:alpha-uses-beta}",
            "2026-01-01T00:00:00Z",
            "",
            &[],
        ),
    ));
    let link = GraphDocument::project(&edge).link_ids()["demo:alpha-uses-beta"].clone();
    let report = conform::check(&edge, None, true, &LocalPredicates, NOW);
    assert!(
        !report.violations.is_empty() && report.violations.iter().all(|f| f.subject == link),
        "{}",
        report.to_json()
    );

    let none = resolved(&topology(OWNERS, ""));
    let report = conform::check(&none, None, true, &LocalPredicates, NOW);
    assert!(!report.counts.contains_key("TS015"), "{:?}", report.counts);
    let approved = resolved(&topology(
        OWNERS,
        &exception(
            "{kind: system, id: demo:alpha}",
            "2099-01-01T00:00:00Z",
            "demo:a",
            &[("demo:a", "demo:maintainers", "demo:x", "DIGEST")],
        ),
    ));
    let report = conform::check(&approved, None, true, &LocalPredicates, NOW);
    assert_eq!(report.counts["TS015"], 0);
    assert_eq!(report.verdict, Verdict::Unknown);
}
