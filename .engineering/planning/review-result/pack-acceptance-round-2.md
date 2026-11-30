---
format: aep.planning-md/3
id: review-result:pack-acceptance-round-2
kind: review-result
status: active
title: Acceptance critic, pack plan round 2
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
# Acceptance critic, pack plan round 2

```findings
[
{"file":".engineering/planning/story/kpi-catalogue.md","line":75,"category":"acceptance","severity":"warning","verdict":"needs-revision","origin":"introduced","message":"the reads cells are bare names while the acceptance requires qualified ESS names or unlisted non-model sources, so the test has no fixed rule"},
{"file":".engineering/planning/story/conformance-report.md","line":54,"category":"acceptance","severity":"warning","verdict":"needs-revision","origin":"introduced","message":"the acceptance names fixtures/conform/error-stale-projection/ but the Scope fixture list omits it"},
{"file":".engineering/planning/story/conformance-report.md","line":52,"category":"acceptance","severity":"warning","verdict":"needs-revision","origin":"introduced","message":"no acceptance clause reads the KPI status move in kpis/catalogue.yaml"},
{"file":".engineering/planning/story/relocation-change.md","line":53,"category":"acceptance","severity":"blocker","verdict":"needs-revision","origin":"introduced","message":"the glob fail-<code>.yaml does not match fail-TS002-unknown-system.yaml"},
{"file":".engineering/planning/story/relocation-change.md","line":53,"category":"acceptance","severity":"warning","verdict":"needs-revision","origin":"introduced","message":"the 256-case property test is in no acceptance clause"},
{"file":".engineering/planning/story/spec-review-fixes.md","line":72,"category":"acceptance","severity":"warning","verdict":"needs-revision","origin":"introduced","message":"the acceptance reads the same with R13 unwritten"},
{"file":".engineering/planning/story/pack-tool.md","line":48,"category":"acceptance","severity":"warning","verdict":"needs-revision","origin":"introduced","message":"the link <a>-><b> uses placeholders and a two-system cycle has two links"},
{"file":".engineering/planning/epic/metaspec-pack.md","line":56,"category":"acceptance","severity":"warning","verdict":"needs-revision","origin":"introduced","message":"render check ran for the b10x document has no trust step and no child acceptance checks it"},
{"file":".engineering/planning/epic/metaspec-pack.md","line":54,"category":"acceptance","severity":"warning","verdict":"needs-revision","origin":"introduced","message":"the acceptance joins three independent commands with and"}
]
```
