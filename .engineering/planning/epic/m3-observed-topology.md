---
format: aep.planning-md/3
id: epic:m3-observed-topology
kind: epic
status: proposed
title: 'M3: observed topology from GitHub and Cargo with pinned evidence and coverage'
relations:
- serves: vision:topospec
- depends_on: epic:m2-semantic-mvp
- depends_on: epic:m1-inventory
revision: 2
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:00:47Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"review_outcome":2}}}
---
## Outcome

Milestone M3 of design § 18: observed topology. A GitHub adapter and a Cargo adapter produce
observation records pinned to commits, with explicit coverage, and report ambiguous and
unresolved mappings. Serves objective 2 of `vision:topospec`.

## Scope

- The observation record (§ 10.3): subject, assertion, evidence with repository, revision, path
  and locator, collector and version, confidence.
- GitHub adapter: repository inventory, default branch head, archive state, visibility (§ 10.2).
- Cargo adapter: workspace manifests, dependency kinds (normal, dev, build), git and path
  dependencies mapped to systems; registry and feature conditions reported as unexamined where not
  resolved (§ 10.2).
- Attribution: an observed artifact maps to a system or is reported ambiguous (§ 6.6).
- Observations are collected by a separate command and committed; tests read the committed files
  and make no network request.

## Out of Scope

- Source-level import analysis, other package ecosystems, CI and runtime telemetry adapters.
- Non-public repositories (§ 22 R2).

## Acceptance

- Each committed observation names a 40-hex commit, a path and a locator that resolve in that
  commit of a public repository.
- The coverage report lists, per in-scope system, which adapters observed it, and lists every
  ambiguous or unresolved mapping by name.
- The test step reads committed observations only; it passes with the network disabled.
