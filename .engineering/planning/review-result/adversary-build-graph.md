---
format: aep.planning-md/3
id: review-result:adversary-build-graph
kind: review-result
status: active
title: 'Adversary, story build-graph: needs change'
relations:
- reviews: story:build-graph
revision: 1
---
# Adversary, story build-graph: needs change

```findings
[
{"file":"crates/topospec-core/src/graph.rs","line":70,"category":"contract-drift","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"projection nodes are keyed by ID alone, so an artifact or infrastructure endpoint sharing a system's ID merges into that system and yields a false TS003 cycle (red cases core graph_adversary.rs:34 and :46)"},
{"file":"docs/graph.md","line":11,"category":"judgement","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"the claim that TS001's one namespace makes an ID name one node of any kind is false for unresolved endpoint kinds, a state no fixture reaches today"},
{"file":"docs/graph.md","line":13,"category":"judgement","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"a build cycle closed through a provider's contract or capability endpoint is not reported by TS003, a design choice the owner has not ruled on"},
{"file":"docs/design/topospec-v0.1.md","line":685,"category":"acceptance","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the story scope names six trait predicates and only cycles shipped, with the narrowing recorded by the unit inside an owner-decided R7 row"}
]
```
