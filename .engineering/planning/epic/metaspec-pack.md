---
format: aep.planning-md/3
id: epic:metaspec-pack
kind: epic
status: proposed
title: 'TopoSpec as a MetaSpec pack: layered blocks, KPI catalogue, parts/links document and check tool'
relations:
- serves: vision:topospec
revision: 6
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T03:28:46Z", actor: "human:operator", revision: 2}
---
## Outcome

MetaSpec reads topospec as a specification pack: its blocks in numbered layers, a KPI catalogue, the
b10x topology as a document in the parts/links shape, and `topospec check` as the pack's tool. The
manifest stays in topospec at `ci/pack-manifest.yaml` until MetaSpec adds `packs/topospec.yaml` from it.

## Context

Design § 22 R6 and R8: TopoSpec's documents follow the MetaSpec parts/links shape; nouns are ESS
entities and MetaSpec parts, relationships are links. A pack (MetaSpec README) is an ESS system of
building blocks in numbered layers, a KPI catalogue, documents that compose the blocks into a graph of
parts and links, and a tool that checks such a document. Gap analysis of 2026-11-30: `metaspec pack
check` over topospec reports 1 block, 0 layers and the warning `block_without_layer`; the authored
`topospec/0.1` file is no parts/links document; `topospec check` is a skeleton.

MetaSpec owner's answers (2026-11-30, `docs/design/metaspec-pack-answers.md`): a committed projection
is a valid document; UNKNOWN and excepted results map to `not_run` and `gate: false` warnings; link IDs
are derived from document order until MetaSpec lets a class name a link-ID field; MetaSpec is built
from its tag or default branch with `cargo install` (no release binaries yet).

## Scope

- `story:spec-layers`: one ESS domain per block in numbered layer directories; creates
  `ci/pack-manifest.yaml` with its `blocks` section.
- `story:kpi-catalogue`: `kpis/catalogue.yaml`, `docs/kpis.md` and the manifest's `kpis` section.
- `story:graph-projection`: `topospec graph --format parts-links`, a committed projection of the b10x
  topology in `topospec-graph/1`.
- `story:pack-manifest`: the manifest's `documents` section, `pack check` over the whole manifest and
  the docs site.
- `story:pack-tool`: the manifest's `tool` section over the `topospec-check/1` answer of
  `story:conformance-report`, and a render that draws a finding.
- `story:example-sources`: `topospec check --projection` finds each example's own source, so the
  example class holds several example documents, each checked against its own source (the MetaSpec
  session's first gap as a consumer, 2026-11-30: its KPI measures read each document's own answer).

Related work in `epic:m2-semantic-mvp`, not part of this epic: `story:spec-review-fixes` and
`story:spec-diff-gate` (ESS hardening).

## Out of Scope

Any change in the MetaSpec repository; those are requests to its owner. A studio.

## Acceptance

The epic is done only when all three hold, each with `metaspec` built from tag 0.2.0: `metaspec docs
build` over `ci/pack-manifest.yaml` exits 0 (`story:pack-manifest`); after `metaspec trust`, `metaspec
render` prints `check ran` for the b10x projection and every example document (`story:pack-tool`, `story:example-sources`); and
`metaspec pack check` over the complete manifest prints `valid: true` and `warnings: []`
(`docs/pack-check.json`, `story:pack-tool`).
