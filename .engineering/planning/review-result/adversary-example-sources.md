---
format: aep.planning-md/3
id: review-result:adversary-example-sources
kind: review-result
status: active
title: 'Adversary, story example-sources: two warnings'
relations:
- reviews: story:example-sources
revision: 1
---
# Adversary, story example-sources: two warnings

```findings
[
{"file":"crates/topospec-cli/src/cmd/check.rs","line":323,"category":"judgement","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"with three candidate sources the stale refusal names no file, so a stale or same-name wrong src/<name>.yaml shadowing a matching ecosystem.yaml gives no clue which file was compared or which to regenerate from"},
{"file":"crates/topospec-cli/src/cmd/check.rs","line":296,"category":"judgement","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"a src/<name>.yaml that is not a topology wins over a valid ecosystem.yaml and the exit-2 refusal is a bare load diagnostic naming neither the file nor that the lookup took it as the source"},
{"file":"fixtures/pack/src/pass-layers.yaml","line":null,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the example named pass-layers and described in R26 (3) as passing answers UNKNOWN (exit 3), not PASS"}
]
```
