---
format: aep.planning-md/3
id: story:spec-diff-gate
kind: story
status: proposed
title: 'M2: a breaking change to spec/ fails the gate until acknowledged'
relations:
- decomposes: epic:m2-semantic-mvp
- serves: vision:topospec
- depends_on: story:model-spec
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
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T03:28:45Z", actor: "human:operator", revision: 3}
---
## Epic

Decomposes `epic:m2-semantic-mvp`.

## Context

ESS hardening technique 7: a breaking change to `spec/` must fail the gate until it is acknowledged.
Probe of 2026-11-30: `ess verify diff --fail-on breaking-or-unknown` of `spec/` against itself exits
0; against a copy with the edge type `supersedes` removed it exits 4 naming
`type/topospec.topology.EdgeType/variant-removed/supersedes`.

## Scope

- A `spec-diff` task in `Taskfile.yml`, run by `task check`: it writes the `spec/` of a baseline
  revision into `target/spec-baseline/` and runs `ess verify diff --from target/spec-baseline --to spec
  --compatibility --fail-on breaking-or-unknown`. Baseline: the newest release tag; before the first
  release, the merge base with `origin/main`; when the baseline has no `spec/`, the task prints that
  and passes.
- `spec/acknowledgements.yaml` (`ess-diff-acknowledgements/1`) for a reviewed breaking change, with
  the reason; stale endpoint digests refuse.
- The CI job fetches the history the baseline needs.
- A Rust test that runs the task's diff on a fixture pair: an unchanged copy (exit 0) and a copy with
  one enum variant removed (exit 4).

## Acceptance

On a branch that removes one `EdgeType` variant, `task check` fails naming the change, and passes once
the change is acknowledged in `spec/acknowledgements.yaml`.
