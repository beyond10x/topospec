# Policies, TS003 to TS005 and `--strict`

Policies (design [`design/topospec-v0.1.md`](design/topospec-v0.1.md) § 9.1 to § 9.3, § 12.2,
§ 18.1) are part of a topology that loads and resolves as [`format.md`](format.md) describes, and
judge its projections ([`graph.md`](graph.md)). Code: `crates/topospec-core/src/policy.rs`.
Fixtures: [`../fixtures/policy/`](../fixtures/policy/) and the three reviewed policies of the b10x
instance in [`../fixtures/b10x/policies/`](../fixtures/b10x/policies/).

## A policy document

```yaml
policies:                                    # optional, in the ecosystem file
  - id: demo:layer-matrix                    # required, an ID (one namespace, TS001)
    select:                                  # required
      edge_types: [build_depends_on]         # required, not empty, the edge types of § 7
      source_layers: [primitives]            # optional; or source_layer: primitives
    assert:                                  # required, exactly one predicate
      target_layers: [semantics, primitives] # or a matrix, see below
    severity: error                          # required, closed set: error
    mode: report                             # required, closed set: report, enforce
    explanation: Primitives build down.      # required, text
policy_files:                                # optional, in the ecosystem file
  - policies/layer-matrix.yaml
```

A policy file holds `schema` (the same value) and `policies`, nothing else. `policy_files` follows
every rule of `system_files` in [`format.md`](format.md): relative paths of plain names under the
ecosystem file's directory (`TS-FILE` otherwise), each name once across both lists, at most 1,024
policy files, each file within 16 MiB and all files read within 64 MiB together
(`TS-INPUT-SIZE`), and text that is not read from a file names none. A finding in a policy file
has the path `$.policy_files[<name>]` in place of `$`. A malformed policy is `TS-SCHEMA`, and so is
a policy that can never report (below); a policy ID declared twice, or also declared as another
ID, is `TS001`, and one outside the ID characters is `TS-ID-CHARS`.

The canonical form holds the policies sorted by ID, each list of edge types and layers sorted in
declaration order of its closed set, each value once, and `source_layer` written as
`source_layers` of one layer. A topology without policies has no `policies` key in its canonical
form, so its digest is the one it had before policies were read.

## Selection

A policy judges the projection of its `edge_types` (§ 7): a capability or contract endpoint stands
for the system that provides it, as in the build view (design § 22 R7 (2)), so an edge to a
provider's contract is an edge to the provider. `source_layers` selects the systems the policy
judges from: those whose `layer` is one of them, every system with a layer when absent. A system
without a layer is outside the layer scheme (§ 6.3): it is never judged as a source or as a
target, but a path may pass through it. Only the selected edge types make a path: a `realizes`
edge followed by a `runtime_calls` edge is no build path (§ 7).

## Predicates

| predicate | code | finding |
|---|---|---|
| `graph: acyclic` | `TS003` | each cycle of the projection; takes no `source_layers` |
| `target_layers` | `TS004` | each edge from a selected system to a system of a layer its row does not allow |
| `reachable_layers` | `TS005` | each edge by which the reach of a selected system leaves the listed layers: from a selected system, or from a system of a listed layer or of none that a selected system reaches, to a system of a layer outside the list |

`target_layers` is a list of layers, allowed as targets for every selected source layer (§ 9.1),
or a mapping from a layer to such a list, one row of the matrix of § 9.3 per source layer; a
selected layer without a row is not judged. `reachable_layers` judges every system reachable by
one or more edges, so a foundation that reaches a consumer through a system outside the layer
scheme, which `target_layers` cannot judge, is found. All predicates are evaluated through the
trait `GraphPredicates` (design § 22 R7): cycles, `layer_violations`, `reachable` and `nearest`.

`reachable` takes every selected system of a policy at once and builds the adjacency of the
projection once for them. It returns one breadth-first tree per start: each node the start
reaches by one or more edges, in byte order, with its parent, the node before it on a shortest
path. `evaluate` counts from those trees how many selected systems reach each node (a selected
system counts for itself). `nearest` is one breadth-first search from every selected system at
once, the selected systems in byte order and the targets of each node in byte order: it gives each
reached node a shortest path from the selected system nearest to it, which is the witness path of
a `TS005` line. A policy that holds costs one breadth-first search per selected system and no
path. Design § 16 bounds it: one `TS005` policy over 1,000 systems evaluates within
5 s in the test profile, both over a chain of 999 edges and over 20,000 edges from each system to
ones after it (`crates/topospec-core/tests/policy_adversary.rs`, `tests/policy.rs`).

Each finding is one line, `<code> $.policies[<policy ID>]: <message>`, sorted by code, then
policy ID, then message, each compared byte by byte as a value of its own, so `demo:p` comes
before `demo:p-x`:

```text
TS003 $.policies[demo:lineage]: a cycle in the projection of supersedes: demo:engine, demo:kernel
TS004 $.policies[demo:layer-matrix]: demo:kernel (primitives) depends on demo:engine (execution) in the projection of build_depends_on; primitives may depend on semantics, primitives
TS005 $.policies[demo:foundation-independence]: demo:tool -> demo:studio (composition) in the projection of build_depends_on is reached from 1 selected system; the nearest, demo:kernel (primitives), reaches demo:studio through demo:kernel -> demo:tool -> demo:studio; primitives may reach semantics, primitives
```

A `TS005` line is about one edge of the projection, `<source> -> <target> (<layer>)`, by which the
reach of selected systems leaves the listed layers (design § 22 R15 (8)): its source is a selected
system, or a system of a listed layer or without a layer that a selected system reaches, and its
target has a layer outside the list. Two relationships between the same two systems are one edge
and one finding. The line names the number of selected systems whose reach takes the edge (each
that is the source or reaches it), and one witness path: a shortest path from the nearest of them
to the source, then the edge. An edge from a system of a refused layer is no finding, since every
system behind it is reached through an edge that is one. A witness path of more than eight nodes
names its first four and its last four with the number left out between them, `a -> b -> c -> d ->
(6 more) -> w -> x -> y -> z`, so each line is bounded and the lines of every policy grow at most
linearly with the relationships: one per cycle (TS003, its members), one per refused edge (TS004),
one per edge out of the listed layers (TS005). Before, each `TS005` line was one reached system of
one selected system with its whole path, and a chain of 600 systems gave 86,400 lines, 407 MB. The
findings, their order and their witness paths do not depend on the order of the declarations. The
explanation is not printed; it is the reviewed reason of the policy.

## `topospec validate` and `--strict`

```console
topospec validate --spec fixtures/b10x/ecosystem.yaml --strict
```

After the file loads and resolves, `topospec validate` runs the built-in `TS003` check of
[`graph.md`](graph.md) and every policy, and prints their lines on stderr: the built-in `TS003`
lines first, in the order of [`graph.md`](graph.md), then the policy findings in the order
`evaluate` returns them, the order above. The lines are not sorted again as text; `topospec change
validate` prints the lines of a post-state through the same function ([`change.md`](change.md)).
It exits 1 when there is a built-in `TS003` cycle or an enforced finding: an `error` finding of a
`mode: enforce` policy, or with `--strict` an `error` finding of any policy. Otherwise it exits 0:
a finding of a `mode: report` policy is printed and does not fail the run (§ 12.2). With
`--digest` it prints the digest either way, since the digest identifies the input, not its
verdict (design § 22 R18 (10)). `--strict` is given at most once.

| fixture | outcome with `--strict` |
|---|---|
| `pass-layers.yaml` | three policies over edges down and across the matrix; exit 0 |
| `pass-realizes-then-runtime.yaml` | a foundation that realizes a protocol whose server calls a consumer; exit 0 |
| `fail-TS004-upward.yaml` | a primitives system builds on an execution system's contract; exit 1 |
| `fail-TS005-foundation.yaml` | a foundation reaches a composition system through a tool outside the scheme; exit 1 |
| `fail-TS-SCHEMA-empty-source-layers.yaml` | `source_layers: []`; exit 2 |
| `fail-TS-SCHEMA-empty-matrix.yaml` | `target_layers: {}`; exit 2 |
| `fail-TS-SCHEMA-no-selected-row.yaml` | a matrix without a row for the selected layer; exit 2 |
| `fail-TS-SCHEMA-every-target-layer.yaml` | `target_layers` lists every layer; exit 2 |
| `fail-TS-SCHEMA-every-reachable-layer.yaml` | `reachable_layers` lists every layer; exit 2 |

## A policy that can never report

A policy whose declaration alone keeps it from ever reporting is refused when the file loads,
`TS-SCHEMA` ([`format.md`](format.md)), and the run exits 2 before any policy is evaluated:

| declaration | path | message |
|---|---|---|
| `source_layers: []`, no system selected | `select.source_layers` | `must not be empty` |
| `target_layers: {}`, a matrix without a row | `assert.target_layers` | `must not be empty` |
| a matrix without a row for any selected layer | `assert.target_layers` | `has no row for a selected layer (<layers>), so the policy can never report` |
| `target_layers` that allows every layer to each selected layer: a list of all five, or a full row for each selected layer that has one | `assert.target_layers` | `allows every layer to each selected layer, so the policy can never report` |
| `reachable_layers` of all five layers | `assert.reachable_layers` | `allows every layer to each selected layer, so the policy can never report` |

An empty `edge_types` is refused the same way (`must not be empty`), and `graph: acyclic` with
`source_layers` is refused as above. A policy that can report on some topology stays valid even
when the topology it is in has no system to judge: `target_layers: []` and `reachable_layers: []`
refuse every layered target, and a matrix row for a layer that is not selected is not judged
but does not make the policy refused.

## Exceptions and approvals

Design § 9.4, § 14, § 20 item 8, § 22 R31. An exception authorizes a deviation from one policy
for one system or one edge, until its expiry. An approval is a record: an owner approves a
decision at the digest of the decision as written, at a time. An ecosystem's approval rules say,
per kind of decision, whose approval it needs. The mechanism is TopoSpec's; the rule is each
ecosystem's data.

```yaml
ecosystem:
  id: demo
  approval_rules:                            # optional, at most one rule per subject
    - subject: exception                     # required: exception, transition or change
      approvers:                             # required, at least one
        - {role: owner_of_each_affected_system}
        - {owner: demo:architecture-board}   # a named owner
exceptions:                                  # optional, in the ecosystem file
  - id: demo:alpha-may-build-up              # required, an ID (one namespace, TS001)
    policy_id: demo:layers                   # required, a declared policy (TS002)
    scope: {kind: system, id: demo:alpha}    # required: a system (or alias) or a relationship
    rationale: Alpha builds up until its interface moves down   # required, text
    approval: [demo:alpha-may-build-up/approval]   # optional, declared approvals (TS002)
    created_revision: sha256:<hex>           # required: the topology revision it was created at
    expiry: 2027-06-30T00:00:00Z             # required, UTC, YYYY-MM-DDTHH:MM:SSZ
approvals:                                   # optional, in the ecosystem file
  - id: demo:alpha-may-build-up/approval     # required, an ID (one namespace, TS001)
    approver: demo:maintainers               # required, an owner as a system's `owner` names one
    subject: {kind: exception, id: demo:alpha-may-build-up}   # a declared exception (TS002)
    revision: sha256:<hex>                   # required: the digest of the exception (below)
    approved_at: 2026-11-30T12:00:00Z        # required, UTC, YYYY-MM-DDTHH:MM:SSZ
```

- The subjects: `exception`, an exception; `transition`, the lifecycle transitions of a change
  (§ 11.1; a graduation is one); `change`, the other operations of a change, on one system or on
  several (§ 11.2). An approval in the ecosystem file approves an exception; the approvals of a
  change are held in its change file ([`change.md`](change.md) "Approvals"), since an approval
  added to the topology would change the digest the change is based on.
- `owner_of_each_affected_system` requires the owner of each system the decision affects: the
  system of an exception's scope, or the systems at both ends of the relationship of its scope (a
  capability or contract end stands for its provider, as in a projection); the system a
  transition or a relocation moves. A named `owner` is required whatever the decision affects.
  Each required owner is required once.
- An ecosystem without a rule for a subject requires no approval of it. A rule, an approver, an
  exception or an approval that is malformed is `TS-SCHEMA`: an unknown subject, a subject with
  two rules, no approver, an approver with both or neither of `role` and `owner`, a time not in
  the form above, a scope of another kind, an approval in the ecosystem file of another subject
  than an exception.
- Exceptions are not applied to the findings of policies yet: an exception authorizes a
  deviation, and its finding stays printed (§ 9.4: an exception never suppresses evidence).

### The digest an approval names

An approval binds to its subject as written: its `revision` is a digest TopoSpec computes over the
subject, so editing the subject takes its approvals away (design § 22 R31 (11)). The author's
`created_revision` and `base_revision` are part of what is digested, not what is approved.

- Input. For an exception: the JSON object of its fields as the file writes them, without its
  `approval` list: `id`, `policy_id`, `scope` (`kind`, `id`), `rationale`, `created_revision`,
  `expiry`. An alias in the scope stays the alias. Editing any of these, the expiry among them,
  needs a new approval; adding an approval to the list does not. For a change: the change without
  its `approvals`: `id`, `base_revision`, `actor` and `operations`, each operation `{op: relocate,
  system, from, to}` or `{op: transition, system, to}` with its values as written, in their order.
  One digest serves the approvals of the change's transitions and of its other operations; the
  `subject.kind` tells them apart.
- Algorithm and encoding. The canonical JSON of that object, the form of a topology's digest:
  object keys in byte order, no white space, strings escaped as JSON; its SHA-256, written
  `sha256:` and 64 lowercase hex digits.
- `topospec approval digest --spec <file>` prints one line `exception <id> <digest>` per exception
  of a declaration file, in order of ID; `topospec approval digest --change <file>` prints `change
  <id> <digest>` for a change file. Exit 2 on bad arguments or a file that does not load, with the
  loader's lines on stderr.

```console
$ topospec approval digest --spec fixtures/approval/pass-TS015-approved.yaml
exception demo:alpha-may-build-up sha256:fc7ee1a02189d17c52a02610e4a1a8b3d6ce9c330bbfa4251a769d741384c17c
```

An approval also counts only when it was given (`approved_at`) at or before the time of the run;
an approval of an exception only when given at or before the exception's `expiry` too. The time
of the run is the clock the expiry is judged against: the command reads it and passes it to the
core, which reads none.

### TS015

`topospec validate` then checks each exception against the time of the run and the rule for
exceptions, and prints its findings after the lifecycle findings, sorted by code, path and
message: for an exception both unapproved and expired, its `approval` lines come before its
`expiry` line. With `--strict` a `TS015` finding exits 1 (§ 9.4: "Expired exceptions fail strict
validation"); without it the finding is printed and does not fail the run, as a finding of a
`mode: report` policy. `topospec check --strict` runs the same checks, each finding a violation of
its answer ([`conformance.md`](conformance.md)); `topospec check` without `--strict` does not run
them. `topospec change validate` prints the post-state's `TS015` lines in the same place as
`validate` and, having no `--strict`, does not fail on them.

| code | finding |
|---|---|
| `TS015` | an exception has expired: its `expiry` is not after the time of the run (`$.exceptions[<id>].expiry`); or it references no approval by an owner its rule requires of the subject `{kind: exception, id: <its ID>}` at the exception's digest, given by the time of the run and by its expiry (`$.exceptions[<id>].approval`, one line per owner) |

```text
TS015 $.exceptions[demo:alpha-may-build-up].approval: exception `demo:alpha-may-build-up` has no approval by `demo:maintainers`, the owner of `demo:alpha`, whose subject is `{kind: exception, id: demo:alpha-may-build-up}` and revision the exception's digest `sha256:fc7ee1a02189d17c52a02610e4a1a8b3d6ce9c330bbfa4251a769d741384c17c`, given by the time of the run and by its expiry; the ecosystem's approval rule for exceptions requires one
```

[`../fixtures/approval/`](../fixtures/approval/) holds the cases: `fail-TS015-unapproved.yaml`, an
exception approved by another owner than its system's, and `fail-TS015-expired.yaml`, one that
expired, each with its twin that passes (`pass-TS015-approved.yaml`, `pass-TS015-unexpired.yaml`);
and the change cases of [`change.md`](change.md) "Approvals".

The b10x rule (the owner, 2026-11-30): the owner of each affected system approves its exceptions,
lifecycle transitions and changes, `owner_of_each_affected_system` for every subject
([`../fixtures/b10x/ecosystem.yaml`](../fixtures/b10x/ecosystem.yaml)).

In the ESS model (`spec/1-governance/policy.yaml`) an approval is the entity `Approval`, recorded by
`RecordApproval`, which refuses a taken ID; an exception's `approval` and a change's `approvals`
reference approvals by ID, and the rules are the `Ecosystem` field `approval_rules`. Whether the
approvals of a decision meet its rule is the Rust checker's, as the predicates of policies are.

## The b10x policies

[`../fixtures/b10x/policies/`](../fixtures/b10x/policies/) holds the three reviewed boundary
policies of the vertical slice (§ 18.1), each `mode: report` with its explanation:
`b10x:acyclic-build` (TS003), `b10x:layer-matrix` (TS004, the matrix of § 9.3) and
`b10x:foundation-independence` (TS005, semantics and primitives reach no higher layer). Each
selects `build_depends_on` and `generated_from`: a system that compiles generated code builds on
the generator's output. The b10x fixture meets all three.

## In CI

The `check` job of `.github/workflows/check.yml` runs `task topology:validate`, that is `topospec
validate --strict --spec fixtures/b10x/ecosystem.yaml`, as its own step before the gate: an `error`
finding of any b10x policy fails the job there (design § 22 R25). `task check` runs the same task,
then `task topology:check`, before any of its tasks builds, as the forge does: the local gate
refuses what the forge refuses, in the same step.

[`../fixtures/negative/upward-build-edge/`](../fixtures/negative/upward-build-edge/) is the b10x
fixture, byte for byte, with one relationship appended: `b10x:ess` (semantics) `build_depends_on`
`b10x:slot` (execution). `topospec validate --strict` and `topospec check --strict` each exit 1
on it with a TS004 finding of `b10x:layer-matrix`, and with one TS005 finding of
`b10x:foundation-independence` on the added edge, the one edge out of the foundation layers, reached
from three foundations: `b10x:cloudspec`, `b10x:ess` and `b10x:substrate`
(`crates/topospec-cli/tests/negative.rs`, which also holds that the fixture stays b10x plus that
one edge).
