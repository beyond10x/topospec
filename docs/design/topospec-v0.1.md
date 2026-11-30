# TopoSpec

## Design proposal: executable architecture for software ecosystems

**Status:** Draft for discussion · **Version:** 0.1.0 · **Date:** 2026-11-30  
**Initial reference ecosystem:** beyond10x (b10x)  
**Proposed repositories:** `beyond10x/topospec` (generic specification and tooling), `beyond10x/topology` (ecosystem instance)

> A software ecosystem should be specified, reasoned about, governed and evolved as a system—not inferred from its repository layout.

This document designs the software-architecture domain of TopoSpec; the general core comes in v0.2.

## 1. Executive summary

TopoSpec is a proposed specification framework for the architecture of an evolving software ecosystem. It represents logical systems, their responsibilities, contracts, capabilities, dependencies, ownership, lifecycle and implementation bindings as a typed graph. Its executable semantics validate architecture changes, compare intended and observed architecture, and produce evidence of conformance.

The initial problem is concrete: beyond10x has grown from an incubation environment into a portfolio of specifications, execution systems, services, developer tools and experiments. GitHub's flat organization namespace obscures the logical structure. Moving repositories to multiple organizations or a nested GitLab hierarchy would improve navigation but would not, by itself, protect architectural boundaries.

TopoSpec makes the logical architecture independent of hosting, branding, packaging and deployment. Weft can graduate from `beyond10x/weft` to `weft-systems/weft` without changing its system identity. A shared foundation can serve many products without belonging to one product's hierarchy. Architectural policies become testable constraints rather than prose alone.

The first deliverable should be a working b10x ecosystem instance and a small validator, not a new general-purpose language. Reuse ESS and MetaSpec wherever their verified semantics fit; extend them only where the reference case establishes a need.

## 2. Context and motivation

### 2.1 The incubation problem

Incubation encourages rapid experimentation, extraction, recombination and replacement. Successful experiments eventually acquire external consumers, stable contracts and maintenance obligations. Their historical repository location is not an adequate architectural classification.

A flat repository list mixes specification standards, implementations, shared libraries, deployed services, application products, experiments, documentation, and retired work. These are not equivalent units. One repository can implement several logical systems; one system can span several repositories. A product can compose systems that remain independently maintained.

### 2.2 The boundary problem

Uncontrolled dependencies gradually turn reusable primitives into application-specific code. Duplicate capabilities emerge when teams or agents cannot discover existing owners. Internal implementation details become de facto public interfaces. Experimental dependencies can silently become critical. Changes to protocols can affect consumers that the author did not know existed.

These problems are architectural, not merely organizational. A catalog, diagram or package dependency scanner alone cannot solve them.

### 2.3 The b10x hypothesis

The working portfolio hypothesis is that ESS and MetaSpec provide specification foundations; OrgSpec, CloudSpec and AgenticSpec define domain architectures; Weft, Spindle, Substrate and Loom provide execution capabilities; Cortex and Connectors provide reusable services; Slot and Ratchet offer independent engineering utility; and other repositories explore future directions.

This is an initial classification derived from prior discussion, not an audited dependency graph. TopoSpec must support correcting this model with repository evidence and maintainer decisions.

## 3. Goals, non-goals and principles

### 3.1 Goals

- Provide stable identities for logical systems independently of repositories and brands.
- Express architectural roles, boundaries, public contracts, capability ownership and typed relationships.
- Make selected architectural invariants machine-checkable.
- Discover actual dependencies and compare them against intended architecture with provenance and coverage.
- Support incremental adoption without blocking incubation unnecessarily.
- Model graduation, relocation, extraction, consolidation and retirement as explicit changes.
- Generate consistent views for maintainers, external users, agents and hosting platforms.
- Support architecture-aware impact analysis and proposed changes before implementation.

### 3.2 Non-goals

- Replace Git, GitHub, GitLab, package registries, build systems or deployment platforms.
- Replace ESS, MetaSpec, OrgSpec, CloudSpec or AgenticSpec with competing semantics.
- Infer every architectural relationship automatically from source code.
- Prove arbitrary semantic correctness, runtime safety or business responsibility from static dependency checks.
- Force all systems into a monorepo, one technology stack or a universal strict layer hierarchy.
- Become a mandatory centralized runtime dependency for every product.
- Require repository moves or rebranding before delivering value.

### 3.3 Design principles

1. Logical identity is independent of physical realization.
2. A graph is authoritative; trees are projections.
3. Domains, kinds, layers, ownership and lifecycle are orthogonal.
4. Intent and observation are separate; discovery cannot silently rewrite policy.
5. Edges have semantics; a build dependency is not a service interaction.
6. Contracts define boundaries; repositories are implementation containers.
7. Unknown is not equivalent to absent or conformant.
8. Governance is proportional to stability and criticality.
9. Specifications, diagnostics and generated views are reproducible and portable.
10. Experiments may be disposable; stable consumer obligations are not.

## 4. Relationship to the specification family

| Specification | Proposed responsibility relative to TopoSpec |
|---|---|
| ESS | General system behavior, state transitions and invariants; candidate execution foundation |
| MetaSpec | Candidate common specification-pack representation, tooling and composition |
| OrgSpec | Actors, teams, authority, ownership and organizational responsibilities |
| CloudSpec | Infrastructure architecture, resource and deployment topology |
| AgenticSpec | Agent architectures, roles, execution and evaluation |
| TopoSpec | Logical software-system topology, contracts, dependency boundaries and ecosystem evolution |

TopoSpec references external identities and contracts rather than duplicating their definitions. For example, an ownership record may reference an OrgSpec role; a deployment binding may reference a CloudSpec resource; an agent authorized to propose changes may be described in AgenticSpec. None of these integrations is required for the initial validator.

**Integration decision gate:** inspect current ESS/MetaSpec schema, identity, graph, invariant and transition semantics before choosing serialization or execution strategy. The examples below are proposed TopoSpec notation, not claims about existing ESS syntax or implementations.

## 5. Conceptual architecture

```mermaid
flowchart TD
  I[Intent: ecosystem and local declarations] --> N[Normalize and resolve identities]
  O[Observation: repositories, registries, APIs] --> E[Evidence normalization]
  N --> G[Typed intended graph]
  E --> H[Typed observed graph]
  G --> V[Conformance and impact engine]
  H --> V
  P[Policies and approved exceptions] --> V
  V --> R[Diagnostics and evidence]
  G --> X[Projection engine]
  R --> X
  X --> W[Catalog, graphs, agent context, hosting metadata]
  C[Proposed topology changes] --> N
```

A generic engine has no knowledge of b10x-specific repository names. The b10x instance defines domains, layer rules, ownership, lifecycle policy and actual systems. Discovery adapters provide observations; projection adapters create derived views. Neither adapter type owns the intended architecture.

## 6. Semantic model

### 6.1 Core entities

| Entity | Meaning | Required minimum |
|---|---|---|
| Ecosystem | Governance scope containing related systems | ID, schema version, policy references |
| System | Independently identifiable unit of architectural responsibility | ID, kind, purpose, lifecycle, owner reference |
| Domain | Bounded subject area | ID, name |
| Layer | Architectural role within a named dependency policy | ID, policy membership |
| Capability | Named responsibility or behavior offered by a system | ID, bounded context, provider/authority |
| Contract | Versioned boundary describing permitted interaction | ID, provider, kind, stability, reference |
| Component | Optional internal unit of a system | ID, containing system |
| Binding | Physical realization or location | ID, system, kind, locator |
| Relationship | Typed directed edge | ID, source, target, type |
| Ownership | Governance or maintenance responsibility | subject, role, owner reference |
| Policy | Constraint over entities, edges or transitions | ID, scope, severity, predicate |
| Exception | Time-bounded authorization for a policy deviation | ID, policy, scope, rationale, approval, expiry |
| Observation | Evidence-backed assertion about current realization | subject, assertion, source, revision, collector |
| Change | Proposed transition from one topology revision to another | ID, base revision, operations, actor |

### 6.2 Identity and references

System IDs are immutable within an ecosystem and never reused after retirement. Use canonical ecosystem-qualified IDs such as `b10x:weft`; short names may resolve locally. Human names, aliases, brands and repository paths may change. Contract and capability IDs are likewise stable and scoped by provider or bounded context.

External ecosystems use qualified references and explicit trust/import policies. A reference can be unresolved during discovery, but unresolved required internal references block strict validation. Alias resolution must reject ambiguity and cycles. Rename operations preserve identity; splits introduce new identities and record lineage.

### 6.3 System classifications

| Dimension | Example values | Cardinality |
|---|---|---|
| Kind | specification, library, runtime, service, tool, application, documentation, research | One primary kind; optional secondary roles |
| Domain | infrastructure, knowledge, agentic, organization, engineering, systems | Primary plus optional additional domains |
| Layer | semantics, primitives, execution, composition, experience | Per named layer scheme; optional for nonparticipating systems |
| Lifecycle | experimental, incubating, validated, graduated, deprecated, retired: the default, where an ecosystem declares no lifecycle of its own (§ 22 R30) | One current state |
| Stability | internal, unstable, stable | Per contract, not inferred from lifecycle |
| Criticality | exploratory, supporting, strategic, critical | Policy-defined classification |
| Brand | b10x, weft-systems, independent | Optional presentation identity |

Do not use these classifications to infer dependencies. A runtime may expose a stable library contract while other interfaces remain internal. A graduated product can still contain experimental components.

### 6.4 Boundaries and capabilities

Each system declares its purpose, owned responsibilities, explicitly excluded responsibilities and public contracts. A capability may have multiple implementations. Distinguish the authority that defines or controls a capability in a bounded context from providers that implement it. Multiple interchangeable providers are legitimate; competing authoritative owners require explicit delegation or coordination.

Responsibility statements are useful for humans and agents but are not automatically enforceable from free text. Machine checks operate on typed capability IDs, declared contracts, imports and ownership rules. Semantic responsibility violations require structured evidence or human review.

### 6.5 Contracts

Contract kinds include package API, protocol, service API, event schema, specification schema, CLI, plugin interface and data format. Each has provider, visibility, stability, version scheme, compatibility policy and an artifact reference or digest where available.

Consumers declare the contract or capability they require and compatible version range. Internal contracts are inaccessible outside their declared scope except by approved exception. Version compatibility is assessed using contract-specific tooling; a generic version comparison does not prove behavioral compatibility.

### 6.6 Physical bindings

Bindings include repositories, repository subpaths, packages, container images, deployments, documentation sites and source archives. They are many-to-many with systems. A repository observation must be attributable to a system or marked ambiguous; a repo-wide dependency does not automatically imply a dependency for every system within it.

## 7. Relationship algebra

All edge directions below are source to target. Dependency projections select relevant edge types and normalize their direction; not every relation is a dependency.

| Type | Meaning | Typical rule |
|---|---|---|
| `build_depends_on` | Source requires target to build | Acyclic in declared build graph |
| `test_depends_on` | Source uses target for tests | Separate from production build policy |
| `uses_contract` | Source consumes target's public contract | Visibility and version checks |
| `requires_capability` | Source needs capability | Resolve provider or explicit external obligation |
| `provides_capability` | Source implements capability | May have multiple providers |
| `realizes` | Source implements a specification | Conformance evidence, not automatically a build edge |
| `runtime_calls` | Source invokes target at runtime | May be cyclic; evaluate contract and failure coupling |
| `publishes_event` / `subscribes_event` | Source exchanges events via a contract | Schema and authority checks |
| `deploys_on` | Source is realized on infrastructure | Deployment projection |
| `contains` | Source contains an internal component | Acyclic containment |
| `governed_by` | Source is governed by an authority | Ownership projection |
| `supersedes` | Source replaces target | Lineage, no lineage cycles |
| `generated_from` | Source artifact derives from target | Provenance, not necessarily runtime coupling |

Edges may carry scope, optionality, feature conditions, environment, version constraints and justification. Conditions use a constrained, deterministic expression model. Evaluate per supported configuration where feasible; report unexamined configurations rather than assuming coverage. Transitive reachability is projection-specific. For example, `realizes` followed by `runtime_calls` does not imply a transitive build dependency.

## 8. Proposed serialization and example

YAML is a human-authored interchange candidate. Normalize into a canonical typed representation before validation and hashing. Reject duplicate keys, ambiguous IDs and unsupported schema versions. JSON Schema may validate shape, but graph and transition constraints require semantic validation.

The following illustrative instance declares a few systems, not a verified b10x baseline. In particular, the proposed Weft/Substrate dependency needs source verification and owner approval.

```yaml
schema: topospec/v0alpha1
ecosystem:
  id: b10x
  name: beyond10x
  purpose: Incubate and graduate specification-native systems
  policy_refs: [b10x:architecture-policy]

owners:
  - id: b10x:maintainers
    kind: team
    label: Proposed maintainer group

systems:
  - id: b10x:ess
    name: ESS
    kind: specification
    domain: systems
    layer: semantics
    lifecycle: incubating
    owner: b10x:maintainers
    purpose: Define executable system semantics
    bindings:
      - kind: repository
        locator: https://github.com/beyond10x/ess

  - id: b10x:cloudspec
    name: CloudSpec
    kind: specification
    domain: infrastructure
    layer: semantics
    lifecycle: incubating
    owner: b10x:maintainers
    purpose: Define infrastructure architectures
    bindings:
      - kind: repository
        locator: https://github.com/beyond10x/cloudspec

  - id: b10x:substrate
    name: Substrate
    kind: runtime
    domain: execution
    layer: primitives
    lifecycle: incubating
    owner: b10x:maintainers
    purpose: Capability-constrained execution
    bindings:
      - kind: repository
        locator: https://github.com/beyond10x/substrate
    capabilities:
      - id: b10x:substrate/confined-execution
        context: execution
        role: provider

  - id: b10x:weft
    name: Weft
    kind: runtime
    domain: infrastructure
    layer: execution
    lifecycle: incubating
    owner: b10x:maintainers
    brand: weft-systems
    purpose: Realize specification-defined infrastructure
    bindings:
      - kind: repository
        locator: https://github.com/beyond10x/weft
    boundaries:
      owns: [workload-placement, infrastructure-lifecycle]
      excludes: [specification-translation, general-agent-reasoning]

relationships:
  - id: b10x:weft-realizes-cloudspec
    type: realizes
    source: b10x:weft
    target: b10x:cloudspec
    status: proposed
  - id: b10x:weft-requires-confinement
    type: requires_capability
    source: b10x:weft
    target: b10x:substrate/confined-execution
    optional: true
    status: proposed
```

Proposed edges do not authorize actual dependencies in strict mode until approved. Real declarations must include contract references for any public interaction that policy requires. Ownership and lifecycle values above are placeholders, not actual assignments.

## 9. Architecture policies and invariants

### 9.1 Policy model

Policies have stable IDs, scope selectors, deterministic predicates, severity, enforcement mode and explanation templates. An implementation should initially provide built-in predicates rather than an unrestricted scripting language. Custom policy evaluation must be sandboxed and reproducible.

```yaml
policies:
  - id: b10x:acyclic-build
    select: {edge_types: [build_depends_on]}
    assert: {graph: acyclic}
    severity: error
    mode: report
  - id: b10x:foundation-independence
    select: {source_layer: primitives, edge_types: [build_depends_on]}
    assert: {target_layers: [semantics, primitives]}
    severity: error
    mode: report
  - id: b10x:public-boundaries
    select: {edge_types: [uses_contract]}
    assert: {contract_access: permitted}
    severity: error
    mode: report
```

### 9.2 Baseline invariant catalog

| ID | Constraint | Evidence / mechanism |
|---|---|---|
| TS001 | Unique immutable system identity | Schema, revision history |
| TS002 | Valid required references | Resolver |
| TS003 | No cycles in selected build projection | Strongly connected components; self-loop check |
| TS004 | Permitted layer dependencies | Policy matrix, resolved edges |
| TS005 | Foundations independent of their consumers | Direct and configured transitive reachability |
| TS006 | Observed internal dependencies declared | Manifest/lockfile/import evidence |
| TS007 | Consumers use permitted contracts | Contract reference, source-level checks where available |
| TS008 | Required capabilities resolvable | Capability/provider registry |
| TS009 | Authority ownership unambiguous in context | Ownership records and delegations |
| TS010 | Stable contracts maintain compatibility | Contract-specific check result |
| TS011 | Critical required dependencies meet stability policy | Lifecycle and contract metadata |
| TS012 | Experiments isolated from stable critical paths | Scoped dependency reachability |
| TS013 | Lifecycle transitions authorized | Transition validator and approval evidence |
| TS014 | Repository metadata matches projection | Hosting API observations |
| TS015 | Exceptions authorized and unexpired | Policy exception records |
| TS016 | Retired systems have no unresolved required consumers | Reverse reachability and obligations |
| TS017 | Required observation coverage satisfied | Coverage matrix and freshness checks |

### 9.3 Example layer policy

Rows are consumers; columns are dependencies. This matrix applies to production build dependencies only, and is a starting hypothesis for b10x.

| Consumer ↓ / dependency → | Semantics | Primitives | Execution | Composition | Experience |
|---|---:|---:|---:|---:|---:|
| Semantics | Allow* | Deny | Deny | Deny | Deny |
| Primitives | Allow | Allow* | Deny | Deny | Deny |
| Execution | Allow | Allow | Allow* | Deny | Deny |
| Composition | Allow | Allow | Allow | Allow* | Deny |
| Experience | Allow | Allow | Allow | Allow | Allow* |

*Same-layer edges must still satisfy acyclicity and contract constraints. Tools, specifications with implementation tooling, and cross-cutting infrastructure may need component-level classification or separate schemes. Do not assign arbitrary layers merely to make the matrix pass. Runtime service interactions and test tooling have their own policies.

### 9.4 Exceptions and baseline ratchet

An exception is narrowly scoped to policy, edge/system, reason, approver, creation revision and expiry. It never suppresses evidence. Expired exceptions fail strict validation. Existing violations can be baselined individually; new violations and expanded baseline violations fail as enforcement is enabled. No blanket waiver for an entire repository unless explicitly justified.

## 10. Intent, observation and conformance

### 10.1 Sources of truth

- Central ecosystem instance owns global identity, architecture rules, cross-system authorizations and lifecycle decisions.
- Local declarations own system-provided contracts, components and local metadata within delegated scope.
- Observations record facts about implementation at specific revisions.
- Generated views never become authoritative inputs by accident.

Define field-level authority and reject contradictory declarations. Proposed local changes to central architectural facts are submitted as topology changes; they do not overwrite approved intent. Snapshot composition pins local declarations to immutable revisions.

### 10.2 Discovery adapters

| Adapter | Evidence | Important limitation |
|---|---|---|
| GitHub/GitLab | Repository inventory, default branches, archive state, metadata | Visibility and API limits; repository is not system |
| Cargo | Workspace manifests, dependency kinds, feature/target conditions, resolved graph | Registry aliases and optional features require resolution |
| Other package ecosystems | Manifests and lockfiles | Dynamic imports and generated code may be missed |
| Source analysis | Imports and internal API use | Language-specific precision and false positives |
| API/schema | OpenAPI, protobuf, event schemas, CLI metadata | Behavioral semantics not guaranteed |
| CI/deployment | Workflow references, image and service bindings | Deployment intent may differ from live state |
| Runtime telemetry | Observed service calls and events | Sampling cannot establish absence |
| Manual attestation | Design decisions and semantic responsibilities | Requires attributable owner and review |

Start with GitHub and Cargo discovery; do not make a comprehensive language analyzer an MVP prerequisite. Use immutable commit references, collector versions, timestamps, scope and artifact hashes. Keep credentials and sensitive payloads out of public evidence.

### 10.3 Observation record example

```yaml
observation:
  id: obs-example-001
  collector: cargo-adapter@0.1.0
  subject: b10x:weft
  assertion:
    type: build_depends_on
    target: b10x:substrate
    scope: production
  evidence:
    repository: https://github.com/beyond10x/weft
    revision: EXAMPLE_COMMIT_SHA
    path: Cargo.toml
    locator: dependencies.substrate
  observed_at: 2026-11-30T00:00:00Z
  confidence: exact-manifest
```

This is synthetic evidence illustrating the record format; it does not assert that the referenced dependency or manifest entry actually exists.

### 10.4 Conformance algorithm

1. Load and validate schemas; normalize identities and references.
2. Compose pinned central and local declarations with authority rules.
3. Materialize intended graphs per edge type and applicable configuration.
4. Collect or load observations; map artifacts to systems; record coverage and ambiguity.
5. Normalize observed relationships; compare with authorized and required relationships.
6. Evaluate graph, contract, ownership and lifecycle policies; apply scoped exceptions.
7. Produce deterministic findings, evidence, coverage report and overall verdict.
8. Generate a change/impact report when comparing revisions.

A finding has stable fingerprint, policy ID, affected entities, expected versus observed values, evidence, severity, exception status and suggested remediation. Fingerprints exclude volatile timestamps. Sort outputs canonically.

### 10.5 Verdict semantics

| Verdict | Meaning |
|---|---|
| PASS | All required checks pass with sufficient evidence and coverage |
| FAIL | At least one enforced constraint is violated |
| UNKNOWN | Required evidence or coverage is missing and no enforced failure is known |
| PASS_WITH_EXCEPTIONS | Required checks pass except explicitly authorized deviations |

Report-only findings remain visible and do not imply an enforced failure. Strict CI fails on FAIL or UNKNOWN; approved exceptions may pass according to policy. Missing observations cannot prove a relationship absent. Distinguish unexpected observed edges, missing required edges, unresolved targets and stale evidence.

## 11. Architecture evolution and governance

### 11.1 Lifecycle state machine

```mermaid
stateDiagram-v2
  [*] --> experimental
  experimental --> incubating
  incubating --> validated
  validated --> graduated
  experimental --> retired
  incubating --> deprecated
  validated --> deprecated
  graduated --> deprecated
  deprecated --> retired
  validated --> incubating: requalification
```

Lifecycle is an explicit architectural decision, not a popularity or release-count metric. Graduation is independent of hosting relocation. Consolidation is an operation that may lead to deprecation of an old system; it is not itself a lifecycle state. The states above and the transitions of this diagram are the default: an ecosystem may declare its own states, with the organization a system in each belongs to, and its own transitions, and assessments its systems record (§ 22 R30).

### 11.2 Transition operations

| Operation | Preconditions and effects |
|---|---|
| Introduce | New immutable identity, purpose, owner; initial lifecycle set |
| Extract | Identify moved capability/contracts, create new system, preserve consumer compatibility or migration plan |
| Split | New identities and lineage; map obligations to successors |
| Consolidate | Resolve overlapping authority, map contracts and consumers, deprecate superseded identity |
| Delegate | Authorized transfer of a responsibility or capability authority |
| Graduate | Meet graduation policy; assign governance, stability commitments and public identity |
| Relocate | Change binding without changing logical identity; verify redirects and consumer references |
| Deprecate | Publish replacement or migration plan and support window |
| Retire | No unresolved mandatory consumers; preserve identity tombstone and lineage |

Changes apply transactionally to the intended graph at an explicit base revision. Validate post-state invariants and transition preconditions; reject stale base revisions or require rebase/revalidation. External effects (GitHub transfer, publishing packages) are separate, auditable operations with idempotent retry and compensation plans. A successful spec transition does not assert external actions succeeded.

### 11.3 Graduation criteria

A candidate should have a defined purpose and boundaries, named maintainers, versioned public contracts, documented dependency obligations, reproducible build/release process, security reporting and license clarity, sufficient conformance evidence, and a sustainable support model. Any outstanding exception must be reviewed. Criteria are policy-driven and appropriate to the system kind; a small CLI should not need a cloud platform's governance burden.

### 11.4 Example: Weft graduation and relocation

```yaml
change:
  id: b10x:graduate-weft-example
  base_revision: EXAMPLE_TOPOLOGY_DIGEST
  operations:
    - op: graduate
      system: b10x:weft
      governance: weft-systems
    - op: relocate
      system: b10x:weft
      from: https://github.com/beyond10x/weft
      to: https://github.com/weft-systems/weft
```

This hypothetical change requires separate approvals, evidence and verified destination control. Preserve contract and package identities where practical. Validate redirects, workflows, secrets, registry publishing, documentation, incoming links and integrations before declaring migration complete. No repository transfer is implied by this design document.

## 12. Tooling architecture and interfaces

### 12.1 Logical components

- Model: typed entities, relationships, schema versions and canonical serialization.
- Resolver: identity, alias, external reference and declaration composition.
- Graph: typed projections, reachability, SCCs, path explanations and diffs.
- Policy: built-in predicates, exception handling and transition checks.
- Discovery: adapter interface and provenance normalization.
- Conformance: intent/observation comparison, coverage and reporting.
- Projection: catalog, diagrams, agent context and hosting metadata plans.
- CLI: thin entry point over the core library.

Rust is a plausible implementation choice given the b10x ecosystem, but verify compatibility with existing ESS/MetaSpec tooling before committing. Keep policy evaluation independent of network I/O. Use a normalized in-memory graph initially; a database or hosted control plane is not required for the MVP.

### 12.2 CLI contract (proposed)

```bash
topospec validate --spec ecosystem.yaml
topospec discover --adapter github --adapter cargo --output observations.json
topospec check --spec ecosystem.yaml --observations observations.json
topospec graph --view build --format mermaid
topospec explain --system b10x:weft
topospec impact --system b10x:substrate --edge build_depends_on
topospec diff --base REV_A --head REV_B
topospec change validate --file changes/graduate-weft.yaml
topospec project --target github --plan
topospec project --target catalog --output generated/catalog.json
```

Suggested exit codes: 0 success/pass; 1 enforced violation; 2 invalid input/configuration; 3 insufficient evidence; 4 adapter or operational failure. A report-only mode can return success while preserving actual findings in output. JSON output is versioned; human output is explanatory. Mutating hosting projections require a distinct apply operation with authorization, dry-run preview and audit record.

### 12.3 Agent interface

Provide read-only structured queries for system purpose, owners, allowed dependencies, exported contracts, capability providers, policy explanations and impact paths. Responses include topology revision and evidence status. Agents can propose changes but cannot approve their own exceptions or rewrite intent through discovery. Provide compact per-system architecture context for coding agents and validate their resulting changes against the same rules as human changes.

## 13. Hosting and presentation projections

GitHub organizations remain flat repository namespaces; nested teams are not nested repository paths. GitLab subgroups offer hierarchical namespace projection, but neither hosting model represents the full typed graph.

Generate a portfolio tree (domain/kind/lifecycle), dependency diagrams, contract indexes, public catalog and repository metadata from the canonical graph. GitHub custom properties and topics can express selected classifications where supported; rulesets can target selected repositories subject to plan and permission constraints. The GitLab adapter may propose subgroup placement. Neither should mandate migration.

Branding is another projection: beyond10x can remain the incubator, with graduated brands and shared specification ecosystems presented independently. Public catalogs must filter private systems, private edges and sensitive metadata. Never infer that a private dependency can be disclosed because one endpoint is public.

## 14. Repository layout

```text
beyond10x/topospec/          # generic semantics and tooling
  spec/                     # normative model, schema, policy semantics
  crates/                   # proposed implementation modules
  adapters/                 # reusable discovery/projection adapters
  fixtures/                 # synthetic ecosystems
  tests/                    # conformance and compatibility suite
  docs/

beyond10x/topology/          # concrete ecosystem instance
  ecosystem.yaml
  systems/                  # central identity and boundary declarations
  contracts/                # cross-system contract references
  policies/                 # b10x-specific rules
  lifecycle/                # graduation and retirement policies
  exceptions/               # approved deviations
  changes/                  # architecture change proposals/records
  observations/             # pinned sanitized snapshots or artifact references
  generated/                # derived catalog, diagrams and metadata plans
  tests/                    # b10x-specific architecture assertions
```

Start with one instance repository and a small reusable validator if that reduces overhead. Extract the generic repository after the model has been tested. Existing project-owned ecosystem manifests should be reused or adapted, not duplicated without a migration plan. Local `topospec.yaml` declarations are optional until delegation semantics are established.

## 15. Initial b10x portfolio seed

The following is a **proposed seed taxonomy**, based on prior repository discussion. It is not a complete or current inventory, and does not establish actual dependency edges, owners, stability or maturity. Every entry should be confirmed by discovery and maintainer review before becoming authoritative.

| Family | Candidate systems / repositories | Architectural concern |
|---|---|---|
| Specification foundations | ESS, MetaSpec | General system and specification-pack semantics |
| Domain specifications | OrgSpec, CloudSpec, AgenticSpec | Organization, infrastructure and agentic architecture |
| Specialized specifications | RFCSpec, CodeSpec, ShellSpec, ModelSpec, Gatter | Domain exploration and supporting semantics |
| Execution foundations | Spindle, Substrate, Entity Runtime | Execution primitives and system realization |
| Infrastructure products | Weft, Mantle, Sandbox | Infrastructure and confined environments |
| Governed autonomy | Canon, AEP, Loom, Harness, MetaHarness, Takt, Conductor | Governed agent and engineering execution |
| Agent ecosystem support | Engineering Protocols, AEP Service, Workspace, Tools, Extensions, AgentPlugins, A2A, MCP, Runbook | Protocols, integration and coordination |
| Knowledge | Cortex, Epistemic Knowledge Runtime | Evidence-backed knowledge systems |
| Shared services | Connectors, Connectors Definitions, Eventlog, Identity, Mandate, Secrets, LLM, LLM Gateway, Inference, Inbox, Thalamus | Integration, authority, persistence, inference and observation |
| Engineering tools | Slot, Ratchet, Codegate, Gates, Worktree, Repoview, UXUI, UILab | Developer utility and engineering quality |
| Research | Surf, Swell, Patchback, Swarm, Workflow, Widgets, Research, Agentic Principles | Experiments and demonstrators |
| Portfolio infrastructure | Website, Docs System, ESS UI Templates, examples, architecture documentation | Presentation and shared documentation |
| Legacy candidates | Agency, AgentIDE, Control Plane, Service SDK, Commission, Governor, Intake | Verify archive status, lineage and replacement obligations |

Initial architecture hypotheses to review:

- Domain specifications should not require a particular downstream runtime merely to define their semantics.
- Weft should not own infrastructure format translation if that responsibility is assigned to CloudSpec.
- Spindle and Substrate should retain general-purpose boundaries rather than acquire product-specific dependencies.
- Shared knowledge, identity and integration services should expose explicit contracts usable by multiple products.
- Standalone tools such as Slot should not require adoption of the entire ecosystem.
- Experimental projects may consume stable foundations; stable critical paths should not silently acquire experimental dependencies.

These are candidate policy decisions, not assertions about today's source code.

## 16. Security, trust and operational requirements

- Read-only discovery credentials with minimum scope; separate credentials for optional projection application.
- Treat repository contents, local declarations and adapter outputs as untrusted input. Never execute arbitrary repository scripts during default discovery.
- Pin tool and schema versions; record artifact provenance; verify signatures where policy requires them.
- Bound graph size, recursion, input size and policy evaluation resources; reject malicious references and YAML expansion attacks.
- Avoid storing secrets, private source excerpts or sensitive graph edges in public reports.
- Require independent approval for policy changes, broad exceptions and governance transitions.
- Separate authoritative intent from generated files; reproducible diffs must show changes to policy and declared dependencies.
- Cache immutable observations by revision; detect stale observations and unavailable adapters.
- Define recovery for interrupted discovery and projection; never mark partial apply as complete.

Performance targets for the MVP (proposed, not measured): validate a graph of 1,000 systems and 20,000 edges in under five seconds on a typical development machine, excluding network discovery. Ensure bounded memory and report actual benchmark conditions. Incremental validation may follow once full validation is reliable.

## 17. Verification strategy

| Test category | Required cases |
|---|---|
| Schema and identity | Duplicate IDs, unknown version, alias cycle, missing required target |
| Graph semantics | Build cycle, self-loop, allowed runtime cycle, conditional edges, multiple providers |
| Layering | Valid downward edge, forbidden upward edge, forbidden transitive consumer coupling |
| Contracts | Internal access, incompatible version, missing contract evidence |
| Ownership | Multiple authorized providers, conflicting authority, delegated responsibility |
| Observations | Undeclared edge, missing required edge with full coverage, partial coverage, ambiguous attribution |
| Exceptions | Valid exception, expired exception, incorrect scope, baseline expansion |
| Lifecycle | Valid graduation, rejected retirement with consumers, relocation preserving identity |
| Reproducibility | Identical canonical digest and findings from reordered equivalent input |
| Security | Oversized input, untrusted declarations, redaction of private topology |
| Adapters | Pagination, API failure, rate limiting, renamed repos, workspace feature conditions |
| Projection | Generated catalog agrees with model; dry-run has no side effects |

Use synthetic fixtures and pinned b10x snapshots. Property tests should verify that relocation does not alter dependency identity, projection never changes intent, and adding an unrelated node cannot eliminate an existing violation. Test negative cases as first-class conformance examples.

## 18. Delivery plan and acceptance criteria

| Milestone | Scope | Exit criteria |
|---|---|---|
| M0: Foundation review | Inspect ESS, MetaSpec and existing catalog tooling | Written reuse/extension decision and agreed vocabulary |
| M1: Inventory | Public/private inventory as authorized, stable IDs, system/repo bindings | All in-scope repositories mapped or explicitly unclassified; coverage report |
| M2: Semantic MVP | Schema, resolver, typed edges, graph validation | Fixtures pass; deterministic diagnostics; no remote runtime required |
| M3: Observed topology | GitHub and Cargo adapters | Pinned evidence, explicit coverage, ambiguous/unresolved mappings reported |
| M4: Boundary governance | Layer rules, contracts, ownership and exceptions | Reviewed b10x baseline; report-only conformance in CI |
| M5: Ratchet | Enforce selected constraints on changed systems | New violations rejected; legacy baseline and exceptions visible |
| M6: Projections | Catalog, diagrams, agent context, GitHub metadata plan | Views reproducible from topology; no manual duplication of authoritative metadata |
| M7: Evolution | Change operations and graduation workflow | Tested relocation and graduation dry-run without identity change |
| M8: Generalization | Extract reusable TopoSpec model and adapters | At least one non-b10x fixture or real ecosystem supported without hard-coded b10x semantics |

No timeline is prescribed: scope and implementation choices depend on foundation compatibility and inventory quality. The critical path is M0–M4. Hosting migration and broad adapter coverage are not prerequisites.

### 18.1 First useful vertical slice

Model ESS, CloudSpec, Weft, Substrate, Cortex and Slot; map real repositories and Cargo packages; establish two or three reviewed boundary policies; collect pinned dependency evidence; render a graph and conformance report; introduce a deliberate invalid edge in a fixture and demonstrate that CI rejects it. Include a relocation-only change that preserves system identity.

### 18.2 Success measures

Track inventory coverage, dependency attribution coverage, unresolved architectural responsibilities, undeclared internal dependencies, new violations, baseline burn-down, expired exceptions, contract compatibility coverage and projection drift. Do not treat raw repository count, graph density or zero reported violations under incomplete coverage as success.

## 19. Alternatives and tradeoffs

| Alternative | Strength | Limitation / decision |
|---|---|---|
| GitLab nested groups | Better physical hierarchy | Not an architecture graph; optional projection only |
| Multiple GitHub organizations | Independent branding and governance | Can fragment discovery; use for genuine graduation, not taxonomy alone |
| Monorepo | Atomic changes and easier dependency discovery | Changes development and release model; not required |
| Service catalog / software catalog | Mature ownership and discovery concepts | Evaluate interoperability; TopoSpec focuses on normative constraints and evolution |
| Package graph only | Objective build dependency evidence | Misses contracts, capability ownership, runtime and lifecycle |
| Architecture diagrams / ADRs | Human-readable decisions | Cannot alone provide machine conformance; retain as complementary evidence |
| Entirely new DSL | Maximum control | Premature duplication; prefer existing ESS/MetaSpec semantics where suitable |

The main risk is building a sophisticated specification framework before validating that it improves real architectural decisions. Mitigate with a small instance, a limited number of high-value rules, and measurable conformance coverage.

## 20. Open decisions

1. Which existing ESS and MetaSpec primitives can express the model and transitions without extension?
2. Is TopoSpec best represented as a MetaSpec pack, an ESS system, a combination, or an adjacent schema with adapters?
3. Which identities and contract declarations should be locally authored versus centrally approved?
4. What is the actual b10x dependency graph, including private repositories and conditional build configurations?
5. Which architectural invariants are immediately enforceable, and which require manual review?
6. What constitutes a bounded context for capability authority across the ecosystem?
7. Which stability/version schemes already exist in the projects?
8. Who approves cross-system changes, exceptions and graduation decisions?
9. Which existing project-owned catalog manifests should be migrated or referenced?
10. Is TopoSpec an available name and namespace? Branding/trademark clearance remains unperformed. Decided 2026-11-30 by the owner: the name stays, and the first release is tagged without a trademark search. The crate name `topospec` was unused on crates.io that day.

## 21. Recommended decision

Adopt TopoSpec as an architectural initiative, with beyond10x itself as the first reference ecosystem. Preserve the incubator's flexibility while introducing explicit system identity, contract boundaries, dependency evidence and graduation governance.

Do not begin with a repository migration or a fully generalized language. Begin with a concrete model and a conformance checker. When the model can explain why a proposed dependency is permitted, why a boundary is violated, and what a project relocation changes (or does not change), it has delivered its essential value.

> TopoSpec is the specification of how independently evolving systems fit together—and the executable guardrail that keeps those relationships intentional.

## 22. Decision record

Decisions taken since the design was accepted as a project. Each names its date and who took it. Decisions of
the repository's maintainers are defaults inside the repository; decisions that change the shape of the
project come from the owner.

| ID | Date | Decision | By |
|---|---|---|---|
| R1 | 2026-11-30 | Start with `beyond10x/topospec` only. `beyond10x/topology` is not created: the b10x instance starts as a fixture inside this repository (`fixtures/b10x/`), as § 14 allows ("start with one instance repository and a small reusable validator"). A separate instance repository comes back to the owner as a decision. | owner |
| R2 | 2026-11-30 | The b10x fixture covers public repositories of the beyond10x organization only. The non-public part of § 18 M1 ("public/private inventory as authorized") and § 20 item 4 are open until the owner authorizes them. | owner |
| R3 | 2026-11-30 | Planning lives in an AEP store under `.engineering/planning/` (profile `development.standard`). Milestones M0–M4 of § 18 are epics; the vertical slice of § 18.1 is decomposed into stories. M5–M8 are not filed yet. | maintainers |
| R4 | 2026-11-30 | Specifications first: TopoSpec's nouns get a typed home (ESS or MetaSpec, per the M0 decision) before code. Tests are written in Rust and as ESS scenarios; no shell, AWK or jq tests, and no Python in anything committed. | maintainers |
| R5 | 2026-11-30 | The test step of the gate ends within 120 s and no test runs over 60 s. The § 16 performance target (1,000 systems, 20,000 edges) is measured in a separate `slow` lane, not in the test step. | maintainers |
| R6 | 2026-11-30 | § 20 items 1–2, the M0 decision: TopoSpec is an ESS system for its nouns, lifecycle and change operations (`spec/`), plus a Rust library and thin CLI for graph checks, canonical digest and verdicts; documents follow MetaSpec's parts/links shape so MetaSpec can render them. The review behind it is [`m0-foundation-review.md`](m0-foundation-review.md), option A there. | owner |
| R7 | 2026-11-30 | Graph predicates (cycles, reachability, layer matrix, containment tree, graph diff) are written behind a trait in `topospec-core`, not as one more private copy beside those in other specification repositories. A shared graph-predicate library is requested from MetaSpec; TopoSpec moves to it when it lands, and its own implementation of the trait is then removed. (1) The trait is `GraphPredicates` in `crates/topospec-core/src/graph.rs`, over a projection of the topology by edge type; it holds the predicates a built check uses (cycles, for TS003, first), and each other predicate named here joins it with the first check that needs it (maintainers, story `build-graph`, [`../graph.md`](../graph.md)). (2) In the build projection a capability or contract endpoint stands for its provider system, so a build cycle closed through a provider's contract or capability is a TS003 cycle (A builds on B's contract, B builds on A); a capability or contract whose provider does not resolve stays its own node. A projection node is an endpoint kind and an ID, so an endpoint of another kind never merges into a system of the same ID (maintainers, story `build-graph`, [`../graph.md`](../graph.md)). (3) The trait holds, beside cycles, `layer_violations` (the layer matrix, for TS004) and `reachable` (reachability with a shortest witness path, for TS005); both take layers as names, so a shared library need not know TopoSpec's layer set. `Projection::select_by_provider` selects any edge types with the provider mapping of (2) (maintainers, story `boundary-policies`, [`../policy.md`](../policy.md)). | owner |
| R8 | 2026-11-30 | The vocabulary is the mapping in § 6 of the M0 review: TopoSpec nouns are ESS entities and MetaSpec parts; a relationship is an ESS entity (it carries attributes) and a MetaSpec link. | maintainers |
| R9 | 2026-11-30 | From the MetaSpec owner's answers ([`m0-metaspec-answers.md`](m0-metaspec-answers.md)): MetaSpec has no id grammar and builds link ids as `<from>-><to>:<carries>` with a `#n` repeat suffix, so TopoSpec rejects IDs holding `->`, `#` or `?` (`TS-ID-CHARS`). A relationship keeps its own TopoSpec ID; it is never derived from its ends. UNKNOWN and excepted findings, stable link ids and a size bound are not in MetaSpec today and are not needed by the § 18.1 slice, which renders and judges inside TopoSpec. | maintainers |
| R10 | 2026-11-30 | The open points of the ESS system in `spec/` (story `model-spec`): (1) a relationship's source and target and an observation's subject are an `EndpointRef {kind, id}`, `kind` a closed set (system, capability, contract, component, authority, infrastructure, artifact); no ESS relation carries it, and the resolver checks that the ID resolves (TS002). (2) Contract `provider` and (3) Exception `policy_id` are `references`, cardinality one. (4) An ecosystem's systems are its `contains` edges (§ 7), not a field or an ESS relation. (5) Capability `provider` is the system that provides it; authority over a capability is an OrgSpec reference, outside the § 18.1 slice. (6) System kind, binding kind, contract kind, stability and severity are closed sets of the values § 6.3, § 6.5, § 6.6 and § 9.1 list; a new value is a design change. (7) Policy scope and predicate, an observation's assertion and a change's operations are JSON in the ESS model for v0.1; the Rust checker types them, and policies TS001–TS017 are built in. (8) An exception's approval stays text while § 20 item 8 is open. (9) Only System has a lifecycle (§ 6.3); ESS requires one on every entity, so each other entity holds one placeholder state, `Declared`. (10) The preconditions of § 11.2 and § 11.3 (graduation policy, approval, a deprecation's replacement plan and support window, no unresolved mandatory consumers) are checked by the TopoSpec policies (TS013, TS016), not as ESS guards. (11) A binding belongs to one system and a system has many bindings; one repository hosting several systems is several bindings with the same locator, which is the many-to-many of § 6.6. A contract's `reference` is required, as the § 6.1 minimum fields say. An observation keeps the ID of its record (§ 10.3). (12) A system holds `domain`, a typed domain ID with no ESS relation (Domain is not a noun of the § 18.1 slice), and `layer`, a closed set of the § 6.3 layers (semantics, primitives, execution, composition, experience), absent for a system outside the layer scheme. | maintainers |
| R11 | 2026-11-30 | Input bounds of `topospec validate` (story `load-and-resolve`, [`../format.md`](../format.md)): (1) Every ID matches one allowed character set, ASCII only, `^[A-Za-z0-9][A-Za-z0-9._:/-]*$`; anything else is `TS-ID-CHARS`. This covers R9's `->`, `#` and `?`, and also line breaks, spaces, trailing spaces and Unicode-normalization twins; `/` inside an ID scopes it, as in `b10x:substrate/confined-execution` (§ 6.2, § 8). (2) A declaration file over 16 MiB (16,777,216 bytes) is refused before it is parsed, with `TS-INPUT-SIZE` and exit 2; the command reads at most one byte past the bound. | maintainers |
| R12 | 2026-11-30 | Declarations over several files and the intent of an edge (story `slice-fixture`, [`../format.md`](../format.md)): (1) An ecosystem file names its system files in `system_files`: relative paths of plain names under its own directory. An absolute path, a `..`, `.` or empty part, a symbolic link that leaves the directory, a name that is not a regular file, a file that cannot be read and a name given twice are `TS-FILE`. `system_files` is a concern of the authored document and the loader; the ESS model in `spec/` does not hold it, as it holds no other field of the authored document's layout. (2) The R11 bound holds for each file read. A finding in a system file has the path `$.system_files[<name>]` in place of `$`; IDs are unique across all files (`TS001`). (3) The digest is that of the merged topology: it covers the content of every file read, and neither the order of `system_files` nor which file declares a system changes it. (4) A relationship carries an optional `status`, the closed set `proposed`, `accepted` (§ 8), and an optional `justification`, text; both stay absent when absent and are not part of the canonical form then. (5) A Cargo package binding (`kind: package`) has the ID `<system>/package/<package name>` and, as its locator, the URL of its `Cargo.toml` at a pinned commit, `https://github.com/<owner>/<repository>/blob/<commit>/<path>/Cargo.toml`; a repository binding's locator is the repository URL, and its pinned commit is recorded beside the fixture. (6) An ecosystem file names at most 1,024 system files, and the files read, the ecosystem file included, hold at most 64 MiB (67,108,864 bytes) together; beyond either bound the finding is `TS-INPUT-SIZE`, every file is read before any is parsed, and none is parsed once a bound is passed. | maintainers |
| R13 | 2026-11-30 | The ESS system in `spec/` is a MetaSpec pack of nine blocks in seven layers (story `spec-layers`; the MetaSpec owner's answers are [`metaspec-pack-answers.md`](metaspec-pack-answers.md)). (1) The one domain of R10 (`spec/domains/topology.yaml`) is split into one ESS domain per block, named `topospec.<block>`, each in the file `spec/<n>-<layer>/<block>.yaml`; MetaSpec reads a block's layer from that numbered directory. The blocks: `0-foundation/shared` (every identifier, `EndpointRef`, and every closed set declared as a type: `SystemKind`, `Layer`, `BindingKind`, `EndpointKind`, `EdgeType`, `RelationshipStatus`, `ContractKind`, `Stability`, `Severity`), `1-governance/policy` (Policy, Exception), `2-model/system` (System, Binding, and the commands, error and event of the system lifecycle), `3-boundary/capability`, `3-boundary/contract`, `4-composition/ecosystem`, `4-composition/relationship`, `5-evidence/observation`, `6-evolution/change`. The closed sets of lifecycle states are not in `shared`: each sits with its entity, the System lifecycle (the closed set of a system's `lifecycle` in [`../format.md`](../format.md)) in `2-model/system` and the one placeholder state `Declared` of each other entity in that entity's block. (2) Entities, fields, lifecycles and commands are unchanged; only qualified names and file paths moved. Each domain's wire and display name is its block's. `ess verify diff --compatibility` from the one domain to the blocks classifies the split as breaking (the removed domain, its ten entities, seven commands and one event: their qualified names changed) and every added name as compatible; the system version stays `v1`, because nothing consumes the qualified names yet. (3) Each negative example under `spec/negative/` is a minimal subset of `spec/`: the blocks its defect needs, each in the file and layer directory `spec/` keeps it in, refused for its own defect only and valid otherwise. (4) `ci/pack-manifest.yaml` is the draft MetaSpec manifest of the pack (`blocks.path: spec`, `strip_prefix: topospec.`), read with `metaspec pack check --manifest`. MetaSpec's pack-directory check, a script of the MetaSpec repository, refuses a pack directory that holds a file named `metaspec*.yaml`, `metaspec*.yml` or `metaspec*.json`; MetaSpec 0.2.0's `pack check` does not enforce it. The pack directory of the acceptance run is the repository, so no file of it (outside `target/` and `.git/`) has such a name, which a Rust test checks. The gate checks the layout and the manifest's keys in Rust and does not run MetaSpec. (5) A block references only blocks of its own or a lower layer, the number of its layer directory: every qualified name `topospec.<block>.<name>` in a block's file names a block whose layer is less than or equal to its own. A Rust test checks it from the files of `spec/` and of each negative example. | maintainers |
| R14 | 2026-11-30 | The gaps the design review of `spec/` found (story `spec-review-fixes`; review `review-result:design-review-spec`): one item per finding marked NEEDS-CHANGE, each quoting it. The loader keeps reading the subset of [`../format.md`](../format.md), which lists the model fields it does not read yet. (1) "R10 item 4 makes an ecosystem's systems its contains edges, but contains is system-to-component": an ecosystem's systems are the systems its ID qualifies, `b10x` in `b10x:weft` (§ 6.2), not `contains` edges, an ESS relation or a field; this replaces R10 item 4, and `EndpointKind` gains no `ecosystem`. (2) "Relationship has no status, optionality, scope, conditions, environment, version constraint or justification" and "R8 makes Relationship an entity because it carries attributes, but it carries only source, target and type": beside `status` and `justification` (R12 (4)) a relationship has the optional `optional` (bool), `scope`, `environment` and `version_constraint` (text) and `conditions`, a list of feature conditions, empty when the edge always holds (§ 7); a condition is text in the ESS model, and the expression model of § 7 is the Rust checker's. (3) "System has no owned and excluded responsibilities", "System has no name and the model has no alias, though the loader reads aliases", "no secondary roles or additional domains" and "System has no criticality or brand": a system has the optional `name`, `owns` and `excludes` (lists of text, § 6.4), `roles` (system kinds beside the primary kind) and `domains` (domain IDs beside the primary domain, § 6.3), `criticality`, the closed set `exploratory`, `supporting`, `strategic`, `critical` (§ 6.3), and `brand` (text). An `Alias` is `{name, target}`, and the ecosystem holds its `aliases`, where the loader reads them. (4) "EndpointKind names component but no Component entity exists": `Component {component_id, system_id}` sits in `2-model/system`, owned by its system as a binding is, so a `contains` edge and a `component` endpoint name a declared entity. (5) "IntroduceSystem has no outcome for an existing or retired ID": IntroduceSystem refuses an ID a system holds with `SystemIdTaken` (an ESS `existing_instance` outcome); a retired system keeps its row in the terminal state, so the refusal covers a retired ID too (§ 6.2, TS001). (6) "Observation has no ambiguous-attribution marker" and "Observation has no observed_at, confidence or artifact digest": an observation has `observed_at` (timestamp), `confidence` (text, as § 10.3 writes it), `attribution`, the closed set `exact`, `ambiguous` (§ 6.6), and an optional `artifact_digest`. Evaluating observations, freshness for TS017 included, stays with M3. (7) "Contract has no visibility, version scheme or compatibility policy": a contract has `visibility`, the closed set `public`, `internal`, and the optional `version_scheme` and `compatibility_policy`, text (§ 6.5). (8) "Policy has no enforcement mode (report or enforce) and no explanation template": a policy has `mode`, the closed set `report`, `enforce`, and an `explanation` (§ 9.1), required since R15 (7). Evaluating policies stays with M4. (9) "Exception scope is any entity" and "Exception has no creation revision": an exception's `scope` is `ExceptionScope`, a tagged union of a system ID and a relationship ID, never a binding, a policy or an ecosystem (§ 9.4; item (17) keeps the union), and it has a `created_revision`. Evaluating exceptions stays with M4. (10) "the ID character set of R11 is declared on no ID type": ESS has no pattern, but states this set without one: the newtype `Id` holds the characters of R11 as its `alphabet:`, and its invariants refuse the empty text and an ID that starts with `.`, `_`, `:`, `/` or `-`; every ID type of TopoSpec is a newtype of `Id`. `ActorRef` (OrgSpec's), `BoundedContext` and `FeatureCondition` are not TopoSpec IDs and stay plain text. The ecosystem qualifier is not declared on `SystemId`: ESS's `prefix:` states only a fixed beginning, so the ESS `SystemId` cannot state the prefix of each ecosystem; the loader enforces it (item (18)). (11) "the specification carries no scenario": `task spec` runs `ess verify conform synthesize` (declared coverage, with the authored scenarios of `spec/scenarios/`) and `ess verify conform run` against the ESS reference implementation (`--target interpreted --strict`), writing under `target/ess/`. The suite holds each transition of § 11.1, each wrong-state refusal and the refused reintroduction of an existing ID; the authored scenario refuses the reintroduction of a retired one. ESS observes a refused system through a view of its identity and state, so `2-model/system` declares `SystemById`. The authored scenarios are listed in `spec/ess-inputs.yaml` (item (20)) and `task spec` selects them by their directory. A Rust test runs the same suite. (12) "R6 puts change operations in spec/, but Extract, Split, Consolidate, Delegate and Relocate have no command" and "no command applies a Change at a base revision or rejects a stale base revision": each change operation of § 11.2 enters `spec/` with the story that implements it; Relocate, with its stale-base rule, enters with story `relocation-change`. The inputs of Graduate and Deprecate, a named layer scheme and the general base-revision check of applying a Change stay with M7. (13) "nine placeholder single-state lifecycles exist only because ESS refuses an entity without a lifecycle": the placeholder lifecycles stay, ten with Component's, until ESS makes `lifecycle:` optional (ESS story `an-entity-may-be-a-stored-record-without-a-lifecycle`, a source format after ESS 0.99.25); the summary of each placeholder state names that story. Items (14) to (20) are the fixes of the adversary's findings on the story, each a decision of its coordinator. (14) "the loader reads an ecosystem's name and purpose, and the ESS Ecosystem holds neither": the `Ecosystem` has the optional `name` and `purpose`. Every field the loader reads is a field or a relation of its ESS entity, except where the model holds it another way, which [`../format.md`](../format.md) lists (a system's `lifecycle`, its `capabilities` and `contracts`, a policy's `select` and `assert`); a test reads both sides for every noun the loader reads. (15) "SystemById publishes only system_id and state, so the mutation audit names each sets entry of IntroduceSystem unobserved_field": IntroduceSystem takes and sets every field of a system, and `SystemById` publishes the identity, the state and every field, so the mutation audit of the pinned `ess` leaves no surviving mutant and no `unobserved_field` site; a test runs the audit. (16) A system's attributes are reachable: `ReviseSystem` sets the mutable ones, `name`, `owns`, `excludes`, `roles`, `domains`, `criticality` and `brand`, in every state but `Retired`, emits `SystemRevised`, and refuses a retired system with `SystemStateConflict`, unchanged. It never changes the ID (§ 6.2). Kind, purpose, owner, domain and layer change through the operations of § 11.2, each with its story (item (12)). The authored scenario `a-system-is-revised-in-every-state-but-retired` revises one system in each of the five other states. (17) The exception scope stays the tagged union of item (9). ESS states "exactly one of two `Optional` fields is set" as an entity invariant (`any:` of `defined`/`missing` pairs), and `references` relations from those fields validate, but `Exception` sits in block `policy` (layer 1), and a relation from it to `System` (layer 2) or `Relationship` (layer 4) is a reference to a higher layer, which R13 (5) refuses; ESS relations are `owns` or `references`, declared on the side that carries the field, so the higher block cannot declare a non-owning one. Two `Optional` fields without relations would say what the union says, less directly; the resolver checks the scope when exceptions are read (M4). (18) Membership by qualifier (item (1)) is enforced by the loader: every declared system's ID starts with `<ecosystem id>:` and one more character, and `TS-QUALIFIER` (exit 2, `fixtures/validate/fail-TS-QUALIFIER.yaml`) refuses one that does not. A reference to a system of another ecosystem is a reference, not a declaration, and is not checked for it. (19) Compatibility: the narrowings of this row, every ID type re-wrapped onto `Id` with its alphabet and invariants (item (10)), the exception scope narrowed from any entity to `ExceptionScope` (item (9)), and the added required fields and inputs (`Contract.visibility`, `Policy.mode`, `Policy.explanation`, `Observation.observed_at`, `confidence` and `attribution`, `Exception.created_revision`, and the list inputs of IntroduceSystem), are breaking for a consumer of the model. The version stays `v1` because nothing consumes the model yet, as in R13 (2). An ESS limit: `ess verify diff` classes the re-wrap of an ID newtype onto the alphabet-bearing `Id` as unknown, not breaking (reported to ESS). (20) The authored scenarios under `spec/scenarios/` are listed in the `scenarios` of `spec/ess-inputs.yaml`, so `ess specify validate` reads them (`10 file(s), 2 scenario(s), valid`); a test holds the list and the directory equal. Item (21) is a decision of the coordinator of the fixes of story `kpi-catalogue` (R17 (10)). (21) A system's placeholders (§ 8: "Ownership and lifecycle values above are placeholders, not actual assignments") are a field of the model: `System` has `placeholders`, a list of `topospec.shared.SystemField`, the closed set of each field of a system but its ID and `placeholders`, and `lifecycle`, its state; empty when every value is established. IntroduceSystem takes and sets it (item (15)); ReviseSystem sets it in every state but `Retired`, since marking a value as settled changes no value (item (16)); `SystemById` publishes it; BindSystem and RelocateSystem change bindings only and keep it (R18). The authored scenario `a-placeholder-is-marked-and-settled` marks and settles one, each other authored scenario gives it a value it observes, and the mutation audit leaves no surviving mutant and no `unobserved_field` site. The loader does not read it yet ([`../format.md`](../format.md) lists it). | owner (the story's defaults); maintainers (the ESS forms of (10) and (11)); coordinator (14) to (21) |
| R15 | 2026-11-30 | Boundary policies (story `boundary-policies`, [`../policy.md`](../policy.md)): (1) A policy document holds `id`, `select` (`edge_types`, and `source_layer` or `source_layers`), `assert` (exactly one built-in predicate), `severity`, `mode` (the closed set `report`, `enforce`) and `explanation`, text that is not printed. An ecosystem file holds policies in `policies` and names policy files in `policy_files`, read under every rule and bound of `system_files` (R12); a policy file holds `schema` and `policies`. Policy IDs join the one namespace (TS001, TS-ID-CHARS). The ESS `Policy` in `spec/` holds each of these fields (item (7)). (2) Three built-in predicates: `graph: acyclic` (TS003 over the whole selected projection; it takes no source layers), `target_layers` (TS004: one list for every selected source layer, as in § 9.1, or a mapping from a layer to its row, the matrix of § 9.3) and `reachable_layers` (TS005: every system reachable by one or more selected edges from a selected system has one of the listed layers). A system without a layer is never judged, as a source or a target, but a path passes through it; that is what TS005 adds to TS004. (3) A policy judges the projection of its edge types with each capability and contract endpoint standing for its provider, as the build view does (R7 (2)). (4) A finding is one line, `<code> $.policies[<policy ID>]: <message>`, sorted. `topospec validate` prints every finding on stderr; it exits 1 on a built-in TS003 cycle or an enforced finding (an `error` finding of a `mode: enforce` policy, or of any policy with `--strict`) and else exits 0, so a `mode: report` finding is printed and does not fail the run (§ 12.2). (5) A topology without policies has no `policies` key in its canonical form, so its digest is the one it had before policies were read. (6) The b10x fixture holds three policies in `mode: report`, `b10x:acyclic-build`, `b10x:layer-matrix` and `b10x:foundation-independence`, each over `build_depends_on` and `generated_from`, since a system that compiles generated code builds on it; the pull request that merges them, listing the three, is their review record (§ 18.1). (7) The ESS `Policy` matches what the loader reads (a decision of the coordinator of the fixes of story `spec-review-fixes`, R14 (14)): `mode` (`PolicyMode`) and `explanation`, now required as the loader requires it, and `select` and `assert`, held as the fields `scope` and `predicate` that § 6.1 names; no other field the loader reads is missing, and a test reads both sides. (8) TS005 names edges, not reached systems (a decision of the coordinator of the fixes of story `load-speed`, from its adversary: 600 systems in an upward chain gave 86,400 TS005 findings, 407 MB, 17.6 s, each finding carrying its whole witness path). The findings and the output of every policy grow at most linearly in the number of relationships times a constant: TS003 one finding per cycle, TS004 one per refused edge, and TS005 one per edge of the projection by which the reach of a selected system leaves the listed layers: from a selected system, or from a system of a listed layer or of none that a selected system reaches, to a system of a layer outside the list. Its line names that edge, the number of selected systems that are its source or reach it, and one shortest witness path from the nearest of them (`GraphPredicates::nearest`, one breadth-first search from all selected systems, in byte order) through the edge; a witness path of more than eight nodes names its first four and last four and the number left out. An edge from a system of a refused layer is no finding, since every system behind it is reached through one that is. The findings, their order and their fingerprints do not depend on the order of the declarations; `topospec check` reads the nodes the line names and the relationships of their hops as the evidence. The negative fixture of R25 gives one TS005 finding where it gave three, one per foundation. | maintainers |
| R16 | 2026-11-30 | The document MetaSpec draws is the projection `topospec-graph/1` of the authored topology, which stays the source of truth (story `graph-projection`, [`../projection.md`](../projection.md); answers 1, 4 and 5 of [`metaspec-pack-answers.md`](metaspec-pack-answers.md)). (1) `topospec graph --spec <file> --format parts-links` writes it for the whole topology and refuses `--view`. Its keys: `format`; `ecosystem`, the ecosystem's name or else its ID, as MetaSpec's name key; `summary`, the ecosystem's purpose, absent without one; `source`, the digest of the merged topology that `topospec validate --digest` prints (R12 (3)); `parts`; `links`. The document holds no path: the digest identifies the topology, so a relative, a `./`-prefixed and an absolute `--spec` and any working directory give the same bytes, and the committed projection of the b10x fixture holds no local path. A policy (R15) is neither a part nor a link; the digest, of the whole topology, covers it. (2) Every system, capability and contract is a part keyed by its ID, with `block` (`system`, `capability`, `contract`), `in` (the provider) for a capability or contract, and its fields in the model's order; a binding is a field of its system, not a part, and an alias is no part. (3) One link per relationship, sorted by relationship ID, with `from`, `to`, `carries` (the edge type), `status` when the relationship has one and `relationship`, its own ID (R9); the justification stays in the authored file. An end that names a part of its own endpoint kind is that part's ID (a system end after its aliases, a capability, a contract); every other end (an authority, infrastructure or artifact end, or a capability or contract that is not drawn as a part) is `<kind> <id>`, as `docs/graph.md` labels a node, for example `artifact demo:alpha`. No ID holds a space, so such an end never collides with a part ID, also when a part has its ID, and MetaSpec draws it as an outside end (answer 4). (4) The link ID every consumer uses is MetaSpec's derived form: `<from>-><to>:<carries>` for the first link with that text and `#<n>` appended for the n-th (n from 2, by order in `links`), as MetaSpec's reader numbers a repeat; `topospec_core::project::derived_link_ids` computes it. Sorting `links` by relationship ID keeps it stable for an unchanged topology and independent of the authored order. | maintainers |
| R17 | 2026-11-30 | The KPI catalogue of the pack (story `kpi-catalogue`, [`../kpis.md`](../kpis.md)): (1) `kpis/catalogue.yaml`, format `topospec-kpis/1`, holds its rows in a list `kpis`, each with `id`, `block`, `kind`, `unit`, `summary`, `how`, `direction`, `modes`, `gate`, `reads`, `status` and `source`, in that order (and `under` after `gate` where item (12) asks for it). MetaSpec reads it through the `kpis` section of `ci/pack-manifest.yaml`, `path: kpis/catalogue.yaml` and `fields: {measure: kind, modes: modes}`; MetaSpec 0.2.0's `pack check` loads it with 19 KPIs, 0 planned blocks, 0 errors and 0 warnings. (2) `kind` is the closed set `correctness`, `coverage`, `quality`, `performance`; `unit` is `count`, `share` (0 to 1) or `seconds`; `direction` is `lower_is_better` or `higher_is_better` (item (8); first `lower` or `higher`). (3) `modes` maps each enforcement mode of § 9.1, `report` and `enforce`, to the KPI's direction word; a KPI has the same direction in both, and only `enforce` lets a gated KPI fail a run. This item first called `modes` the direction-per-mode shape MetaSpec reads; that was wrong: MetaSpec 0.2.0 takes a KPI's direction from the row's `direction` word, read through the manifest's `kpis.directions` and, without it, as `higher_is_better` or `lower_is_better` (item (8)). (4) A gated KPI is a count, direction `lower_is_better`, whose only passing value is 0, written `gate: 0` (item (7)); every KPI is reported with the coverage it was computed under, and a zero under incomplete coverage makes the verdict UNKNOWN, not PASS (§ 10.5, § 18.2). (5) A `reads` entry is a § 9.2 code, `source <name>` with `<name>` one of `baseline`, `projections`, `verdicts`, `benchmark`, or a qualified ESS name of `spec/` that the pinned `ess` resolves: an entity `topospec.<block>.<Entity>`, one of its fields, or its lifecycle state type `topospec.<block>.<Entity>.State`. The story listed `topospec.system.System.lifecycle` for `placeholder_value_share`; the lifecycle is no field of the ESS `System` (ESS refuses that name), so the row reads `topospec.system.System.State`. (6) `source` is the text of the design sections the KPI comes from (`§ 9.2`); `status` is `planned` on every row until a story computes the KPI (story `conformance-report` moves it to `computed`). A Rust test (`crates/topospec-core/tests/kpis.rs`) holds the 19 rows of the story and resolves each `reads` entry; the gate does not run MetaSpec. Items (7) to (12) are the fixes of the adversary's findings on the story, each a decision of its coordinator. (7) A gated KPI writes its threshold as a number, `gate: 0`, and every other KPI `gate: false`: MetaSpec 0.2.0 reads a numeric `gate` as the threshold and `gate: true` as a gate without one, which left the 8 gated rows incomplete (`metaspec quality kpis`: `completeness.fields` 0.58); with `gate: 0` it reports 1.0. (8) `direction` and each value of `modes` are `lower_is_better` or `higher_is_better`, the words MetaSpec 0.2.0 reads with no manifest mapping; it read `lower` and `higher` as no direction, so no score ordered a KPI. The manifest keeps no `kpis.directions`. (9) `reads` names every § 9.2 code a KPI counts: TS006 (`undeclared_internal_dependency_count`), TS015 (`expired_exception_count`), TS010 (`contract_compatibility_share`) and TS014 (`projection_drift_count`) join the codes already read. A Rust test holds every code a row's `summary` or `how`, or its section of [`../kpis.md`](../kpis.md), names to its `reads`; `unresolved_responsibility_count` reads a provider and `owns` directly and counts no code's findings. The findings of TS010 are the compatibility check results (§ 9.2, "Contract-specific check result"); nothing in this design's model or in `spec/` holds such a result yet (a contract's `compatibility_policy` says what a compatible change is), so `contract_compatibility_share` reads `source verdicts`, the conformance run whose findings will hold it (§ 10.4), beside TS010, `Contract` and `Relationship`. (10) Placeholder values are part of the model (specs first): `System.placeholders`, a list of the closed set `topospec.shared.SystemField` (each field of a system but its ID and `placeholders`, and `lifecycle`, its state), names the fields whose value is a placeholder (§ 8), empty when every value is established; R14 (21) holds the model side. `placeholder_value_share` counts a system whose `placeholders` names `owner` or `lifecycle`, and reads `System.placeholders` and the two values it counts, `System.owner` and `System.State`. (11) The story's test pins `unit` and `direction` per row, for each of the 19 rows, not only that they are not empty. (12) § 18.2's coverage rule is a field: a gated KPI that reads observations (an entry under `topospec.observation.`, or TS006, TS014 or TS017, whose evidence is observed) names in `under` the coverage KPIs it is computed under, and no other row has `under`. Today that is `undeclared_internal_dependency_count`, under `inventory_coverage_share`, `dependency_attribution_share` and `stale_observation_share`, the three coverages of the run's observations. MetaSpec 0.2.0 loads `under` with no warning and `completeness.fields` stays 1.0; it does not read it. A Rust test holds the rule from the catalogue. | maintainers; coordinator (7) to (12) |
| R18 | 2026-11-30 | Relocate, the first change operation (story `relocation-change`, [`../change.md`](../change.md); § 11.2, § 17, § 18.1; R14 (12)). (1) A change file is `schema: topospec/0.1` and one `change` with `id`, `base_revision`, `actor` (required, the § 6.1 minimum, text) and `operations`, one or more, applied in order. The one operation read is `relocate` with `system` (an ID or an alias, § 6.2), `from` and `to`, two different locators; any other `op` is `TS-SCHEMA` until its story lands. Every binding of the system whose locator is exactly `from` moves to `to`; nothing else changes. (2) The base revision is the digest `topospec validate --digest` prints (R12 (3)). Another one is `TS-STALE-BASE`, exit 2, its only finding: the change is not applied, and no rebase is attempted (§ 11.2 allows either). A system the topology does not declare, and a `from` no binding of the system holds at the current base, are `TS002`, exit 2. `TS-STALE-BASE` is a code of `topospec change` only; it is not one of the codes of `topospec validate` and has no `fixtures/validate/` file. (3) `topospec change validate --spec <file> --file <change>` applies the change in memory, resolves the post-state again and checks it as `topospec validate` does (TS003 and the policies, exit 1 on a cycle or an enforced finding), and prints `post-state <digest>` and the diff on stdout: bindings by ID (added, removed, kind or locator), systems by ID and every field but their bindings, and `(source, type, target)` edges. Nothing is written. (4) The edge diff is the graph diff of R7: `GraphPredicates::diff` gives the edges one projection holds and another does not, and the diff calls it once per edge type. (5) In the ESS model, `topospec.change.RelocateSystem` addresses the binding it moves by `binding_id`, beside `system_id`, `from`, `to` and `base_revision`, since an ESS command updates the one row its identity input names; it refuses a binding of another system (`BindingOfAnotherSystem`) and a binding that does not hold `from` (`StaleBase`, the part of the stale-base rule one binding decides, as ESS holds no topology digest), and otherwise sets the binding's `locator` and nothing else, emitting `SystemRelocated` with the base revision. An unknown system needs no ESS refusal: a binding of the named system exists only for a declared one. (6) The binding a relocation moves must exist in the ESS model, so `2-model/system` gains `BindSystem` (create a binding of a declared system; refuses an unknown system, `SystemNotFound`, and a binding ID taken, `BindingIdTaken`), its event `SystemBound`, and the view `BindingById`, which publishes the binding's identity and every field, so the mutation audit leaves no `unobserved_field` site. The authored scenario `a-relocation-moves-one-binding-and-keeps-the-system` relocates a binding, refuses a relocation that names another system with a stale locator as another system's (the precedence the mutation audit asks to pin) and a stale one as stale, and observes the system unchanged. Items (7) to (11) are the fixes of the adversary's findings on the story, each a decision of its coordinator. (7) Order: `topospec change validate` prints the post-state's lines in the order `topospec validate` prints them, through the one function both commands call (`policy::check`): the TS003 lines, then the policy findings in `evaluate` order, then the change's own `TS-CONSUMER-REFERENCE` lines (item (11)). Every exit-2 finding, of the spec, of the change file or of the change, is printed in the typed order of the core (code, path, message), as `topospec validate` prints its loader findings; no output of either command is sorted as text. (8) The ESS model and the CLI agree: each refusal of `RelocateSystem` names the code the CLI prints for the same case. A binding not at `from` at a current base is `TS002` in the CLI, so the ESS refusal is `BindingNotAtFrom` (outcome `not-at-from`), whose summary names `TS002`; this replaces the name `StaleBase` of item (5), since a stale base is the digest's, which ESS does not hold. `RelocateSystem` refuses a `to` equal to `from` (`SameLocator`, outcome `same-locator`, `TS-SCHEMA` in the CLI) before any other refusal, as the CLI refuses it when it reads the change file. The authored scenario `a-relocation-is-refused-as-the-cli-refuses-it` pins both and that precedence, it is listed in `spec/ess-inputs.yaml`, and the mutation audit leaves no surviving mutant and no `unobserved_field` site. (9) The tests of the diff hold a diff that is not empty, checked entry by entry (each system and edge on its side, added or removed), so a graph diff that returns nothing, swaps its sides or drops an entry is caught. The property `change::relocation_preserves_identity` checks the edges through the projection and `GraphPredicates::diff`, not the raw relationships, over generated topologies with several bindings on one locator, package and repository bindings, aliases, policies, capability, contract and artifact endpoints, and relocations by ID or alias; the rule of item (1) that every binding of the system at `from` moves has its own test. (10) The digest identifies the input, not its verdict: `topospec validate --digest` prints the digest whenever the input loads and resolves (no exit-2 finding), also when TS003 or an enforced policy finding makes it exit 1, so a change to a topology with a cycle can name its base. This reverses the choice of story `build-graph` ([`../graph.md`](../graph.md)) to print no digest with `--digest` on a cycle. Likewise `topospec change validate` prints `post-state <digest>` and the diff whenever the change applies and the post-state resolves, on exit 0 and on exit 1. (11) Consumer references (§ 11.2 Relocate: "verify redirects and consumer references"): a relationship whose `source` or `target` is the artifact at a relocated `from` (`{kind: artifact, id: <from>}`) still names the old locator; `topospec change validate` reports each such end as `TS-CONSUMER-REFERENCE $.relationships[<id>].<source or target>`, naming the relationship ID and the old locator, and exits 1, an enforced violation (§ 12.2). `fixtures/change/fail-TS-CONSUMER-REFERENCE/` shows it with its own topology; a fixture of `fixtures/change/` that is a directory holds its `ecosystem.yaml` and `change.yaml`. Following a redirect is an observation (M3) and is not checked. | maintainers; coordinator (7) to (11) |
| R19 | 2026-11-30 | The document class of the pack (story `pack-manifest`, [`../metaspec-pack.md`](../metaspec-pack.md); answers 2, 4 and 7 of [`metaspec-pack-answers.md`](metaspec-pack-answers.md)). (1) `ci/pack-manifest.yaml` holds one document class, `ecosystem`: `paths: [fixtures/b10x/generated/*.yaml]`, `shape: parts-links/1`, `name: ecosystem`, `contain: {in: in}` and `ignore: [source]`, the digest MetaSpec does not read (R16 (1)). MetaSpec 0.2.0 refuses a `formats` key, so the glob alone selects the documents, and a Rust test holds that every file it matches is a `topospec-graph/1` projection whose top-level keys MetaSpec reads or the class ignores. (2) The class has one view per edge family, and each of the 14 edge types of § 7 is carried by exactly one of them, so no link falls to an implicit `all` view: `build` (`build_depends_on`, `test_depends_on`, `contains`; layout `rows`), `contracts` (`uses_contract`, `requires_capability`, `provides_capability`, `realizes`, `governed_by`; layout `nested`), `runtime` (`runtime_calls`, `publishes_event`, `subscribes_event`, `deploys_on`; layout `rows`) and `lineage` (`supersedes`, `generated_from`; layout `rows`). `contains` joins the build family as structure, `realizes` and `governed_by` the contracts family as obligations a system meets; `generated_from` is provenance (§ 7), so it is lineage, although the b10x policies judge it with the build edges (R15 (6)). (3) The build view collapses the systems by `layer` (`collapse.groups: [{block: system, by: layer}]`), because a `rows` view keys a row on the layer of a part's block and every system has the block `system` (answer 2). MetaSpec 0.2.0 keeps a group of one part a plain part, so the build view draws one box per `layer` that holds two or more systems; a layer with one system shows that system without a layer box (in the b10x projection: boxes for `semantics` and `execution`, `b10x:substrate` and `b10x:cortex` bare). A Rust test applies MetaSpec's group rule to the manifest and the projection and holds the result to this rule, so a build view that loses its collapse fails. (4) The recorded `metaspec pack check --json` is `docs/pack-check.json`, not `docs/metaspec-pack-check.json` as the story and the epic name it: the pack directory holds no file named `metaspec*.json` (R13 (4)). It holds no path; MetaSpec 0.2.0 reports 9 blocks in 7 layers, 19 KPIs, 1 document in 1 class, level L2, 0 errors and 0 warnings. The gate does not run MetaSpec; a Rust test reads the record. (5) The edge types a view carries are the ones the projection emits: a Rust test reads them from the model (`EdgeType::ALL`, the type of a link's `carries`) and from `spec/` (`topospec.shared.EdgeType`), and fails if the two sets differ, if a type of either is in no view or in two, or if a link of the committed projection carries a type no view carries. (6) A Rust test compares the record `docs/pack-check.json` with what the pack holds: its block count and layer list (each layer's number, name and blocks) with `spec/`, its KPI count with `kpis/catalogue.yaml`, its class and document counts with the manifest's classes and the files their globs match, and the counts `docs/metaspec-pack.md` quotes with the same; a stale record fails the gate and is recorded again. | maintainers |
| R20 | 2026-11-30 | The spec diff in the gate (story `spec-diff-gate`; ESS hardening technique 7). (1) `task check` runs `task spec-diff` after `task spec`: `ci/spec-diff-baseline.sh` writes the `spec/` of the baseline revision into `target/spec-baseline/` (`git archive`) and runs `ci/spec-diff.sh`, which runs `ess verify diff --fail-on breaking-or-unknown` over all three dimensions (callers, readers, history) in `spec/`, so that the head's `requires:` pin decides the `ess` release; without `--strict-requires`, since a baseline may pin an older release. Exit 4 is an unacknowledged breaking or unknown change, exit 1 a refused input or acknowledgement. (2) The baseline is the newest release tag reachable from HEAD (item 8). Before the first release it is the merge base of HEAD with the target branch: `origin/$GITHUB_BASE_REF` on a pull request in CI, else `$SPEC_DIFF_TARGET` (an integration branch, say), else `origin/main`. On a pull request the merge base is the tip of the target, so the comparison is the pull request's own change; on a push to `main` it is HEAD, so the push compares nothing the pull request did not. A baseline without `spec/` passes with a message: on 2026-11-30 `main` holds no `spec/`, so until slice 1 lands there the gate compares nothing and `spec/acknowledgements.yaml` does not exist, there being no change to acknowledge. The CI job keeps its checkout of the merge commit and its parents (`fetch-depth: 2`, the path check) and then fetches the whole history, the branches and the tags in a step of its own; a pull request that changes only planning or prose paths skips that step and `task check`, and with it this step, and runs the files and plan checks. (3) `spec/acknowledgements.yaml` is the `ess-diff-acknowledgements/1` JSON document (`format`, `before`, `after`, `acknowledged`) with YAML comment lines, which is YAML: `ess` reads only that JSON and refuses an unknown field, so the reason a change was accepted is a `#` line directly above its id. `ci/spec-diff.sh` refuses an acknowledged id without one (exit 1), removes the comment lines and gives the rest to `ess`, which refuses digests of another pair of revisions. (4) The file is read only when the comparison fails at 4. A file left from an earlier change, whose digests are stale, then neither waives a change nor fails one that needs no acknowledgement; once a change needs one, its stale digests refuse, and the change rewrites the file for the new pair. After the first release the file collects every acknowledged change since the newest tag, and every later change to `spec/` rewrites its digests. (5) A known limit of `ess` 0.99.22, to be fixed in a later release: re-wrapping an ID newtype onto the base `Id` that carries the alphabet is classed `unknown`, not breaking; the gate fails on it, and it is acknowledged as the narrowing it is. (6) The fixture pair of `crates/topospec-core/tests/spec_diff.rs` (`tests/fixtures/spec-diff/`, `unchanged` and `variant-removed`, one enum variant apart) pins the release `spec/` pins; one test runs every case of the pair through `ci/spec-diff.sh` (removed variant exits 4 naming it, acknowledged exits 0, stale digests and a missing reason exit 1, a missing file 4, an unneeded stale file 0), in well under a second. (7) The acknowledgements file has one layout, and `ci/spec-diff.sh` refuses every other with a message naming the line (exit 1) before `ess` reads it: an id written on the line of the `acknowledged` key or of the closing `]` escaped the reason check of (3), and `ess` accepted it. Inside the `acknowledged` list each line is blank, a `#` comment, one quoted id with at most a comma, or the closing `]` on its own line; each id line is directly below a `#` line that holds a reason (a line of only `#` and blanks holds none); the key line ends with `[`. Outside the list the document is `{`, one `"key": "value"` line for each of `format`, `before` and `after`, each once and with no escape in a key or a string, and `}`, so that no other spelling of the same JSON (an escaped key, a one-line document, a second list) carries an id past the check. (8) A release tag is a tag `<major>.<minor>.<patch>` of digits only, without `v`, as the other repositories of the organisation tag; a tag of any other form is never a baseline. Of the release tags reachable from HEAD the newest is the highest version (`git tag --merged HEAD --sort=-version:refname`). (9) The order of (2) holds as written: the newest release tag, else the merge base with `origin/$GITHUB_BASE_REF` on a pull request, else with `$SPEC_DIFF_TARGET`, else with `origin/main`; no merge base fails, exit 1, naming the target. (10) The baseline is chosen in `ci/spec-diff-baseline.sh`, not in `Taskfile.yml`, so that a Rust test drives it: the tests of `spec_diff.rs` build git repositories under the test's temporary directory, read no git configuration of the host and make no network request, and hold that a release tag wins over the merge base, that a tag of another form is ignored, that a baseline without `spec/` passes saying there is nothing to compare, that no merge base fails, and the order of the targets. (11) The suite keeps the cases of `spec_diff_adversary.rs`: an id followed by the list's comma needs a reason of its own, and a reason line of only `#` holds none. | maintainers |
| R21 | 2026-11-30 | The Cargo adapter and its evidence (story `cargo-evidence`, [`../cargo-evidence.md`](../cargo-evidence.md); § 6.6, § 10.2, § 10.3, § 16). (1) Each repository is read at the commit its GitHub observation pinned (`--observations`, the output of `topospec discover --adapter github`), under the name the API gave it; each package binding at the commit its own locator pins. At the observed commits of 2026-11-30 three repositories (CloudSpec, Weft, Slot) are ahead of the commits `fixtures/b10x/README.md` pins; both `build_depends_on` relationships of the fixture are still borne out there (CloudSpec's five ESS crates, Weft's `b10x-substrate-sdk`). (2) The output is its own document, `topospec-cargo-evidence/0.1`: `observations`, records of `topospec-observations/0.1` with every field the ESS `Observation` requires (`confidence: exact-manifest`, § 10.3; `attribution: exact`), and `coverage`. Coverage is a section of the run's report (§ 10.4 step 4), not a field of an observation, so `spec/` does not change. (3) The assertion types `build_depends_on` (`[dependencies]`, `[build-dependencies]`) and `test_depends_on` (`[dev-dependencies]`), each in a manifest or a `[target.<cfg>]` table, hold `target` (a system ID, as § 10.3 writes it), `path` and `locator` (the manifest and the key path in it, § 10.3's evidence), `package`, `dependency`, `source` (`git` with `rev`, `tag` or `branch`, `path`, or a `registry`) and `conditions`; the assertion is JSON in the ESS model (R10 (7)) and the Rust checker types it. (4) A git dependency maps to the system of a package binding of its repository and package, else to every system bound to its repository; a path dependency the same way within its own repository. One system on each side, not the same: an observation. The same: `internal`, counted, not observed, since a relationship from a system to itself would be a TS003 cycle. None: `unresolved`. Several on either side, including a manifest in a repository bound to several systems: `ambiguous` (§ 6.6), listed and not observed, so every observation is `exact`. (5) A path dependency on a directory with no `Cargo.toml` at the commit is `unresolved`: Cargo cannot attribute code generated at build time (Weft's 14 dependencies on `target/generated`, the evidence of its `generated_from` edge to ESS). (6) Every registry dependency and every dependency behind a feature or target condition is listed `unexamined`, with its conditions; the adapter evaluates no feature and no `cfg`. (7) The manifests read are the root's and every workspace member's (`members` matched part by part with `*` and `?`, less `exclude`); every other manifest of the tree is listed `unread` with the reason, and a repository with no root `Cargo.toml` is `not-observed`. (8) The tree comes from the REST API (`/git/trees/<commit>?recursive=1`, one request per repository) and each manifest from `raw.githubusercontent.com`, so the anonymous API limit is spent once per repository; a truncated tree fails the run. (9) A recording names a body `.json` or `.txt` by what it keeps of it, since a manifest may start with `[`. Items (10) to (15) are the fixes of the adversary's findings on the story, each a decision of its coordinator. (10) Workspace membership as Cargo computes it, replacing (7): the members are the root's package and the directories the `members` entries match; a directory under an `exclude` entry is not a member unless a member named in the list (not a pattern) holds it; every path dependency inside the workspace root is a member unless excluded; and the manifest of every path dependency, from any dependency table, a target table, a workspace entry or a path patch, an excluded directory included, is read with its dependencies, transitively. Each manifest's dependencies are recorded as it declares them; the kind and conditions of the dependency through which Cargo reached a non-member manifest are not carried over. The manifests of the tree nothing reaches stay `unread`. (11) `[patch.<source>]` tables of the workspace root are read, recorded (the key path of each entry in the coverage entry's `patches`, and in the patched dependency's `patch`) and applied: `crates-io` to crates.io dependencies, a URL to that git repository's, another name to that registry's, by package name whatever the version; a patched dependency carries the patch's source and maps as it does, so a patch to another system's repository is attributed like a git dependency (substrate's path patch of `axum` is read as `vendor/axum-0.8.9`). (12) Each observation carries `artifact_digest`, the optional field of the ESS `Observation` (R14 (6)): `git-blob:` and the Git blob hash of its manifest, as the tree at the commit lists it, which the recording keeps; the core `Observation` gains it as an optional field, written after `attribution` and absent when there is none, and a reader refuses an empty one or one with white space. `spec/` does not change. (13) `repository_subpath` bindings (§ 6.6) are honoured, with the locator `https://github.com/<owner>/<name>/tree/<ref>/<path>` read at the commit the GitHub observation of a repository binding to that repository pinned: a manifest under a binding's subpath is attributed to that binding's system exactly (the longest subpath when they nest), a path dependency into it maps to it, and only a manifest no subpath claims falls back to the repository bindings, ambiguous when several systems bind the repository; a git dependency on a repository with no package or repository binding maps to its subpath bindings' systems. Each subpath binding has its own coverage entry, listing the manifests under its subpath. (14) Registry dependencies are summarised, replacing their part of (6): `coverage.registry` holds one entry per manifest with its counts in `dependencies`, `dev_dependencies` and `build_dependencies`, not one entry per name; `unexamined` lists the conditional git and path dependencies, and a system's `unexamined` count stays their sum, so the coverage stays derivable. (15) `fixtures/b10x/observations/cargo.json` is regenerated by one new live run, unauthenticated, since the earlier recording held neither blob hashes, `[patch]` tables nor the manifests (10) reads: 54,013 bytes, down from 195,574, the same commits, the same six observations, and both relationships still observed. | maintainers; coordinator (10) to (15) |
| R22 | 2026-11-30 | The fixes of the adversary's findings on story `github-inventory` ([`../observations.md`](../observations.md)). (1) Specs first: an observation record carries every field the ESS `Observation` requires (`spec/5-evidence/observation.yaml`), `confidence` and `attribution` included, after `observed_at`; a reader refuses a record without them, an `attribution` outside `exact`, `ambiguous` and an empty `confidence`. The optional `artifact_digest` is not written where there is no artifact, as for a read of the GitHub API. No required field is unknown to the GitHub adapter, so none takes an unknown value. (2) A repository bound to more than one system is observed once per binding, each observation attributed `ambiguous` (§ 6.6); the repository is the one the API names, so an old name that redirects to it counts with it. A system with two bindings to one repository is `exact`. (3) A 404 on the first page of an owner's listing lists nothing, and each binding of that owner is looked up on its own, following the API's redirect for a renamed or moved repository or owner; the observation carries the new location in `repository` and `source`. A 404 on a later page fails the run. (4) A recording whose `responses.json` does not parse (a `recorded_at` that is not a UTC time, a missing or unknown key, a value of the wrong type) exits 2 and names the file and the JSON path, not the API. (5) `topospec discover --api` refuses a URL with a user or password with exit 2, and the message does not repeat the URL. (6) The output is written to a temporary file in its directory and renamed into place, so a failed write leaves the previous file as it was. (7) The connect timeout stays tested as its constant: a behavioural test needs a route off the loopback interface. (8) `fixtures/b10x/observations/github.json` is regenerated from the committed recording by replay, without a request. Items (9) to (11) are where § 6.6, § 8 and § 10.3 are silent. (9) The GitHub adapter's `confidence` is `exact-api`, after § 10.3's `exact-manifest`: the API's own record of the repository. § 10.3 gives no confidence for an ambiguous attribution, and an ambiguous observation keeps `exact-api`: its facts are exact, only their system is not, and `attribution` says that once. (10) The schema stays `topospec-observations/0.1`: the added fields break a reader of the earlier record, and nothing outside this repository reads it yet, as in R14 (19). (11) A run requests each URL once, however many bindings need it, so a recording holds no URL twice and replays. | coordinator (1) to (8); maintainers (9) to (11) |
| R23 | 2026-11-30 | Conformance (story `conformance-report`, [`../conformance.md`](../conformance.md); § 10.4, § 10.5, § 12.2). (1) `topospec check` runs what `topospec validate` runs through `policy::check` (R18 (7)) and, with `--observations`, the comparison; it answers `topospec-check/1` and exits by the verdict, 0 PASS, 1 FAIL, 3 UNKNOWN, a FAIL outranking UNKNOWN; `--strict` makes every `error` policy finding a violation and lets a `proposed` relationship authorize no dependency (§ 8). (2) Codes: § 9.2 has no code for a declared dependency that is not observed; TS006 (observed internal dependencies declared, by manifest evidence) holds both directions of the dependency comparison, `unexpected-edge` and `missing-required-edge`, and TS017 (required observation coverage, coverage and freshness) holds the three kinds of missing evidence, `unresolved-target`, `stale-evidence` and `missing-observation`. A finding's `rule` is its policy ID, or the code of a built-in check (TS003, TS006, TS017); its `code` is the § 9.2 code. (3) Freshness: the head of a repository is the revision of its newest `repository` observation; evidence of the repository at another revision is stale, proves nothing and is not compared. (4) Absence: a declared dependency that no observation shows is `missing-required-edge`, a violation, only when the system's Cargo evidence was read whole at its head (every coverage entry `observed`, nothing `unread`, `unresolved`, `ambiguous` or `unexamined`); otherwise it is `missing-observation`. A system with no observation is `missing-observation` (story Scope). An `ambiguous` observation counts for nothing. The verdict does not yet weigh the unexamined, unresolved and ambiguous dependencies of a coverage section beyond (4), so `undeclared_internal_dependency_count` and its coverage KPIs stay `planned`. (5) Without observations TS006 and TS017 are listed in `not_run` and the verdict is UNKNOWN unless there is a violation, since PASS needs sufficient evidence (§ 10.5). (6) A finding's `subject` is a part ID or a derived link ID of `topospec-graph/1` (R16 (4)): a cycle's is the smallest link ID in byte order among the links within its members, as story `pack-tool` reads it; the fingerprint is the SHA-256 of `[rule, type, subject, entities, expected, observed]`, with no time, evidence ID or message. To name the links of a finding, `policy::Finding` carries the projection nodes it names (`nodes`, not printed) and `Projection::relationship_edges_by_provider` gives each relationship's edge in a policy's projection. (7) `--projection` checks the projection's source: `--spec`, or else the `ecosystem.yaml` in the projection's directory or the one above it, since the projection holds no path (R16 (1)); a stale `source.digest` is exit 2. Exit 2 prints `{"error": …}` on stdout in the JSON form. (8) `check` computes `build_cycle_count`, `layer_violation_count`, `duplicate_identity_count` and `unresolved_reference_count` (0 whenever the topology loads, since TS001 and TS002 exit 2), and their catalogue `status` is `computed` (R17 (6)); `conform::COMPUTED_KPIS` is the list, held against the catalogue by a test. Items (9) to (12) are the fixes of the adversary's findings on the story, each a decision of its coordinator; TS017 holds five kinds of missing evidence, (2)'s three and `freshness-unknown` and `incomplete-coverage`. (9) Only a coverage entry of a system at its head, or a dependency observation of the system (exact, not stale, of known freshness), makes the system observed. A `repository` observation says nothing of dependencies: it fixes its repository's head and observes no system, so a run over repository observations alone gives TS017 `missing-observation` per system and UNKNOWN; before, it observed every system and the b10x fixture with `github.json` alone passed. (10) An observed system whose evidence is not whole (a coverage entry `complete: false`, i.e. a manifest unread or a dependency unresolved, ambiguous or unexamined, or no coverage entry at all) adds one TS017 `incomplete-coverage` finding, whose `observed` names the counts above 0 that make it so, summed over its coverage entries at the head; the verdict is then at best UNKNOWN, a FAIL still outranking it (§ 10.5, § 18.2). This replaces (4)'s sentence that the verdict does not yet weigh those dependencies; `undeclared_internal_dependency_count` and its coverage KPIs stay `planned`. The b10x fixture with both observation files is UNKNOWN (exit 3): every system's manifests left dependencies unexamined. (11) `build_cycle_count` counts every TS003 finding of the answer, the built-in check's and each `graph: acyclic` policy's (the catalogue's "Findings of TS003"), so one cycle both find counts twice; `layer_violation_count` counts every TS004 finding of the answer alike. (12) Evidence of a repository that no `repository` observation names (a dependency observation or a coverage entry of such a repository, or a coverage entry without a repository) has no head to judge its freshness by: one TS017 `freshness-unknown` finding per subject, repository and revision; like stale evidence (3) it proves nothing, is not compared and never fails a run, so the run is UNKNOWN. | maintainers; coordinator (9) to (12) |
| R24 | 2026-11-30 | The tool of the pack (story `pack-tool`, [`../metaspec-pack.md`](../metaspec-pack.md); answer 3 of [`metaspec-pack-answers.md`](metaspec-pack-answers.md)). (1) `ci/pack-manifest.yaml` names the tool `run: [target/debug/topospec]`, a path inside the pack, with the one verb `check`: `args: [check, --format, json, --projection]` (MetaSpec appends the document's path), `exit: [0, 1, 3]`, `error: /error`, `valid: {at: /valid}`, `counts: /counts`, `kpis: /kpis`, findings from `/violations` (`gate: {at: /gate}`) and `/warnings` (`gate: false`), each with `rule`, `message` and `subject` from the finding and `link_when_contains: "->"`, and `not_run: {at: /not_run}`. UNKNOWN has no outcome in MetaSpec 0.2.0, so an UNKNOWN answer is valid, its gaps warnings and its rules not run in `not_run` (answer 3). `ignore: [format, ecosystem, verdict, revision]` lists the members of `topospec-check/1` MetaSpec does not read, so no answer draws an `unread_member` finding; a Rust test holds every member of the answers of both classes and of the committed conformance fixtures read or ignored. (2) A second document class, `example`, reads `fixtures/pack/*.topospec-graph.yaml`, the projections of the topologies under `fixtures/pack/src/` (`fail-TS003`: `example:alpha` and `example:beta` build-depend on each other), with one view, `build`. This amends R19 (1), one class: `ecosystem` stays first and unchanged. `topospec check --projection` finds a source only in the projection's directory or the one above it (R23 (7)), and `fixtures/pack/src/` is neither, so the adapter's `classes` entry for `example` names the source with `--spec fixtures/pack/src/fail-TS003.yaml`; `crates/` is not changed for it. An entry is per class, so the class holds exactly one example, and a Rust test fails on a second until `check` finds each example's own source. (3) `docs/pack-check.json` is recorded again with the tool: 9 blocks in 7 layers, 19 KPIs, 2 documents in 2 classes, the tool found, level L3, 0 errors and 0 warnings (replacing R19 (4)'s counts). `docs/metaspec-pack-render.txt` is the output of `metaspec render` over the manifest after `metaspec trust`, recorded by hand: `check ran` for both documents, the example's TS003 finding drawn on `example:alpha->example:beta:build_depends_on`. Its name starts with `metaspec` and ends in `.txt`, which the pack-directory rule allows (R13 (4)). The gate does not run MetaSpec; Rust tests read both records and hold them to no local path. (4) MetaSpec 0.2.0 renders an UNKNOWN answer as a valid page and its default text for a rule not run names no verdict, so UNKNOWN would appear nowhere on the page. The `not_run` entry of the adapter sets `message`: the finding concerns the whole document and is not drawn, and the verdict of the check (PASS, FAIL or UNKNOWN, UNKNOWN meaning incomplete evidence) is the `verdict` member of the answer, shown this way until MetaSpec has an UNKNOWN outcome (answer 3). A Rust test holds the manifest to setting it. The steps of `docs/metaspec-pack.md` that record `docs/pack-check.json` build `target/debug/topospec` first, since `pack check` records the tool `not_found` without it, and the page says MetaSpec reports an exit-2 answer as refused (it reads `error` first); a second example document is refused with the stale-projection text when the real cause is a wrong source, which the page notes beside the one-example limit. | maintainers |
| R25 | 2026-11-30 | The boundary checks in CI (story `invalid-edge-in-ci`, [`../policy.md`](../policy.md) § In CI, [`../conformance.md`](../conformance.md) § In CI; § 18.1, § 18 M4). (1) Intent is validated strictly and blocks: the `check` job runs `task topology:validate`, `topospec validate --strict` over `fixtures/b10x/ecosystem.yaml`, as its own step before the gate, so an `error` finding of a b10x policy fails the job in that step, ahead of the tests of the gate that would fail on the same change for other reasons (a stale generated file, a fixture test). `task topology:check` follows as the next step. Locally and in CI both run in that order before the tests: `task check` runs `task topology:validate` and then `task topology:check` before any of its tasks builds, as the forge runs only `task files plan` before its two topology steps. (2) Conformance is report-only: `task topology:check` runs `topospec check` over the same file with every file of `fixtures/b10x/observations/` and `--format json`, without `--strict`, since every b10x relationship is `proposed` and `--strict` would let none of them authorize an observed dependency. Exit 0, 1 and 3 (PASS, FAIL, UNKNOWN) pass; any other exit fails the step: 2 (invalid input), 4 (output not written) or a failed build. The answer is written to `target/topology/check.json` and uploaded as the artifact `topospec-check` by `actions/upload-artifact` pinned by commit, also when the check step failed; not when the check step was skipped (a prose-only pull request, or the validate step failed first) or the run was cancelled; a missing answer fails the upload (`if-no-files-found: error`). A test evaluates the upload's `if:` with the forge's rules, the implicit `success()` included, over each of those runs. (3) The local gate runs what the forge runs: `task check` runs both tasks, and `crates/topospec-cli/tests/negative.rs` runs their command lines as `Taskfile.yml` writes them, with `topospec` replaced by a command of each exit code for the report-only rule. A workflow step that reaches the build only through a task names no build word itself; a step's tasks are expanded through `Taskfile.yml`, and every step whose expansion names one carries the prose-only skip. A step's tasks are the names after each `task` command of its `run:` (Task's flags skipped with their values, variables and the arguments after `--` not names); a task's expansion is everything Task runs for it: its `deps`, `cmds`, `cmd`, `defer`, `preconditions`, `status` and the `sh` of dynamic variables, called tasks expanded. (4) `fixtures/negative/upward-build-edge/` is the b10x fixture, byte for byte, with one relationship appended, `b10x:ess` (semantics) `build_depends_on` `b10x:slot` (execution); a test holds that it stays so. Besides its TS004 it gives TS005 for every foundation that reaches `b10x:slot` through it: any edge from a semantics system to an execution system is also a foundation reaching a higher layer. The demonstration pull request appends the same lines to `fixtures/b10x/ecosystem.yaml`. | maintainers |
| R26 | 2026-11-30 | Each projection's own source (story `example-sources`, [`../conformance.md`](../conformance.md), [`../metaspec-pack.md`](../metaspec-pack.md)): MetaSpec's KPI measures read each document's own check answer, and the class `example` gave them one document. (1) `topospec check --projection` without `--spec` takes as its source the first that exists of `<dir>/src/<name>.yaml` for a projection `<dir>/<name>.topospec-graph.yaml`, `<dir>/ecosystem.yaml` and `<dir>/../ecosystem.yaml`; a projection of another name has the last two only, as before. This extends R23 (7). The first that exists wins, so a source under `src/` is never passed over for an `ecosystem.yaml` beside or above it, even one whose digest would match; with none, the refusal names every candidate (exit 2). `--spec` still names the source when given. (2) The wrong source and a stale projection are told apart by the ecosystem: the projection holds no path (R16 (1)) but names its ecosystem (`ecosystem`, the ecosystem's name or else its ID). A source whose digest is not the projection's `source.digest` is the wrong source when the `ecosystem` its own projection would carry differs from the projection's, refused with exit 2 and `the wrong source: the projection is of the ecosystem "<projection's>", and <file>, <taken>, is of the ecosystem "<source's>"`, and else stale, with R23 (7)'s text followed by `; its source is <file>, <taken>`, the rest of it unchanged; both for a source found and for one named by `--spec` (`<file>` and `<taken>`: (6)). The projection carries nothing finer, so a changed source that also renamed its ecosystem reads as the wrong source, and another topology under the same ecosystem name as stale. The `topospec` CLI reads the projection's `ecosystem` itself (it gains `serde_yaml_ng` as a dependency); the core does not change. (3) The adapter of `ci/pack-manifest.yaml` has no `classes` entry: both classes run `args`, `[check, --format, json, --projection]`. The class `example` holds three examples, each in an ecosystem of its own: `fail-TS003` (`example`, the TS003 cycle), `fail-TS004` (`upward`, a primitives system building on an execution system) and `pass-layers` (`layered`, which has no violation and answers UNKNOWN for want of observations, exit 3, no finding drawn: (8)). Their layer matrices are `mode: enforce`, so TS004 is a violation without `--strict`, as MetaSpec runs the check. A Rust test holds that no two examples share a source digest or an ecosystem, so a mix-up is reported as the wrong source. (4) This supersedes R24 (1) and (2) where they bind the class `example` to one source: the `classes` entry with `--spec fixtures/pack/src/fail-TS003.yaml`, the one-example limit and the test that failed on a second example, which now holds each example to its own source; and the last sentence of R24 (4), since a second example is no longer refused with the stale text. R24 (1) and (2) otherwise stand. (5) `docs/pack-check.json` is recorded again: 4 documents in 2 classes (3 examples), the rest as R24 (3); `docs/metaspec-pack-render.txt` records `check ran` for all four documents, the TS003 and TS004 examples each drawing one finding on a link and `pass-layers` none. (6) Every refusal about the source names the file: `<file>` is its path relative to the working directory, `..` for each directory above it (a `..` within the path stays as written, since a symbolic link may stand before it), and `<taken>` is `found by the lookup` or `given by --spec`. The lookup has three candidates, and the stale text without the file did not say which one was compared. The refusal for no candidate names its candidates the same way. (7) The first candidate that exists wins, as (1) says, also when it does not load: a `src/<name>.yaml` that is not a topology is taken before a valid `ecosystem.yaml` beside it, and the run is refused (exit 2). The load diagnostics of a source the lookup took follow the line `the lookup took <file> as the projection's source, and it does not load or resolve:`, so the refusal says which file was taken and why; those of a source named by `--spec` stand alone, as before. (8) `pass-layers` keeps its name, which says it has no violation: without observations its verdict is UNKNOWN (exit 3), not PASS, which (3) said before. A test pins verdict UNKNOWN with no violation. The tests of (6) to (8) are in `crates/topospec-cli/tests/projection_source.rs`; `fixtures/conform/error-stale-projection/` records the stale text found by the lookup (`expected.json`) and given by `--spec` (`expected-spec.json`). | maintainers |
| R27 | 2026-11-30 | A file a test reads is not prose to the CI skip (story `prose-read-by-tests`). (1) `ci/prose-paths.txt` holds, besides its patterns, lines `!<path>`: a changed path that matches one is not a planning or prose path, whatever pattern it also matches, so `ci/prose-only.sh` exits 1 for a pull request that changes it, alone or with prose. The list names the four Markdown files the tests read: `docs/design/topospec-v0.1.md`, `docs/format.md`, `docs/kpis.md` and `docs/metaspec-pack.md`. A change to `.engineering/` alone still skips the build and the tests. (2) The list is derived and checked, not trusted: `crates/topospec-cli/tests/prose_paths.rs` reads the string literals of every Rust source under `crates/` (comments and character literals skipped), takes each run of path characters without a leading `/`, `./` or `../` that is a file of the repository, and fails when `ci/prose-only.sh` calls one of them prose, and when a `!` line holds nothing (6). The classifier stays a pattern list in POSIX sh; it does not parse Rust. (3) Its bound: a test that reads a file through a path it assembles at run time (`format!`, a `join` of pieces) is not seen, so a test names the file it reads in one literal, relative to the repository root or to its crate directory. `prose_paths.rs` itself is not read: its Markdown literals are inputs of the classifier and files of its fixture repositories. (4) A Markdown file under a directory the tests read as a tree is never prose: tests list `fixtures/` directories whole and fail on a file they do not expect, and walk `crates/` and `spec/`, so the list holds `!crates/*`, `!fixtures/*` and `!spec/*`. A `*` of a `case` pattern matches `/` too, so each holds every path under its directory at any depth; a change to `fixtures/b10x/README.md` alone runs the tests. The same name outside those directories (`docs/fixtures/x.md`) is still prose. (5) The derivation of (2) resolves each literal against the repository root, against the crate directory `crates/<name>` of the source that names it (a join on `CARGO_MANIFEST_DIR`) and against that source's own directory (`include_str!`, `include_bytes!`), `.` and `..` resolved by name and nothing outside the repository. (6) A `!` line is either a file path, which must be a file a source names as (2) and (5) find it, or a pattern (it holds `*`, `?` or `[`), which must match at least one file of the repository (directories `.git` and `target` skipped), matched by `sh` as `ci/prose-only.sh` matches; `prose_paths.rs` pins both forms. (7) A known limit: a test that walks the whole tree (`crates/topospec-core/tests/spec_layers_adversary.rs` refuses a file named `metaspec*.yaml`, `metaspec*.yml` or `metaspec*.json` anywhere) also reads names under `.engineering/`, which stays prose, so a planning change that adds such a name skips the test that refuses it. | maintainers |
| R28 | 2026-11-30 | The § 16 benchmark and the `slow` lane (story `load-speed`; § 16, R5). (1) `task slow` is the slow lane: a list of steps, run one after another, that `task check` never runs. Its first step is the benchmark `load_speed::validate_of_1000_systems_and_20000_relationships_ends_within_5_s` of `crates/topospec-core/tests/load_speed.rs`, an ignored test that `task slow` selects with `cargo nextest run --run-ignored only` and a filter naming it. A test of the same module checks that no command `task check` runs (its `deps` and `cmds`, through every task they call) runs ignored tests, and that the benchmark is ignored. (2) The benchmark writes a topology in the shape of the b10x fixture at the size of § 16: an ecosystem file with 20,000 relationships between 1,000 systems (each from a system to one after it, drawn by a fixed generator; one in ten `generated_from`, the rest `build_depends_on`; dense, acyclic and refused by no policy), one system file per system with a binding, a capability and a contract, and the fixture's three policies, one file each. It times load, resolve, the built-in graph check (TS003) and policy evaluation, as `topospec validate` runs them, in the test profile the gate builds (unoptimized, debug assertions on); it prints each phase and the conditions and fails over 5 s for the four together. Writing the files is not timed. (3) Measured on the code before this row: no phase grows faster than linearly in the number of relationships (load of 2,500 to 40,000 relationships about doubles with each doubling). Load was most of the time, and most of load was two full parses of each file (libyaml through `serde_yaml_ng`, then `saphyr-parser` for tags) and a JSON serialization of every item as part of its sort key. (4) The tag pass of each file runs on its own thread while the first parser reads the text, and a finding of the first parser still comes first; the canonical form (JSON) of an item is written only to order items that share an ID. Neither changes what is accepted or refused, a finding, or the canonical order. (5) Decisions of the coordinator of the fixes of story `load-speed`, on its adversary findings, items (5) to (7). The benchmark times the whole of `topospec validate --strict --digest` as the command runs it (`load_and_resolve_file`, `check`, `failed`, the lines and the digest, both written to a sink; a test of the module holds that `crates/topospec-cli/src/cmd/validate.rs` calls the same in that order), and replaces the four timed phases of item (2). It runs over two topologies of 1,000 systems and 20,000 relationships, each within 5 s: the clean one of item (2), and the same systems with the upward chain of the adversary through all 1,000 (999 relationships, each from a system to the one before it, with 19,001 of the clean ones), on which every policy reports. Both run in `task slow` only, in the one benchmark test. Measured on this host in the test profile: clean 3.48 s, upward 3.52 s (load and resolve 2.2 s, checks 0.4 and 0.6 s, digest 0.7 to 0.8 s, lines under 1 ms); the code before item (8) of R15 took 17.6 s for 600 systems of the chain alone. (6) Both YAML parsers take time that grows with the square of the nesting of flow collections (a file of 64,000 nested `[`, 128 KB, took 20.7 s; files up to 16 MiB are read). Before either parser reads a file, one pass over its text, linear in its length, counts that nesting, conservatively (it may count deeper than the parsers nest, never shallower: a bracket in a plain scalar counts, a closing bracket in a quoted scalar closes only what that scalar opened, comments and block scalar lines are skipped), and refuses a file nested deeper than 32 with `TS-INPUT-SIZE $: flow collections nest deeper than 32 at line <n>`. The deepest YAML file of the repository nests 3; a test holds that the bound is at least eight times that and at least 32. The adversary's inputs of 16 MiB (nested sequences, nested mappings, and lines nested 33 deep) are refused within 1 ms together. Block nesting is parsed in linear time and bounded by the parser's recursion limit (`TS-YAML`). (7) When the thread of the tag pass cannot be started, the loader runs the tag pass after the first parser on its own thread, only when the first parser accepts the text, and does not panic (before, `std::thread::scope` panicked and the command exited 101). When the thread starts, the tag pass still reads text the first parser refuses; that cost stays, bounded by item (6) and the 16 MiB of a file. | maintainers |
| R29 | 2026-11-30 | The ESS mutation audit runs once per change of `spec/` (story `audit-once`; R5, R14, R28). (1) Of the two forms the test budget accepts, the audit is a committed generated file, not a cache under `target/`: the result changes only with `spec/` and the `ess` release, CI installs the pinned release, and a change of the audit shows in review. `crates/topospec-core/tests/fixtures/mutation-audit.json`, format `topospec-mutation-audit/1`, holds the report of `ess verify conform mutate --path . --target interpreted --scenarios scenarios --strict-requires --format json` run in `spec/`, that command, the exit status of that run (`ess_exit`), the release `spec/ess-inputs.yaml` requires, and `sources_digest`: SHA-256 over `ess <release>\n` and then over every file of `spec/` in byte order of its relative path, each as `<path>\n<length>\n<bytes>`. (2) The test step reads the file and starts no audit: `mutation_audit::the_committed_mutation_audit_is_of_spec_as_it_is` fails when its digest or release is not that of `spec/` now (a stale result), and the audit's assertions run on its report and its exit status (`mutation_audit::the_committed_mutation_audit_passes`): every mutant is `killed`, `equivalent` or `stillborn`, by its verdict and by the counts, so a survivor (exit 1), an unwitnessed or an inconclusive mutant (exit 3), and a verdict a later release adds fail; at least one mutant ran that was not equivalent; no `unobserved_field` site; at least one mutant and one scenario. The exit status passes when it is 0 and the report lists no unavailable site, or 3 and the report lists at least one, each with its reason: the assertions above refuse every other cause of 3 that `ess verify conform mutate --help` names, so a 3 passes only when every cause of it is an entry of `unavailable_sites`. Any other status, none (a signal), 0 beside an unavailable site and 3 without one fail. Tests feed the assertions the committed report with one mutant turned into a survivor, an unwitnessed, an inconclusive or an unknown verdict, and the committed result with each exit status, and expect them to fail. (3) `task slow` runs the audit as its second step, after the benchmark, through the task `slow:audit`, which runs only the ignored test `mutation_audit::the_committed_mutation_audit_is_a_regeneration_of_spec`: it checks that the `ess` run in `spec/` is the pinned release, runs the audit, and compares the file it makes byte for byte with the committed one. When they differ it writes the new file into the working tree and fails, so `task slow` fails. The test step reads the working tree: from then on it reads the new result, committed or not, and fails on it only where the assertions of (2) do; the new file carries the digest of `spec/` now, so the stale check passes on it. A committed result that is not a regeneration (a digest pasted from the stale check's failure) is caught by the CI lane of (5), not by the test step. When the bytes are equal the test also holds the result to the assertions of (2), so `task slow` fails on an audit that fails. It regenerates on every run of `task slow`; the stale check of the test step says when `task slow` must run. (4) `task check` starts no `ess verify conform mutate` process: a test checks that no command it runs, through every task it calls, names the audit, and that in the Rust sources of every crate only the body of `regenerate` in `mutation_audit.rs` names it, called only from ignored tests, which no command of `task check` runs (R28 (1)). (5) The CI lane `slow` (`.github/workflows/slow.yml`, one job named `slow`, bounded by `timeout-minutes`) reruns the audit through `task slow:audit`, the same task `task slow` calls, and not the benchmark; it fails when the regeneration differs from the committed file or the audit fails. It runs on a pull request, and on a push to `main`, that changes a file under `spec/`, the committed result, `crates/topospec-core/tests/mutation_audit.rs` (the test that reads it) or the workflow itself, and by hand (`workflow_dispatch`). It installs the ESS CLI with the same step as the `check` workflow. It is not a required check: the ruleset is the owner's. `audit_lane` of the tests of `topospec-core` reads the workflow file: both sides of its path filter (paths that run the lane and paths that do not, matched as GitHub matches `**` and `*`), the same filter for both events, the one job, its bound, its task and its ESS step. (6) The run of 2026-11-30 exits 3 with 10 unavailable sites, all of class `emit-swap`, reason `no_compatible_event_alternative`: emit-swap replaces an outcome's only event with another declared event of exactly the same fields that every component accepting the command publishes, and `spec/` declares four events, each with a field set of its own (`SystemRevised`: `system_id`; `SystemLifecycleChanged`: `system_id`, `lifecycle`; `SystemBound`: `system_id`, `binding_id`; `SystemRelocated`: five fields), so no outcome has an event to swap in. This is the shape of `spec/`, not a defect of `ess`: no mutant of that class exists to be made. Single-event substitution is not audited until `spec/` declares two events with the same fields; the exit status 3 is accepted for that cause alone (2). | maintainers |
| R30 | 2026-11-30 | An ecosystem declares its system lifecycle and its assessments (story `declared-lifecycle`, [`../format.md`](../format.md) "Declared lifecycle", [`../change.md`](../change.md); § 6.3, § 11.1, § 12.2). (1) The authored form sits in the `ecosystem` mapping of the ecosystem file, not in a file it names: one declaration per ecosystem, read with the ecosystem. `system_lifecycle` holds `states` (each `name`, optional `requirements` as text, optional `organization`, optional `terminal`, false when absent) and optional `transitions` (each `from`, `to`, optional `requirements` and `note`); `assessments` holds the declared assessments (each `name` and `readings`). A system holds optional `assessments`, each `name`, `reading` and `reason`, at most one of each name. A reading is text, and a YAML boolean is read as `true` or `false`. An `organization` is an OrgSpec reference, checked by `TS-ID-CHARS` and not resolved. (2) Without `system_lifecycle` the six states of § 6.3 and the nine transitions of § 11.1 apply; § 6.3 and § 11.1 now say they are the default. Without declarations an ecosystem, and without assessments a system, have no such keys in the canonical form, so `fixtures/b10x/` keeps its digest and validates unchanged. (3) The declaration's own defects are `TS-SCHEMA` (exit 2): no state, a state, transition, assessment or reading declared twice, a transition from or to an undeclared state or from a terminal one, an assessment without readings, two assessments of one name on a system. (4) A topology that loads and resolves is checked against the declaration: `TS-ASSESSMENT-NAME`, `TS-ASSESSMENT-READING` and `TS-LIFECYCLE-STATE`, printed by `topospec validate` and, on the post-state, by `topospec change validate` after the policy findings, sorted by code, path and message. A change's new operation `transition` (`system`, `to`; the state left is the one the system is in) that takes no listed transition is `TS-LIFECYCLE-TRANSITION`, one line per operation in order, before `TS-CONSUMER-REFERENCE`. Each is an enforced violation and exits 1 with or without `--strict` (§ 12.2: the declared lifecycle is the ecosystem's rule, not a report-only policy). A finding about a system declared in a system file names that file (`$.system_files[<name>].systems[<id>]`), as every finding there does. `topospec check`, `topospec graph` and `topospec discover` (both adapters, by the decision of the adversary review) read a topology with a `TS-ASSESSMENT-NAME`, `TS-ASSESSMENT-READING` or `TS-LIFECYCLE-STATE` finding as invalid input, as they read a state outside the six of § 6.3 before this story: exit 2 with the lines `topospec validate` prints, each naming the file and the field, before any other check or request (the adversary review of the story: `check` had answered UNKNOWN, exit 3, over a topology `validate` refuses, which passes the `check` step). None of them reads a change, so none evaluates transitions, and none of the four is a finding of `check`'s answer. (5) The ESS model: the System lifecycle in `spec/2-model/system.yaml` stays the model of the default. A declared lifecycle is data the checker validates against: the entity `SystemLifecycle` (`spec/4-composition/ecosystem.yaml`; its ID the ecosystem's, its `states` and `transitions` the types `DeclaredState` and `DeclaredTransition` of `spec/0-foundation/shared.yaml`), the Ecosystem field `assessments` (`AssessmentKind`), the entity `Assessment` (ID `<system>/assessment/<name>`), and the System field `declared_lifecycle`, a system's state under a declared lifecycle, set only by `EnterDeclaredState` and `TakeDeclaredTransition`. Their refusals are the CLI's rules, each with an authored scenario: `NoDeclaredLifecycle` (the default applies), `UndeclaredState`, `UndeclaredTransition`, `UndeclaredAssessment`, `UndeclaredReading`; and the loader's: `SystemLifecycleTaken` for a second lifecycle of an ecosystem under any lifecycle ID (a row-set `when_related` over `SystemLifecycle` by `ecosystem_id`), and `AssessmentNameTaken` for a second assessment of one name on a system under any assessment ID (a row-set guard over `Assessment` by `system_id` and `name`). (6) What ESS 0.99.22 cannot express, reported and not worked around: (a) an entity's lifecycle states are fixed when the specification is written, so a declared state is a text field and not a state of an ESS lifecycle, and ESS's own transition and wrong-state checks do not apply to it; (b) `TakeDeclaredTransition` takes the state it leaves as input, and ESS does not check that `from` is the system's state; the CLI does. The identity-addressed `when_related` (`via`) reads no field of the subject and does not combine with `when_subject`; the row-set form reads `subject.`, at the cost of (f), and the adversary review of the story kept `from` unchecked; (c) the declaration was first an `Optional` field of the Ecosystem, and synthesis found no arrangement with it absent for the no-declaration refusal (`ESS-SYNTH-003`); it is a record of its own, whose absence a guard reads as a missing row; (d) `EnterDeclaredState` and `TakeDeclaredTransition` accept the lifecycle of another ecosystem than the system's: a system's ecosystem is the qualifier of its ID and no field of it (R14), and no ESS predicate reads the qualifier of an ID or compares one field as a prefix of another (`starts_with` takes a literal only); the CLI reads the one ecosystem of the file; (e) synthesis witnesses no outcome of a command that holds a row-set `when_related` beside an identity-addressed one whose predicate reads the input (`ESS-SYNTH-003`, no candidate beside the row the scenario is arranged around): the 4 outcomes of `AssessSystem` and the 2 `Id` invariants of `AssessmentById` are covered by the authored scenarios that reach them (`covers:`, `ess-scenario/7`), each refused act naming its error, while the guard of `DeclareSystemLifecycle`, beside a `via` guard that reads no input, is synthesized; (f) `EnterDeclaredState` and `TakeDeclaredTransition` accept a system in a terminal declared state. A row-set guard over `SystemLifecycle` that reads `subject.declared_lifecycle` states the refusal and passes an authored scenario, but it needs `defined(subject.declared_lifecycle)` (the field is absent before a system enters a declared state, and the guard is otherwise Unknown, `ESS-CF-TARGET`), synthesis witnesses none of the 8 outcomes of the two commands beside it (`ESS-SYNTH-003`, and `ESS-SYNTH-001` for the subject field the steps leave unset), and one synthesis of `spec/` took 1.0 s of CPU against 0.58 s without it (0.65 s with the guards of (5)); the mutation audit synthesizes once per mutant and ran 122 s against 73 s at the base on one host, over the 60 s a test may run. The refusal is therefore not in the model; the CLI holds it: no declared transition leaves a terminal state (`TS-SCHEMA`, (3)), so `topospec change validate` refuses a `transition` out of one (`TS-LIFECYCLE-TRANSITION`). (7) `fixtures/declared-lifecycle/` holds eight states (two not of § 6.3), eleven transitions, the organization per state and graduation assessments with neutral names, and a change that takes a declared transition; one CLI test table runs it and a copy per rule (`crates/topospec-cli/tests/lifecycle.rs`). (8) The mutation audit of R29, run again on 2026-11-30 over the new `spec/`: 90 mutants, 73 killed, 17 stillborn, none survived; after the refusals of the adversary review in (5), 92 mutants, 75 killed, 17 stillborn, none survived, over 94 scenarios with the 6 refusals of (6)(e) covered by authored ones, each of whose refused acts names its error (without that, `error-swap` mutants of the covered refusals survived); 15 unavailable `emit-swap` sites, for the cause of R29 (6): the eight events `spec/` declares now each have a field set of their own (`SystemDeclaredStateChanged`: `system_id`, `state`; `SystemAssessed`: `assessment_id`, `system_id`, `name`, `reading`; `SystemLifecycleDeclared`: `lifecycle_id`, `ecosystem_id`; `EcosystemDeclared`: `ecosystem_id`). | maintainers |

Open, and decided by the owner: § 20 item 8 (who approves cross-system changes, exceptions and graduation)
and item 10 (name and trademark clearance).

## Appendix A. Glossary

- **Intended topology:** approved normative architecture at a particular revision.
- **Observed topology:** evidence-derived assertions about implementation at pinned revisions.
- **Conformance:** evaluated relationship between intent, observation and policies under declared coverage.
- **Boundary:** explicit allocation of responsibilities and permitted interfaces.
- **Capability:** named function or responsibility in a bounded context.
- **Contract:** versioned interaction boundary exposed by a provider.
- **Projection:** derived representation optimized for a specific audience or platform.
- **Graduation:** transition from incubation to defined independent or stable governance; not necessarily a repository move.
- **Ratchet:** incremental enforcement that prevents new violations while existing ones are resolved.

## Appendix B. Design provenance and limitations

This proposal develops the architecture discussed in the b10x conversation. Repository names, proposed classifications and example relationships are seed inputs, not freshly audited implementation facts. No source tree, private repository, dependency manifest, existing ESS/MetaSpec schema or hosting plan was independently verified during preparation of this document. The YAML, CLI, policy identifiers, state machine, performance targets and repository layout are proposed design choices, not existing TopoSpec features. No external repository or organization was created or modified.

Reference entry points for the foundation review: [beyond10x repositories](https://github.com/orgs/beyond10x/repositories), [ESS](https://github.com/beyond10x/ess), [MetaSpec](https://github.com/beyond10x/metaspec), [OrgSpec](https://github.com/beyond10x/orgspec), [CloudSpec](https://github.com/beyond10x/cloudspec), [AgenticSpec](https://github.com/beyond10x/agenticspec), [Weft](https://github.com/beyond10x/weft).
