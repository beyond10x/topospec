---
format: aep.planning-md/3
id: review-result:adversary-pack-manifest
kind: review-result
status: active
title: 'Adversary, story pack-manifest: needs change'
relations:
- reviews: story:pack-manifest
revision: 1
---
# Adversary, story pack-manifest: needs change

```findings
[
{"file":"crates/topospec-core/tests/pack_manifest_adversary.rs","line":69,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"R19 (3) promises one box per layer in the build view, but MetaSpec 0.2.0 draws a one-system layer (primitives, composition) as a bare part with no layer shown."},
{"file":"crates/topospec-core/tests/pack_manifest.rs","line":82,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"The one-view-per-edge-type guard reads spec/ and not model.rs EdgeType, which the projection emits, so a model-only edge type falls into an implicit all view and no test fails."},
{"file":"crates/topospec-core/tests/pack_manifest.rs","line":325,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"The recorded pack-check test does not compare counts or layers with spec/, the catalogue or the glob, so a stale docs/pack-check.json stays green."}
]
```
