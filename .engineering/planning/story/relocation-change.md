---
format: aep.planning-md/3
id: story:relocation-change
kind: story
status: implemented
title: 'M1: a relocation-only change validates and keeps every system identity and edge'
relations:
- decomposes: epic:m1-inventory
- serves: vision:topospec
- depends_on: story:slice-fixture
- depends_on: story:spec-review-fixes
scope:
- confidence: cited
  path: crates/topospec-cli/src/cmd/change.rs
- confidence: cited
  path: crates/topospec-core/src/change.rs
- confidence: cited
  path: crates/topospec-core/tests/change.rs
- confidence: cited
  path: fixtures/change
- confidence: cited
  path: spec
revision: 10
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:00:48Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"review_outcome":1}}}
- {from: "proposed", to: "active", at: "2026-11-30T04:50:52Z", actor: "human:operator", revision: 9, decided_on: {"recorded":{"review_outcome":14}}}
- {from: "active", to: "implemented", at: "2026-11-30T05:51:50Z", actor: "human:operator", revision: 10, decided_on: {"recorded":{"test_result":1,"review_outcome":15}}}
---
## Epic

Decomposes `epic:m1-inventory`. Pulled forward from M7 because § 18.1 includes it.

## Context

Design § 11.2 Relocate: change a binding without changing logical identity. § 11.2: changes
apply at an explicit base revision; a stale base revision is rejected. § 17 property: relocation
does not alter dependency identity.

## Scope

- Files: `crates/topospec-core/src/change.rs`, `crates/topospec-cli/src/cmd/change.rs`,
  `crates/topospec-core/tests/change.rs`, `fixtures/change/`.
- The `relocate` operation of the Change noun: system, from-locator, to-locator, base digest; specified first as an ESS command `RelocateSystem` in `spec/` (design § 22 R14: each change operation enters `spec/` with the story that implements it).
- `topospec change validate --spec <file> --file <change>`: applies the change in memory and
  prints the post-state digest and a diff of bindings.
- Fixtures: `fixtures/change/pass-relocate-weft.yaml` (a relocation of `b10x:weft` to another
  organization's locator), `fail-TS-STALE-BASE.yaml`, `fail-TS002-unknown-system.yaml`.
- A property test: for generated topologies and relocations, the set of system IDs and the set of
  (source, type, target) edges is the same before and after; 256 cases.

## Acceptance

`topospec change validate --spec fixtures/b10x/ecosystem.yaml --file
fixtures/change/pass-relocate-weft.yaml` exits 0 and its diff names one binding changed, zero
systems changed and zero edges changed; each `fixtures/change/fail-<code>*.yaml` exits 2 printing `<code>`; `ess specify inspect` on `spec/` resolves the command `RelocateSystem`; and the property test `change::relocation_preserves_identity` passes its 256 cases.
