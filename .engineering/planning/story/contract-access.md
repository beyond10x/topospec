---
format: aep.planning-md/3
id: story:contract-access
kind: story
status: draft
title: 'M4: contract access (TS007) as a built-in predicate'
relations:
- decomposes: epic:m4-boundary-governance
- serves: vision:topospec
revision: 1
---
## Outcome

The built-in predicate contract access of design § 9.1 is evaluated: a `uses_contract` edge to an
internal contract from outside the contract's declared scope is a finding (TS007), unless an approved,
unexpired exception covers it.

## Context

`epic:m4-boundary-governance` promises four built-in predicates; graph acyclic (TS003), layer matrix
(TS004) and foundation independence (TS005) are implemented, contract access is claimed by no story
(scope critic of slice 2, 2026-11-30). `spec/3-boundary/contract.yaml` declares the contract's
visibility and scope. Not part of slice 2.

## Scope

To be scoped: the policy predicate in `crates/topospec-core`, fixtures with a public contract, an
internal contract used inside and outside its scope, and an exception that covers one use.

## Acceptance

`topospec validate --strict` on a fixture with a `uses_contract` edge to an internal contract from
outside its scope exits 1 with TS007, where today the edge passes unchecked.
