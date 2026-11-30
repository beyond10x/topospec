---
format: aep.planning-md/3
id: story:example-sources
kind: story
status: implemented
title: 'Pack: check finds each example''s own source; the example class holds several examples'
relations:
- decomposes: epic:metaspec-pack
- serves: vision:topospec
scope:
- confidence: cited
  path: ci/pack-manifest.yaml
- confidence: cited
  path: crates/topospec-cli/src/cmd/check.rs
- confidence: cited
  path: crates/topospec-core/tests/pack_tool.rs
- confidence: cited
  path: docs/design/topospec-v0.1.md
- confidence: cited
  path: docs/metaspec-pack-render.txt
- confidence: cited
  path: docs/metaspec-pack.md
- confidence: cited
  path: docs/pack-check.json
- confidence: cited
  path: fixtures/pack
revision: 13
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T08:29:09Z", actor: "human:operator", revision: 11}
- {from: "proposed", to: "active", at: "2026-11-30T08:29:09Z", actor: "human:operator", revision: 12}
- {from: "active", to: "implemented", at: "2026-11-30T08:58:31Z", actor: "human:operator", revision: 13, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
## Outcome

`topospec check --projection <file>` finds the authored source of every projection in a pack's
document class by itself, so the pack's `example` class may hold several examples, each checked
against its own source, and the manifest's per-class `--spec` goes.

## Context

Consumer gap: the MetaSpec KPI measures alive, discrimination and redundancy read each document's own
check answer; with one example the class gives them one document (the MetaSpec session's first gap,
2026-11-30). Today `check --projection` looks for `ecosystem.yaml` in the projection's directory or the
one above it (crates/topospec-cli/src/cmd/check.rs, `source_of`), so `fixtures/pack/src/<name>.yaml`
is never found and the manifest passes `--spec` for the whole class (design § 22 R24 (1), (2)). A second
example is refused with the stale-digest text although the cause is the wrong source
(docs/metaspec-pack.md).

## Scope

- `crates/topospec-cli/src/cmd/check.rs`: the source lookup. For `<dir>/<name>.topospec-graph.yaml`
  the candidates are `<dir>/src/<name>.yaml`, `<dir>/ecosystem.yaml`, `<dir>/../ecosystem.yaml`; the
  first that exists wins; a candidate whose digest does not match the projection's `source.digest` is
  refused with a message naming it as the wrong source (not stale). A CLI test pins that message.
- `ci/pack-manifest.yaml`: the example class drops its `--spec`.
- `fixtures/pack/`: three examples, each with its own source under `fixtures/pack/src/`: the TS003
  cycle, a TS004 upward edge, and one that passes; a test checks each example page's findings come only
  from its own source.
- `docs/metaspec-pack.md`, `docs/pack-check.json`, `docs/metaspec-pack-render.txt` refreshed;
  `crates/topospec-core/tests/pack_tool.rs`.
- `docs/design/topospec-v0.1.md`: a new § 22 row for the lookup rule (shared with
  `story:approval-records`, which runs after this story).

## Acceptance

With the manifest's per-class `--spec` removed, `metaspec render` over `ci/pack-manifest.yaml` prints
`check ran` for each of the three example documents, where today an example class without `--spec` is
refused for want of a source.
