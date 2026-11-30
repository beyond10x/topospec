---
format: aep.planning-md/3
id: story:declared-lifecycle
kind: story
status: implemented
title: An ecosystem declares its lifecycle and system assessments
relations:
- decomposes: epic:format-gaps
- depends_on: story:load-speed
- depends_on: story:audit-once
- serves: vision:topospec
scope:
- confidence: cited
  path: crates/topospec-cli/tests/main.rs
- confidence: cited
  path: crates/topospec-core/src/change.rs
- confidence: cited
  path: crates/topospec-core/src/load.rs
- confidence: cited
  path: crates/topospec-core/src/model.rs
- confidence: cited
  path: crates/topospec-core/src/resolve.rs
- confidence: cited
  path: crates/topospec-core/tests/fixtures/mutation-audit.json
- confidence: cited
  path: crates/topospec-core/tests/main.rs
- confidence: cited
  path: docs/design/topospec-v0.1.md
- confidence: cited
  path: docs/format.md
- confidence: cited
  path: docs/metaspec-pack-render.txt
- confidence: cited
  path: docs/pack-check.json
- confidence: cited
  path: fixtures/declared-lifecycle
- confidence: cited
  path: spec/0-foundation/shared.yaml
- confidence: cited
  path: spec/2-model/system.yaml
- confidence: cited
  path: spec/4-composition/ecosystem.yaml
- confidence: cited
  path: spec/ess-inputs.yaml
- confidence: cited
  path: spec/scenarios
revision: 11
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T09:11:25Z", actor: "human:operator", revision: 9}
- {from: "proposed", to: "active", at: "2026-11-30T09:24:05Z", actor: "human:operator", revision: 10}
- {from: "active", to: "implemented", at: "2026-11-30T10:52:51Z", actor: "human:operator", revision: 11, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
## Outcome

An ecosystem declares its own system lifecycle: the states, each with optional requirement texts,
an optional organization a system in that state belongs to (a state without one keeps the
system's organization) and a terminal flag; and the transitions between them, each with optional
requirement texts and a free-text note. A system records named assessments: an assessment the ecosystem declares (for
example readiness to graduate), a reading from the values declared for it, and a reason.
`topospec validate` refuses a system whose lifecycle state, or an assessment whose name or reading,
the ecosystem does not declare; `topospec change validate` refuses a lifecycle transition the
declaration does not list. An ecosystem that declares no lifecycle keeps the six states of design
§ 6.3 and their transitions.

## Context

entaxis/topology, the instance of the beyond10x ecosystem and the register through which a system
graduates out of the incubator organization, was converted to topospec/0.1 on 2026-11-30 and
validates with no findings. Its maintainers do not merge the conversion until the format holds its
lifecycle: eight states (two of them, `graduation-candidate` and `maintained`, not in § 6.3; one
with a requirement of its own), eleven transitions (some with requirements, three with a note),
the organization per state (none on `deprecated` and `retired`), and a graduation reading (`true`,
`false` or `later`) with its reason on 71 of 76 systems. Its maintainers agreed to the generic
assessment list in place of a `graduation` key on 2026-11-30. It is the consumer's first gap (`epic:format-gaps` item 5 and the assessments of item 25, and
the lifecycle file and the graduation field of its gap list). The lifecycle is part of the
domain-neutral core (`epic:general-systems-core`); this story declares it per ecosystem inside
topospec/0.1 without waiting for design v0.2.

## Scope

- `spec/`: the declared lifecycle (states with optional requirement texts, an optional
  organization and a terminal flag; transitions with optional requirement texts and a note) and the system assessment (name, reading, reason) as typed
  records; the declared assessment kinds (name, allowed readings) on the ecosystem; the default
  lifecycle of § 6.3 when none is declared; scenarios for each refusal.
- `crates/topospec-core`: load the declaration and the assessments (load.rs, the model), validate
  states, transitions and assessments with stable finding codes, in the documented order;
  `change validate` reads transitions from the declaration.
- `docs/format.md`: the authored form; `docs/design/topospec-v0.1.md`: a new § 22 row, and § 6.3
  saying the six states are the default.
- `fixtures/`: one new fixture with a declared lifecycle of eight states and assessments on its
  systems, with neutral names; `fixtures/b10x/` unchanged (it declares none).
- `crates/topospec-cli/tests/` and `crates/topospec-core/tests/` (their `main.rs`).
- `spec/4-composition/ecosystem.yaml` (the declarations on the ecosystem; shared with
  `story:approval-records`, which runs after this story) and `spec/ess-inputs.yaml` (the scenario
  list a test holds equal to `spec/scenarios/`, R14 (20)).
- Regenerated records: a change of `spec/` stales the committed mutation audit (R29 (2)), so this
  story reruns it with `task slow` after `story:audit-once` and commits
  `crates/topospec-core/tests/fixtures/mutation-audit.json`; where `spec/` gains a block it
  regenerates `docs/pack-check.json` and `docs/metaspec-pack-render.txt` (R19 (6)).

## Out of Scope

- The mapping from an outside assessment tool's verdicts to lifecycle states: it stays with the
  ecosystem that runs that tool.
- Who approves a transition: `story:approval-records`, which depends on this story.
- The other gaps of the same list (system status, contract kinds, evidence, locators and the rest),
  and the open review questions per system of item 25: `epic:format-gaps`.

## Acceptance

One CLI test table in the gate runs `topospec validate --strict` and `topospec change validate`
over the new fixture (eight declared states including `graduation-candidate` and `maintained`,
graduation assessments on its systems) and five copies of it that each break one rule of the
Outcome (a system in an undeclared state, an undeclared assessment name, an undeclared reading, a
change with a transition the declaration does not list, and the same states with no declaration,
where the six default states apply), and passes when the fixture exits 0 and each copy exits 1 with
a finding naming the rule and the file, where at the parent commit the fixture itself exits 1.
