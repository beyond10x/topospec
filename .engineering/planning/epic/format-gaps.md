---
format: aep.planning-md/3
id: epic:format-gaps
kind: epic
status: draft
title: Format gaps found by a second ecosystem written in topospec/0.1
relations:
- serves: vision:topospec
revision: 3
---
## Outcome

The authored format and the checker cover the shapes two independently written ecosystems needed
and topospec/0.1 could not express, so a topology outside software repositories on GitHub, and the
instance of the beyond10x ecosystem, can be written without workarounds.

## Context

On 2026-11-30 a second ecosystem (non-public, hosted outside GitHub) was written in topospec/0.1 at
commit 4b30247 and found 15 format gaps, each with a minimal example kept by its authors (items 1 to
15). Only the shapes are recorded here. The same day entaxis/topology, the public instance of the
beyond10x ecosystem (76 systems, 297 relationships), was converted to topospec/0.1 by its
maintainers: it validates with no findings, and its gap list names 32 fields with no place in the
format. Those that match items 1 to 15 are counted there; the others are items 16 to 32. The owner
set the direction the same day: TopoSpec is a general systems specification on ESS with domain
packs (software architecture, organizations); several gaps below belong to the domain-neutral core,
others to the software-architecture pack. The first gap of entaxis/topology, a lifecycle the
ecosystem declares and assessments per system, is `story:declared-lifecycle`.

## Scope

1. A product entity and an `offers` edge from a product to the systems it offers.
2. Variants and versions of one system, and a former repository of a system (a binding role).
3. Roles on contracts (provider, consumer and others named per contract).
4. A status on contracts.
5. A lifecycle state between candidate and draft, and states an ecosystem adds to the system
   lifecycle (`story:declared-lifecycle`).
6. Evidence attached to authored edges and contracts, including the mechanism an edge was found by.
7. Intermediaries on an edge (a call that passes through a gateway or broker): a reference into a
   CloudSpec architecture, not a topospec noun (design § 4: TopoSpec references CloudSpec and does
   not duplicate it). CloudSpec models endpoints, routes, gateways and link protocols; the edge names
   the CloudSpec part it passes through.
8. Infrastructure and tenancy (where a system runs, for whom): a `deployment` binding whose locator
   names a CloudSpec architecture and part, `{architecture: <path or repo@commit:path>, part:
   <name>}`, not topospec nouns. CloudSpec models scopes, node pools, placement and scope ownership,
   and every part has a stable name and a `source`. Agreed with the CloudSpec maintainers on
   2026-11-30; they offered a parts list by name as JSON for a check to resolve the locator.
9. References across ecosystems.
10. Locators other than GitHub URLs (other forges, registries, a `forge:owner/repo` data locator).
11. Relationships declared outside the ecosystem file (in system files).
12. Render views beyond the build view (a portfolio view, a lifecycle view).
13. Discovery from other forges and from ESS specifications.
14. A layer scheme and closed sets each ecosystem declares instead of fixed ones.
15. Policy exceptions read and applied (§ 9.4; `story:approval-records` adds the approval records).
16. A status on a system declaration (proposed, accepted), as relationships have.
17. A revision on a repository binding (the commit the declaration was read at).
18. An archived state on a binding.
19. A capability whose bounded context is not assigned yet, read as a placeholder.
20. Required capabilities named without a provider system.
21. Contract kinds finer than the closed set (a crate, an npm package, an HTTP API, an MCP server, a
    JSON Schema, a container image, other declared formats).
22. A contract whose stability is undeclared.
23. A contract name besides its reference.
24. Two packages of one name in one system without an identifier collision.
25. Assessments per system with a reading and a reason (`story:declared-lifecycle`), and open review
    questions per system.
26. The provenance of a declaration: the assessment it came from, a confidence and evidence.
27. Ecosystem-level declarations: a scope, owner entities with a kind and a label, observed
    repositories bound to no system on purpose, and edge targets kept out of the declared topology.
28. System boundaries (`owns`, `excludes`) and components, which topospec/0.1 does not read.
29. Optional (feature-gated) build edges, marked so a cycle check can tell them apart.
30. A domain placeholder on a system whose domain is not assigned yet.
31. Policy predicates for the invariants an ecosystem states beyond the acyclic and layer rules
    (14 of 18 in entaxis/topology), among them no build edge onto a retired system.
32. `topospec check` against observations written by another collector.

## Out of Scope

Anything that names the non-public ecosystem; its topology stays with its owners. The mapping from
an outside assessment tool's verdicts to lifecycle states stays with the ecosystem that runs it.

## Acceptance

The non-public ecosystem's minimal examples, rewritten with its names replaced, and the fields of
entaxis/topology's gap list, each shown in a fixture with neutral names, validate under the format
the stories of this epic deliver, where at commit 4b30247 each fails or needs a workaround.
