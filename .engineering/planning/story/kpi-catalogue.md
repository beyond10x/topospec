---
format: aep.planning-md/3
id: story:kpi-catalogue
kind: story
status: implemented
title: 'Pack: the KPI catalogue of design 18.2, 9.2 and 16'
relations:
- decomposes: epic:metaspec-pack
- serves: vision:topospec
- depends_on: story:spec-layers
- depends_on: story:spec-review-fixes
scope:
- confidence: cited
  path: ci/pack-manifest.yaml
- confidence: cited
  path: crates/topospec-core/tests/kpis.rs
- confidence: cited
  path: docs/kpis.md
- confidence: cited
  path: kpis
revision: 8
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T03:28:46Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-30T04:50:51Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"review_outcome":12}}}
- {from: "active", to: "implemented", at: "2026-11-30T05:18:59Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"test_result":1,"review_outcome":13}}}
---
## Epic

Decomposes `epic:metaspec-pack`. Follows `story:spec-layers` (block names, the manifest file).

## Context

Design § 18.2: "Track inventory coverage, dependency attribution coverage, unresolved architectural
responsibilities, undeclared internal dependencies, new violations, baseline burn-down, expired
exceptions, contract compatibility coverage and projection drift. Do not treat raw repository count,
graph density or zero reported violations under incomplete coverage as success." § 9.2 lists the
invariants, § 10.5 the verdicts, § 16 the performance target. A MetaSpec pack carries a KPI catalogue,
one entry per KPI naming its block.

## Scope

`kpis/catalogue.yaml` in format `topospec-kpis/1`, `docs/kpis.md` with one section per KPI, and the
`kpis` section of `ci/pack-manifest.yaml` (`fields: {measure: kind, modes: modes}`). Each entry: `id`,
`block` (a block of `spec/`), `kind` (correctness, coverage, quality, performance), `unit`, `summary`,
`how`, `direction`, `modes` (the enforcement modes of § 9.1: `report`, `enforce`), `gate`, `reads` (§ 9.2
policy codes, or qualified ESS names of `spec/`), `status` (`planned` until a story computes it),
`source` (design section). The KPIs:

| id | block | kind | gate | reads | source |
|---|---|---|---|---|---|
| `duplicate_identity_count` | system | correctness | yes | TS001 | § 9.2 |
| `unresolved_reference_count` | relationship | correctness | yes | TS002 | § 9.2 |
| `build_cycle_count` | relationship | correctness | yes | TS003 | § 9.2 |
| `layer_violation_count` | relationship | correctness | yes | TS004 | § 9.2 |
| `undeclared_internal_dependency_count` | observation | correctness | yes | `topospec.observation.Observation`, `topospec.relationship.Relationship` | § 18.2 |
| `new_violation_count` | policy | correctness | yes | `topospec.policy.Policy`, source `baseline` | § 9.4, § 18.2 |
| `expired_exception_count` | policy | correctness | yes | `topospec.policy.Exception.expiry` | § 9.4, § 18.2 |
| `retired_dependency_count` | system | correctness | yes | TS016 | § 9.2 |
| `inventory_coverage_share` | system | coverage | no | `topospec.system.Binding`, `topospec.observation.Observation` | § 18.2 |
| `dependency_attribution_share` | observation | coverage | no | `topospec.observation.Observation`, `topospec.relationship.Relationship` | § 18.2 |
| `unresolved_responsibility_count` | capability | quality | no | `topospec.capability.Capability.provider`, `topospec.system.System.owns` | § 6.4, § 18.2 |
| `baseline_violation_count` | policy | quality | no | `topospec.policy.Policy`, source `baseline` | § 9.4, § 18.2 |
| `contract_compatibility_share` | contract | coverage | no | `topospec.contract.Contract`, `topospec.relationship.Relationship` | § 18.2 |
| `projection_drift_count` | ecosystem | quality | no | source `projections` | § 13, § 18.2 |
| `proposed_relationship_share` | relationship | quality | no | `topospec.relationship.Relationship.status` | § 8 ("Proposed edges do not authorize actual dependencies in strict mode until approved") |
| `placeholder_value_share` | system | quality | no | `topospec.system.System.owner`, `topospec.system.System.lifecycle` | § 8 |
| `stale_observation_share` | observation | coverage | no | TS017 | § 9.2 |
| `unknown_verdict_share` | ecosystem | coverage | no | source `verdicts` | § 10.5 |
| `validate_seconds_1k` | ecosystem | performance | no | source `benchmark`: `topospec validate` on 1,000 systems and 20,000 edges, target under 5 s, `slow` lane | § 16 |

Gated KPIs must be 0, and each is reported with the coverage it was computed under: a zero under
incomplete coverage is not a pass (§ 18.2). `story:conformance-report` moves the `status` of each KPI
it computes to `computed`.

## Acceptance

The test `kpis::every_kpi_names_a_block_and_reads_what_exists` passes: the catalogue has the 19 rows
above, each `block` is a block of `spec/`, and each `reads` entry is a § 9.2 policy code, a qualified
ESS name of `spec/` (`topospec.<block>.<Entity>` or `topospec.<block>.<Entity>.<field>`), or `source <name>` with
`<name>` one of `baseline`, `projections`, `verdicts`, `benchmark`; `docs/kpis.md` has a section headed with each
KPI id; and `ci/pack-manifest.yaml` has a `kpis` section whose path is `kpis/catalogue.yaml`.
