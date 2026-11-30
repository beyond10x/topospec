---
format: aep.planning-md/3
id: story:build-graph
kind: story
status: implemented
title: 'M2: build-cycle check (TS003) on the build projection and a mermaid rendering of it'
relations:
- decomposes: epic:m2-semantic-mvp
- serves: vision:topospec
- depends_on: story:load-and-resolve
- depends_on: story:slice-fixture
scope:
- confidence: cited
  path: crates/topospec-cli/src/cmd/graph.rs
- confidence: cited
  path: crates/topospec-cli/src/cmd/validate.rs
- confidence: cited
  path: crates/topospec-core/src/graph.rs
- confidence: cited
  path: crates/topospec-core/tests/graph.rs
- confidence: cited
  path: fixtures/b10x/generated/build.mmd
- confidence: cited
  path: fixtures/graph
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:00:48Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"review_outcome":2}}}
- {from: "proposed", to: "active", at: "2026-11-30T03:42:47Z", actor: "human:operator", revision: 6, decided_on: {"recorded":{"review_outcome":2}}}
- {from: "active", to: "implemented", at: "2026-11-30T04:12:19Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1,"review_outcome":3}}}
---
## Epic

Decomposes `epic:m2-semantic-mvp`.

## Context

Design § 7: `build_depends_on` is acyclic in the declared build graph; `runtime_calls` may be
cyclic; projections select edge types. § 9.2 TS003: no cycles in the build projection, with a
self-loop check. § 18.1: render a graph of the modelled systems.

## Scope

- Files: `crates/topospec-core/src/graph.rs`, `crates/topospec-cli/src/cmd/graph.rs`,
  `crates/topospec-core/tests/graph.rs`, `fixtures/graph/`, `fixtures/b10x/generated/build.mmd`;
  a TS003 call added to `crates/topospec-cli/src/cmd/validate.rs` (after `story:load-and-resolve`).
- Typed projections by edge type; strongly connected components over the build projection.
- The predicates sit behind a trait `GraphPredicates` in `crates/topospec-core/src/graph.rs`
  (cycles, reachability with a witness path, reverse reachability, layer matrix, containment tree,
  graph diff), with one implementation in topospec until the shared library requested from
  MetaSpec lands (design § 22 R7); callers use the trait only.
- TS003 as a built-in check of `topospec validate`: each cycle reported once, as its sorted
  member list; a self-loop is a cycle of one; exit 1.
- `topospec graph --spec <file> --view build --format mermaid`.
- Fixtures: `fixtures/graph/fail-TS003-cycle.yaml` (three systems), `fail-TS003-self-loop.yaml`,
  `pass-runtime-cycle.yaml`.

## Acceptance

`topospec graph --spec fixtures/b10x/ecosystem.yaml --view build --format mermaid` prints a file
byte-identical to the committed `fixtures/b10x/generated/build.mmd`, which names all six slice
systems.
