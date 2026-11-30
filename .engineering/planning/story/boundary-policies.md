---
format: aep.planning-md/3
id: story:boundary-policies
kind: story
status: implemented
title: 'M4: layer matrix (TS004) and foundation independence (TS005) as report-only policies of the b10x fixture'
relations:
- decomposes: epic:m4-boundary-governance
- serves: vision:topospec
- depends_on: story:build-graph
- depends_on: story:slice-fixture
scope:
- confidence: cited
  path: crates/topospec-cli/src/cmd/validate.rs
- confidence: cited
  path: crates/topospec-core/src/policy.rs
- confidence: cited
  path: crates/topospec-core/tests/policy.rs
- confidence: cited
  path: fixtures/b10x/policies
- confidence: cited
  path: fixtures/policy
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:00:48Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"review_outcome":2}}}
- {from: "proposed", to: "active", at: "2026-11-30T04:12:44Z", actor: "human:operator", revision: 6, decided_on: {"recorded":{"review_outcome":2}}}
- {from: "active", to: "implemented", at: "2026-11-30T04:57:43Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1,"review_outcome":3}}}
---
## Epic

Decomposes `epic:m4-boundary-governance`.

## Context

Design § 18.1: establish two or three reviewed boundary policies. § 9.1: built-in predicates
only. § 9.3: the layer matrix for production build dependencies. § 9.2 TS004, TS005. § 12.2: in
report mode a run may exit 0 while findings remain.

## Scope

- Files: `crates/topospec-core/src/policy.rs`, `crates/topospec-core/tests/policy.rs`,
  `fixtures/policy/`, `fixtures/b10x/policies/`; policy evaluation added to
  `crates/topospec-cli/src/cmd/validate.rs` (after `story:build-graph`).
- Policy documents with ID, selector, predicate, severity and mode (§ 9.1).
- Predicates are called through the `GraphPredicates` trait of `story:build-graph` (design § 22
  R7); this story adds no graph algorithm of its own.
- Built-in predicates: `graph: acyclic` (TS003, from `story:build-graph`), `target_layers` (TS004,
  the matrix of § 9.3), foundation independence over configured reachability (TS005).
- `topospec validate` evaluates the policies of the topology: in `mode: report` it prints each
  finding and exits 0; with `--strict` an `error` finding exits 1.
- `fixtures/b10x/policies/`: three policies in `mode: report`, each with an explanation; merged
  through a pull request whose description lists the three, as the review record.
- Fixtures: `fixtures/policy/pass-layers.yaml`, `fail-TS004-upward.yaml`,
  `fail-TS005-foundation.yaml`, `pass-realizes-then-runtime.yaml` (a `realizes` edge followed by a
  `runtime_calls` edge is not a build path, § 7).

## Acceptance

`topospec validate --strict` exits 0 on each `fixtures/policy/pass-*.yaml` and exits 1 on each
`fixtures/policy/fail-<code>-*.yaml` printing that `<code>`.
