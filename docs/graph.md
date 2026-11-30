# Graph projections, TS003 and `topospec graph`

The graph part of TopoSpec (design [`design/topospec-v0.1.md`](design/topospec-v0.1.md) § 7,
§ 9.2, § 12.1, § 18.1) reads a topology that loads and resolves as [`format.md`](format.md)
describes. Code: `crates/topospec-core/src/graph.rs`. Fixtures: [`../fixtures/graph/`](../fixtures/graph/)
and [`../fixtures/b10x/generated/build.mmd`](../fixtures/b10x/generated/build.mmd).

## Projections

A projection selects the relationships of some edge types (§ 7). Its nodes are every declared
system and every endpoint of a selected relationship, by ID: IDs share one namespace (`TS001`), so
an ID names one node whatever its endpoint kind. A `system` endpoint named by an alias is the
system the alias resolves to. A capability or contract endpoint stays its own node; it is not
replaced by its provider. Edges run from source to target, as declared; two relationships between
the same two nodes are one edge.

| view | edge types |
|---|---|
| `build` | `build_depends_on` |

## Graph predicates

The predicates sit behind the trait `GraphPredicates` (design § 22 R7). The trait holds what a
built check uses, cycles for TS003 so far; reachability with a witness path, reverse reachability,
the layer matrix, the containment tree and the graph diff join it with the first check that needs
each. `LocalPredicates` implements it until MetaSpec's shared graph-predicate library does.

A cycle is a strongly connected component of two or more nodes, or one node with an edge to
itself. It is reported as its member IDs in byte order; cycles come in byte order of those lists,
each once.

## TS003

`topospec validate` runs TS003 after the file loads and resolves: no cycle in the build projection
(§ 9.2). Each cycle is one line on stderr,

```text
TS003 $.relationships: a cycle in the build projection: demo:alpha, demo:beta, demo:gamma
```

and any cycle exits 1, an enforced violation (§ 12.2), with nothing on stdout, also with
`--digest`. A file with loader or resolver findings exits 2 with those and is not checked for
cycles. `runtime_calls` and every other edge type may be cyclic (§ 7).

| fixture | outcome |
|---|---|
| `fail-TS003-cycle.yaml` | three systems in one build cycle; exit 1 |
| `fail-TS003-self-loop.yaml` | a system that builds on itself, named through an alias; exit 1 |
| `pass-runtime-cycle.yaml` | a runtime cycle and an acyclic build edge; exit 0 |

## `topospec graph`

```console
topospec graph --spec fixtures/b10x/ecosystem.yaml --view build --format mermaid
```

`--spec`, `--view` and `--format` are each required once; `mermaid` is the one format. The command
loads and resolves the file as `topospec validate` does and prints the projection on stdout; exit
0, also when the projection has a cycle, since a rendering is no check. Bad arguments, an unknown
view or format, and a file with findings exit 2; output that cannot be written exits 4.

The rendering is a mermaid flowchart, `flowchart LR`, then one node line per node in ID byte order,
`n<i>["<id>"]` with `<i>` its position, then one `n<s> --> n<t>` line per edge in byte order of
source, then target, each indented by four spaces and ended by a line feed. The label is the ID
alone: an ID holds no character mermaid would need escaped (`format.md`), a name may.
`fixtures/b10x/generated/build.mmd` is this rendering of the b10x fixture; a test compares the
command's output with it byte for byte.
