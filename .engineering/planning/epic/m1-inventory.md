---
format: aep.planning-md/3
id: epic:m1-inventory
kind: epic
status: proposed
title: 'M1: inventory of public beyond10x repositories with stable system IDs and bindings'
relations:
- serves: vision:topospec
- depends_on: epic:m0-foundation-review
- depends_on: story:load-and-resolve
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:00:47Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"review_outcome":5}}}
---
## Outcome

Milestone M1 of design § 18: an inventory of the in-scope repositories of the beyond10x
organization, each bound to a system with a stable ecosystem-qualified ID (`b10x:<name>`) or
listed as unclassified, with a coverage report. In scope: the public repositories (design § 22
R2). Serves objectives 1 and 3 of `vision:topospec`.

## Scope

- The b10x instance as a fixture under `fixtures/b10x/` (design § 22 R1).
- System identities, repository bindings and Cargo package bindings (§ 6.2, § 6.6).
- A pinned listing of the organization's public repositories: `fixtures/b10x/inventory.json`
  (name, archived, date of the listing), committed. The GitHub adapter of M3 later regenerates and
  compares it.
- A coverage report: every listed repository is either mapped or unclassified; archived is a
  flag counted inside those two, not a third category.
- Identity under relocation: a relocation-only change keeps every system ID (§ 11.2 Relocate,
  pulled forward from M7 because the § 18.1 slice includes it).
- The § 18.1 slice files two stories here (six systems, relocation). The stories that map the
  remaining public repositories are filed after the slice.

## Out of Scope

- Non-public repositories, until the owner decides (§ 22 R2).
- A separate `beyond10x/topology` repository, until the owner decides (§ 22 R1).
- Owners, lifecycle and criticality values beyond placeholders: they need maintainer review
  (§ 8, § 15).

## Acceptance

`topospec validate --spec fixtures/b10x/ecosystem.yaml --inventory fixtures/b10x/inventory.json`
prints a coverage line whose `mapped` and `unclassified` counts sum to the number of repositories
in `fixtures/b10x/inventory.json`.
