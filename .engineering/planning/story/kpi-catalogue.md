---
format: aep.planning-md/3
id: story:kpi-catalogue
kind: story
status: proposed
title: 'Pack: the KPI catalogue of design 18.2, 9.2 and 16'
relations:
- decomposes: epic:metaspec-pack
- serves: vision:topospec
- depends_on: story:spec-layers
scope:
- confidence: cited
  path: ci/pack-manifest.yaml
- confidence: cited
  path: crates/topospec-core/tests/kpis.rs
- confidence: cited
  path: docs/kpis.md
- confidence: cited
  path: kpis
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T03:28:46Z", actor: "human:operator", revision: 3}
---
## Epic

Decomposes `epic:metaspec-pack`.

## Context

Design § 18.2: "Track inventory coverage, dependency attribution coverage, unresolved architectural
responsibilities, undeclared internal dependencies, new violations, baseline burn-down, expired
exceptions, contract compatibility coverage and projection drift. Do not treat raw repository count,
graph density or zero reported violations under incomplete coverage as success." § 9.2 lists the
invariants, § 16 the performance target. A MetaSpec pack carries a KPI catalogue, one entry per KPI
naming its block.

## Scope

`kpis/catalogue.yaml` in format `topospec-kpis/1`, and `docs/kpis.md` with one section per KPI. Each
entry: `id`, `block`, `kind` (correctness, coverage, quality, performance), `unit`, `summary`, `how`
(the computation, from which policy result or entity), `direction`, `modes` (the enforcement modes of
§ 9.1: `report`, `enforce`), `gate`, `reads`, `status` (`planned` or `computed`), `source` (design
section). The KPIs:

Gated, must be 0 (correctness):

| id | block | reads |
|---|---|---|
| `duplicate_identity_count` | system | TS001 |
| `unresolved_reference_count` | relationship | TS002 |
| `build_cycle_count` | relationship | TS003 |
| `layer_violation_count` | relationship | TS004 |
| `undeclared_internal_dependency_count` | observation | conformance: observed, not declared (§ 18.2) |
| `new_violation_count` | policy | violations not in the baseline (§ 18.2, M5) |
| `expired_exception_count` | exception | exceptions past expiry (§ 9.4, § 18.2) |
| `retired_dependency_count` | system | edges into retired systems (TS016) |

Not gated:

| id | kind | direction | definition |
|---|---|---|---|
| `inventory_coverage_share` | coverage | higher | systems with a binding found at its pinned commit, over systems (§ 18.2) |
| `dependency_attribution_share` | coverage | higher | observed edges attributed to a declared pair of systems, over observed edges (§ 18.2) |
| `unresolved_responsibility_count` | quality | lower | capabilities with no provider, and responsibilities two systems own (§ 6.4, § 18.2) |
| `baseline_violation_count` | quality | lower | violations held in the baseline: the burn-down (§ 18.2) |
| `contract_compatibility_share` | coverage | higher | `uses_contract` edges with compatibility evidence, over such edges (§ 18.2) |
| `projection_drift_count` | quality | lower | committed projections that differ from a fresh one (§ 13, § 18.2) |
| `proposed_relationship_share` | quality | lower | relationships still `proposed` |
| `placeholder_value_share` | quality | lower | owner, lifecycle and criticality values marked placeholder (§ 8) |
| `stale_observation_share` | coverage | lower | observations older than the freshness bound (TS017) |
| `unknown_verdict_share` | coverage | lower | checks whose verdict is UNKNOWN |
| `validate_seconds_1k` | performance | lower | `topospec validate` on 1,000 systems and 20,000 edges; target under 5 s (§ 16), measured in the `slow` lane |

A gated count is reported with the coverage it was computed under; a zero under incomplete coverage
is not a pass (§ 18.2). The manifest's `kpis` section maps `measure: kind`, `modes: modes`.

## Acceptance

`metaspec pack check --manifest ci/pack-manifest.yaml --pack . --json` reports `counts.kpis` equal to
the 19 rows of the catalogue and no KPI warning, and a Rust test holds that every `block` of the
catalogue names a block of `spec/` and every `reads` policy code exists in design § 9.2.
