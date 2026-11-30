# KPIs

The KPI catalogue of the TopoSpec pack: [`../kpis/catalogue.yaml`](../kpis/catalogue.yaml), format
`topospec-kpis/1`. Its KPIs are the success measures of design
[`design/topospec-v0.1.md`](design/topospec-v0.1.md) § 18.2, the invariants of § 9.2 that count
findings, the placeholders and proposed edges of § 8, the verdicts of § 10.5 and the performance
target of § 16. The decisions behind this file are § 22 R17. Test:
`crates/topospec-core/tests/kpis.rs`.

## The catalogue

```yaml
format: topospec-kpis/1
kpis:
  - id: build_cycle_count         # snake case, unique
    block: relationship           # a block of spec/ (spec/<n>-<layer>/<block>.yaml)
    kind: correctness             # correctness, coverage, quality, performance
    unit: count                   # count, share (0 to 1), seconds
    summary: ...                  # one line
    how: ...                      # how it is computed, from what
    direction: lower              # lower or higher is better
    modes: { report: lower, enforce: lower }   # the direction in each mode of § 9.1
    gate: true                    # a gated KPI must be 0
    reads: [TS003]                # what it reads, see below
    status: planned               # planned until a story computes it, then computed
    source: § 9.2                 # the design sections it comes from
```

`reads` lists, per entry, one of:

- a policy code of the baseline invariant catalog, § 9.2 (`TS001` to `TS017`);
- a qualified ESS name of `spec/`: an entity, `topospec.<block>.<Entity>`, one of its fields,
  `topospec.<block>.<Entity>.<field>`, or its lifecycle state, `topospec.<block>.<Entity>.State`;
- `source <name>`, a source that is no part of `spec/`: `baseline` (the recorded baseline of
  violations, § 9.4), `projections` (the committed generated projections, § 13), `verdicts` (the
  verdicts of a conformance run, § 10.5) or `benchmark` (the § 16 benchmark of the `slow` lane).

The `modes` are the enforcement modes of a policy, § 9.1. A KPI has the same direction in both:
`enforce` makes a gated KPI fail the run; `report` shows it and fails nothing.

A gated KPI is a count whose only passing value is 0. Each KPI is reported with the coverage it
was computed under (`inventory_coverage_share`, `dependency_attribution_share`,
`stale_observation_share`): a zero under incomplete coverage is not a pass, and the run's verdict
is then UNKNOWN, not PASS (§ 10.5, § 18.2). Raw repository count, graph density and the number of
reported violations alone are not KPIs (§ 18.2).

`status` is `planned` on every KPI until a story computes it; story `conformance-report` moves the
`status` of each KPI it computes to `computed`.

MetaSpec reads the catalogue through the `kpis` section of
[`../ci/pack-manifest.yaml`](../ci/pack-manifest.yaml): `path: kpis/catalogue.yaml` and `fields:
{measure: kind, modes: modes}`, the catalogue's names for MetaSpec's measure kind and modes.

## duplicate_identity_count

System IDs declared more than once, or held again after retirement. Counts the findings of TS001
(unique immutable system identity) in one validation, with the revision history. Gated: must be 0.
Block `system`; § 9.2.

## unresolved_reference_count

References that resolve to no declared endpoint: relationship ends, contract and capability
providers, exception scopes. Counts the findings of TS002. Gated: must be 0. Block
`relationship`; § 9.2.

## build_cycle_count

Cycles in the selected build projection ([`graph.md`](graph.md)): one per strongly connected
component of more than one node and one per self-loop, the findings of TS003. Gated: must be 0.
Block `relationship`; § 9.2.

## layer_violation_count

Resolved edges the layer matrix denies ([`policy.md`](policy.md)), the findings of TS004. Gated:
must be 0. Block `relationship`; § 9.2.

## undeclared_internal_dependency_count

Observed dependencies between two systems of the ecosystem (manifest, lockfile or import
evidence) that no declared relationship of the same ends and edge type covers (TS006). Reported
with the observation coverage it was computed under. Gated: must be 0. Block `observation`; reads
`Observation` and `Relationship`; § 18.2.

## new_violation_count

Findings of the policies that the baseline does not list, matched by policy and subject; a
baseline finding that grew in scope counts as new (§ 9.4). Gated: must be 0. Block `policy`; reads
`Policy` and the baseline; § 9.4, § 18.2.

## expired_exception_count

Exceptions whose `expiry` lies before the time of the validation (TS015). An expired exception
fails strict validation (§ 9.4). Gated: must be 0. Block `policy`; reads `Exception.expiry`; § 9.4,
§ 18.2.

## retired_dependency_count

Retired systems that a consumer still requires and that no replacement resolves, found by reverse
reachability (TS016). Gated: must be 0. Block `system`; § 9.2.

## inventory_coverage_share

Repositories the discovery adapters observed that a binding's locator names, divided by all
observed repositories; a repository explicitly left unclassified counts as mapped (§ 18 M1).
Higher is better. Block `system`; reads `Binding` and `Observation`; § 18.2.

## dependency_attribution_share

Observed dependencies whose both ends are attributed `exact` to a declared system, capability or
contract, divided by all observed dependencies; ambiguous and unresolved attributions count
against it (§ 6.6). Higher is better. Block `observation`; reads `Observation` and
`Relationship`; § 18.2.

## unresolved_responsibility_count

Capabilities whose provider resolves to no declared system, plus declared systems that list no
owned responsibility in `owns`. Responsibility statements are free text and no machine check
compares them (§ 6.4): a conflict between two systems' statements is a finding of human review,
not of this count. Lower is better. Block `capability`; reads `Capability.provider` and
`System.owns`; § 6.4, § 18.2.

## baseline_violation_count

Findings of the policies that the baseline lists: the baseline burn-down. It only falls; a
baseline that grows makes new violations (`new_violation_count`). Lower is better. Block
`policy`; reads `Policy` and the baseline; § 9.4, § 18.2.

## contract_compatibility_share

Relationships of type `uses_contract` whose contract has a compatibility check result for the
used version (TS010), divided by all relationships of type `uses_contract`. Higher is better.
Block `contract`; reads `Contract` and `Relationship`; § 18.2.

## projection_drift_count

Committed projections (catalog, diagrams, agent context, repository metadata plan) whose bytes
differ from a regeneration from the topology, plus hosting metadata that differs from its
projection (TS014). Lower is better. Block `ecosystem`; reads the projections; § 13, § 18.2.

## proposed_relationship_share

Relationships with status `proposed` divided by all declared relationships. Proposed edges do not
authorize actual dependencies in strict mode until approved (§ 8). Lower is better. Block
`relationship`; reads `Relationship.status`; § 8.

## placeholder_value_share

Systems whose owner or lifecycle state the instance marks as a placeholder rather than an actual
assignment (§ 8; the b10x instance lists its placeholders in
[`../fixtures/b10x/README.md`](../fixtures/b10x/README.md)), divided by all declared systems.
Lower is better. Block `system`; reads `System.owner` and the lifecycle state `System.State`,
since the lifecycle is no field of the ESS `System`; § 8.

## stale_observation_share

Cells of the coverage matrix of TS017 (system and adapter) with no observation or one older than
the freshness the policy allows, divided by all required cells. Lower is better. Block
`observation`; § 9.2.

## unknown_verdict_share

Verdicts UNKNOWN (required evidence or coverage missing and no enforced failure known) divided by
all verdicts of one conformance run (§ 10.5). Lower is better. Block `ecosystem`; reads the
verdicts; § 10.5.

## validate_seconds_1k

Wall time of `topospec validate` on a generated topology of 1,000 systems and 20,000 edges,
network discovery excluded. Measured in the `slow` lane, never in the test step (§ 22 R5); the
report names the machine and the build. Target: under 5 s (§ 16, proposed, not measured). Lower is
better. Block `ecosystem`; reads the benchmark; § 16.
