---
format: aep.planning-md/3
id: review-result:adversary-slice-fixture
kind: review-result
status: active
title: Adversary review of story:slice-fixture
relations:
- reviews: story:slice-fixture
revision: 1
---
# Adversary review of story:slice-fixture

```findings
[
{"file":"crates/topospec-core/src/resolve.rs","line":122,"category":"contract-drift","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"TS001 for an ID declared in two system files reports $.systems[id] instead of $.system_files[name], against format.md and R12 (2)"},
{"file":"crates/topospec-core/src/resolve.rs","line":52,"category":"contract-drift","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"every resolver finding for a value in a system file names no file, so a typo in fixtures/b10x/systems points at a list the ecosystem file does not have"},
{"file":"fixtures/b10x/ecosystem.yaml","line":null,"category":"judgement","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"weft at dc774309 compiles crates synthesized by ess (weft-bin/Cargo.toml:35-37, tools/synth.sh:4), yet the fixture declares no weft-to-ess relationship"},
{"file":"crates/topospec-core/src/load.rs","line":26,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"undecided","message":"the 16 MiB bound is per file and the count of system files is unbounded, so the total read has no bound"}
]
```
