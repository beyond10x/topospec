---
format: aep.planning-md/3
id: story:pack-tool
kind: story
status: implemented
title: 'Pack: the manifest''s tool section and a render that draws a finding'
relations:
- decomposes: epic:metaspec-pack
- serves: vision:topospec
- depends_on: story:pack-manifest
- depends_on: story:conformance-report
scope:
- confidence: cited
  path: ci/pack-manifest.yaml
- confidence: cited
  path: docs/metaspec-pack-render.txt
- confidence: cited
  path: docs/pack-check.json
- confidence: cited
  path: fixtures/pack
revision: 11
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T03:33:44Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-30T07:14:11Z", actor: "human:operator", revision: 10, decided_on: {"recorded":{"review_outcome":5}}}
- {from: "active", to: "implemented", at: "2026-11-30T07:36:42Z", actor: "human:operator", revision: 11, decided_on: {"recorded":{"test_result":1,"review_outcome":6}}}
---
## Epic

Decomposes `epic:metaspec-pack`. Follows `story:pack-manifest` and `story:conformance-report` (the
`topospec-check/1` answer, TS003 in `check`, the subject rule for a cycle).

## Context

A pack's tool section runs the pack's own check and maps its answer to findings on parts and links.
MetaSpec has no UNKNOWN or excepted outcome yet (owner's answer 3): `not_run` and `gate: false`
warnings stand in.

## Scope

- Adds the `tool` section to `ci/pack-manifest.yaml`: `run: [target/debug/topospec]`, verb `check` with
  `args: [check, --format, json, --projection]`, `exit: [0, 1, 3]`, `error: /error`, `valid`, `counts`,
  `kpis: /kpis`, findings from `/violations` (gate from the entry) and `/warnings` (`gate: false`), each
  `subject` a part ID or a derived link ID (`link_when_contains: "->"`), and `not_run`.
- A second document class `example` over `fixtures/pack/*.topospec-graph.yaml`, with the authored
  sources beside them under `fixtures/pack/src/`: `fail-TS003.topospec-graph.yaml` projects a topology
  whose systems `example:alpha` and `example:beta` build-depend on each other, so its cycle links are
  `example:alpha->example:beta:build_depends_on` and `example:beta->example:alpha:build_depends_on`.
- Refreshes `docs/pack-check.json` with `metaspec pack check` over the complete manifest, and
  commits the render's output summary as `docs/metaspec-pack-render.txt`; both are recorded as
  `test_result` evidence on this story.

## Acceptance

With `metaspec` built from tag 0.2.0 and after `metaspec trust`, `metaspec render --manifest
ci/pack-manifest.yaml --pack . --out <dir>` prints `check ran` for both documents, the b10x projection
and `fail-TS003.topospec-graph.yaml`, and the latter's page marks one TS003 finding on the link
`example:alpha->example:beta:build_depends_on`; the refreshed `docs/pack-check.json` holds `valid: true`
and `warnings: []`.
