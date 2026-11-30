---
format: aep.planning-md/3
id: story:conformance-report
kind: story
status: implemented
title: 'M4: topospec check compares intent and observations and prints a verdict with fingerprinted findings'
relations:
- decomposes: epic:m4-boundary-governance
- serves: vision:topospec
- depends_on: story:boundary-policies
- depends_on: story:cargo-evidence
- depends_on: story:graph-projection
- depends_on: story:kpi-catalogue
- depends_on: story:build-graph
scope:
- confidence: cited
  path: crates/topospec-cli/src/cmd/check.rs
- confidence: cited
  path: crates/topospec-core/src/conform.rs
- confidence: cited
  path: crates/topospec-core/tests/conform.rs
- confidence: cited
  path: fixtures/conform
- confidence: cited
  path: kpis/catalogue.yaml
revision: 13
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:00:48Z", actor: "human:operator", revision: 4}
- {from: "proposed", to: "active", at: "2026-11-30T06:37:55Z", actor: "human:operator", revision: 12, decided_on: {"recorded":{"review_outcome":13}}}
- {from: "active", to: "implemented", at: "2026-11-30T07:16:08Z", actor: "human:operator", revision: 13, decided_on: {"recorded":{"test_result":1,"review_outcome":14}}}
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
- Comparison finding types: `unexpected-edge` and `missing-required-edge` are enforced
  violations (FAIL, exit 1); `unresolved-target` and `stale-evidence` are missing evidence
  (UNKNOWN, exit 3, design § 10.5); each finding has policy ID, entities, expected and observed values, evidence
  and fingerprint.
- Coverage: a system with no observation gets a `missing-observation` finding and makes the
  verdict UNKNOWN (exit 3), never PASS. A
  FAIL outranks UNKNOWN: a run with an enforced violation exits 1 whatever the coverage.
- `check` also evaluates TS003 (build acyclicity) through the `GraphPredicates` trait of
  `story:build-graph`; a TS003 finding's `subject` is the smallest link ID, in byte order, among the
  links of the cycle (link IDs as `story:graph-projection` defines them).
- Moves the catalogue `status` of each KPI it computes to `computed` (`kpis/catalogue.yaml`); the test
  `conform::every_computed_kpi_is_answered` holds that `duplicate_identity_count`,
  `unresolved_reference_count`, `build_cycle_count` and `layer_violation_count` have `status: computed`,
  and that each KPI with `status: computed` appears in the `kpis` of every `expected.json` outside the
  `error-*` directories.
- `fixtures/conform/error-stale-projection/` holds `ecosystem.yaml`, a `projection.yaml` whose
  `source.digest` is not the digest of that `ecosystem.yaml`, and `expected.json`.
- Versioned JSON output, `topospec-check/1`: `format`, `ecosystem`, `verdict`, `valid` (false only when an enforced violation exists), `revision` (the topology digest), `counts` per policy, `violations` and `warnings` (each `rule`, `gate`, `subject`, `message`; `subject` is a part ID or the link ID `<from>-><to>:<type>` that `story:graph-projection` writes), `not_run` (policies that need observations when none are given) and, from `story:kpi-catalogue`, `kpis` with the values it can compute. Exit 2 prints `{"error": "<text>"}` on stdout. `--projection <file>` reads a `topospec-graph/1` projection, refuses one whose source digest is stale, and checks its source. This is the answer the `tool` section of the MetaSpec manifest reads (`epic:metaspec-pack`).
- Fixtures: one directory per case, holding `ecosystem.yaml` and `observations.json`:
  `fixtures/conform/fail-unexpected-edge/`, `fixtures/conform/fail-missing-required-edge/`,
  `fixtures/conform/unknown-unresolved-target/`, `fixtures/conform/unknown-stale-evidence/`,
  `fixtures/conform/unknown-missing-observation/`, each with a reordered copy
  `reordered/` beside its files.

## Acceptance

For each directory `fixtures/conform/<verdict>-<type>/`, `topospec check --strict --format json
--spec <dir>/ecosystem.yaml --observations <dir>/observations.json` exits 1 for `fail` and 3 for
`unknown`, and prints one finding of that `<type>` whose fingerprint is the same on the copy in
`<dir>/reordered/`, and its standard output is byte-identical to the committed `<dir>/expected.json`, a `topospec-check/1` document; `fixtures/conform/error-stale-projection/`, checked with `--projection`, exits 2 printing `{"error": …}` byte-identical to its `expected.json`; and `conform::every_computed_kpi_is_answered` passes.
