---
format: aep.planning-md/3
id: review-result:pack-design-round-1
kind: review-result
status: active
title: Design critic, pack plan round 1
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
revision: 1
---
needs-revision

Design critic over the same set. 8 findings; no cycle in about 75 depends_on edges.

```findings
- file: .engineering/planning/story/kpi-catalogue.md
  line: 55
  category: design
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "expired_exception_count names block exception, which story:spec-layers does not create (Exception lives in the policy block)"
- file: .engineering/planning/story/graph-projection.md
  line: 55
  category: design
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "the acceptance needs a manifest declaring the document class, written only by story:pack-manifest, a dependent of this story"
- file: .engineering/planning/story/pack-manifest.md
  line: 35
  category: design
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "ci/pack-manifest.yaml has three owners; pack-manifest should add only the documents and tool sections"
- file: .engineering/planning/story/spec-diff-gate.md
  line: 35
  category: design
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "the acceptance names topospec.topology.EdgeType, which story:spec-layers removes, and no edge orders the two"
- file: .engineering/planning/story/graph-projection.md
  line: 45
  category: design
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "the link id has no stated format, though story:conformance-report relies on it"
- file: .engineering/planning/epic/metaspec-pack.md
  line: 35
  category: design
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "the epic lists story:spec-review-fixes and story:spec-diff-gate as its own, but both decompose epic:m2-semantic-mvp"
- file: .engineering/planning/story/kpi-catalogue.md
  line: 42
  category: design
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "the catalogue status planned or computed has no owner of its flip"
- file: .engineering/planning/story/pack-manifest.md
  line: 52
  category: design
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "the whole pack outcome waits on story:conformance-report and M3 and M4 though only the tool section needs it"
```
