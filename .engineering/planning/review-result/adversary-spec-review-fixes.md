---
format: aep.planning-md/3
id: review-result:adversary-spec-review-fixes
kind: review-result
status: active
title: 'Adversary (ESS hardening), story spec-review-fixes: needs change'
relations:
- reviews: story:spec-review-fixes
revision: 1
---
# Adversary (ESS hardening), story spec-review-fixes: needs change

```findings
[
{"file":"spec/4-composition/ecosystem.yaml","line":17,"category":"contract-drift","severity":"warning","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"the loader reads an ecosystem's name and purpose but the ESS Ecosystem holds neither, so the R14 and docs/format.md claim that the loader reads a subset of the model is false (red case every_ecosystem_field_the_loader_reads_is_a_field_of_the_model)"},
{"file":"spec/2-model/system.yaml","line":373,"category":"missing-scenario","severity":"warning","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"SystemById publishes only system_id and state, so the mutation audit marks the five IntroduceSystem sets unobserved_field and no scenario catches a target that stores other values or overwrites them on the refused reintroduction (red case the_mutation_audit_observes_every_field_introduce_system_sets)"},
{"file":"docs/design/topospec-v0.1.md","line":692,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"R14 records neither the compatibility class of its narrowings (every ID type, Exception scope, added required fields) nor why the version stays v1, as R13 (2) did"},
{"file":"spec/0-foundation/shared.yaml","line":117,"category":"ess-limit","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"ess verify diff classes a newtype re-wrapped onto an alphabet-bearing newtype as unknown while the same alphabet added directly is a breaking narrowing, so --fail-on breaking misses the R11 narrowing"},
{"file":"spec/1-governance/policy.yaml","line":72,"category":"spec-gap","severity":"note","verdict":"CONFIRMED","origin":"pre-existing","message":"ExceptionScope has no relation to a System or Relationship, so the second half of design-review finding 28 stays open; ESS refuses a relation through a union field, but two Optional fields with relations would express it"},
{"file":"spec/2-model/system.yaml","line":34,"category":"spec-gap","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"no command writes System's name, owns, excludes, roles, domains, criticality or brand, so they are unreachable in the ESS model and a rename has no command"},
{"file":"crates/topospec-core/src/resolve.rs","line":49,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"pre-existing","message":"with R14 (1) membership by ID qualifier and a loader that requires no qualifier, a declared system with no qualifier or another one belongs to no declared ecosystem"}
]
```
