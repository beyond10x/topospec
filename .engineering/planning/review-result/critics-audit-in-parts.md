---
format: aep.planning-md/3
id: review-result:critics-audit-in-parts
kind: review-result
status: active
title: 'Plan critics, audit-in-parts, benchmark-cpu-time, lifecycle-guards: rounds 1 and 2'
relations:
- reviews: story:audit-in-parts
- reviews: story:benchmark-cpu-time
- reviews: story:lifecycle-guards-in-the-model
revision: 1
---
# Plan critics, stories audit-in-parts, benchmark-cpu-time, lifecycle-guards-in-the-model: rounds 1 and 2

Round 1: every lane needs-revision. Acceptances started load on a shared host (40 busy loops) or named
a test the split removes; benchmark-cpu-time and audit-in-parts both edit Taskfile.yml with no edge;
lifecycle-guards had no edge to audit-in-parts or approval-records, an empty scope and a parent that
does not ask for it.

Round 2: parallel safety approve. Acceptance needs-revision on audit-in-parts (two outcomes, no source
for the offered classes, count against time), fixed in revision 5: the committed result lists the
classes, one named test applies R29 (2) to every report, the cap of 30 mutants stands for the time.
Scope needs-revision on lifecycle-guards (AssessSystem in the acceptance but not the outcome), fixed in
revision 4. lifecycle-guards stays draft until the ESS release it waits for.

```findings
[
{"file":".engineering/planning/story/audit-in-parts.md","category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the acceptance joined the named test with R29 (2) over every report, which named no test of its own"},
{"file":".engineering/planning/story/audit-in-parts.md","category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the classes mutate offers had no source the test step may read"},
{"file":".engineering/planning/story/audit-in-parts.md","category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the outcome promised time under load while the acceptance checked the mutant count"},
{"file":".engineering/planning/story/lifecycle-guards-in-the-model.md","line":57,"category":"scope","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the acceptance required AssessSystem examples the outcome did not claim"}
]
```
