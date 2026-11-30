---
format: aep.planning-md/3
id: review-result:adversary-audit-once
kind: review-result
status: active
title: 'Adversary, story audit-once: needs change'
relations:
- reviews: story:audit-once
revision: 1
---
# Adversary, story audit-once: needs change

```findings
[
{"file":"crates/topospec-core/tests/mutation_audit.rs","line":110,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"findings passes a report with an unwitnessed or inconclusive mutant, which ess exits 3 on, and the regeneration neither checks nor records the exit status (red cases in mutation_audit_adversary.rs:31 and :45)"},
{"file":".github/workflows/check.yml","line":162,"category":"judgement","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"no CI job reruns the mutation audit after this story, so a digest copied from the stale-check failure (mutation_audit.rs:237) passes CI without any audit of the changed spec/"},
{"file":"crates/topospec-core/tests/mutation_audit.rs","line":209,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the doc comment says the test step fails until the rewritten result is committed, but the test step reads the working tree and passes on an uncommitted clean rewrite"}
]
```
