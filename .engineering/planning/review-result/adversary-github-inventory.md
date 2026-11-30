---
format: aep.planning-md/3
id: review-result:adversary-github-inventory
kind: review-result
status: active
title: 'Adversary, story github-inventory: needs change'
relations:
- reviews: story:github-inventory
revision: 1
---
# Adversary, story github-inventory: needs change

```findings
[
{"file":"crates/topospec-adapters/src/github.rs","line":230,"category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"a repository bound to several systems yields one observation per system with no ambiguous attribution, against design 6.6"},
{"file":"crates/topospec-adapters/src/github.rs","line":209,"category":"boundary","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"a 404 on a renamed owner's listing ends the whole run instead of falling back to the redirect-following repository lookup"},
{"file":"crates/topospec-core/src/observe.rs","line":29,"category":"contract-drift","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the record omits confidence and attribution, which the ESS Observation in spec/5-evidence/observation.yaml requires"},
{"file":"crates/topospec-cli/src/cmd/discover.rs","line":152,"category":"contract-drift","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"a recording with a malformed recorded_at exits 4 and blames the API, where the documented code for an invalid recording is 2"},
{"file":"crates/topospec-cli/src/cmd/discover.rs","line":30,"category":"boundary","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"--api accepts a user and password in the URL, which then reach stderr and the url fields of a recording"},
{"file":"crates/topospec-cli/src/cmd/discover.rs","line":188,"category":"judgement","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"the output write is not atomic, so a write failing partway leaves a truncated file despite the nothing-is-written promise"},
{"file":"crates/topospec-adapters/tests/http.rs","line":38,"category":"judgement","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"the connect-timeout test only pins the constants and stays green when the connect timeout is removed from the agent"}
]
```
