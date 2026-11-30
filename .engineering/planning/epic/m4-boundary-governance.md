---
format: aep.planning-md/3
id: epic:m4-boundary-governance
kind: epic
status: proposed
title: 'M4: boundary governance: layer rules, contracts, exceptions and report-only conformance in CI'
relations:
- serves: vision:topospec
- depends_on: epic:m2-semantic-mvp
- depends_on: epic:m3-observed-topology
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:00:47Z", actor: "human:operator", revision: 2}
---
## Outcome

Milestone M4 of design § 18: boundary governance. Layer rules, contract access, ownership and
exceptions are evaluated against the intended and observed graphs, and a reviewed b10x baseline
runs as report-only conformance in CI with verdicts PASS, FAIL, UNKNOWN and
PASS_WITH_EXCEPTIONS. Serves objective 2 of `vision:topospec`.

## Scope

- Policy model with built-in predicates only (§ 9.1): graph acyclic, layer matrix, foundation
  independence, contract access.
- Exceptions: scoped, approved, expiring; an expired exception fails strict validation (§ 9.4,
  TS015).
- Approvals (§ 20 item 8, decided by the owner on 2026-11-30: the owner of each affected system
  approves its exceptions, lifecycle transitions and cross-system changes): typed approval records
  and a per-ecosystem approval rule, checked by TS015 for exceptions and TS013 for a relocation and for a declared lifecycle `transition`, a graduation among them (§ 22 R30; `story:approval-records`); the TS013 checks of the `graduate` operation of § 11.4 and of changes touching several systems come with those operations in M7 (§ 22 R14 (12)).
- The conformance algorithm and verdicts (§ 10.4, § 10.5): findings with stable fingerprints,
  expected versus observed, evidence, severity; undeclared observed edges, missing required edges,
  unresolved targets and stale evidence reported apart.
- Report-only conformance of the b10x fixture in CI, and a negative fixture CI must reject.
- The check's versioned JSON answer, `topospec-check/1`, which the MetaSpec pack's tool section
  reads (`epic:metaspec-pack`): the check reads the authored topology or a committed
  `topospec-graph/1` projection of it (`--projection`, a stale one refused), and answers the KPIs of
  the catalogue it can compute.

## Out of Scope

- Enforcing on changed systems (M5 ratchet).
- An approver's authority beyond the owner references of the topology (no identity provider, no
  signatures).

## Acceptance

- `topospec check` on the b10x fixture with its committed observations exits 0 in report-only
  mode and prints every finding with policy ID and fingerprint.
- A fixture with a deliberate invalid build edge makes `topospec check --strict` exit 1, and the
  CI job fails on it.
- Two runs over reordered equivalent input print byte-identical findings.
