//! Tests of `topospec_core::lifecycle` and of the declared lifecycle the loader reads (design
//! § 22 R30, `docs/format.md` "Declared lifecycle"): the declaration's own defects are TS-SCHEMA,
//! a system's state and assessments are checked against the declaration (or the six default
//! states), and a change's transition against its transitions.

use topospec_core::change::{self, apply};
use topospec_core::graph::LocalPredicates;
use topospec_core::lifecycle::{
    self, TS_ASSESSMENT_NAME, TS_ASSESSMENT_READING, TS_LIFECYCLE_STATE, TS_LIFECYCLE_TRANSITION,
};
use topospec_core::load::load_str;
use topospec_core::resolve::{Resolved, resolve};

/// A topology whose ecosystem holds `declarations` (indented under `ecosystem:`) and whose one
/// system is in `state` with `assessments` (a flow list, or empty).
fn topology(declarations: &str, state: &str, assessments: &str) -> String {
    format!(
        "schema: topospec/0.1\necosystem:\n  id: demo\n{declarations}systems:\n  - id: demo:alpha\n    kind: library\n    domain: systems\n    lifecycle: {state}\n    owner: demo:maintainers\n    purpose: Read the nouns\n{assessments}"
    )
}

const DECLARED: &str = "  system_lifecycle:
    states:
      - {name: incubating, organization: incubator}
      - {name: graduation-candidate, organization: incubator, requirements: [a proposal]}
      - {name: maintained, organization: steward}
      - {name: retired, terminal: true}
    transitions:
      - {from: incubating, to: graduation-candidate, requirements: [criteria met]}
      - {from: graduation-candidate, to: maintained}
      - {from: incubating, to: retired, note: abandonment}
  assessments:
    - {name: graduation, readings: [true, false, later]}
";

fn resolved(text: &str) -> Resolved {
    resolve(&load_str(text).expect("the topology loads")).expect("the topology resolves")
}

fn lines(findings: &[lifecycle::Finding]) -> Vec<String> {
    findings.iter().map(ToString::to_string).collect()
}

/// The loader's findings for `text`, each line.
fn refused(text: &str) -> Vec<String> {
    match load_str(text) {
        Ok(topology) => panic!("loaded: {topology:?}"),
        Err(found) => found.iter().map(ToString::to_string).collect(),
    }
}

#[test]
fn a_system_in_a_declared_state_with_declared_assessments_passes() {
    let text = topology(
        DECLARED,
        "graduation-candidate",
        "    assessments:\n      - {name: graduation, reading: true, reason: Criteria met}\n",
    );
    let resolved = resolved(&text);
    assert_eq!(lifecycle::check(&resolved), Vec::new());
    let system = &resolved.topology.systems[0];
    assert_eq!(
        system.assessments[0].reading, "true",
        "a YAML boolean reads as its text"
    );
}

#[test]
fn each_rule_has_its_code_and_names_the_field() {
    let state = resolved(&topology(DECLARED, "archived", ""));
    assert_eq!(
        lines(&lifecycle::check(&state)),
        [format!(
            "{TS_LIFECYCLE_STATE} $.systems[demo:alpha].lifecycle: system `demo:alpha` is in the state `archived`, which is not a state of the ecosystem's system_lifecycle: graduation-candidate, incubating, maintained, retired"
        )]
    );
    let assessments = resolved(&topology(
        DECLARED,
        "maintained",
        "    assessments:\n      - {name: readiness, reading: later, reason: r}\n      - {name: graduation, reading: soon, reason: r}\n",
    ));
    assert_eq!(
        lines(&lifecycle::check(&assessments)),
        [
            format!(
                "{TS_ASSESSMENT_NAME} $.systems[demo:alpha].assessments[readiness].name: the ecosystem declares no assessment `readiness`; it declares: graduation"
            ),
            format!(
                "{TS_ASSESSMENT_READING} $.systems[demo:alpha].assessments[graduation].reading: `soon` is not a reading the ecosystem declares for the assessment `graduation`: false, later, true"
            ),
        ]
    );
}

/// Without a declaration the six default states apply, and no assessment is declared.
#[test]
fn without_a_declaration_the_six_default_states_apply() {
    let fine = resolved(&topology("", "validated", ""));
    assert_eq!(lifecycle::check(&fine), Vec::new());
    let other = resolved(&topology(
        "",
        "maintained",
        "    assessments:\n      - {name: graduation, reading: later, reason: r}\n",
    ));
    let found = lines(&lifecycle::check(&other));
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        found[0].starts_with(&format!(
            "{TS_ASSESSMENT_NAME} $.systems[demo:alpha].assessments[graduation].name: the ecosystem declares no assessment `graduation`; it declares: none"
        )),
        "{found:?}"
    );
    assert_eq!(
        found[1],
        format!(
            "{TS_LIFECYCLE_STATE} $.systems[demo:alpha].lifecycle: system `demo:alpha` is in the state `maintained`, which is not a state of the six default states of design § 6.3 (the ecosystem declares no system_lifecycle): experimental, incubating, validated, graduated, deprecated, retired"
        )
    );
}

/// Every transition of § 11.1 is a default transition, and nothing else is.
#[test]
fn the_default_transitions_are_those_of_section_11_1() {
    let ecosystem = resolved(&topology("", "experimental", ""))
        .topology
        .ecosystem;
    let states = lifecycle::states(&ecosystem);
    let mut listed = Vec::new();
    for from in &states {
        for to in &states {
            if lifecycle::is_transition(&ecosystem, from, to) {
                listed.push(format!("{from}->{to}"));
            }
        }
    }
    listed.sort();
    assert_eq!(
        listed,
        [
            "deprecated->retired",
            "experimental->incubating",
            "experimental->retired",
            "graduated->deprecated",
            "incubating->deprecated",
            "incubating->validated",
            "validated->deprecated",
            "validated->graduated",
            "validated->incubating",
        ]
    );
}

fn transition(resolved: &Resolved, to: &str) -> Vec<String> {
    let text = format!(
        "schema: topospec/0.1\nchange:\n  id: demo:move\n  base_revision: {}\n  actor: demo:maintainers\n  operations:\n    - {{op: transition, system: demo:alpha, to: {to}}}\n",
        resolved.topology.digest()
    );
    let change = change::load_str(&text).expect("the change reads");
    let applied = apply(resolved, &change, &LocalPredicates).expect("the change applies");
    assert_eq!(
        applied
            .resolved
            .topology
            .systems
            .iter()
            .find(|s| s.id == "demo:alpha")
            .map(|s| s.lifecycle.as_str()),
        Some(to),
        "the transition moves the system"
    );
    lines(&applied.transitions)
}

#[test]
fn a_change_takes_only_a_listed_transition() {
    let declared = resolved(&topology(DECLARED, "graduation-candidate", ""));
    assert_eq!(transition(&declared, "maintained"), Vec::<String>::new());
    assert_eq!(
        transition(&declared, "incubating"),
        [format!(
            "{TS_LIFECYCLE_TRANSITION} $.change.operations[0].to: system `demo:alpha` moves from `graduation-candidate` to `incubating`, a transition the ecosystem's system_lifecycle does not list"
        )]
    );
    let default = resolved(&topology("", "experimental", ""));
    assert_eq!(transition(&default, "incubating"), Vec::<String>::new());
    assert_eq!(
        transition(&default, "graduated"),
        [format!(
            "{TS_LIFECYCLE_TRANSITION} $.change.operations[0].to: system `demo:alpha` moves from `experimental` to `graduated`, a transition design § 11.1 (the ecosystem declares no system_lifecycle) does not list"
        )]
    );
}

#[test]
fn a_transition_names_its_target_only() {
    let text = "schema: topospec/0.1\nchange:\n  id: demo:move\n  base_revision: sha256:00\n  actor: demo:maintainers\n  operations:\n    - {op: transition, system: demo:alpha, from: incubating, to: maintained}\n";
    let found: Vec<String> = change::load_str(text)
        .expect_err("a transition with `from` is refused")
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        found,
        ["TS-SCHEMA $.change.operations[0].from: unknown field"]
    );
}

/// Each defect of the declaration itself is TS-SCHEMA at the field that holds it.
#[test]
fn a_declaration_that_contradicts_itself_is_ts_schema() {
    let cases: [(&str, &str); 9] = [
        (
            "  system_lifecycle:\n    states: [{name: a}, {name: a}]\n",
            "TS-SCHEMA $.ecosystem.system_lifecycle.states[a]: state `a` is declared 2 times",
        ),
        (
            "  system_lifecycle:\n    states: []\n",
            "TS-SCHEMA $.ecosystem.system_lifecycle.states: must not be empty",
        ),
        (
            "  system_lifecycle:\n    states: [{name: a}]\n    transitions: [{from: a, to: b}]\n",
            "TS-SCHEMA $.ecosystem.system_lifecycle.transitions[0].to: `b` is not a declared state",
        ),
        (
            "  system_lifecycle:\n    states: [{name: a, terminal: true}, {name: b}]\n    transitions: [{from: a, to: b}]\n",
            "TS-SCHEMA $.ecosystem.system_lifecycle.transitions[0].from: `a` is terminal; no transition leaves it",
        ),
        (
            "  system_lifecycle:\n    states: [{name: a}, {name: b}]\n    transitions: [{from: a, to: b}, {from: a, to: b, note: again}]\n",
            "TS-SCHEMA $.ecosystem.system_lifecycle.transitions: the transition from `a` to `b` is declared 2 times",
        ),
        (
            "  system_lifecycle:\n    states: [{name: a, terminal: yes}]\n",
            "TS-SCHEMA $.ecosystem.system_lifecycle.states[a].terminal: expected true or false",
        ),
        (
            "  assessments: [{name: g, readings: [x]}, {name: g, readings: [y]}]\n",
            "TS-SCHEMA $.ecosystem.assessments[g]: assessment `g` is declared 2 times",
        ),
        (
            "  assessments: [{name: g, readings: []}]\n",
            "TS-SCHEMA $.ecosystem.assessments[g].readings: must not be empty",
        ),
        (
            "  assessments: [{name: g, readings: [x, x]}]\n",
            "TS-SCHEMA $.ecosystem.assessments[g].readings[x]: reading `x` is declared 2 times",
        ),
    ];
    for (declarations, expected) in cases {
        assert_eq!(
            refused(&topology(declarations, "a", "")),
            [expected],
            "{declarations}"
        );
    }
    assert_eq!(
        refused(&topology(
            "",
            "experimental",
            "    assessments:\n      - {name: g, reading: x, reason: r}\n      - {name: g, reading: y, reason: r}\n",
        )),
        ["TS-SCHEMA $.systems[demo:alpha].assessments[g]: assessment `g` is declared 2 times"]
    );
}

/// The canonical form sorts the declaration, so its order does not change the digest.
#[test]
fn the_order_of_the_declaration_does_not_change_the_digest() {
    let reordered = "  assessments:
    - {readings: [later, false, true], name: graduation}
  system_lifecycle:
    transitions:
      - {from: incubating, to: retired, note: abandonment}
      - {from: graduation-candidate, to: maintained}
      - {to: graduation-candidate, from: incubating, requirements: [criteria met]}
    states:
      - {name: retired, terminal: true}
      - {name: maintained, organization: steward}
      - {name: graduation-candidate, requirements: [a proposal], organization: incubator}
      - {name: incubating, organization: incubator}
";
    let a = load_str(&topology(DECLARED, "maintained", "")).expect("loads");
    let b = load_str(&topology(reordered, "maintained", "")).expect("loads");
    assert_eq!(a.digest(), b.digest());
    let none = load_str(&topology("", "maintained", "")).expect("loads");
    assert_ne!(
        a.digest(),
        none.digest(),
        "the declaration is part of the digest"
    );
}

/// A declared state's organization is a reference in the ID character set (TS-ID-CHARS).
#[test]
fn an_organization_is_an_id() {
    let text = topology(
        "  system_lifecycle:\n    states: [{name: a, organization: an org}]\n",
        "a",
        "",
    );
    let found: Vec<String> = resolve(&load_str(&text).expect("loads"))
        .expect_err("refused")
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].starts_with("TS-ID-CHARS $.ecosystem.system_lifecycle.states[a].organization: "),
        "{found:?}"
    );
}
