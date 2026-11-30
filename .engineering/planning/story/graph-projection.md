---
format: aep.planning-md/3
id: story:graph-projection
kind: story
status: implemented
title: 'Pack: topospec graph writes the b10x topology as a parts/links projection'
relations:
- decomposes: epic:metaspec-pack
- serves: vision:topospec
- depends_on: story:build-graph
- depends_on: story:spec-layers
- depends_on: story:slice-fixture
scope:
- confidence: cited
  path: crates/topospec-cli/src/cmd/graph.rs
- confidence: cited
  path: crates/topospec-core/src/project.rs
- confidence: cited
  path: crates/topospec-core/tests/project.rs
- confidence: cited
  path: docs/projection.md
- confidence: cited
  path: fixtures/b10x/generated/b10x.topospec-graph.yaml
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T03:28:46Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-30T04:12:44Z", actor: "human:operator", revision: 6, decided_on: {"recorded":{"review_outcome":12}}}
- {from: "active", to: "implemented", at: "2026-11-30T04:42:09Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1,"review_outcome":13}}}
---
## Epic

Decomposes `epic:metaspec-pack`. Follows `story:build-graph` (same CLI file), `story:spec-layers`
(block names) and `story:slice-fixture` (the b10x topology).

## Context

MetaSpec reads a document as one file with `parts` as a mapping, `links` with plain-string ends and a
text name key. The authored `topospec/0.1` topology is lists, mapping ends and several files (design
§ 22 R12). The authored form stays the source of truth; a projection in the parts/links shape (design
§ 13, projections) is what MetaSpec draws (owner's answer 1, `docs/design/metaspec-pack-answers.md`).

## Scope

- `topospec graph --spec <ecosystem> --format parts-links` writes one `topospec-graph/1` file: `ecosystem`
  (name), `summary`, `source` (path and digest of the authored topology), `parts` keyed by ID with
  `block` (`system`, `capability`, `contract`), `in` (the provider, for capabilities and contracts)
  and the part's fields, and `links` with `from`, `to`, `carries` (the edge type), `status` and the
  relationship's own ID as `relationship`. Endpoints of other specifications stay plain IDs (ghost
  ends).
- The link ID every consumer uses is MetaSpec's derived form `<from>-><to>:<carries>`, with `#<n>`
  (1-based, by order in `links`) when two links share it; `links` is sorted by relationship ID, so the
  derived IDs are stable for an unchanged topology. `docs/projection.md` states this; a function in
  `crates/topospec-core/src/project.rs` computes it for `story:conformance-report`.
- Code in `crates/topospec-core/src/project.rs` and `crates/topospec-cli/src/cmd/graph.rs`; tests in
  `crates/topospec-core/tests/project.rs`.
- The committed projection `fixtures/b10x/generated/b10x.topospec-graph.yaml`, and a test that it
  equals a fresh projection of `fixtures/b10x/ecosystem.yaml`.

## Acceptance

`topospec graph --spec fixtures/b10x/ecosystem.yaml --format parts-links` is byte-identical to
`fixtures/b10x/generated/b10x.topospec-graph.yaml`, and the test
`project::links_sharing_a_derived_id_are_numbered` passes on a topology with two relationships of one
type between the same pair.
