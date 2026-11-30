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
- depends_on: story:conformance-report
scope:
- confidence: cited
  path: AGENTS.md
- confidence: cited
  path: README.md
- confidence: cited
  path: ci/pack-manifest.yaml
- confidence: cited
  path: docs/metaspec-pack.md
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T03:28:46Z", actor: "human:operator", revision: 3}
---
## Epic

Decomposes `epic:metaspec-pack`. Needs `story:spec-layers`, `story:graph-projection`,
`story:kpi-catalogue` and the `topospec-check/1` answer of `story:conformance-report`.

## Context

MetaSpec keeps the manifest of each pack it knows in its own repository. Until it adds topospec's,
topospec carries a draft at `ci/pack-manifest.yaml` (a name MetaSpec's directory check does not flag)
and is read with `--manifest`.

## Scope

- `ci/pack-manifest.yaml`: `format: metaspec-pack/1`, `pack: topospec`, `visibility: public`, the
  `blocks`, `kpis`, `documents` (class `ecosystem`, `paths: [fixtures/b10x/generated/*.yaml]`, `formats:
  [topospec-graph/1]`, `shape: parts-links/1`, `name: ecosystem`, `contain: {in: in}`, views per edge
  family: build, contracts, runtime, lineage) and `tool` (verb `check` over `topospec check --format
  json --projection`, exit 0, 1, 3, findings from `violations` and `warnings`, `not_run`) sections.
- `docs/metaspec-pack.md` (how to run MetaSpec over topospec), a map row in `AGENTS.md`, a line in
  `README.md`.
- The acceptance run is recorded as evidence; topospec's own gate does not run MetaSpec.

## Acceptance

With a `metaspec` built from its default branch and a scratch `XDG_STATE_HOME`: `metaspec trust`, then
`metaspec render --manifest ci/pack-manifest.yaml --pack . --out <dir>` prints `check ran` for the b10x
document with each finding on a part or link marked, and `metaspec docs build --manifest
ci/pack-manifest.yaml --pack . --out <dir>` exits 0 with one document page and one page per block.
