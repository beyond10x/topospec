---
format: aep.planning-md/3
id: story:ci-path-skip
kind: story
status: implemented
title: 'M2: planning-only pull requests pass the check job without building'
relations:
- decomposes: epic:m2-semantic-mvp
- serves: vision:topospec
- depends_on: story:workspace-and-gate
scope:
- confidence: cited
  path: .github/workflows/check.yml
- confidence: cited
  path: AGENTS.md
- confidence: cited
  path: ci/prose-only.sh
- confidence: cited
  path: ci/prose-paths.txt
- confidence: cited
  path: crates/topospec-cli/tests/prose_paths.rs
revision: 6
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:00:48Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-30T02:05:15Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-30T02:26:45Z", actor: "human:operator", revision: 6, decided_on: {"recorded":{"test_result":2}}}
---
## Epic

Decomposes `epic:m2-semantic-mvp`.

## Context

The organization's rule "Planning-only pull requests skip the tests": a pull request whose changed
files are all planning or prose files passes its required checks without building or testing; one
path list in the workflow, with a test case for both sides of it.

## Scope

- In `.github/workflows/check.yml`: a first step that lists the changed paths and ends the job
  with exit 0 when every path is under `.engineering/` or matches `*.md`.
- The path list in one place, `ci/prose-paths.txt`, read by the workflow and by a Rust test in
  `crates/topospec-cli/tests/` that checks one prose-only and one code-touching path set.

## Acceptance

A pull request that changes only files under `.engineering/` has a green `check` job whose log
holds no `cargo` invocation.
