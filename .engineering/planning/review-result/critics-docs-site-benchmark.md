---
format: aep.planning-md/3
id: review-result:critics-docs-site-benchmark
kind: review-result
status: active
title: 'Plan critics, stories docs-site and benchmark-cpu-time: rounds 1 to 3'
relations:
- reviews: story:docs-site
- reviews: story:benchmark-cpu-time
revision: 1
---
# Plan critics, stories docs-site and benchmark-cpu-time: rounds 1 to 3

Round 1: design approve; acceptance, scope and parallel safety needs-revision (docs-site: the
landing paragraph only in Scope, three outcomes in one acceptance, no install route;
benchmark-cpu-time: the whole of task slow named, no load named, CPU time against a wall-time
target and KPI, the design document and the slow task shared without edges).

Round 2: scope and parallel safety approve; acceptance needs-revision (a before state that one
failure does not reproduce, no failing side, a necessary condition only).

Round 3 (acceptance only): benchmark-cpu-time approved; docs-site needed one statement and a third
planted fixture in Scope, both applied in revision 14; the slow task's filter now names the new
benchmark test (benchmark-cpu-time revision 7).

```findings
[
{"file":".engineering/planning/story/docs-site.md","line":74,"category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the Acceptance had a second sentence about the getting-started output test, a second statement with no before state and no failing side"},
{"file":".engineering/planning/story/docs-site.md","line":72,"category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the Acceptance required a third planted fixture (landing page) the Scope did not build"}
]
```
