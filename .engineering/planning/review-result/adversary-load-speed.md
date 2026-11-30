---
format: aep.planning-md/3
id: review-result:adversary-load-speed
kind: review-result
status: active
title: 'Adversary, story load-speed: needs change'
relations:
- reviews: story:load-speed
revision: 1
---
# Adversary, story load-speed: needs change

```findings
[
{"file":"crates/topospec-core/tests/load_speed_adversary.rs","line":74,"category":"acceptance","severity":"warning","verdict":"CONFIRMED","origin":"undecided","message":"validate of 600 systems in an upward chain (599 relationships) takes 17.6 s and prints 407 MB because each TS005 finding carries its whole witness path (policy.rs:309), cubic in chain length, far over the 16 bound set for 1,000 systems and 20,000 relationships"},
{"file":"crates/topospec-core/tests/load_speed.rs","line":167,"category":"judgement","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the benchmark times only a topology with no cycles and no findings and leaves out the --digest step and the output, so one upward edge, which gives 186,553 lines and 3.3 to 4.7 s, is outside what task slow bounds"},
{"file":"crates/topospec-core/src/load.rs","line":431,"category":"boundary","severity":"warning","verdict":"CONFIRMED","origin":"pre-existing","message":"the main YAML parser is superlinear on nested flow collections (200 KB of nested flow mappings 17.3 s, a nested flow sequence of mappings over 60 s) while files up to 16 MiB are accepted, against the resource bounds of 16"},
{"file":"crates/topospec-core/src/load.rs","line":430,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the tag pass now also runs on text the main parser refuses, so a refused file costs both parsers (400 KB of nested block sequence 0.12 s to 0.31 s) and a failed thread spawn panics where the base needed no thread"}
]
```
