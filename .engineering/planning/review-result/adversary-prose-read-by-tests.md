---
format: aep.planning-md/3
id: review-result:adversary-prose-read-by-tests
kind: review-result
status: active
title: 'Adversary, story prose-read-by-tests: needs change'
relations:
- reviews: story:prose-read-by-tests
revision: 1
---
# Adversary, story prose-read-by-tests: needs change

```findings
[
{"file":"crates/topospec-cli/tests/prose_paths_adversary.rs","line":70,"category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"a README.md added to a fixture directory that a test lists in full (policy, graph, change, conform, negative, b10x/systems) is prose, so a pull request adding only that file skips the tests that then fail on main; the derivation never sees directory listings"},
{"file":"crates/topospec-cli/tests/prose_paths.rs","line":727,"category":"contract-drift","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"files_named looks a path up only under the repository root, so a Markdown file named relative to its crate directory, which design R27 (3) allows, is not found and stays prose"},
{"file":"crates/topospec-cli/tests/prose_paths.rs","line":278,"category":"judgement","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"the stale check rejects any glob ! line although prose-only.sh accepts !<pattern>, which blocks the natural fix !fixtures/* for the first finding"},
{"file":"crates/topospec-core/tests/spec_layers_adversary.rs","line":21,"category":"judgement","severity":"note","verdict":"INFEASIBLE","origin":"pre-existing","message":"the whole-tree walk reads names under .engineering/, so a prose-only pull request adding .engineering/**/metaspec*.yaml would fail it on main; no realistic change creates such a file"}
]
```
