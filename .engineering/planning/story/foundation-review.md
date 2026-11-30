---
format: aep.planning-md/3
id: story:foundation-review
kind: story
status: implemented
title: 'M0: written reuse decision for ESS and MetaSpec, put to the owner as lettered options'
relations:
- decomposes: epic:m0-foundation-review
- serves: vision:topospec
scope:
- confidence: cited
  path: docs/design/m0-foundation-review.md
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:00:47Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"review_outcome":2}}}
- {from: "proposed", to: "active", at: "2026-11-30T01:30:02Z", actor: "human:operator", revision: 6, decided_on: {"recorded":{"review_outcome":2}}}
- {from: "active", to: "implemented", at: "2026-11-30T01:36:04Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1,"review_outcome":2}}}
---
## Epic

Decomposes `epic:m0-foundation-review`.

## Context

Design § 4 sets an integration decision gate: inspect ESS and MetaSpec schema, identity, graph,
invariant and transition semantics before choosing serialization or execution strategy. CloudSpec,
AgenticSpec and OrgSpec are the precedent: how a domain specification of this ecosystem is built.

## Scope

- `docs/design/m0-foundation-review.md`: per need (typed IDs and cross-spec references, typed
  entities, typed edges with attributes, graph predicates, invariants, lifecycle state machine,
  change operations against a base revision, canonical digest, observations with provenance,
  conformance scenarios and negative cases, projections, a callable Rust API) the covering
  primitive with a citation, or `gap`.
- How CloudSpec, AgenticSpec and OrgSpec are built, with citations.
- Options for § 20 item 2, each with what it costs and gives, and a recommendation; the options
  go to the owner. The owner's answer is recorded in design § 22 under `epic:m0-foundation-review`.
- The vocabulary mapping (§ 18 M0 "agreed vocabulary"): TopoSpec term to the term of the
  specification it builds on.
- Existing catalog manifests in public repositories (§ 20 item 9), each with its path.
- Design § 22: a row recording the agreed vocabulary, pointing at § 6 of the review.
- Questions for the MetaSpec owner, sent through the owner of this project; no edit in another
  repository.

## Acceptance

`docs/design/m0-foundation-review.md` lists every need of the Scope's first bullet with a
`repository:path:line` citation or the word `gap`.
