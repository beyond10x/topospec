---
format: aep.planning-md/3
id: story:audit-once
kind: story
status: implemented
title: 'M2: the ESS mutation audit runs once per change of spec/'
relations:
- decomposes: epic:m2-semantic-mvp
- depends_on: story:load-speed
- depends_on: story:example-sources
- serves: vision:topospec
scope:
- confidence: cited
  path: Taskfile.yml
- confidence: cited
  path: crates/topospec-core/tests/spec_review_fixes_adversary.rs
- confidence: cited
  path: docs/design/topospec-v0.1.md
revision: 9
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T08:31:06Z", actor: "human:operator", revision: 7}
- {from: "proposed", to: "active", at: "2026-11-30T08:43:39Z", actor: "human:operator", revision: 8}
- {from: "active", to: "implemented", at: "2026-11-30T09:31:39Z", actor: "human:operator", revision: 9, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
## Outcome

The ESS mutation audit of `spec/` runs once per change of its sources, not on every test run: the
test step reads a cached result keyed by the digest of `spec/`, and a lane named `slow` regenerates it
when that digest changes.

## Context

The test `spec_review_fixes_adversary::the_mutation_audit_observes_every_field_introduce_system_sets`
runs `ess verify conform mutate` over the whole suite. Its time grew with each command added to
`spec/`: 1.4 s at its first run, 5.1 s after the spec-review-fixes fix, 7.1 s and 9.6 s with the
relocation commands, 13.0 s after the kpi-catalogue fix (2026-11-30). The repository's test budget
forbids an expensive product made inside a test whose cost grows with the sources; the accepted forms
are a committed generated file with a digest, or a fixture built once per run keyed by the digest of
its sources.

## Scope

- The audit result as a committed generated file with the digest of its sources (`spec/` files and the
  pinned `ess` version), or a cache under `target/` keyed by that digest; the implementor picks one of
  the two accepted forms and records it in a new § 22 row of `docs/design/topospec-v0.1.md` (shared
  with `story:example-sources`, which runs first).
- The audit tests assert on that result: 0 survivors, no `unobserved_field` site; a test fails when the
  result's digest differs from the digest of `spec/` (stale result).
- A `slow` task in `Taskfile.yml` regenerates the result and compares; a planted surviving mutant
  makes the audit tests fail after `task slow`.
- `crates/topospec-core/tests/spec_review_fixes_adversary.rs` and the tests that read the result.

## Acceptance

With `spec/` unchanged since the last audit, `task check` starts no `ess verify conform mutate`
process, where today its test step starts one on every run.
