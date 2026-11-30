---
format: aep.planning-md/3
id: review-result:adversary-relocation-change
kind: review-result
status: active
title: 'Adversary, story relocation-change: needs change'
relations:
- reviews: story:relocation-change
revision: 1
---
# Adversary, story relocation-change: needs change

```findings
[
{"file":"crates/topospec-cli/src/cmd/change.rs","line":41,"category":"contract-drift","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"change validate sorts the post-state lines as text, while docs/change.md and R18 (3) promise the order topospec validate prints (TS003 lines first, then the policy findings in evaluate order); red in change_adversary.rs:76"},
{"file":"crates/topospec-core/src/change.rs","line":292,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"no test ever sees a non-empty edge or system diff, so LocalPredicates::diff returning nothing or swapping added/removed, or the system diff dropping every entry, keeps the suite green; the property test reads raw relationships, so its edge check passes by construction"},
{"file":"crates/topospec-core/src/change.rs","line":275,"category":"property","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the property-test generator always gives each binding its own locator and never produces aliases, policies, packages or capability/contract endpoints, so the rule that every binding at from moves has no test"},
{"file":"spec/6-evolution/change.yaml","line":48,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the ESS StaleBase summary names TS-STALE-BASE, but for the same condition the CLI reports TS002, and ESS accepts a relocation from==to that the CLI refuses with TS-SCHEMA"},
{"file":"docs/change.md","line":29,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"base_revision is what topospec validate --digest prints, but validate prints no digest for a topology with a cycle or an enforced finding, so the base of such a topology cannot be obtained"},
{"file":"docs/design/topospec-v0.1.md","line":450,"category":"judgement","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"11.2 Relocate asks to verify consumer references, but a relationship whose artifact endpoint names the old locator stays and the diff reports edges changed 0 with no finding; R18 does not decide this"}
]
```
