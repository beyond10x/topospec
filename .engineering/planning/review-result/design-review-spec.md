---
format: aep.planning-md/3
id: review-result:design-review-spec
kind: review-result
status: active
title: ESS hardening, design review of spec/ (technique 8)
relations:
- reviews: story:model-spec
revision: 1
---
# ESS hardening, design review of spec/ (technique 8)

```findings
[
{"file":"spec/domains/topology.yaml","line":233,"category":"spec-gap","severity":"warning","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"R10 item 4 makes an ecosystem's systems its contains edges, but contains is system-to-component (design 7) and EndpointKind has no ecosystem, so membership cannot be stated"},
{"file":"spec/domains/topology.yaml","line":326,"category":"spec-gap","severity":"warning","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"R8 makes Relationship an entity because it carries attributes, but it carries only source, target and type"},
{"file":"spec/domains/topology.yaml","line":517,"category":"spec-gap","severity":"warning","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"R6 puts change operations in spec/, but Extract, Split, Consolidate, Delegate and Relocate have no command; Relocate is in the 18.1 slice"},
{"file":"spec/domains/topology.yaml","line":332,"category":"spec-gap","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"Relationship has no status, optionality, scope, conditions, environment, version constraint or justification (design 7, 8), so proposed edges cannot be stated"},
{"file":"spec/domains/topology.yaml","line":542,"category":"spec-gap","severity":"warning","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"IntroduceSystem has no outcome for an existing or retired ID; never reused after retirement (design 6.2, TS001) lives only in a summary"},
{"file":"spec/domains/topology.yaml","line":513,"category":"spec-gap","severity":"warning","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"no command applies a Change at a base revision or rejects a stale base revision (design 11.2)"},
{"file":"spec/domains/topology.yaml","line":548,"category":"spec-gap","severity":"note","verdict":"CONFIRMED","origin":"pre-existing","message":"transition commands carry no actor or approval input for TS013; decided otherwise by R10 item 10 (checked by policies)"},
{"file":"spec/domains/topology.yaml","line":623,"category":"spec-gap","severity":"note","verdict":"CONFIRMED","origin":"pre-existing","message":"Graduate and Deprecate take no governance, stability, replacement plan or support window input (design 11.2)"},
{"file":"docs/design/topospec-v0.1.md","line":228,"category":"spec-gap","severity":"note","verdict":"CONFIRMED","origin":"pre-existing","message":"the design example uses lifecycle incubating while the state machine starts at experimental; the spec follows the state machine"},
{"file":"spec/domains/topology.yaml","line":248,"category":"spec-gap","severity":"warning","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"System has no owned and excluded responsibilities (design 6.4 boundaries owns and excludes)"},
{"file":"spec/domains/topology.yaml","line":248,"category":"spec-gap","severity":"warning","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"System has no name and the model has no alias, though the loader reads aliases (design 6.2), against specs first"},
{"file":"spec/domains/topology.yaml","line":249,"category":"spec-gap","severity":"note","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"no secondary roles or additional domains (design 6.3)"},
{"file":"spec/domains/topology.yaml","line":259,"category":"spec-gap","severity":"note","verdict":"CONFIRMED","origin":"pre-existing","message":"one implicit layer scheme with no scheme name (design 6.3, 9.3)"},
{"file":"spec/domains/topology.yaml","line":248,"category":"spec-gap","severity":"warning","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"System has no criticality or brand (design 6.3); TS011 reads criticality"},
{"file":"spec/domains/topology.yaml","line":32,"category":"spec-gap","severity":"note","verdict":"CONFIRMED","origin":"pre-existing","message":"the design headed the 6.3 values as examples; R10 item 6 closed them as enums"},
{"file":"spec/domains/topology.yaml","line":93,"category":"spec-gap","severity":"warning","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"EndpointKind names component but no Component entity exists (design 6.1), so contains edges cannot resolve"},
{"file":"spec/domains/topology.yaml","line":310,"category":"spec-gap","severity":"note","verdict":"CONFIRMED","origin":"pre-existing","message":"design 6.6 says bindings are many-to-many with systems; R10 item 11 decided one system per binding"},
{"file":"spec/domains/topology.yaml","line":482,"category":"spec-gap","severity":"warning","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"Observation has no ambiguous-attribution marker (design 6.6, 17)"},
{"file":"spec/domains/topology.yaml","line":482,"category":"spec-gap","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"Observation has no observed_at, confidence or artifact digest (design 10.2, 10.3), so TS017 freshness cannot be computed"},
{"file":"spec/domains/topology.yaml","line":107,"category":"spec-gap","severity":"note","verdict":"CONFIRMED","origin":"pre-existing","message":"design 8 writes endpoints as bare IDs; R10 item 1 made them EndpointRef with a kind"},
{"file":"spec/domains/topology.yaml","line":385,"category":"spec-gap","severity":"warning","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"Contract has no visibility, version scheme or compatibility policy (design 6.5)"},
{"file":"spec/domains/topology.yaml","line":391,"category":"spec-gap","severity":"note","verdict":"CONFIRMED","origin":"pre-existing","message":"contract reference is required in 6.1 and where available in 6.5; R10 item 11 chose required"},
{"file":"spec/domains/topology.yaml","line":355,"category":"spec-gap","severity":"note","verdict":"CONFIRMED","origin":"pre-existing","message":"capability authority versus provider is left to OrgSpec by R10 item 5"},
{"file":"spec/domains/topology.yaml","line":417,"category":"spec-gap","severity":"warning","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"Policy has no enforcement mode (report or enforce) and no explanation template (design 9.1)"},
{"file":"spec/domains/topology.yaml","line":202,"category":"spec-gap","severity":"note","verdict":"CONFIRMED","origin":"pre-existing","message":"the design never lists severities; the spec closes the set at error"},
{"file":"spec/domains/topology.yaml","line":447,"category":"spec-gap","severity":"warning","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"Exception scope is any entity, so a repository binding or a whole ecosystem can be waived, against design 9.4"},
{"file":"spec/domains/topology.yaml","line":445,"category":"spec-gap","severity":"note","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"Exception has no creation revision (design 9.4)"},
{"file":"spec/domains/topology.yaml","line":13,"category":"spec-gap","severity":"note","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"the ID character set of R11 is declared on no ID type in the model"},
{"file":"spec/ess-inputs.yaml","line":6,"category":"missing-scenario","severity":"warning","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"the specification carries no scenario, though R4 and the M0 vocabulary make negative fixtures ESS scenarios"},
{"file":"spec/domains/topology.yaml","line":528,"category":"false-positive","severity":"note","verdict":"CONFIRMED","origin":"pre-existing","message":"the lifecycle event and conflict error have no design statement; ESS requires an event per outcome and an error per refusal"},
{"file":"spec/domains/topology.yaml","line":237,"category":"ess-limit","severity":"note","verdict":"CONFIRMED","origin":"pre-existing","message":"nine placeholder single-state lifecycles exist only because ESS refuses an entity without a lifecycle"}
]
```
