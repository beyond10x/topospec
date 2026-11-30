---
format: aep.planning-md/3
id: review-result:adversary-cargo-evidence
kind: review-result
status: active
title: 'Adversary, story cargo-evidence: needs change'
relations:
- reviews: story:cargo-evidence
revision: 1
---
# Adversary, story cargo-evidence: needs change

```findings
[
{"file":"crates/topospec-adapters/src/cargo.rs","line":817,"category":"acceptance","severity":"warning","verdict":"INFEASIBLE","origin":"introduced","message":"the workspace members come from the members list only, so a path dependency inside the workspace root (a member to Cargo) is listed not a workspace member and its dependencies on other systems are never read"},
{"file":"crates/topospec-adapters/src/cargo.rs","line":1000,"category":"acceptance","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"the manifest of a path dependency into an excluded directory is never read, though Cargo builds it with its dependencies; cortex's root has this shape"},
{"file":"crates/topospec-adapters/src/cargo.rs","line":825,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"a member listed by name under an exclude entry is dropped, while Cargo keeps it"},
{"file":"crates/topospec-adapters/src/cargo.rs","line":64,"category":"acceptance","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"patch sections are neither read nor recorded, so a registry dependency that a patch replaces with a git or path source is listed as a plain registry dependency with an empty source"},
{"file":"crates/topospec-adapters/src/cargo.rs","line":1059,"category":"judgement","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"each observation reads an artifact (a Cargo.toml blob whose hash the tree response gives, but the recording drops it) yet carries no artifact_digest, which 10.2 asks for and the ESS Observation provides"},
{"file":"crates/topospec-adapters/src/cargo.rs","line":545,"category":"judgement","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"repository_subpath bindings, the 6.6 way to split a repository between systems, are ignored, so a shared repository's manifests can only ever come out ambiguous"},
{"file":"fixtures/b10x/observations/cargo.json","line":null,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the 443 registry entries are about 136 KB of the 196 KB (69 %), each with an empty source and no version, while the 6 observations are 4 KB; a count per manifest would carry the same coverage"}
]
```
