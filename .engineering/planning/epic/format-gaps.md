---
format: aep.planning-md/3
id: epic:format-gaps
kind: epic
status: draft
title: Format gaps found by a second ecosystem written in topospec/0.1
relations:
- serves: vision:topospec
revision: 1
---
## Outcome

The authored format and the checker cover the shapes a second, independently written ecosystem
needed and topospec/0.1 could not express, so a topology outside software repositories on GitHub
can be written without workarounds.

## Context

On 2026-11-30 a second ecosystem (non-public, hosted outside GitHub) was written in topospec/0.1 at
commit 4b30247 and found 15 format gaps, each with a minimal example kept by its authors. Only the
shapes are recorded here. The owner set the direction the same day: TopoSpec is a general systems
specification on ESS with domain packs (software architecture, organizations); several gaps below
belong to the domain-neutral core, others to the software-architecture pack.

## Scope

1. A product entity and an `offers` edge from a product to the systems it offers.
2. Variants and versions of one system.
3. Roles on contracts (provider, consumer and others named per contract).
4. A status on contracts.
5. A lifecycle state between candidate and draft.
6. Evidence attached to authored edges.
7. Intermediaries on an edge (a call that passes through a gateway or broker).
8. Infrastructure and tenancy as nouns (where a system runs, for whom).
9. References across ecosystems.
10. Locators other than GitHub (other forges, registries).
11. Relationships declared outside the ecosystem file (in system files).
12. Render views beyond the build view.
13. Discovery from other forges and from ESS specifications.
14. A layer scheme each ecosystem declares instead of a fixed one.
15. Policy exceptions read and applied (§ 9.4; `story:approval-records` adds the approval records).

## Out of Scope

Anything that names the second ecosystem; its topology stays with its owners.

## Acceptance

The second ecosystem's minimal examples, rewritten with its names replaced, validate under the
format each story of this epic delivers, where today each of the 15 fails or needs a workaround.
