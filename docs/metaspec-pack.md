# topospec as a MetaSpec pack

[MetaSpec](https://github.com/beyond10x/metaspec) reads topospec as a specification pack: the blocks
of [`../spec/`](../spec/) in their numbered layers, the KPI catalogue
[`../kpis/catalogue.yaml`](../kpis/catalogue.yaml) and the b10x topology as a parts/links document,
the projection [`../fixtures/b10x/generated/b10x.topospec-graph.yaml`](../fixtures/b10x/generated/b10x.topospec-graph.yaml)
([`projection.md`](projection.md)). MetaSpec keeps the manifest of each pack it knows in its own
repository; until it adds topospec's, topospec carries the draft
[`../ci/pack-manifest.yaml`](../ci/pack-manifest.yaml), passed with `--manifest` (the MetaSpec
owner's answer 7 in [`design/metaspec-pack-answers.md`](design/metaspec-pack-answers.md)). Decisions:
design § 22 R13, R17 and R19.

topospec's own gate does not run MetaSpec. A Rust test (`crates/topospec-core/tests/pack_manifest.rs`)
holds the manifest's `documents` section to the rules below, and the recorded check
[`pack-check.json`](pack-check.json) to a valid pack that counts what the pack holds now.

## Build MetaSpec

Tag 0.2.0 has no released binaries; build it from source. Where builds go through a shared build
pool, run the command through it.

```console
cargo install --locked --git https://github.com/beyond10x/metaspec --tag 0.2.0 metaspec
```

`metaspec pack check` and `metaspec docs build` compile the blocks with `ess specify compile`, so
`ess` is on `PATH`, at the release [`../spec/ess-inputs.yaml`](../spec/ess-inputs.yaml) requires.
Neither command runs a tool of the pack: the manifest names none yet (story `pack-tool`), so no
`metaspec trust` is needed.

## Run it over topospec

From the root of this repository, which is the pack directory:

```console
metaspec pack check --manifest ci/pack-manifest.yaml --pack .
metaspec pack check --manifest ci/pack-manifest.yaml --pack . --json > docs/pack-check.json
metaspec docs build --manifest ci/pack-manifest.yaml --pack . --out target/metaspec-docs
```

`pack check` loads the pack and prints its counts: 9 blocks in 7 layers, 19 KPIs, 1 document in 1
class, no tool, 0 errors and 0 warnings. With `--json` it prints `metaspec-pack-check/1`;
[`pack-check.json`](pack-check.json) is that output over the manifest as committed, recorded by hand
whenever the manifest or the pack changes (story `pack-tool` refreshes it with the `tool`
section). It holds no path. A Rust test compares the record with the pack: its block count
and layer list (number, name and blocks of each layer) with `spec/`, its KPI count with
`kpis/catalogue.yaml`, its class and document counts with the manifest's classes and the files
their globs match, and the counts this page quotes with the same. A record that differs is stale:
the gate fails until it is recorded again (R19 (6)). Its name does not start with `metaspec`:
MetaSpec's pack-directory check refuses a pack directory that holds a file named
`metaspec*.yaml`, `metaspec*.yml` or `metaspec*.json` (R13 (4)).

`docs build` writes the pages of the docs site to the directory `--out` names, which MetaSpec owns:
it removes a file there that it did not write and refuses a directory that holds other files, so
give it a directory of its own (under `target/`, which git ignores). It writes, for the pack, one
page per block of `spec/` (9), the layer map, the KPI catalogue, the planned blocks, the index of
the document class `ecosystem`, one page for the b10x projection and one focus page per part of it
(6): 21 pages.

## The document class

The `documents` section of the manifest holds one class, `ecosystem`:

| key | value | why |
|---|---|---|
| `paths` | `[fixtures/b10x/generated/*.yaml]` | the committed projections; `*` does not cross a slash, and every file it matches is a `topospec-graph/1` document (MetaSpec 0.2.0 refuses a `formats` key, so the glob alone selects) |
| `shape` | `parts-links/1` | the projection is MetaSpec's shape (answer 1) |
| `name` | `ecosystem` | the projection's name key, the ecosystem's name |
| `contain` | `{in: in}` | a capability or contract sits in the system its `in` names |
| `ignore` | `[source]` | `source` holds the digest of the topology; MetaSpec has no use for it, and without `ignore` it would be an `unread_key` finding |
| `views` | `build`, `contracts`, `runtime`, `lineage` | one view per edge family, below |

Each edge type the projection emits is carried by exactly one view, so no link falls to an
implicit `all` view. A Rust test reads the edge types from the model (`EdgeType::ALL`, the type of
a link's `carries`) and from `spec/` (the closed set `topospec.shared.EdgeType` of § 7), and fails if
the two sets differ, if a type is in no view or in two, or if a link of the committed projection
carries a type no view carries (R19 (5)):

| view | layout | edge types |
|---|---|---|
| `build` | `rows`, the systems collapsed by `layer` (`collapse.groups`, answer 2), below | `build_depends_on`, `test_depends_on`, `contains` |
| `contracts` | `nested`, each capability and contract inside its provider | `uses_contract`, `requires_capability`, `provides_capability`, `realizes`, `governed_by` |
| `runtime` | `rows` | `runtime_calls`, `publishes_event`, `subscribes_event`, `deploys_on` |
| `lineage` | `rows` | `supersedes`, `generated_from` |

A `rows` view draws a part's row from the layer of its block, and every system has the block
`system`, so the systems share one row; the build view therefore groups them by the part field
`layer` until MetaSpec keys a row on a part field (draft `story:rows-by-field`).

MetaSpec 0.2.0 keeps a group of one part a plain part, with no box. So the build view draws
one box per `layer` that holds two or more systems; a layer with one system shows that system
without a layer box (R19 (3)). In the b10x projection that is a box for `semantics` (CloudSpec,
ESS) and one for `execution` (Slot, Weft), and `b10x:substrate` (`primitives`) and `b10x:cortex`
(`composition`) drawn bare, with no layer shown for them. A Rust test
(`crates/topospec-core/tests/pack_manifest_adversary.rs`) applies MetaSpec's group rule to the
manifest and the projection and holds the result to this rule.

An end that is no
part (`<kind> <id>`, [`projection.md`](projection.md)) is drawn as a ghost end (answer 4).
