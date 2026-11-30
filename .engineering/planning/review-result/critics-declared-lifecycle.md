---
format: aep.planning-md/3
id: review-result:critics-declared-lifecycle
kind: review-result
status: active
title: 'Plan critics, story declared-lifecycle: rounds 1 and 2'
relations:
- reviews: story:declared-lifecycle
revision: 1
---
# Plan critics, story declared-lifecycle: rounds 1 and 2

Round 1: design approve; acceptance needs-revision (two outcomes in one acceptance; refusals of
assessments, transitions and the default untested); scope needs-revision (item 14 claimed and not
delivered; assessments not in the parent); parallel safety needs-revision (ecosystem.yaml and
ess-inputs.yaml missing from scope; the audit regeneration after audit-once not named).

Round 2, after the revision: acceptance approve; parallel safety approve; scope needs-revision
(item 25 claimed whole, its open review questions carried by nothing), fixed in revision 8 by
claiming the assessments of item 25 only and naming the review questions in Out of Scope.

```findings
[
{"file":".engineering/planning/story/declared-lifecycle.md","category":"scope","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"Context claims epic:format-gaps item 25 whole, but the story carries only the assessments half; open review questions per system are claimed by nothing and not named in Out of Scope"}
]
```
