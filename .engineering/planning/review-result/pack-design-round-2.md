---
format: aep.planning-md/3
id: review-result:pack-design-round-2
kind: review-result
status: active
title: Design critic, pack plan round 2
relations:
- reviews: epic:metaspec-pack
- reviews: story:spec-layers
- reviews: story:spec-review-fixes
- reviews: story:spec-diff-gate
- reviews: story:graph-projection
- reviews: story:kpi-catalogue
- reviews: story:pack-manifest
- reviews: story:pack-tool
- reviews: story:conformance-report
- reviews: story:relocation-change
revision: 1
---
# Design critic, pack plan round 2

```findings
[
{"file":".engineering/planning/story/kpi-catalogue.md","line":58,"category":"design","severity":"blocker","verdict":"needs-revision","origin":"introduced","message":"unresolved_responsibility_count reads System.owns, which story:spec-review-fixes adds, with no depends_on edge"},
{"file":".engineering/planning/story/spec-layers.md","line":54,"category":"design","severity":"warning","verdict":"needs-revision","origin":"introduced","message":"the scope edits design R13, which story:spec-review-fixes records"},
{"file":".engineering/planning/story/conformance-report.md","line":53,"category":"design","severity":"warning","verdict":"needs-revision","origin":"introduced","message":"no body says a TS003 finding's subject is a link ID of the cycle"},
{"file":".engineering/planning/story/pack-tool.md","line":40,"category":"design","severity":"warning","verdict":"needs-revision","origin":"introduced","message":"the example class makes docs/metaspec-pack-check.json stale and no scope re-runs it"},
{"file":".engineering/planning/story/pack-tool.md","line":47,"category":"design","severity":"warning","verdict":"needs-revision","origin":"introduced","message":"no story shows render check ran over the b10x projection"}
]
```
