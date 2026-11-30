---
format: aep.planning-md/3
id: story:approval-records
kind: story
status: implemented
title: 'M4: approvals are typed records and a topology declares who must approve what'
relations:
- decomposes: epic:m4-boundary-governance
- serves: vision:topospec
- depends_on: story:audit-once
- depends_on: story:load-speed
- depends_on: story:example-sources
- depends_on: story:declared-lifecycle
scope:
- confidence: inferred
  path: crates/topospec-cli/src/cmd/change.rs
- confidence: inferred
  path: crates/topospec-cli/src/cmd/validate.rs
- confidence: cited
  path: crates/topospec-cli/tests
- confidence: cited
  path: crates/topospec-core/src/change.rs
- confidence: cited
  path: crates/topospec-core/src/load.rs
- confidence: cited
  path: crates/topospec-core/src/model.rs
- confidence: inferred
  path: crates/topospec-core/src/policy.rs
- confidence: cited
  path: crates/topospec-core/tests/fixtures/mutation-audit.json
- confidence: cited
  path: crates/topospec-core/tests/main.rs
- confidence: inferred
  path: crates/topospec-core/tests/spec_design.rs
- confidence: cited
  path: docs/design/topospec-v0.1.md
- confidence: inferred
  path: docs/format.md
- confidence: cited
  path: docs/metaspec-pack-render.txt
- confidence: cited
  path: docs/pack-check.json
- confidence: inferred
  path: docs/policy.md
- confidence: cited
  path: fixtures/b10x/ecosystem.yaml
- confidence: cited
  path: fixtures/b10x/generated/b10x.topospec-graph.yaml
- confidence: cited
  path: fixtures/negative/upward-build-edge/ecosystem.yaml
- confidence: cited
  path: spec/0-foundation/shared.yaml
- confidence: cited
  path: spec/1-governance/policy.yaml
- confidence: cited
  path: spec/2-model/system.yaml
- confidence: cited
  path: spec/4-composition/ecosystem.yaml
- confidence: cited
  path: spec/ess-inputs.yaml
- confidence: cited
  path: spec/scenarios
- confidence: cited
  path: website/getting-started
revision: 27
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T08:31:07Z", actor: "human:operator", revision: 18}
- {from: "proposed", to: "active", at: "2026-11-30T10:53:28Z", actor: "human:operator", revision: 26}
- {from: "active", to: "implemented", at: "2026-11-30T12:18:01Z", actor: "human:operator", revision: 27, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
## Outcome

An approval is a typed record, and a topology declares which owners must approve which kind of
decision: an exception, a lifecycle transition (graduation among them) and a change that touches
more than one system. `topospec validate --strict` refuses an exception that lacks a required
approval or has expired (TS015), and `topospec change validate` refuses a relocation or a declared
lifecycle `transition` (a graduation is one, design § 22 R30) that lacks its required approval
(TS013). For the separate `graduate` operation of § 11.4 and changes touching several systems the
record and the rule name the subject kind; their refusal comes with those operations in M7.

## Context

Design § 20 item 8 asks who approves cross-system changes, exceptions and graduation decisions. The
owner decided on 2026-11-30 for b10x: the owner of each affected system approves its exceptions,
lifecycle transitions and cross-system changes. The mechanism is TopoSpec's; the rule is each
ecosystem's data. Today `topospec.policy.Exception.approval` is free text marked UNMAPPED
(spec/1-governance/policy.yaml), lifecycle transitions name TS013 with no approval evidence
(spec/2-model/system.yaml), and § 9.4, § 11.4 and § 14 ("independent approval for policy changes,
broad exceptions and governance transitions") ask for approvals the model cannot hold.
`epic:m4-boundary-governance` carries this since the owner's decision. The entaxis/topology instance is
the graduation register (the owner, 2026-11-30): a system moves from the beyond10x incubator into the
entaxis organization through it, and its last lifecycle step needs an approval; the record this story
adds is where that approval is held, and `change validate` checks it on the declared `transition`
that takes a system to its graduated state.

## Scope

- `spec/`: an `Approval` record (approver: an owner reference, `topospec.shared.OwnerRef`, the type of
  a system's `owner`; subject: an exception, a lifecycle transition or a change; the topology
  revision; the time) and an approval rule on the ecosystem: per subject kind, the approvers required,
  as roles over the topology (`owner_of_each_affected_system`, a named owner). The exception's
  `approval` field references approvals; the UNMAPPED marker goes.
- `crates/topospec-core`: load the records and the rule; TS015 (exception approved and unexpired) in
  `validate`, TS013 (change approved) in `change validate` for the operations that exist today
  (`relocate`, and the declared `transition` of `story:declared-lifecycle`, design § 22 R30, of which
  a graduation is one); findings in the documented order. Tests, each with its own fixture: an
  exception without its system owner's approval (TS015); an expired exception (TS015); a relocation
  without its system owner's approval (TS013); a declared transition without it (TS013); each passes
  once the approval is present.
- Regenerated because `spec/` and `fixtures/b10x/` change: the audit result of `story:audit-once`
  (`task slow:audit`, the audit step alone, not the benchmark), the b10x projection
  `fixtures/b10x/generated/b10x.topospec-graph.yaml`, and `docs/pack-check.json` and
  `docs/metaspec-pack-render.txt` (shared with `story:example-sources`, which runs first).
  The getting-started transcripts under `website/getting-started/` show the b10x digest; they are
  rewritten with what `crates/topospec-cli/tests/getting_started.rs` prints (shared with
  `story:docs-site`, implemented).
- Deferred to M7, where design § 22 R14 (12) puts the Graduate input and the multi-system operations:
  the TS013 checks of the `graduate` operation of § 11.4 and of a change touching several systems.
  The record and the rule already name those subject kinds, so M7 only applies them.
- `fixtures/b10x/`: the b10x rule (`owner_of_each_affected_system` for every subject kind);
  `fixtures/negative/upward-build-edge/` follows it, as R25 (4) holds it byte-equal to b10x plus one
  edge.
- `docs/design/topospec-v0.1.md`: a new § 22 row, § 20 item 8 answered, the "Open, and decided by the
  owner" line updated (shared with `story:example-sources`, which runs first);
  `crates/topospec-core/tests/main.rs` (shared with `story:load-speed`, which runs first).
  `story:benchmark-cpu-time` runs after this story (its `depends_on` edge): it records its work-count
  baseline over the loader this story changes, and edits the R28 row, `Taskfile.yml` `slow` and
  `load_speed.rs`, none of which this story touches.

## Acceptance

The CLI test table `approval::each_decision_needs_its_owners_approval` runs `topospec validate --strict` and `topospec change validate` over four fixtures (an exception without its system owner's approval, an expired exception, a relocation and a declared transition without it) and four twins that pass (the first three with the owner's approval present, the expired one approved with an `expiry` in the future), and passes when the first four exit 1 with TS015, TS015, TS013 and TS013 and the other four exit 0, where today the free-text `approval` of an exception is not checked and the first fixture exits 0.
