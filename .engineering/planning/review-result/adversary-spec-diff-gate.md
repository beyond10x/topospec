---
format: aep.planning-md/3
id: review-result:adversary-spec-diff-gate
kind: review-result
status: active
title: 'Adversary, story spec-diff-gate: needs change'
relations:
- reviews: story:spec-diff-gate
revision: 1
---
# Adversary, story spec-diff-gate: needs change

```findings
[
{"file":"ci/spec-diff.sh","line":47,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"an acknowledged id on the acknowledged key line or on the line closing the list skips the reason check, so the gate exits 0 for a breaking change acknowledged with no reason, against R20 (3)"},
{"file":"crates/topospec-core/tests/spec_diff.rs","line":89,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the suite builds only one id with no comma and never a reason line of only #, so removing the comma strip or the non-empty-reason pattern from the script leaves it green"},
{"file":"Taskfile.yml","line":62,"category":"contract-drift","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"SPEC_DIFF_TARGET is checked before origin/$GITHUB_BASE_REF while R20 (2) and the task description give the opposite order; nothing sets SPEC_DIFF_TARGET today"},
{"file":"Taskfile.yml","line":59,"category":"judgement","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"git describe --tags takes any tag as the baseline where the story names the newest release tag; no tag exists yet"},
{"file":"Taskfile.yml","line":58,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the baseline choice (tag first, merge base, baseline without spec/, missing merge base) runs inline in the Taskfile and no test reaches it"}
]
```
