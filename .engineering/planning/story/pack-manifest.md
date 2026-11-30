---
format: aep.planning-md/3
id: story:pack-manifest
kind: story
status: implemented
title: 'Pack: the draft manifest and a MetaSpec render and docs build over topospec'
relations:
- decomposes: epic:metaspec-pack
- serves: vision:topospec
- depends_on: story:spec-layers
- depends_on: story:graph-projection
- depends_on: story:kpi-catalogue
scope:
- confidence: cited
  path: AGENTS.md
- confidence: cited
  path: README.md
- confidence: cited
  path: ci/pack-manifest.yaml
- confidence: cited
  path: docs/metaspec-pack.md
- confidence: cited
  path: docs/pack-check.json
revision: 12
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T03:28:46Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-30T05:19:27Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"review_outcome":12}}}
- {from: "active", to: "implemented", at: "2026-11-30T05:46:21Z", actor: "human:operator", revision: 12, decided_on: {"recorded":{"test_result":1,"review_outcome":13}}}
---
## Epic

Decomposes `epic:metaspec-pack`. Follows `story:spec-layers`, `story:kpi-catalogue` and
`story:graph-projection`.

## Context

MetaSpec keeps the manifest of each pack it knows in its own repository; until it adds topospec's
(owner's answer 7), topospec carries the draft `ci/pack-manifest.yaml`, read with `--manifest`.
`story:spec-layers` wrote its `blocks` section and `story:kpi-catalogue` its `kpis` section.

## Scope

- Adds the `documents` section to `ci/pack-manifest.yaml`: class `ecosystem`, `paths:
  [fixtures/b10x/generated/*.yaml]`, `shape: parts-links/1` (MetaSpec 0.2.0 refuses a `formats` key), `name:
  ecosystem`, `contain: {in: in}`, `ignore: [source]`, views per edge family (build, contracts,
  runtime, lineage; `collapse.groups by: layer` for the build view, owner's answer 2).
- `docs/metaspec-pack.md`: how to build `metaspec` (tag 0.2.0, `cargo install` through slot) and run
  it over topospec; a map row in `AGENTS.md`; a line in `README.md`.
- `metaspec pack check` over the manifest as it stands after this story is committed as
  `docs/pack-check.json` (`story:pack-tool` refreshes it), and recorded as `test_result`
  evidence on this story naming the MetaSpec tag. topospec's own gate does not run MetaSpec.

## Acceptance

`metaspec docs build --manifest ci/pack-manifest.yaml --pack . --out <dir>`, with `metaspec` built from
tag 0.2.0, exits 0 and writes one document page for the b10x projection and one page per block of
`spec/`.
