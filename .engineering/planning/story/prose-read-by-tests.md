---
format: aep.planning-md/3
id: story:prose-read-by-tests
kind: story
status: draft
title: 'M2: a Markdown file the tests read is not prose to the CI skip'
relations:
- decomposes: epic:m2-semantic-mvp
revision: 1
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

- `ci/prose-paths.txt`, `ci/prose-only.sh`: a Markdown file that a test reads is not prose.
- A test that derives the list of Markdown files the suites read (from the test sources) and fails when
  one of them is classified as prose.

## Acceptance

`ci/prose-only.sh` classifies a change to `docs/kpis.md` alone as code and a change to
`.engineering/planning/story/load-speed.md` alone as prose, and the derived-list test fails on a
planted test that reads a Markdown file the classifier calls prose.
