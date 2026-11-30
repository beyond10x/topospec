---
format: aep.planning-md/3
id: review-result:critics-benchmark-cpu-time-r12
kind: review-result
status: active
title: Plan critics, benchmark-cpu-time revisions 12 and 13
relations:
- reviews: story:benchmark-cpu-time
revision: 1
---
# Plan critics, story benchmark-cpu-time revisions 12 and 13

Revision 12 replaced the instruction count with allocations and allocated bytes: both build nodes
that run `task slow` expose no hardware event source. Acceptance approved revision 12. Scope asked
for revision 12: which topologies the bound covers, what happens to the wall-time test and its
assertions, and amendments of R28 (1) and (5); revision 13 resolved those three and was asked to
name R28 (2) too, done in revision 14 together with the wording that one test holds both the bound
and the added-work case.

```findings
[
{"file":".engineering/planning/story/benchmark-cpu-time.md","category":"scope","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the story did not say which topologies the work bound covers (R28 (5) runs two)"},
{"file":".engineering/planning/story/benchmark-cpu-time.md","category":"scope","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the story did not say whether the wall-time test and its assertions survive"},
{"file":"docs/design/topospec-v0.1.md","line":708,"category":"scope","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"R28 (1), (2) and (5) state the 5 s bound the story removes; the story amended none, then only (1) and (5)"}
]
```
