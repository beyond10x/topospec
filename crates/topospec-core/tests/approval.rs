//! Tests of `topospec_core::approval` and of the exceptions, approvals and approval rules the
//! loader reads (design § 22 R31, `docs/policy.md` "Exceptions and approvals", `docs/change.md`
//! "Approvals"): the defects of each record are TS-SCHEMA, TS-ID-CHARS, TS001 or TS002; an
//! exception needs the approvals its ecosystem's rule names and an expiry after now (TS015); an
//! operation of a change needs the approvals the rule for its kind names (TS013).

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use serde_json::Value;
use topospec_core::approval::{self, TS013, TS015, parse_time};
use topospec_core::change::{self, apply};
use topospec_core::graph::LocalPredicates;
use topospec_core::lifecycle::Finding;
use topospec_core::load::load_str;
use topospec_core::resolve::{Resolved, resolve};

/// 2026-11-30T12:00:00Z.
const NOW: i64 = 1_796_040_000;

/// Two systems of two owners, an edge from one to the other's contract, an alias and a policy;
/// `rules` is indented under `ecosystem:`, `rest` follows the policies at the top level.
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
aliases:
  - {{name: alpha, target: demo:alpha}}
relationships:
  - id: demo:alpha-uses-beta
    type: uses_contract
    source: {{kind: system, id: demo:alpha}}
    target: {{kind: contract, id: demo:beta/api}}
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
/// `approvals` (each `(id, approver, subject id, revision)`).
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

fn resolved(text: &str) -> Resolved {
    resolve(&load_str(text).unwrap_or_else(|d| panic!("the topology loads: {d:?}")))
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
            &[("demo:a", "demo:maintainers", "demo:x", "r1")],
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

/// Only an approval the exception references, of this exception, at its created revision, by
/// the owner counts.
#[test]
fn only_the_owners_approval_of_the_exception_at_its_created_revision_counts() {
    let rest = |refs: &str, approvals: &[(&str, &str, &str, &str)]| {
        let mut text = exception(
            "{kind: system, id: demo:alpha}",
            "2099-01-01T00:00:00Z",
            refs,
            approvals,
        );
        text = text.replacen(
            "approvals:\n",
            "  - {id: demo:y, policy_id: demo:acyclic, scope: {kind: system, id: demo:beta}, rationale: Other, approval: [], created_revision: r1, expiry: 2099-01-01T00:00:00Z}\napprovals:\n",
            1,
        );
        topology(OWNERS, &text)
    };
    let cases = [
        (
            "nothing referenced",
            rest("", &[("demo:a", "demo:maintainers", "demo:x", "r1")]),
        ),
        (
            "another owner",
            rest("demo:a", &[("demo:a", "demo:stewards", "demo:x", "r1")]),
        ),
        (
            "another revision",
            rest("demo:a", &[("demo:a", "demo:maintainers", "demo:x", "r0")]),
        ),
        (
            "another exception",
            rest("demo:a", &[("demo:a", "demo:maintainers", "demo:y", "r1")]),
        ),
    ];
    for (name, text) in cases {
        let found = lines(&approval::exceptions(&resolved(&text), NOW));
        let wanted: Vec<&String> = found
            .iter()
            .filter(|l| l.starts_with("TS015 $.exceptions[demo:x].approval: "))
            .collect();
        assert_eq!(wanted.len(), 1, "{name}: {found:?}");
        assert!(
            wanted[0].contains("no approval by `demo:maintainers`, the owner of `demo:alpha`, whose subject is `{kind: exception, id: demo:x}` and revision its created revision `r1`"),
            "{name}: {found:?}"
        );
    }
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
    let approvers: Vec<&str> = found
        .iter()
        .map(|l| {
            l.split("no approval by ")
                .nth(1)
                .expect("an approver")
                .split(" whose")
                .next()
                .expect("a who")
        })
        .collect();
    assert_eq!(
        approvers,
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
                ("demo:a", "demo:board", "demo:x", "r1"),
                ("demo:b", "demo:maintainers", "demo:x", "r1"),
                ("demo:c", "demo:stewards", "demo:x", "r1"),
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
/// topology, with `approvals` (each `(kind, approver, revision)`; `BASE` stands for the digest).
fn change_text(base: &str, operation: &str, approvals: &[(&str, &str, &str)]) -> String {
    let mut text = format!(
        "schema: topospec/0.1\nchange:\n  id: demo:c\n  base_revision: {base}\n  actor: demo:maintainers\n  operations:\n{operation}"
    );
    if !approvals.is_empty() {
        text.push_str("  approvals:\n");
        for (index, (kind, approver, revision)) in approvals.iter().enumerate() {
            let revision = if *revision == "BASE" { base } else { revision };
            text.push_str(&format!(
                "    - {{id: demo:c/{index}, approver: {approver}, subject: {{kind: {kind}, id: demo:c}}, revision: {revision}, approved_at: 2026-11-30T00:00:00Z}}\n"
            ));
        }
    }
    text
}

const RELOCATE: &str = "    - {op: relocate, system: alpha, from: https://example.org/alpha, to: https://example.org/moved}\n";
const GRADUATE: &str = "    - {op: transition, system: alpha, to: graduated}\n";

fn change_findings(rules: &str, operation: &str, approvals: &[(&str, &str, &str)]) -> Vec<String> {
    let resolved = resolved(&topology(rules, ""));
    let base = resolved.topology.digest();
    let change = change::load_str(&change_text(&base, operation, approvals))
        .unwrap_or_else(|d| panic!("the change loads: {d:?}"));
    let applied = apply(&resolved, &change, &LocalPredicates).expect("the change applies");
    assert_eq!(applied.approvals, approval::change(&resolved, &change));
    lines(&applied.approvals)
}

#[test]
fn a_change_needs_the_approval_its_kind_names_at_its_base_revision() {
    for (operation, kind, other) in [
        (RELOCATE, "change", "transition"),
        (GRADUATE, "transition", "change"),
    ] {
        assert_eq!(
            change_findings(OWNERS, operation, &[(kind, "demo:maintainers", "BASE")]),
            Vec::<String>::new()
        );
        assert_eq!(
            change_findings("", operation, &[]),
            Vec::<String>::new(),
            "no rule, no approval"
        );
        for (name, approvals) in [
            ("none", vec![]),
            ("another owner", vec![(kind, "demo:stewards", "BASE")]),
            (
                "another revision",
                vec![(kind, "demo:maintainers", "sha256:0")],
            ),
            ("another kind", vec![(other, "demo:maintainers", "BASE")]),
        ] {
            let found = change_findings(OWNERS, operation, &approvals);
            assert_eq!(found.len(), 1, "{kind} {name}: {found:?}");
            assert!(
                found[0].starts_with(&format!("{TS013} $.change.operations[0]: the "))
                    && found[0].contains(&format!(" of system `demo:alpha` has no approval by `demo:maintainers`, the owner of `demo:alpha`, whose subject is `{{kind: {kind}, id: demo:c}}`")),
                "{kind} {name}: {found:?}"
            );
        }
    }
}

/// Each operation is judged on its own, by the owner at the base: a transition and a relocation
/// in one change need one approval of each kind.
#[test]
fn each_operation_of_a_change_needs_its_own_kind_of_approval() {
    let both = format!("{RELOCATE}{GRADUATE}");
    let found = change_findings(OWNERS, &both, &[("change", "demo:maintainers", "BASE")]);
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
        &[("transition", "demo:maintainers", "BASE")],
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
