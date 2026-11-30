---
format: aep.planning-md/3
id: review-result:adversary-conformance-report
kind: review-result
status: active
title: 'Adversary, story conformance-report: needs change'
relations:
- reviews: story:conformance-report
revision: 1
---
# Adversary, story conformance-report: needs change

```findings
[
{"file":"crates/topospec-core/src/conform.rs","line":433,"category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"a GitHub repository observation marks a system observed, so a run with no manifest evidence (b10x with github.json alone) is PASS instead of UNKNOWN, against design 10.5 and R23 (5)"},
{"file":"crates/topospec-core/src/conform.rs","line":651,"category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the verdict ignores coverage with complete false (unexamined, unresolved, ambiguous), so b10x with both observation files is PASS, against design 10.5, 18.2 and R17 (4)"},
{"file":"crates/topospec-core/src/conform.rs","line":663,"category":"contract-drift","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"build_cycle_count counts only built-in build_depends_on cycles while the catalogue defines it as the findings of TS003, so a graph-acyclic policy's TS003 finding sits in the answer beside a KPI of 0"},
{"file":"crates/topospec-core/src/conform.rs","line":null,"category":"judgement","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"freshness is judged only against repository observations, so Cargo evidence given without a GitHub observation is never stale whatever its age"}
]
```
