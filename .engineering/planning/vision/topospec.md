---
format: aep.planning-md/3
id: vision:topospec
kind: vision
status: draft
title: 'TopoSpec: executable specification of system compositions'
summary: Typed, checked graph of systems of any domain with stable identities; software architecture is the first domain pack, beyond10x public repositories the first ecosystem.
revision: 3
---
## Objectives

1. A composition of systems, of any domain, is a typed graph with stable system identities that do
   not change when a part moves, a name changes or an implementation is replaced (design § 1,
   § 6.2). The domain-neutral core (systems and parts, typed relationships, declared layers,
   lifecycle, policies, exceptions and approvals, evidence, conformance and KPIs) is specified on
   ESS; domain packs add what one domain needs (owner, 2026-11-30; `epic:general-systems-core`).
2. Software architecture is the first domain pack: topospec/0.1 and the checker cover repositories,
   packages, contracts, build and test edges, and the GitHub and Cargo readers. An organizations
   pack reading orgspec documents is planned.
3. Selected invariants are machine-checked against declared intent and against pinned
   observations, with a verdict that distinguishes FAIL from UNKNOWN (design § 9, § 10.5).
4. beyond10x is the first reference ecosystem, starting with its public repositories (design § 22
   R1, R2); entaxis/topology is its instance in topospec/0.1.
5. Reuse ESS and MetaSpec where their semantics fit; extend only where a reference case shows a
   need (design § 1, § 4, § 19).

## Measures

Inventory coverage, dependency attribution coverage, undeclared internal dependencies, new
violations and expired exceptions (design § 18.2). Zero violations under incomplete coverage is not
success.
