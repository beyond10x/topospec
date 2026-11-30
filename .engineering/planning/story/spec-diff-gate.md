---
format: aep.planning-md/3
id: story:spec-diff-gate
kind: story
status: implemented
title: 'M2: a breaking change to spec/ fails the gate until acknowledged'
relations:
- decomposes: epic:m2-semantic-mvp
- serves: vision:topospec
- depends_on: story:model-spec
- depends_on: story:spec-review-fixes
- depends_on: story:relocation-change
scope:
- confidence: cited
  path: .github/workflows/check.yml
- confidence: cited
  path: Taskfile.yml
- confidence: cited
  path: crates/topospec-core/tests/fixtures/spec-diff
- confidence: cited
  path: crates/topospec-core/tests/spec_diff.rs
- confidence: cited
  path: spec/acknowledgements.yaml
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T03:28:45Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-30T05:51:50Z", actor: "human:operator", revision: 6, decided_on: {"recorded":{"review_outcome":12}}}
- {from: "active", to: "implemented", at: "2026-11-30T06:19:56Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1,"review_outcome":13}}}
---
## Epic

Decomposes `epic:m2-semantic-mvp` (its specification, held by the gate). Follows
`story:spec-review-fixes` and `story:relocation-change`, the stories that still change `spec/`, so the
gate arms after their renames and additions; `story:invalid-edge-in-ci`, which also edits
`.github/workflows/check.yml`, follows this story.

## Context

ESS hardening technique 7: a breaking change to `spec/` must fail the gate until it is acknowledged.
Probe of 2026-11-30: `ess verify diff --fail-on breaking-or-unknown` of `spec/` against itself exits
0; against a copy with one edge type removed it exits 4 naming the removed variant.

## Scope

- A `spec-diff` task in `Taskfile.yml`, run by `task check`: it writes the `spec/` of a baseline
  revision into `target/spec-baseline/` and runs `ess verify diff --from target/spec-baseline --to spec
  --compatibility --fail-on breaking-or-unknown`. Baseline: the newest release tag; before the first
  release, the merge base with `origin/main`; when the baseline has no `spec/`, the task prints that
  and passes.
- `spec/acknowledgements.yaml` (`ess-diff-acknowledgements/1`) for a reviewed breaking change, with
  the reason; stale endpoint digests refuse.
- The CI job fetches the history the baseline needs.
- A Rust test in `crates/topospec-core/tests/spec_diff.rs` that runs the diff on a fixture pair under
  `crates/topospec-core/tests/fixtures/spec-diff/`: an unchanged copy and a copy with one enum variant
  removed.

## Acceptance

The test `spec_diff::a_removed_variant_fails_until_acknowledged` passes: the diff of the fixture pair
exits 4 naming the removed variant, and exits 0 once an acknowledgement of that change is given; and the `check` task of `Taskfile.yml` runs
the `spec-diff` task.
