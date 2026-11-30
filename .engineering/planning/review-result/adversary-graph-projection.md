---
format: aep.planning-md/3
id: review-result:adversary-graph-projection
kind: review-result
status: active
title: 'Adversary, story graph-projection: needs change'
relations:
- reviews: story:graph-projection
revision: 1
---
# Adversary, story graph-projection: needs change

```findings
[
{"file":"crates/topospec-core/src/project.rs","line":143,"category":"contract-drift","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"an authority, infrastructure or artifact end with the ID of a part is drawn on that part, so MetaSpec shows build self-loops and cycles that TS003 accepts, against docs/graph.md and answer 4 (red case project_adversary::an_end_of_another_specification_is_no_part_even_when_a_part_has_its_id)"},
{"file":"crates/topospec-core/src/project.rs","line":172,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"source.path is the --spec text as given, so an equivalent path changes the bytes and an absolute path writes a local home path into a file meant for a public repository"},
{"file":".engineering/planning/story/pack-manifest.md","line":42,"category":"contract-drift","severity":"note","verdict":"INFEASIBLE","origin":"pre-existing","message":"the planned class key formats is refused by MetaSpec 0.2.0 (manifest_invalid), the tag the story's acceptance names; it cannot be fixed in this unit"}
]
```
