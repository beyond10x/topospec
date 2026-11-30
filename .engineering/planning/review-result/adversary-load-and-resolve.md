---
format: aep.planning-md/3
id: review-result:adversary-load-and-resolve
kind: review-result
status: active
title: Adversary review of story:load-and-resolve
relations:
- reviews: story:load-and-resolve
revision: 1
---
# Adversary review of story:load-and-resolve

```findings
[
{"file":"crates/topospec-core/src/model.rs","line":333,"category":"contract-drift","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"a key or ID holding a line break renders one finding as several lines, forging a finding line, against docs/format.md: each finding is one line"},
{"file":"crates/topospec-cli/src/cmd/validate.rs","line":46,"category":"boundary","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"println!/eprintln! panic when stdout or stderr cannot be written (full disk, closed pipe), so validate exits 101 instead of a section 12.2 code"},
{"file":"crates/topospec-core/src/load.rs","line":21,"category":"boundary","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"a file starting with a UTF-8 byte order mark is refused as TS-YAML more than one document"},
{"file":"crates/topospec-core/src/load.rs","line":89,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"an integer above u64::MAX hits the default visit_u128 and is TS-YAML instead of the TS-SCHEMA wrong-type finding"},
{"file":"crates/topospec-core/src/load.rs","line":93,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"visit_f64 renders 1.0 as 1, so the keys 1 and 1.0 are reported as TS-DUPLICATE-KEY though they are two YAML values"},
{"file":"crates/topospec-core/src/load.rs","line":133,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"only local tags reach visit_enum; !!binary and other !! tags are accepted, though docs/format.md makes a tag TS-YAML"},
{"file":"crates/topospec-core/src/load.rs","line":204,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"no test held that a null value counts as absent or the whitespace-only empty rule (line 240); two green cases now do"},
{"file":"crates/topospec-core/src/resolve.rs","line":111,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"IDs differing only by Unicode normalization or a trailing space are accepted as distinct systems that print identically, while design section 8 asks to reject ambiguous IDs"},
{"file":"crates/topospec-cli/src/cmd/validate.rs","line":36,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the input is read whole with no size bound, while design section 16 asks to bound input size"}
]
```
