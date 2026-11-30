---
format: aep.planning-md/3
id: story:load-speed
kind: story
status: draft
title: 'M2: validate of 1,000 systems and 20,000 relationships within 5 s'
relations:
- decomposes: epic:m2-semantic-mvp
revision: 1
---
## Outcome

`topospec validate` of a topology with 1,000 systems and 20,000 relationships ends within the 5 s of
design § 16 in the test profile, with load, resolve, graph checks and policy evaluation together.

## Context

Found by the fix of the adversary findings on `story:boundary-policies` (2026-11-30): policy
evaluation of 1,000 systems and 20,000 downward edges takes 0.72 s, but loading the same topology
takes about 3.2 s in the test profile, leaving little room under the bound for a whole `validate`.
Pre-existing: the load path (`crates/topospec-core/src/load.rs`, `resolve.rs`) was not measured at
that size before. The KPI `validate_seconds_1k` of `story:kpi-catalogue` reads this benchmark.

## Scope

- Measure load, resolve, graph checks and policy evaluation separately at 1,000 systems with 20,000
  relationships; find where the 3.2 s goes.
- Fix what grows faster than linearly in the number of relationships.
- One test with the 5 s bound over the whole `validate` of that topology.

## Acceptance

A test builds a topology of 1,000 systems and 20,000 relationships, runs the whole validation the
CLI runs, and passes within 5 s in the test profile; the report names the time of each phase before
and after.
