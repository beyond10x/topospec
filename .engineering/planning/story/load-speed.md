---
format: aep.planning-md/3
id: story:load-speed
kind: story
status: implemented
title: 'M2: validate of 1,000 systems and 20,000 relationships within 5 s'
relations:
- decomposes: epic:m2-semantic-mvp
- serves: vision:topospec
scope:
- confidence: cited
  path: Taskfile.yml
- confidence: cited
  path: crates/topospec-core/src/load.rs
- confidence: cited
  path: crates/topospec-core/src/resolve.rs
- confidence: cited
  path: crates/topospec-core/tests/load_speed.rs
- confidence: cited
  path: crates/topospec-core/tests/main.rs
revision: 11
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T08:29:12Z", actor: "human:operator", revision: 8}
- {from: "proposed", to: "active", at: "2026-11-30T08:29:12Z", actor: "human:operator", revision: 9}
- {from: "active", to: "implemented", at: "2026-11-30T09:31:39Z", actor: "human:operator", revision: 11, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
## Outcome

`topospec validate` of a topology with 1,000 systems and 20,000 relationships ends within the 5 s of
design § 16, with load, resolve, graph checks and policy evaluation together, measured in the `slow`
lane that design § 22 R5 names for this target.

## Context

Found by the fix of the adversary findings on `story:boundary-policies` (2026-11-30): policy
evaluation of 1,000 systems and 20,000 downward edges takes 0.72 s, but loading the same topology
takes about 3.2 s in the test profile, leaving little room under the bound for a whole `validate`.
Pre-existing: the load path (`crates/topospec-core/src/load.rs`, `resolve.rs`) was not measured at
that size before. The KPI `validate_seconds_1k` of `story:kpi-catalogue` reads this benchmark. R5
keeps the target out of the test step.

## Scope

- A benchmark run by a `slow` task in `Taskfile.yml`: it builds the topology of 1,000 systems and
  20,000 relationships, runs the whole validation the CLI runs, prints the time of each phase (load,
  resolve, graph checks, policy evaluation) and fails over 5 s.
- Measure each phase on main first and write the times into this story's body; fix what grows faster
  than linearly in the number of relationships; write the times after.
- `crates/topospec-core/src/load.rs`, `resolve.rs`; the benchmark's test module and its line in
  `crates/topospec-core/tests/main.rs` (shared with `story:approval-records`, which runs after this
  story), excluded from the test step.

## Acceptance

`task slow` runs a benchmark that validates a topology of 1,000 systems and 20,000 relationships as
the CLI does and passes within 5 s, where today no task measures or bounds that time.

## Measured (2026-11-30, story branch, same build host, three runs each)

Load grows linearly: 0.52, 0.95, 1.68, 3.32 and 6.58 s at 2,500, 5,000, 10,000, 20,000 and 40,000
relationships. Phase times before and after the two load fixes (R28):

- load: 1.98-3.51 s before, 1.26-1.93 s after
- resolve: 0.09-0.20 s before, 0.10-0.16 s after
- graph checks: 0.05-0.09 s before, 0.05-0.08 s after
- policy evaluation: 0.18-0.32 s before, 0.20-0.31 s after
- total: 2.30-4.06 s before, 1.78-2.48 s after; one red run on a busier host took 5.78 s
