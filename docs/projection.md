# The parts/links projection `topospec-graph/1`

MetaSpec draws a document of one file, with `parts` as a mapping, `links` as a list with
plain-string ends, and a text name key. The authored `topospec/0.1` topology ([`format.md`](format.md))
is lists, mapping ends and several files (design [`design/topospec-v0.1.md`](design/topospec-v0.1.md)
§ 22 R12). It stays the source of truth; `topospec graph --format parts-links` writes a projection of
it in MetaSpec's shape (design § 13; the MetaSpec owner's answer 1 in
[`design/metaspec-pack-answers.md`](design/metaspec-pack-answers.md)). Code:
`crates/topospec-core/src/project.rs`. Decisions: design § 22 R16.

```console
topospec graph --spec fixtures/b10x/ecosystem.yaml --format parts-links
```

`--spec` and `--format` are each required once; `--format parts-links` projects the whole topology
and refuses `--view` (exit 2). The file loads and resolves as `topospec validate` reads it; a file
with findings exits 2 with them on stderr, and output that cannot be written exits 4. A build cycle
is no reason to refuse: a projection is no check.

[`../fixtures/b10x/generated/b10x.topospec-graph.yaml`](../fixtures/b10x/generated/b10x.topospec-graph.yaml)
is the projection of the b10x fixture, written by the command above. Tests compare it byte for
byte with a fresh projection: one through the library, and through the command with the file named
by a relative, a `./`-prefixed and an absolute path from several directories.

## The document

The keys, in this order:

| key | value |
|---|---|
| `format` | `topospec-graph/1` |
| `ecosystem` | the ecosystem's `name`, or its ID when it has none; MetaSpec's name key |
| `summary` | the ecosystem's `purpose`; absent when it has none |
| `source` | `digest`, the digest of the merged topology that `topospec validate --digest` prints (§ 22 R12 (3)) |
| `parts` | every system, capability and contract, keyed by ID, in byte order of the IDs |
| `links` | one link per relationship, in byte order of the relationship IDs |

The document holds no path. The digest identifies the topology, so the bytes do not depend on how
`--spec` names the file (relative, `./`-prefixed or absolute) or on the directory the command runs
in, and no local path reaches a committed projection.

A policy ([`policy.md`](policy.md)) is neither a part nor a link: the projection draws parts and
links. The digest is the digest of the whole topology, policies included, so a changed policy
changes `source.digest` and nothing else.

### Parts

A part is a mapping: `block`, then for a capability or contract `in`, then the part's fields in
the order of the model, each absent when the authored file leaves it absent.

| block | `in` | fields |
|---|---|---|
| `system` | none | `name`, `kind`, `domain`, `layer`, `lifecycle`, `owner`, `purpose`, `bindings` |
| `capability` | the system that provides it | `context` |
| `contract` | the system that provides it | `kind`, `stability`, `reference` |

A system's capabilities and contracts are parts of their own, inside their provider through `in`
(MetaSpec's `contain: { in: in }`). A binding is no part: `bindings` is the list of the system's
bindings, each `id`, `kind`, `locator`, in byte order of the IDs, `[]` for a system with none. An
alias is no part either.

### Links

A link is `from`, `to`, `carries` (the edge type), `status` (absent when the relationship has
none) and `relationship`, the relationship's own TopoSpec ID (§ 22 R9). Its `justification` is not
carried; the relationship ID addresses it in the authored file.

An end that names a part of its own endpoint kind is that part's ID: a `system` end, after the
alias that names it resolves to its system, and a `capability` or `contract` end. Every other end is
not a part and is written `<kind> <id>`, as [`graph.md`](graph.md) labels a node: an `authority`,
`infrastructure` or `artifact` end, which belongs to another specification, for example
`artifact demo:alpha`, and a capability or contract that is not drawn as a part. No ID holds a space,
so such an end is the key of no part, even when its ID is also a part's ID (an artifact
`demo:alpha` beside the system `demo:alpha`, which `TS001` allows), and MetaSpec draws it as an
outside end, a ghost end (answer 4).

## Link IDs

MetaSpec gives a link no ID of its own (answer 5). It derives one from the link's text,
`<from>-><to>:<carries>`: the first link with a given text takes that text, and the n-th link with
the same text, counted in the order of `links` from 1, takes the text and `#<n>`, so the second is
`#2` and the third `#3`. Every consumer uses this derived ID: a MetaSpec finding about a link names
it as `link:<derived ID>`.

Two relationships of one type between the same two ends share a text, for example

| relationship | derived link ID |
|---|---|
| `demo:r2` | `demo:a->demo:b:build_depends_on` |
| `demo:r3` | `demo:a->demo:b:build_depends_on#2` |

`links` is sorted by relationship ID, so the derived IDs do not depend on the order of the authored
files, and an unchanged topology keeps its link IDs. A relationship added or removed before
another of the same text renumbers the later ones. `topospec_core::project::derived_link_ids`
computes the IDs of a list of links, and `GraphDocument::link_ids` maps each relationship ID to its
derived link ID. No ID and no endpoint kind holds `->`, `#` or `?` (`TS-ID-CHARS`, § 22 R9, R11), so
a derived ID splits back into its ends without ambiguity, `artifact demo:alpha` included.
