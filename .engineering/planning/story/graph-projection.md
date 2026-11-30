---
format: aep.planning-md/3
id: story:graph-projection
kind: story
status: proposed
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
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T03:28:46Z", actor: "human:operator", revision: 3}
---
## Epic

Decomposes `epic:metaspec-pack`. Follows `story:build-graph` (same CLI file) and
`story:spec-layers` (block names).

## Context

MetaSpec reads a document as one file with `parts` as a mapping, `links` with plain-string ends and a
text name key. The authored `topospec/0.1` topology is lists, mapping ends and several files (design
§ 22 R12). The authored form stays the source of truth; a projection in the parts/links shape (design
§ 13, projections) is what MetaSpec draws.

## Scope

- `topospec graph --spec <ecosystem> --format parts-links` writes one `topospec-graph/1` file: `ecosystem`
  (name), `summary`, `source` (path and digest of the authored topology), `parts` keyed by ID with
  `block` (`system`, `capability`, `contract`), `in` (the provider, for capabilities and contracts)
  and the part's fields, and `links` with `from`, `to`, `carries` (the edge type), `id` and `status`.
  Endpoints of other specifications stay plain IDs (ghost ends).
- Code in `crates/topospec-core/src/project.rs` and `crates/topospec-cli/src/cmd/graph.rs`; tests in
  `crates/topospec-core/tests/project.rs`; `docs/projection.md`.
- The committed projection `fixtures/b10x/generated/b10x.topospec-graph.yaml`, and a test that it
  equals a fresh projection of `fixtures/b10x/ecosystem.yaml` (the digest of its sources).

## Acceptance

`topospec graph --spec fixtures/b10x/ecosystem.yaml --format parts-links` is byte-identical to
`fixtures/b10x/generated/b10x.topospec-graph.yaml`, and `metaspec pack check` with a manifest that
declares the document class reports 1 document and no `document_parts` or `unread_key` warning.
