---
format: aep.planning-md/3
id: epic:general-systems-core
kind: epic
status: draft
title: TopoSpec as a general systems specification with domain packs
relations:
- serves: vision:topospec
revision: 2
---
## Outcome

TopoSpec is a specification of systems in general, on ESS: a domain-neutral core (systems and parts,
typed relationships, layers an ecosystem declares, lifecycle, policies, exceptions and approvals,
evidence, conformance and KPIs) and domain packs on top of it. The software-architecture pack holds
what is software-specific today (repositories, packages, contracts, build and test edges, the GitHub
and Cargo adapters); an organizations pack reads orgspec documents.

## Context

The owner's direction of 2026-11-30: TopoSpec describes systems in general, not only software
development, with packs for domains such as software architecture and organizations (orgspec).
beyond10x incubates; graduated products live in the entaxis organization. TopoSpec stays in
beyond10x for now, on the same layer as orgspec and the other domain specifications (owner,
2026-11-30). The instance of the
beyond10x ecosystem is entaxis/topology (76 systems, 297 relationships), which moves to
topospec/0.1 and is checked by topospec (agreed with its maintainers the same day). `epic:format-gaps`
lists 15 gaps a second ecosystem found; several belong to the core. The word "pack" is MetaSpec's;
the design calls these domain packs.

## Scope

- Design v0.2: the core and the domain-pack boundary, written before any code, through the plan
  critics.
- Stories decomposed from it: the core, the software-architecture pack, the organizations pack over
  orgspec, checking entaxis/topology, and a comparison of the two GitHub and Cargo readers.

## Out of Scope

Moving the repository to the entaxis organization: the owner keeps all products in beyond10x for now.

## Acceptance

`topospec validate` checks entaxis/topology in topospec/0.1 with the software-architecture pack, and an
orgspec example with the organizations pack, from one core, where today the format is software-only
and reads neither.
