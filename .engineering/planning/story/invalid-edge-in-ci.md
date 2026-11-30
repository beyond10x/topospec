---
format: aep.planning-md/3
id: story:invalid-edge-in-ci
kind: story
status: implemented
title: 'M4: CI rejects a fixture with a deliberate invalid edge and runs the b10x fixture report-only'
relations:
- decomposes: epic:m4-boundary-governance
- serves: vision:topospec
- depends_on: story:conformance-report
- depends_on: story:ci-path-skip
- depends_on: story:spec-diff-gate
scope:
- confidence: cited
  path: .github/workflows/check.yml
- confidence: cited
  path: crates/topospec-cli/tests/negative.rs
- confidence: cited
  path: fixtures/negative/upward-build-edge
revision: 8
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:00:48Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"review_outcome":2}}}
- {from: "proposed", to: "active", at: "2026-11-30T07:14:11Z", actor: "human:operator", revision: 6, decided_on: {"recorded":{"review_outcome":2}}}
- {from: "active", to: "implemented", at: "2026-11-30T08:00:39Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"test_result":2,"review_outcome":3}}}
---
## Epic

Decomposes `epic:m4-boundary-governance`.

## Context

Design § 18.1: introduce a deliberate invalid edge in a fixture and demonstrate that CI rejects
it. M4 exit: report-only conformance in CI. The two are different steps: intent is validated
strictly against the layer policy; conformance of intent against observations runs report-only.

## Scope

- Files: `.github/workflows/check.yml` (two steps added after `story:ci-path-skip`),
  `fixtures/negative/upward-build-edge/`, `crates/topospec-cli/tests/negative.rs`.
- CI step `topospec validate --strict --spec fixtures/b10x/ecosystem.yaml`: fails on any `error`
  finding of the intended graph.
- CI step `topospec check --spec fixtures/b10x/ecosystem.yaml --observations
  fixtures/b10x/observations/*.json --format json` in report-only mode, its JSON uploaded as the
  job's artifact.
- `fixtures/negative/upward-build-edge/`: the b10x fixture with one added `build_depends_on` from
  a semantics-layer system to an execution-layer system; a Rust test asserts that `topospec validate --strict` and
  `topospec check --strict` each exit 1 with TS004 on it.
- A demonstration pull request (draft, closed after) that adds the same edge to
  `fixtures/b10x/` itself.

## Acceptance

The demonstration pull request's `check` job fails in the `topospec validate --strict` step with
a TS004 finding, and the pull request's URL is written in this story's body.

## Demonstration

https://github.com/beyond10x/topospec/pull/4 (draft, closed unmerged): its `check` job, run
https://github.com/beyond10x/topospec/actions/runs/46374038791, failed in the step `topospec validate
--strict on the b10x fixture` with TS004 (`b10x:ess` semantics depends on `b10x:slot` execution) and three
TS005 findings; the check, upload and gate steps were skipped.
