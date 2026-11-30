---
format: aep.planning-md/3
id: story:spec-layers
kind: story
status: implemented
title: 'Pack: one ESS domain per block in numbered layer directories'
relations:
- decomposes: epic:metaspec-pack
- serves: vision:topospec
- depends_on: story:model-spec
- depends_on: story:slice-fixture
scope:
- confidence: cited
  path: ci/pack-manifest.yaml
- confidence: cited
  path: crates/topospec-core/src/model.rs
- confidence: cited
  path: crates/topospec-core/tests/model.rs
- confidence: cited
  path: crates/topospec-core/tests/spec_design.rs
- confidence: cited
  path: docs/design/metaspec-pack-answers.md
- confidence: cited
  path: docs/design/topospec-v0.1.md
- confidence: cited
  path: docs/format.md
- confidence: cited
  path: spec
revision: 9
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T03:28:45Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-30T03:42:47Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"review_outcome":12}}}
- {from: "active", to: "implemented", at: "2026-11-30T04:12:19Z", actor: "human:operator", revision: 9, decided_on: {"recorded":{"test_result":1,"review_outcome":13}}}
---
## Epic

Decomposes `epic:metaspec-pack`. Follows `story:slice-fixture`, which also edits
`crates/topospec-core/src/model.rs` and `docs/format.md`.

## Context

MetaSpec derives a pack's layers from block directories named `<n>-<name>/` and draws one row, colour
and page per block (ESS domain). `spec/` has one domain, `topospec.topology`, in `spec/domains/`, so
`metaspec pack check` warns `block_without_layer` and every part would be the same block.

## Scope

- Split `spec/domains/topology.yaml` into one ESS domain per block, in numbered layer directories:
  `0-foundation/shared` (IDs, closed sets, EndpointRef), `1-governance/policy` (Policy, Exception),
  `2-model/system` (System, Binding), `3-boundary/capability`, `3-boundary/contract`,
  `4-composition/ecosystem`, `4-composition/relationship`, `5-evidence/observation`,
  `6-evolution/change`. Domain names `topospec.<block>`. Entities, fields, lifecycles and commands
  are unchanged; only qualified names and file paths move.
- `spec/ess-inputs.yaml`, `spec/system.yaml`, both `spec/negative/*/`, and every test and document
  that cites the old path or qualified names (`crates/topospec-core/tests/{model,spec_design}.rs`,
  `crates/topospec-core/src/model.rs`, `docs/format.md`), and design § 22 row R13 recording the split and the block names.
- Creates `ci/pack-manifest.yaml` (`format: metaspec-pack/1`, `pack: topospec`, `visibility: public`)
  with the `blocks` section (`strip_prefix: topospec.`); later stories add their own sections.
- `docs/design/metaspec-pack-answers.md`: the MetaSpec owner's answers of 2026-11-30.

## Acceptance

`metaspec pack check --manifest ci/pack-manifest.yaml --pack . --json`, with `metaspec` built from tag
0.2.0, reports 9 blocks in 7 layers and no `block_without_layer` warning; `git grep topospec.topology` finds the
old domain name only in design § 22 rows R6 to R12; and design § 22 has row R13.
