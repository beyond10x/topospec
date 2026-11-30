# Graph projections, TS003 and `topospec graph`

The graph part of TopoSpec (design [`design/topospec-v0.1.md`](design/topospec-v0.1.md) § 7,
§ 9.2, § 12.1, § 18.1) reads a topology that loads and resolves as [`format.md`](format.md)
describes. Code: `crates/topospec-core/src/graph.rs`. Fixtures: [`../fixtures/graph/`](../fixtures/graph/)
and [`../fixtures/b10x/generated/build.mmd`](../fixtures/b10x/generated/build.mmd).

## Projections

A projection selects the relationships of some edge types (§ 7). A node is an endpoint kind and an
ID; the nodes are every declared system and every endpoint of a selected relationship. Two
endpoints of different kinds are two nodes even when they share an ID: `TS001`'s one namespace
holds only the IDs a topology declares, and an `authority`, `infrastructure` or `artifact` ID
belongs to another specification (`format.md`), so an artifact `demo:alpha` is not the system
`demo:alpha`. A `system` endpoint named by an alias is the system the alias resolves to. Edges run
from source to target, as declared; two relationships between the same two nodes are one edge.

A node is named by its label: a system by its ID, any other node by its endpoint kind, a space and
its ID, as in `artifact demo:alpha`. An ID holds no space, so no label of one node is the label of
another, and a projection whose nodes are all systems is labelled by IDs alone. Nodes, edges,
cycle members and mermaid lines are ordered by the byte order of these labels.

In the build view a `capability` or `contract` endpoint stands for the system that provides it,
the system that declares it (design § 22 R7 (2)): a system that builds on another's contract
builds on that system, so a build cycle closed through a provider's contract or capability is a
`TS003` cycle, and a system that builds on its own contract or capability is a cycle of one. A
capability or contract whose provider does not resolve stays its own node, `capability <id>` or
`contract <id>`; `topospec validate` refuses such an endpoint before (`TS002`), so only a topology
built in code holds one. A projection selected by edge types alone (`Projection::select`, no view
of the command line yet) keeps every capability and contract as its own node. A policy judges
the projection of its edge types with each capability and contract standing for its provider, as
the build view does (`Projection::select_by_provider`, [`policy.md`](policy.md)).

| view | edge types | capability and contract endpoints |
|---|---|---|
| `build` | `build_depends_on` | their provider system |

## Graph predicates

The predicates sit behind the trait `GraphPredicates` (design § 22 R7). The trait holds what a
built check uses: cycles for TS003, the layer matrix for TS004 and, for TS005, reachability from
many starts, each a breadth-first tree, and the forest of the nearest start, which gives a witness
path ([`policy.md`](policy.md)), and the graph diff, the edges one projection holds and another
does not, for the edge diff of `topospec change validate` ([`change.md`](change.md)); reverse
reachability and the containment tree join it with the first check that needs each.
`LocalPredicates` implements it until MetaSpec's shared graph-predicate library does.

A cycle is a strongly connected component of two or more nodes, or one node with an edge to
itself. It is reported as its member labels in byte order; cycles come in byte order of those
lists, each once.

A node is also named by its position: the nodes of a projection in byte order of their labels,
`Projection::position` and `Projection::label`. `reachable` takes a list of start positions and
builds the adjacency once for all of them. For each start, in the order given, it returns a
`Reach`: every node reachable from the start by one or more edges, in position order, each with
its parent, the node before it on a shortest path found breadth first with the targets of each
node taken in byte order. The start reaches itself only through a cycle. `Reach::path` reads the
witness path from the start to one reached node out of the parents, both ends included, so a
caller builds a path only for a node it reports. `nearest` takes the same list and searches
breadth first from all starts at once, the starts in the order given and the targets of each node
in byte order: its `Forest` gives each reached node its parent on a shortest path from the start
nearest to it (a start is its own parent), and `Forest::path` reads that path, one search for any
number of starts.

## TS003

`topospec validate` runs TS003 after the file loads and resolves: no cycle in the build projection
(§ 9.2). Each cycle is one line on stderr,

```text
TS003 $.relationships: a cycle in the build projection: demo:alpha, demo:beta, demo:gamma
```

each member named by its label, so a cycle of the system `demo:alpha` and the artifact of the same
ID reads `artifact demo:alpha, demo:alpha`. Any cycle exits 1, an enforced violation (§ 12.2).
With `--digest` the digest is still printed on stdout: it identifies the input, not its verdict, so
a change to a topology with a cycle can name it as its base (design § 22 R18 (10), which replaces
the choice of story `build-graph` to print nothing on stdout). A file with loader or resolver
findings exits 2 with those, prints no digest and is not checked for cycles. `runtime_calls` and
every other edge type may be cyclic (§ 7).

| fixture | outcome |
|---|---|
| `fail-TS003-contract.yaml` | a build cycle closed through a provider's contract; exit 1 |
| `fail-TS003-cycle.yaml` | three systems in one build cycle; exit 1 |
| `fail-TS003-self-loop.yaml` | a system that builds on itself, named through an alias; exit 1 |
| `pass-runtime-cycle.yaml` | a runtime cycle and an acyclic build edge; exit 0 |

## `topospec graph`

```console
topospec graph --spec fixtures/b10x/ecosystem.yaml --view build --format mermaid
```

`--spec`, `--view` and `--format` are each required once; `mermaid` is the one format of a view.
`--format parts-links` takes no view and writes the whole topology as parts and links
([`projection.md`](projection.md)). The command
loads and resolves the file as `topospec validate` does and prints the projection on stdout; exit
0, also when the projection has a cycle, since a rendering is no check. Bad arguments, an unknown
view or format, and a file with findings exit 2; output that cannot be written exits 4. A file
with a system in a state its lifecycle does not hold, or with an assessment its ecosystem does not
declare, is such a file: it exits 2 with the lines `topospec validate` prints for it
(`TS-LIFECYCLE-STATE`, `TS-ASSESSMENT-NAME`, `TS-ASSESSMENT-READING`; [`format.md`](format.md)
"Declared lifecycle", design § 22 R30 (4)), and nothing is rendered.

The rendering is a mermaid flowchart, `flowchart LR`, then one node line per node in label byte
order, `n<i>["<label>"]` with `<i>` its position, then one `n<s> --> n<t>` line per edge in byte
order of source, then target, each indented by four spaces and ended by a line feed. The label is
the node's label above, the ID alone for a system: neither an ID nor an endpoint kind holds a
character mermaid would need escaped (`format.md`), a name may.
`fixtures/b10x/generated/build.mmd` is this rendering of the b10x fixture; a test compares the
command's output with it byte for byte.
