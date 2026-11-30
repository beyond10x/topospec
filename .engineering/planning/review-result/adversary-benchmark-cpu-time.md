---
format: aep.planning-md/3
id: review-result:adversary-benchmark-cpu-time
kind: review-result
status: active
title: 'Adversary, story benchmark-cpu-time: needs change'
relations:
- reviews: story:benchmark-cpu-time
revision: 1
---
# Adversary, story benchmark-cpu-time: needs change

One red case on adv/benchmark-cpu-time (cdc3807): the measured run does not run two checks the
validate command runs. Three notes.

```findings
[
{"file":"crates/topospec-core/tests/load_speed.rs","line":328,"category":"contract-drift","severity":"warning","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"the work bound claims to measure validate as the command runs it, but lifecycle::check and approval::exceptions run in validate.rs and not in the measured run"},
{"file":"crates/topospec-core/tests/load_speed_baseline.json","category":"property","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"allocated bytes grow by about 4 KB per character of the checkout path, so the identical-counts claim of R28 (8) holds per path only"},
{"file":"crates/topospec-core/tests/load_speed.rs","line":400,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"read_baseline never reads the baseline's toolchain or profile, so a toolchain bump passes task check and task slow reports it as a code regression"},
{"file":"crates/topospec-core/tests/load_speed.rs","line":594,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"nothing makes sure the benchmark runs alone in its process, so under cargo test other tests' allocations are counted"}
]
```
