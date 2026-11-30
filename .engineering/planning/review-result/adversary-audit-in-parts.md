---
format: aep.planning-md/3
id: review-result:adversary-audit-in-parts
kind: review-result
status: active
title: 'Adversary, story audit-in-parts: four red cases, two notes'
relations:
- reviews: story:audit-in-parts
revision: 1
---
# Adversary, story audit-in-parts: four red cases on hand-built states, two notes

Four failing cases on adv/audit-in-parts (b6c7ee8): the test step's grouping check accepts states the
slow lane's byte comparison would catch. The four groups together reproduce the single 94-mutant run.

```findings
[
{"file":"crates/topospec-core/tests/mutation_audit.rs","line":383,"category":"property","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"grouping_findings does not compare the reports' spec_digest across groups, so a group file from another spec revision with a pasted sources_digest passes the test step"},
{"file":"crates/topospec-core/tests/mutation_audit.rs","line":383,"category":"property","severity":"note","verdict":"INFEASIBLE","origin":"undecided","message":"a group that lists one mutant ID twice, counts unchanged, passes the grouping check"},
{"file":"crates/topospec-core/tests/mutation_audit.rs","line":431,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"undecided","message":"a group's mutant list is compared with its count only against the bound of 30, so a list one shorter than counts.mutants passes"},
{"file":"crates/topospec-core/tests/mutation_audit.rs","line":411,"category":"contract-drift","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"a result's command is never checked against its classes, so a refusals run without --class grant-add passes"},
{"file":"docs/design/topospec-v0.1.md","line":709,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"pre-existing","message":"R29 (6) says 10 unavailable sites while the committed outcomes report and item (7) say 16"},
{"file":".github/workflows/slow.yml","line":6,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"pre-existing","message":"the slow lane's path filter leaves out Cargo.lock, .config/nextest.toml and Taskfile.yml"}
]
```
