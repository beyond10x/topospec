---
format: aep.planning-md/3
id: review-result:adversary-invalid-edge-in-ci
kind: review-result
status: active
title: 'Adversary, story invalid-edge-in-ci: needs change'
relations:
- reviews: story:invalid-edge-in-ci
revision: 1
---
# Adversary, story invalid-edge-in-ci: needs change

```findings
[
{"file":"crates/topospec-cli/tests/negative.rs","line":137,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"step_tasks reads no task from `task --silent <name>`, so a step written that way that builds without the prose-only skip passes the R25 (3) guard"},
{"file":"crates/topospec-cli/tests/negative.rs","line":123,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"task_text expands only cmds and ignores deps, which Task runs first, so a task that builds through a dependency is not seen by the R25 (3) guard"},
{"file":".engineering/planning/story/invalid-edge-in-ci.md","line":null,"category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"no demonstration pull request exists and the story body has no URL, which its Acceptance requires"},
{"file":".github/workflows/check.yml","line":45,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"removing !cancelled() or the topology_check outcome condition from the upload's if, or changing if-no-files-found, leaves the suite green although R25 (2) requires the upload when the check step failed"},
{"file":"docs/policy.md","line":154,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the doc names the TS005 finding but the negative fixture gives three (cloudspec, ess, substrate reach slot), as R25 (4) states"},
{"file":"Taskfile.yml","line":19,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"task check runs topology:validate after test while CI runs it before the gate, so locally the demonstration change fails in a test, not in the validate step R25 (1) names"}
]
```
