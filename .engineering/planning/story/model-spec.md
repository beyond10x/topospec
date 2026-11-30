---
format: aep.planning-md/3
id: story:model-spec
kind: story
status: implemented
title: 'M2: the TopoSpec nouns and edge types have their typed home and validate'
relations:
- decomposes: epic:m2-semantic-mvp
- serves: vision:topospec
- depends_on: story:foundation-review
- depends_on: story:workspace-and-gate
scope:
- confidence: cited
  path: Taskfile.yml
- confidence: cited
  path: spec
revision: 8
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:00:48Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"review_outcome":4}}}
- {from: "proposed", to: "active", at: "2026-11-30T01:50:41Z", actor: "human:operator", revision: 6, decided_on: {"recorded":{"review_outcome":4}}}
- {from: "active", to: "implemented", at: "2026-11-30T02:26:45Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"test_result":1,"review_outcome":4}}}
---
## Epic

Decomposes `epic:m2-semantic-mvp`. Depends on `story:foundation-review` for the representation and
on `story:workspace-and-gate` for `Taskfile.yml`.

## Context

Spec first (design § 22 R4): the nouns of design § 6.1 that the § 18.1 slice uses get a typed home
before any code reads them. This body assumes the recommended M0 option, an ESS system for the
vocabulary beside a Rust checker; if the owner picks another option, this story is rewritten
before it moves to active.

## Scope

- ESS system in `spec/`: Ecosystem, System, Binding, Relationship, Capability, Contract, Policy,
  Exception, Observation, Change, each with the required minimum fields of § 6.1.
- The 14 edge types of § 7 as a closed enumeration: `build_depends_on`, `test_depends_on`,
  `uses_contract`, `requires_capability`, `provides_capability`, `realizes`, `runtime_calls`,
  `publishes_event`, `subscribes_event`, `deploys_on`, `contains`, `governed_by`, `supersedes`,
  `generated_from`.
- The lifecycle values of § 6.3 and the transitions of § 11.1 as an ESS lifecycle.
- Relations between the nouns as ESS `relations:` entries (System owns Binding; Contract and
  Exception reference their System and Policy). A Relationship's source and target, and an
  Observation's subject, are an `EndpointRef { kind, id }` checked by the resolver (TS002), not
  ESS relations (design § 22 R10).
- System carries `domain` and `layer` reference fields; Domain and Layer are not nouns of their own.
- The `ess` pin lives in `spec/ess-inputs.yaml`; each negative example repeats it (ESS refuses `..`
  paths) and a test fails when a copy differs.
- Negative examples under `spec/negative/`: a duplicate entity name and an edge type outside the
  enumeration.
- A `spec` step in `Taskfile.yml` that `task check` runs, and the `ess` version it needs pinned
  in one file the CI job installs from.

## Out of Scope

Domain, Layer, Component and Ownership beyond a reference field: the slice does not need them as
nouns of their own; they are added by the story that first needs them.

## Acceptance

`ess specify validate --path spec` exits 0, and exits non-zero on each directory under
`spec/negative/`.
