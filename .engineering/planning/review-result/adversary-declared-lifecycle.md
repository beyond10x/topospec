---
format: aep.planning-md/3
id: review-result:adversary-declared-lifecycle
kind: review-result
status: active
title: 'Adversary, story declared-lifecycle: needs change'
relations:
- reviews: story:declared-lifecycle
revision: 1
---
# Adversary, story declared-lifecycle: needs change

```findings
[
{"file":"crates/topospec-cli/src/cmd/check.rs","line":341,"category":"contract-drift","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"check no longer refuses a system lifecycle outside the six default states (exit 2 at the base) and answers UNKNOWN or PASS over a topology validate refuses with TS-LIFECYCLE-STATE"},
{"file":"spec/4-composition/ecosystem.yaml","line":213,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"DeclareSystemLifecycle accepts a second lifecycle for one ecosystem under another lifecycle_id, contradicting SystemLifecycleId and the one declaration per ecosystem the loader reads"},
{"file":"spec/4-composition/ecosystem.yaml","line":337,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"AssessSystem records two assessments of one name on one system under different assessment_ids, which the loader refuses as TS-SCHEMA"},
{"file":"spec/4-composition/ecosystem.yaml","line":252,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"EnterDeclaredState and TakeDeclaredTransition take any lifecycle_id with no tie to the system's ecosystem, and EnterDeclaredState can leave a terminal declared state"},
{"file":"spec/4-composition/ecosystem.yaml","line":293,"category":"judgement","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"TakeDeclaredTransition never checks that its input from is the system's stored state; R30 (6)(b) records this as inexpressible in ESS 0.99.22"}
]
```
