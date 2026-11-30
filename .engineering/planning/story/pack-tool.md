---
format: aep.planning-md/3
id: story:pack-tool
kind: story
status: proposed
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
  path: fixtures/pack
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T03:33:44Z", actor: "human:operator", revision: 3}
---
## Epic

Decomposes `epic:metaspec-pack`. Follows `story:pack-manifest` and `story:conformance-report` (the
`topospec-check/1` answer).

## Context

A pack's tool section runs the pack's own check and maps its answer to findings on parts and links.
MetaSpec has no UNKNOWN or excepted outcome yet (owner's answer 3): `not_run` and `gate: false`
warnings stand in.

## Scope

- Adds the `tool` section to `ci/pack-manifest.yaml`: `run: [target/debug/topospec]`, verb `check` with
  `args: [check, --format, json, --projection]`, `exit: [0, 1, 3]`, `error: /error`, `valid`, `counts`,
  `kpis: /kpis`, findings from `/violations` (gate from the entry) and `/warnings` (`gate: false`), each
  `subject` a part ID or a derived link ID (`link_when_contains: "->"`), and `not_run`.
- A second document class `example` over `fixtures/pack/*.yaml`: `fail-TS003.topospec-graph.yaml`, a
  projection whose authored source has a build cycle between two systems.
- The render's output summary is committed as `docs/metaspec-pack-render.txt` and recorded as
  `test_result` evidence on this story.

## Acceptance

After `metaspec trust`, `metaspec render --manifest ci/pack-manifest.yaml --pack . --out <dir>` prints
`check ran` for `fail-TS003.topospec-graph.yaml`, and its page marks a TS003 finding on the link
`<a>-><b>:build_depends_on` of that cycle.
