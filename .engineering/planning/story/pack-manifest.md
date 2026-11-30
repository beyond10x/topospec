---
format: aep.planning-md/3
id: story:pack-manifest
kind: story
status: proposed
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
  path: docs/metaspec-pack-check.json
- confidence: cited
  path: docs/metaspec-pack.md
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T03:28:46Z", actor: "human:operator", revision: 3}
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
  [fixtures/b10x/generated/*.yaml]`, `formats: [topospec-graph/1]`, `shape: parts-links/1`, `name:
  ecosystem`, `contain: {in: in}`, `ignore: [source]`, views per edge family (build, contracts,
  runtime, lineage; `collapse.groups by: layer` for the build view, owner's answer 2).
- `docs/metaspec-pack.md`: how to build `metaspec` (tag 0.2.0, `cargo install` through slot) and run
  it over topospec; a map row in `AGENTS.md`; a line in `README.md`.
- The run's output is committed as `docs/metaspec-pack-check.json` and recorded as `test_result`
  evidence on this story naming the MetaSpec tag. topospec's own gate does not run MetaSpec.

## Acceptance

`metaspec pack check --manifest ci/pack-manifest.yaml --pack . --json`, with `metaspec` built from tag
0.2.0, prints `valid: true`, `warnings: []` and one document.
