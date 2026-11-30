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
has the path `$.policy_files[<name>]` in place of `$`. A malformed policy is `TS-SCHEMA`; a policy
ID declared twice, or also declared as another ID, is `TS001`, and one outside the ID characters
is `TS-ID-CHARS`.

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
| `reachable_layers` | `TS005` | each system of a layer outside the list that a selected system reaches |

`target_layers` is a list of layers, allowed as targets for every selected source layer (§ 9.1),
or a mapping from a layer to such a list, one row of the matrix of § 9.3 per source layer; a
selected layer without a row is not judged. `reachable_layers` judges every system reachable by
one or more edges, so a foundation that reaches a consumer through a system outside the layer
scheme, which `target_layers` cannot judge, is found. All predicates are evaluated through the
trait `GraphPredicates` (design § 22 R7): cycles, `layer_violations` and `reachable`.

Each finding is one line, `<code> $.policies[<policy ID>]: <message>`, sorted by code, policy and
message:

```text
TS003 $.policies[demo:lineage]: a cycle in the projection of supersedes: demo:engine, demo:kernel
TS004 $.policies[demo:layer-matrix]: demo:kernel (primitives) depends on demo:engine (execution) in the projection of build_depends_on; primitives may depend on semantics, primitives
TS005 $.policies[demo:foundation-independence]: demo:kernel (primitives) reaches demo:studio (composition) in the projection of build_depends_on through demo:kernel -> demo:tool -> demo:studio; primitives may reach semantics, primitives
```

A `TS005` line names one witness path: a shortest one, found breadth first with the targets of each
node taken in byte order. The explanation is not printed; it is the reviewed reason of the policy.

## `topospec validate` and `--strict`

```console
topospec validate --spec fixtures/b10x/ecosystem.yaml --strict
```

After the file loads and resolves, `topospec validate` runs the built-in `TS003` check of
[`graph.md`](graph.md) and every policy, and prints all their lines on stderr, sorted. It exits 1
with no digest when there is a built-in `TS003` cycle or an enforced finding: an `error` finding of
a `mode: enforce` policy, or with `--strict` an `error` finding of any policy. Otherwise it exits 0
and prints the digest with `--digest`: a finding of a `mode: report` policy is printed and does not
fail the run (§ 12.2). `--strict` is given at most once.

| fixture | outcome with `--strict` |
|---|---|
| `pass-layers.yaml` | three policies over edges down and across the matrix; exit 0 |
| `pass-realizes-then-runtime.yaml` | a foundation that realizes a protocol whose server calls a consumer; exit 0 |
| `fail-TS004-upward.yaml` | a primitives system builds on an execution system's contract; exit 1 |
| `fail-TS005-foundation.yaml` | a foundation reaches a composition system through a tool outside the scheme; exit 1 |

## The b10x policies

[`../fixtures/b10x/policies/`](../fixtures/b10x/policies/) holds the three reviewed boundary
policies of the vertical slice (§ 18.1), each `mode: report` with its explanation:
`b10x:acyclic-build` (TS003), `b10x:layer-matrix` (TS004, the matrix of § 9.3) and
`b10x:foundation-independence` (TS005, semantics and primitives reach no higher layer). Each
selects `build_depends_on` and `generated_from`: a system that compiles generated code builds on
the generator's output. The b10x fixture meets all three.
