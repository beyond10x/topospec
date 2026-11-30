---
format: aep.planning-md/3
id: review-result:adversary-boundary-policies
kind: review-result
status: active
title: 'Adversary, story boundary-policies: needs change'
relations:
- reviews: story:boundary-policies
revision: 1
---
# Adversary, story boundary-policies: needs change

```findings
[
{"file":"crates/topospec-core/src/policy.rs","line":238,"category":"boundary","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"TS005 builds a witness path for every reached node from every selected start, so a chain of 1,000 systems with no findings runs over the 5 s of design § 16 (500 systems already 3.31 s in the test build, about x8 per doubling)."},
{"file":"crates/topospec-cli/src/cmd/validate.rs","line":75,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"validate sorts finding lines as text, so policy demo:p-x prints before demo:p, against the documented order by code, policy and message that evaluate itself returns."},
{"file":"docs/format.md","line":97,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the table still says the format declares no Policy entities, though policies and policy_files are now read."},
{"file":"docs/format.md","line":159,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the TS-INPUT-SIZE and TS-FILE rows name only system files, though policy files have the same count limit and path checks."},
{"file":"crates/topospec-core/src/load.rs","line":null,"category":"judgement","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"a policy that can never report (source_layers empty, target_layers an empty mapping, or a matrix with no row for a selected layer) loads and passes --strict; nothing in the repository declares one today."},
{"file":"AGENTS.md","line":11,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the State line does not mention policy evaluation or --strict."}
]
```
