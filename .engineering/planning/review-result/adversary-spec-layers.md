---
format: aep.planning-md/3
id: review-result:adversary-spec-layers
kind: review-result
status: active
title: 'Adversary, story spec-layers: needs change'
relations:
- reviews: story:spec-layers
revision: 1
---
# Adversary, story spec-layers: needs change

```findings
[
{"file":"docs/design/topospec-v0.1.md","line":691,"category":"contract-drift","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"R13 (4) cites a rule that a pack directory may not hold a name starting with metaspec, which MetaSpec 0.2.0 does not enforce and which the pack (--pack .) breaks with docs/design/metaspec-pack-answers.md; red case at crates/topospec-core/tests/spec_layers_adversary.rs:53"},
{"file":"docs/design/topospec-v0.1.md","line":null,"category":"judgement","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"R13 states no layer-direction rule and nothing checks one; an upward relation (Exception to topospec.system.System) is accepted by ESS, MetaSpec 0.2.0 and the suite"},
{"file":"AGENTS.md","line":25,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the map row for ci/ omits pack-manifest.yaml, and the spec/ row does not mention the blocks or layer directories"},
{"file":"docs/design/topospec-v0.1.md","line":null,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"R13 (1) puts every closed set in shared while docs/format.md places lifecycle in 2-model/system.yaml, and R13 (3) says the negative examples differ from spec/ only in their defect, though both are minimal subsets"},
{"file":"spec/system.yaml","line":3,"category":"judgement","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"ESS classifies the split as 19 breaking changes while the system version stays v1; no consumer of the qualified names was found"}
]
```
