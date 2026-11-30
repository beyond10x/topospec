---
format: aep.planning-md/3
id: story:spec-review-fixes
kind: story
status: implemented
title: 'M2: the specification gaps of the design review are fixed and recorded as R14'
relations:
- decomposes: epic:m2-semantic-mvp
- serves: vision:topospec
- depends_on: story:spec-layers
scope:
- confidence: cited
  path: Taskfile.yml
- confidence: cited
  path: crates/topospec-core/tests/spec_design.rs
- confidence: cited
  path: docs/design/topospec-v0.1.md
- confidence: cited
  path: docs/format.md
- confidence: cited
  path: spec
revision: 11
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T03:28:45Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-30T04:12:44Z", actor: "human:operator", revision: 10, decided_on: {"recorded":{"review_outcome":12}}}
- {from: "active", to: "implemented", at: "2026-11-30T04:50:51Z", actor: "human:operator", revision: 11, decided_on: {"recorded":{"test_result":1,"review_outcome":13}}}
---
## Epic

Decomposes `epic:m2-semantic-mvp`. Follows `story:spec-layers` (same files).

## Context

ESS hardening technique 8, the design review of `spec/` against design v0.1, recorded as
`review-result:design-review-spec`: 31 findings, after the review reported a planted defect. This
story fixes the ones marked NEEDS-CHANGE and records each decision in design § 22 R14, one item per
finding, citing the finding's message.

## Scope

Owner's defaults, taken:

1. Ecosystem membership is the ecosystem qualifier of an ID (`b10x:` in `b10x:weft`, design § 6.2), not
   `contains` edges; R10 item 4 is superseded.
2. Relationship: optional `optional` (bool), `scope`, `conditions` (list of feature conditions),
   `environment` and `version_constraint` (design § 7), beside `status` and `justification`.
3. System: optional `name`, `owns` and `excludes` (§ 6.4), `roles` and `domains` (secondary kinds and
   domains, § 6.3), `criticality` (closed: exploratory, supporting, strategic, critical) and `brand`;
   an `Alias` type `{name, target}` for the aliases the loader already reads.
4. A `Component` entity `{id, system_id}`, so `contains` and component endpoints resolve (§ 6.1).
5. `IntroduceSystem` refuses an ID that exists or was retired (§ 6.2, TS001).
6. Observation: `observed_at` (timestamp), `confidence` (text, § 10.3), `attribution` (closed: exact,
   ambiguous; § 6.6) and an optional `artifact_digest`.
7. Contract: `visibility` (closed: public, internal), optional `version_scheme` and
   `compatibility_policy` (§ 6.5).
8. Policy: `mode` (closed: report, enforce) and an optional `explanation` (§ 9.1).
9. Exception: `scope` is a system or a relationship, never a binding, policy or ecosystem (§ 9.4); a
   `created_revision`.
10. The ID character set of R11 on the ID types, if ESS can state a pattern; otherwise an ESS-limit
    note in R14.
11. ESS scenarios in `spec/`: each lifecycle transition, each wrong-state refusal and the refused
    reintroduction; `task spec` runs them with `ess verify conform synthesize` and `ess verify conform
    run` against the ESS reference implementation.
12. R6's "change operations": each operation enters `spec/` with the story that implements it;
    Relocate, with its stale-base rule, enters with `story:relocation-change`. Graduate and Deprecate
    inputs, a named layer scheme and the general apply-a-Change base-revision check stay with M7,
    recorded in R14.

13. The nine single-state placeholder lifecycles stay until ESS makes `lifecycle:` optional (ESS story
    `an-entity-may-be-a-stored-record-without-a-lifecycle`, a source format after ESS 0.99.25); each
    carries a summary naming that story.

Items 6, 8 and 9 specify the Observation, Policy and Exception nouns only; evaluating observations stays
with M3 and evaluating policies and exceptions with M4. The loader keeps reading the subset it reads today; `docs/format.md` lists the model fields it does
not read yet.

## Acceptance

`task spec` exits 0, and its output shows `ess specify validate` with no warning and `ess verify
conform run` with 0 failed scenarios out of at least 14 (7 transitions, 6 wrong-state refusals, 1
refused reintroduction), and design § 22 R14 holds one item for each of items 1-12 above.
