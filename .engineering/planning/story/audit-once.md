---
format: aep.planning-md/3
id: story:audit-once
kind: story
status: draft
title: 'M2: the ESS mutation audit runs once per change of spec/'
relations:
- decomposes: epic:m2-semantic-mvp
revision: 1
---
## Outcome

The ESS mutation audit of `spec/` runs once per change of its sources, not on every test run: the
test step reads a cached result keyed by the digest of `spec/`, and a lane named `slow` regenerates it
when that digest changes.

## Context

The test `spec_review_fixes_adversary::the_mutation_audit_observes_every_field_introduce_system_sets`
runs `ess verify conform mutate` over the whole suite. Its time grew with each command added to
`spec/`: 1.4 s at its first run, 5.1 s after the spec-review-fixes fix, 7.1 s and 9.6 s with the
relocation commands, 13.0 s after the kpi-catalogue fix (2026-11-30). The test step took 21.9 s.
The repository's test budget forbids an expensive product made inside a test whose cost grows with the
sources; the accepted forms are a committed generated file with a digest, or a fixture built once per
run keyed by the digest of its sources.

## Scope

- A cached audit result under `target/`, keyed by the digest of `spec/` (files and pinned `ess`
  version), read by the audit tests; a `slow` task that regenerates it and compares.
- The audit tests assert on the cached result: 0 survivors, no `unobserved_field` site.
- The gate's test step reports the audit's own time separately.

## Acceptance

With `spec/` unchanged since the last audit, the test step starts no `ess verify conform mutate`
process and the audit tests take under 1 s; after an edit to `spec/`, the `slow` task regenerates the
result and the audit tests fail on a planted surviving mutant.
