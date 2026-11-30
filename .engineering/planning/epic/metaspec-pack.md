---
format: aep.planning-md/3
id: epic:metaspec-pack
kind: epic
status: proposed
title: 'TopoSpec as a MetaSpec pack: layered blocks, KPI catalogue, parts/links document and check tool'
relations:
- serves: vision:topospec
revision: 2
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T03:28:46Z", actor: "human:operator", revision: 2}
---
## Outcome

MetaSpec reads topospec as a specification pack: its blocks in numbered layers, a KPI catalogue, the
b10x topology as a document in the parts/links shape, and `topospec check` as the pack's tool. A
`metaspec pack check`, `render` and `docs build` over topospec succeed, with the manifest carried in
topospec until MetaSpec adds it to its own list of packs.

## Context

Design § 22 R6 and R8: TopoSpec's documents follow the MetaSpec parts/links shape; nouns are ESS
entities and MetaSpec parts, relationships are links. A pack (MetaSpec README) is an ESS system of
building blocks in numbered layers, a KPI catalogue, documents that compose the blocks into a graph of
parts and links, and a tool that checks such a document. Gap analysis of 2026-11-30: `metaspec pack
check` over topospec today reports 1 block, 0 layers and the warning `block_without_layer`; the
authored `topospec/0.1` file is no parts/links document; `topospec check` is a skeleton.

Design § 18.2 lists the success measures; the KPI catalogue states them as KPIs with a definition, a
direction, a gate and the policy or entity each reads.

## Scope

- `story:spec-layers`: one ESS domain per block in numbered layer directories.
- `story:spec-review-fixes`: the specification gaps of the design review (ESS hardening technique 8).
- `story:spec-diff-gate`: `ess verify diff` in the gate (ESS hardening technique 7).
- `story:graph-projection`: `topospec graph --format parts-links`, a committed projection of the b10x
  topology in `topospec-graph/1`.
- `story:kpi-catalogue`: `kpis/catalogue.yaml` and `docs/kpis.md`.
- `story:pack-manifest`: the draft manifest and the MetaSpec acceptance run.
- `story:conformance-report` gains the `topospec-check/1` JSON answer the manifest's tool section reads.

## Out of Scope

Any change in the MetaSpec repository (its `packs/topospec.yaml`, its schema); those are requests to
MetaSpec's owner. A studio. KPIs computed from observations before `story:conformance-report`.
