---
format: aep.planning-md/3
id: review-result:adversary-model-spec
kind: review-result
status: active
title: Adversary review of story:model-spec
relations:
- reviews: story:model-spec
revision: 1
---
# Adversary review of story:model-spec

```findings
[
{"file":"crates/topospec-core/tests/spec_design.rs","line":228,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"System in spec/ has no domain or layer reference field, though the story keeps Domain and Layer as reference fields and the slice-fixture and boundary-policies stories read them"},
{"file":"crates/topospec-core/tests/model.rs","line":62,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"the negative-example test reads only self-contained copies, so a 15th edge type, a dropped transition or a dropped minimum field in spec/ left the suite green"},
{"file":"spec/ess-inputs.yaml","line":2,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the acceptance command run from the repository root exits 1 on a host whose ess is not the pin, so the negatives are refused there for the version and not their defect"},
{"file":"spec/negative/duplicate-entity-name/ess-inputs.yaml","line":2,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the ess pin is repeated in each negative example's ess-inputs.yaml, not held in one file as the story scopes"},
{"file":".engineering/planning/story/model-spec.md","line":null,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the story scopes Relationship source and target as ESS relations, R10(1) replaced them with EndpointRef, and the story body was not updated"}
]
```
