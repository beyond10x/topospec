---
format: aep.planning-md/3
id: story:slice-fixture
kind: story
status: implemented
title: 'M1: the six slice systems of the b10x fixture with repository and Cargo package bindings'
relations:
- decomposes: epic:m1-inventory
- serves: vision:topospec
- depends_on: story:load-and-resolve
scope:
- confidence: cited
  path: crates/topospec-core/src/load.rs
- confidence: cited
  path: crates/topospec-core/src/model.rs
- confidence: cited
  path: crates/topospec-core/tests/load.rs
- confidence: cited
  path: docs/format.md
- confidence: cited
  path: fixtures/b10x/README.md
- confidence: cited
  path: fixtures/b10x/ecosystem.yaml
- confidence: cited
  path: fixtures/b10x/systems
revision: 8
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:00:48Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-30T03:12:47Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"review_outcome":1}}}
- {from: "active", to: "implemented", at: "2026-11-30T03:42:46Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"test_result":1,"review_outcome":2}}}
---
## Epic

Decomposes `epic:m1-inventory`.

## Context

Design § 18.1: model ESS, CloudSpec, Weft, Substrate, Cortex and Slot; map real repositories and
Cargo packages. § 22 R1: the instance is a fixture in this repository. § 22 R2: public
repositories only. Owners, lifecycle and criticality are placeholders until maintainer review
(§ 8).

## Scope

- `fixtures/b10x/ecosystem.yaml` and one file per system under `fixtures/b10x/systems/`: IDs
  `b10x:ess`, `b10x:cloudspec`, `b10x:weft`, `b10x:substrate`, `b10x:cortex`, `b10x:slot`;
  kind, domain, layer, lifecycle, purpose; one repository binding each; one Cargo package binding
  per workspace member the repository publishes at a pinned commit.
- Declared intended relationships between them, each with `status: proposed` and a citation of
  the manifest line that motivates it, or none.
- `fixtures/b10x/README.md`: the pinned commit per repository and which values are placeholders.
- That each binding exists at its commit is checked against the repositories by
  `story:github-inventory` (repository and commit) and `story:cargo-evidence` (`Cargo.toml` at the
  commit); `topospec validate` makes no network request.
- The loader of `story:load-and-resolve` reads one file and refuses unknown fields (TS-SCHEMA). This
  story extends it, with tests first, in `crates/topospec-core/src/{model,load}.rs`,
  `crates/topospec-core/tests/load.rs` and `docs/format.md`: a relationship's `status`
  (`proposed`, `accepted`) and `justification`, and an ecosystem file that names its system files
  (relative paths under its own directory; `..` and absolute paths refused), so the digest covers
  every file read.

## Acceptance

`topospec validate --spec fixtures/b10x/ecosystem.yaml` exits 0.
