---
format: aep.planning-md/3
id: story:prose-read-by-tests
kind: story
status: implemented
title: 'M2: a Markdown file the tests read is not prose to the CI skip'
relations:
- decomposes: epic:m2-semantic-mvp
- serves: vision:topospec
scope:
- confidence: cited
  path: ci/prose-only.sh
- confidence: cited
  path: ci/prose-paths.txt
- confidence: cited
  path: crates/topospec-cli/tests/prose_paths.rs
revision: 8
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T08:29:12Z", actor: "human:operator", revision: 6}
- {from: "proposed", to: "active", at: "2026-11-30T08:29:13Z", actor: "human:operator", revision: 7}
- {from: "active", to: "implemented", at: "2026-11-30T08:48:49Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
## Outcome

A pull request that changes only a Markdown file the test suite reads still runs the tests.

## Context

Found by the pack-manifest implementor (2026-11-30). `ci/prose-paths.txt` treats every `*.md` as
prose, so a pull request that changes only `docs/format.md`, `docs/kpis.md`, `docs/metaspec-pack.md` or
the design document passes its required checks without the tests that read those files
(`tests/kpis.rs`, `tests/spec_design.rs`, `tests/pack_manifest.rs`, the diagnostic-code table test).
The prose skip is right only for files no test reads.

## Scope

- `ci/prose-paths.txt`, `ci/prose-only.sh`: a Markdown file that a test reads is not prose; a change
  to `.engineering/planning/story/load-speed.md` alone stays prose.
- A test that derives the list of Markdown files the suites read (from the test sources) and fails when
  one of them is classified as prose; it fails on a planted test that reads a Markdown file the
  classifier calls prose.
- `crates/topospec-cli/tests/prose_paths.rs`.

## Acceptance

`ci/prose-only.sh` classifies a change to `docs/kpis.md` alone as code, where today it classifies it
as prose and the pull request skips the tests that read it.
