---
format: aep.planning-md/3
id: story:audit-in-parts
kind: story
status: implemented
title: The mutation audit runs in groups, each within 60 s
relations:
- decomposes: epic:m2-semantic-mvp
- serves: vision:topospec
- depends_on: story:approval-records
scope:
- confidence: cited
  path: .github/workflows/slow.yml
- confidence: cited
  path: Taskfile.yml
- confidence: cited
  path: crates/topospec-core/tests/audit_lane.rs
- confidence: cited
  path: crates/topospec-core/tests/fixtures
- confidence: cited
  path: crates/topospec-core/tests/mutation_audit.rs
- confidence: cited
  path: crates/topospec-core/tests/mutation_audit_adversary.rs
- confidence: cited
  path: docs/design/topospec-v0.1.md
revision: 8
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T11:33:55Z", actor: "human:operator", revision: 6}
- {from: "proposed", to: "active", at: "2026-11-30T11:41:11Z", actor: "human:operator", revision: 7}
- {from: "active", to: "implemented", at: "2026-11-30T12:18:02Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
## Outcome

The ESS mutation audit of `spec/` runs as several tests, each over a fixed group of mutant classes
(`ess verify conform mutate --class`) of at most 30 mutants, about a third of the 60 s bound on an
idle host, so each test stays within the bound under the host load measured on 2026-11-30; the
committed result lists the classes `mutate` offers and holds one report per group, and the audit's
assertions hold over all of them. The regeneration test of each group (the slow lane) fails when
`mutate` offers a class the committed list lacks.

## Context

The audit is one ignored test of the `slow` lane (design § 22 R29). On 2026-11-30, with the host's
load average near 75, it was killed at 60.005 s on the commit of `story:approval-records`
(feb9a4f): run one after the other the base took 68 s and the story 110 s wall time, side by side
62 s and 70 s of CPU. The base was already over the bound under load, and every story that adds to
`spec/` adds mutants (51, 90, 92, 94 across this slice). AGENTS.md of the organization: a test over
60 s is a defect, fixed before the next feature; raising a timeout is not a fix.

## Scope

- `crates/topospec-core/tests/mutation_audit.rs`: one ignored regeneration test per class group,
  each running `mutate --class` for its classes; the groups chosen so that no group holds more than
  30 mutants (each took about a third of the bound on an idle host at feb9a4f), the grouping
  recorded with each group's mutant count and time; the test step's
  assertions read every group's report (no survivor, no unwitnessed or inconclusive mutant, the
  exit status rules of R29 (5) and (6)) and fail when a class `mutate` offers is in no group.
- `crates/topospec-core/tests/fixtures/mutation-audit.json` (or one file per group): format
  `topospec-mutation-audit/2`, the digest of R29 (1) unchanged.
- `Taskfile.yml` `slow:audit` and `.github/workflows/slow.yml` run every group, and the lane's path
  filter names every group file; `crates/topospec-core/tests/audit_lane.rs` (the filter's test) and
  `mutation_audit_adversary.rs` follow the new shape. `story:benchmark-
  cpu-time` edits the `slow` task's benchmark step in the same file and runs after this story.
- `docs/design/topospec-v0.1.md`: an item of R29 for the grouping and the bound.

## Out of Scope

The 60 s bound and the 120 s test step; the ESS synthesis cost itself, which the ESS maintainers
track (R30 (6), R31 (8)).

## Acceptance

The test step's test `mutation_audit::every_class_is_in_one_group_of_at_most_30_mutants` reads the committed result and passes when every class of its committed class list is in exactly one group, no group holds more than 30 mutants, and every group's report meets the assertions of R29 (2), where at feb9a4f the committed result is one report of all 94 mutants and lists no classes.
