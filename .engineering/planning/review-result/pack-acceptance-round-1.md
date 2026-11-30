---
format: aep.planning-md/3
id: review-result:pack-acceptance-round-1
kind: review-result
status: active
title: Acceptance critic, pack plan round 1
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

Acceptance critic over epic:metaspec-pack, its stories, story:spec-review-fixes, story:spec-diff-gate and the amended story:conformance-report and story:relocation-change. 12 findings; story:spec-layers and story:spec-diff-gate had none.

```findings
- file: .engineering/planning/story/spec-review-fixes.md
  line: 66
  category: acceptance
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "the acceptance names ess verify scenarios, which ess verify --help does not list, and hedges with another command, so there is no command to run"
- file: .engineering/planning/story/spec-review-fixes.md
  line: 66
  category: acceptance
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "no NEEDS-CHANGE finding that R13 does not answer is not checkable: aep plan artifact findings answers nothing to compare and no step maps a finding to an R13 answer"
- file: .engineering/planning/story/spec-review-fixes.md
  line: 66
  category: acceptance
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "the acceptance joins three independent outcomes (validate, scenarios, R13 coverage)"
- file: .engineering/planning/story/graph-projection.md
  line: 55
  category: acceptance
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "the acceptance needs a manifest declaring the document class, which only story:pack-manifest writes and it depends on this story"
- file: .engineering/planning/story/graph-projection.md
  line: 54
  category: acceptance
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "the acceptance joins byte-identical CLI output and a MetaSpec pack check, two independent outcomes"
- file: .engineering/planning/story/kpi-catalogue.md
  line: 80
  category: acceptance
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "the test of block and reads names has nothing to read for 14 of 19 rows: the second table has no block or reads column and gated rows read prose"
- file: .engineering/planning/story/kpi-catalogue.md
  line: 79
  category: acceptance
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "the acceptance joins a MetaSpec run and a Rust test, two independent outcomes"
- file: .engineering/planning/story/pack-manifest.md
  line: 51
  category: acceptance
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "each finding on a part or link marked is vacuous when the b10x document yields no findings; no finding that must appear is named"
- file: .engineering/planning/story/pack-manifest.md
  line: 46
  category: acceptance
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "the acceptance run is recorded as evidence names no place or record"
- file: .engineering/planning/story/conformance-report.md
  line: 59
  category: acceptance
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "the acceptance covers none of the topospec-check/1 output, error JSON, stale projection refusal, not_run or kpis the amended scope adds"
- file: .engineering/planning/story/relocation-change.md
  line: 51
  category: acceptance
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "the acceptance reads the same whether or not RelocateSystem was specified and never checks the fail fixtures or the property test"
- file: .engineering/planning/epic/metaspec-pack.md
  line: 15
  category: acceptance
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "the epic has no Acceptance section and its Outcome names no exit status, manifest or metaspec build"
```
