---
format: aep.planning-md/3
id: review-result:adversary-pack-tool
kind: review-result
status: active
title: 'Adversary, story pack-tool: needs change'
relations:
- reviews: story:pack-tool
revision: 1
---
# Adversary, story pack-tool: needs change

```findings
[
{"file":"docs/metaspec-pack.md","line":40,"category":"contract-drift","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the documented steps write docs/pack-check.json before building target/debug/topospec, so on a clean checkout they record state not_found and a tool_not_started warning instead of the committed record"},
{"file":"docs/metaspec-pack.md","line":127,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the exit row says MetaSpec reports an exit-2 answer as failed, but MetaSpec 0.2.0 reads /error first and reports the check as refused"},
{"file":"ci/pack-manifest.yaml","line":80,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"an UNKNOWN verdict renders as Valid. and the word UNKNOWN appears nowhere on the page; only two not-run rows with MetaSpec's default message hint at it"}
]
```
