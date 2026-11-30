---
format: aep.planning-md/3
id: story:conformance-report
kind: story
status: proposed
title: 'M4: topospec check compares intent and observations and prints a verdict with fingerprinted findings'
relations:
- decomposes: epic:m4-boundary-governance
- serves: vision:topospec
- depends_on: story:boundary-policies
- depends_on: story:cargo-evidence
scope:
- confidence: cited
  path: crates/topospec-cli/src/cmd/check.rs
- confidence: cited
  path: crates/topospec-core/src/conform.rs
- confidence: cited
  path: crates/topospec-core/tests/conform.rs
- confidence: cited
  path: fixtures/conform
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:00:48Z", actor: "human:operator", revision: 4}
---
## Epic

Decomposes `epic:m4-boundary-governance`.

## Context

Design § 10.4 conformance algorithm; § 10.5 verdicts PASS, FAIL, UNKNOWN, PASS_WITH_EXCEPTIONS;
missing observations never prove absence; a finding has a stable fingerprint that excludes
timestamps; outputs sorted canonically. § 12.2 exit codes 0, 1, 3.

## Scope

- Files: `crates/topospec-core/src/conform.rs`, `crates/topospec-cli/src/cmd/check.rs`,
  `crates/topospec-core/tests/conform.rs`, `fixtures/conform/`.
- `topospec check --spec <file> --observations <file>... [--strict] [--format json|text]`; it
  evaluates the policies of `story:boundary-policies` through `policy.rs` and adds the comparison.
- Comparison finding types: `unexpected-edge`, `missing-required-edge`, `unresolved-target`,
  `stale-evidence`; each finding has policy ID, entities, expected and observed values, evidence
  and fingerprint.
- Coverage: a system with no observation makes the verdict UNKNOWN (exit 3), never PASS.
- Versioned JSON output.
- Fixtures: `fixtures/conform/fail-<type>.yaml` for each finding type,
  `fixtures/conform/unknown-missing-observation.yaml`.

## Acceptance

`topospec check --strict --format json` prints, for each `fixtures/conform/fail-<type>.yaml`, one
finding of that `<type>` whose fingerprint is the same over two runs and over a reordered copy of
the input.
