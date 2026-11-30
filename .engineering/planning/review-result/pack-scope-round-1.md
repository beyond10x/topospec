---
format: aep.planning-md/3
id: review-result:pack-scope-round-1
kind: review-result
status: active
title: Scope critic, pack plan round 1
relations:
- reviews: epic:metaspec-pack
- reviews: story:spec-layers
- reviews: story:spec-review-fixes
- reviews: story:spec-diff-gate
- reviews: story:graph-projection
- reviews: story:kpi-catalogue
- reviews: story:pack-manifest
- reviews: story:conformance-report
- reviews: story:relocation-change
- reviews: epic:m2-semantic-mvp
revision: 1
---
needs-revision

Scope critic over the same set. 9 promises of epic:metaspec-pack extracted, 8 traced fully. All 19 NEEDS-CHANGE findings of review-result:design-review-spec map to items 1-12 of story:spec-review-fixes. 6 findings.

```findings
- file: .engineering/planning/epic/m2-semantic-mvp.md
  line: 22
  category: scope
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "story:spec-diff-gate claims an outcome that no sentence of epic:m2-semantic-mvp asks for"
- file: .engineering/planning/epic/metaspec-pack.md
  line: 35
  category: scope
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "the epic scope lists two stories of epic:m2-semantic-mvp that serve no sentence of the pack outcome"
- file: .engineering/planning/story/pack-manifest.md
  line: 40
  category: scope
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "story:pack-manifest lists the blocks and kpis sections that story:spec-layers and story:kpi-catalogue already claim"
- file: .engineering/planning/epic/metaspec-pack.md
  line: 16
  category: scope
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "no story claims metaspec pack check over the complete manifest"
- file: .engineering/planning/story/kpi-catalogue.md
  line: 68
  category: scope
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "proposed_relationship_share and unknown_verdict_share name no design section"
- file: .engineering/planning/story/spec-review-fixes.md
  line: 59
  category: scope
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "item 12 defers the base-revision check to M7 while story:relocation-change specifies a stale-base fixture"
```
