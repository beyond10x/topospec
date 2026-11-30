---
format: aep.planning-md/3
id: vision:topospec
kind: vision
status: draft
title: 'TopoSpec: executable architecture for software ecosystems'
summary: Typed, checked ecosystem topology with stable identities; beyond10x public repositories first.
revision: 1
---
## Objectives

1. A software ecosystem's logical architecture is a typed graph with stable system identities that
   do not change when a repository moves, a brand changes or a package is renamed (design § 1,
   § 6.2).
2. Selected architectural invariants are machine-checked against declared intent and against
   pinned observations, with a verdict that distinguishes FAIL from UNKNOWN (design § 9, § 10.5).
3. beyond10x is the first reference ecosystem, starting with its public repositories (design § 22
   R1, R2).
4. Reuse ESS and MetaSpec where their semantics fit; extend only where the reference case shows a
   need (design § 1, § 4, § 19).

## Measures

Inventory coverage, dependency attribution coverage, undeclared internal dependencies, new
violations and expired exceptions (design § 18.2). Zero violations under incomplete coverage is not
success.
