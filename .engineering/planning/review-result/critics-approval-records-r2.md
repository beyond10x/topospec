---
format: aep.planning-md/3
id: review-result:critics-approval-records-r2
kind: review-result
status: active
title: 'Plan critics, story approval-records after declared-lifecycle: rounds 1 and 2'
relations:
- reviews: story:approval-records
revision: 1
---
# Plan critics, story approval-records after declared-lifecycle: rounds 1 and 2

Round 1: acceptance, scope and parallel safety needs-revision (Outcome and Context deferred the
graduation check to M7 while Scope checked the declared transition; the epic promised TS013 for
relocation only; the Acceptance named one refusal; the work-count baseline of benchmark-cpu-time
was not ordered after the loader change; audit file and spec paths missing from scope).

Round 2: scope approve; acceptance needs-revision (the passing twin of the expired exception),
fixed in revision 24 with an expiry in the future; parallel safety needs-revision (docs/format.md,
docs/policy.md, policy.rs, cmd/validate.rs, cmd/change.rs and spec_design.rs missing from scope),
fixed by adding them as inferred paths.

```findings
[
{"file":".engineering/planning/story/approval-records.md","line":118,"category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the acceptance expected exit 0 for the expired exception with its approval present, which stays expired"},
{"file":".engineering/planning/story/approval-records.md","line":82,"category":"parallel-safety","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the scope omitted docs/format.md, docs/policy.md, policy.rs, cmd/validate.rs, cmd/change.rs and spec_design.rs"}
]
```
