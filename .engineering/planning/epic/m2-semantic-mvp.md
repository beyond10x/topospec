---
format: aep.planning-md/3
id: epic:m2-semantic-mvp
kind: epic
status: active
title: 'M2: semantic MVP: model, resolver, typed edges and graph validation'
relations:
- serves: vision:topospec
- depends_on: epic:m0-foundation-review
revision: 6
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:00:47Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"review_outcome":1}}}
- {from: "proposed", to: "active", at: "2026-11-30T01:30:48Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"review_outcome":1}}}
---
## Outcome

Milestone M2 of design § 18: a semantic MVP. The TopoSpec model has its typed home (per the M0
decision), and a validator loads a topology, resolves identities and references, materializes
typed edge projections and runs graph checks with deterministic diagnostics and no remote
runtime. Serves objectives 1 and 2 of `vision:topospec`.

## Scope

- The specification of the model (§ 6.1, § 7) in the representation M0 chose.
- A Rust workspace with a pure core (no network IO) and a thin CLI (§ 12.1), with the gate:
  pinned toolchain, test step within 120 s, each test within 60 s, CI equal to the local gate,
  and the organization's skip of planning-only pull requests.
- Load and normalize: duplicate keys, duplicate IDs, unknown schema version, unresolved required
  references and alias cycles are rejected (§ 8, § 6.2, TS001, TS002).
- Graph checks on typed projections: build acyclicity with self-loops (TS003).
- A rendered graph of a projection (mermaid), as the § 18.1 slice asks.
- Canonical ordering: reordered equivalent input gives identical findings and digest (§ 17
  Reproducibility).
- Fixture naming: `pass-<name>.yaml` must validate; `fail-<code>[-<name>].yaml` must be rejected
  with `<code>`.
- A compatibility gate on the specification: a breaking change to `spec/` fails the gate until it
  is acknowledged (ESS hardening technique 7).
- The § 16 performance target, 1,000 systems and 20,000 relationships validated within 5 s, measured
  in a `slow` lane outside the test step (§ 22 R5), and the mutation audit of `spec/` made once per
  change of its sources, not per test run (the repository's test budget).

## Out of Scope

- Observations and adapters (M3); layer, contract and ownership policies and exceptions (M4).
- Change operations beyond relocation (M7).

## Acceptance

Under `task check`, `topospec validate` exits 0 on every `fixtures/{validate,graph}/pass-*.yaml`
and exits non-zero printing `<code>` on every `fixtures/{validate,graph}/fail-<code>*.yaml`, within
the 120 s test step.
