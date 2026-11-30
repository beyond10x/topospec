---
format: aep.planning-md/3
id: story:declared-lifecycle
kind: story
status: draft
title: An ecosystem declares its lifecycle and system assessments
relations:
- decomposes: epic:format-gaps
- depends_on: story:load-speed
- depends_on: story:audit-once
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
- confidence: inferred
  path: crates/topospec-core/tests/fixtures/mutation-audit.json
- confidence: cited
  path: crates/topospec-core/tests/main.rs
- confidence: cited
  path: docs/design/topospec-v0.1.md
- confidence: cited
  path: docs/format.md
- confidence: cited
  path: fixtures/declared-lifecycle
- confidence: cited
  path: spec/0-foundation/shared.yaml
- confidence: cited
  path: spec/2-model/system.yaml
- confidence: cited
  path: spec/scenarios
revision: 3
---
## Outcome

An ecosystem declares its own system lifecycle: the states, the transitions between them with the
requirements each names, the terminal states, and per state the organization a system in that
state belongs to. A system records named assessments: an assessment the ecosystem declares (for
example readiness to graduate), a reading from the values declared for it, and a reason.
`topospec validate` refuses a system whose lifecycle state, or an assessment whose name or reading,
the ecosystem does not declare; `topospec change validate` refuses a lifecycle transition the
declaration does not list. An ecosystem that declares no lifecycle keeps the six states of design
§ 6.3 and their transitions.

## Context

entaxis/topology, the instance of the beyond10x ecosystem and the register through which a system
graduates out of the incubator organization, was converted to topospec/0.1 on 2026-11-30 and
validates with no findings. Its maintainers do not merge the conversion until the format holds its
lifecycle: eight states (two of them, `graduation-candidate` and `maintained`, not in § 6.3), eleven
transitions with requirements, the organization per state, and a graduation reading with its
reason on 71 of 76 systems. It is the consumer's first gap (`epic:format-gaps` items 5 and 14, and
the lifecycle file and the graduation field of its gap list). The lifecycle is part of the
domain-neutral core (`epic:general-systems-core`); this story declares it per ecosystem inside
topospec/0.1 without waiting for design v0.2.

## Scope

- `spec/`: the declared lifecycle (states with an optional organization and terminal flag,
  transitions with requirement texts) and the system assessment (name, reading, reason) as typed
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

## Out of Scope

- The mapping from an outside assessment tool's verdicts to lifecycle states: it stays with the
  ecosystem that runs that tool.
- Who approves a transition: `story:approval-records`, which depends on this story.
- The other gaps of the same list (system status, contract kinds, evidence, locators and the rest):
  `epic:format-gaps`.

## Acceptance

`topospec validate --strict` on the new fixture, whose ecosystem declares eight lifecycle states
including `graduation-candidate` and `maintained` and whose systems carry graduation assessments,
exits 0, where at the parent commit it exits 1 on the undeclared states and the unread fields; a
copy with one system in an undeclared state exits 1 with a finding naming that state and file.
