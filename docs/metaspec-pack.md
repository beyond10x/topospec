# topospec as a MetaSpec pack

[MetaSpec](https://github.com/beyond10x/metaspec) reads topospec as a specification pack: the blocks
of [`../spec/`](../spec/) in their numbered layers, the KPI catalogue
[`../kpis/catalogue.yaml`](../kpis/catalogue.yaml), the b10x topology as a parts/links document,
the projection [`../fixtures/b10x/generated/b10x.topospec-graph.yaml`](../fixtures/b10x/generated/b10x.topospec-graph.yaml)
([`projection.md`](projection.md)), three examples of findings as a second document class, and its tool,
`topospec check`, whose findings MetaSpec draws on the parts and links they name. MetaSpec keeps the manifest of each pack it knows in its own
repository; until it adds topospec's, topospec carries the draft
[`../ci/pack-manifest.yaml`](../ci/pack-manifest.yaml), passed with `--manifest` (the MetaSpec
owner's answer 7 in [`design/metaspec-pack-answers.md`](design/metaspec-pack-answers.md)). Decisions:
design § 22 R13, R17, R19 and R24.

topospec's own gate does not run MetaSpec. A Rust test (`crates/topospec-core/tests/pack_manifest.rs`)
holds the manifest's class `ecosystem` to the rules below, and the recorded check
[`pack-check.json`](pack-check.json) to a valid pack that counts what the pack holds now;
`crates/topospec-core/tests/pack_tool.rs` holds the `tool` section, the class `example` and the
recorded render [`metaspec-pack-render.txt`](metaspec-pack-render.txt).

## Build MetaSpec

Tag 0.2.0 has no released binaries; build it from source. Where builds go through a shared build
pool, run the command through it.

```console
cargo install --locked --git https://github.com/beyond10x/metaspec --tag 0.2.0 metaspec
```

`metaspec pack check` and `metaspec docs build` compile the blocks with `ess specify compile`, so
`ess` is on `PATH`, at the release [`../spec/ess-inputs.yaml`](../spec/ess-inputs.yaml) requires.
Neither command runs the tool of the pack; `metaspec render` does, once the pack is trusted
(below).

## Run it over topospec

From the root of this repository, which is the pack directory. Build the CLI first (through the build
pool, where one is used): `pack check` looks for the tool's `run` path, `target/debug/topospec`,
and on a checkout that has not built it the record says the tool is `not_found`.

```console
cargo build -p topospec-cli
metaspec pack check --manifest ci/pack-manifest.yaml --pack .
metaspec pack check --manifest ci/pack-manifest.yaml --pack . --json > docs/pack-check.json
metaspec docs build --manifest ci/pack-manifest.yaml --pack . --out target/metaspec-docs
```

`pack check` loads the pack and prints its counts: 9 blocks in 7 layers, 19 KPIs, 4 documents in 2
classes, the tool `target/debug/topospec` found and not run, 0 errors and 0 warnings; it declares
level L3 (L2 before the tool). With `--json` it prints `metaspec-pack-check/1`;
[`pack-check.json`](pack-check.json) is that output over the manifest as committed, recorded by hand
whenever the manifest or the pack changes. It holds no path. A Rust test compares the record with the pack: its block count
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
each document class (2), one page per document (4), one focus page per part of each (13), the
pack page and the rules page: 33 pages.

## The document class `ecosystem`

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

## The tool

The `tool` section names the pack's tool, `topospec check` ([`conformance.md`](conformance.md)),
and maps its answer `topospec-check/1` to MetaSpec's findings (R24). `run` is
`target/debug/topospec`, a path inside the pack, so the tool is the debug build of the CLI in the
checkout: build it first (`cargo build -p topospec-cli`, through the build pool where there is
one). MetaSpec runs a tool only for a trusted pack, and a changed `tool` section is not trusted
until it is trusted again:

```console
metaspec trust --manifest ci/pack-manifest.yaml --pack .
metaspec render --manifest ci/pack-manifest.yaml --pack . --out target/metaspec-render
```

`render` writes one page per document and prints one line per page;
[`metaspec-pack-render.txt`](metaspec-pack-render.txt) is that output over the manifest as
committed, recorded by hand like `pack-check.json`. The check ran on every document, each against
its own source: the b10x page is valid and lists the two rules not run; the `fail-TS003` page is
not valid and marks its TS003 finding on the link `example:alpha->example:beta:build_depends_on`,
the `fail-TS004` page is not valid and marks its TS004 finding on the link
`upward:kernel->upward:engine:build_depends_on`, and the `pass-layers` page is valid and lists the
two rules not run.

| key of `verbs.check` | value | why |
|---|---|---|
| `args` | `[check, --format, json, --projection]` | MetaSpec appends the document's path; `--projection` checks the projection's source, which `check` finds by the projection's path (R26), so no class needs an entry of its own in `classes` |
| `exit` | `[0, 1, 3]` | PASS, FAIL and UNKNOWN come with an answer; exit 2 does not, and MetaSpec 0.2.0 reads `error` first and reports the check as refused, with the text at `error` |
| `error` | `/error` | the answer of exit 2, `{"error": …}` |
| `valid`, `counts`, `kpis` | `/valid`, `/counts`, `/kpis` | as the answer names them |
| `findings` | `/violations` with `gate` from the entry, `/warnings` with `gate: false` | `rule`, `message` and `subject` from the finding; a `subject` that holds `->` is a link (`link_when_contains`), any other a part |
| `not_run` | `at: /not_run`, `message` (below) | TS006 and TS017 without observations, each a finding about the document that does not gate |
| `ignore` | `[format, ecosystem, verdict, revision]` | the members MetaSpec has no use for; any other unread member would be an `unread_member` finding |

MetaSpec 0.2.0 has no UNKNOWN outcome (the MetaSpec owner's answer 3): an UNKNOWN answer is
valid, with its gaps as warnings (`gate: false`) and the rules that did not run in `not_run`. The
b10x projection is checked without observations, so it is UNKNOWN with TS006 and TS017 not run.

The page of such a document reads "Valid." and, from MetaSpec alone, never says UNKNOWN. The only
text of the page that can say what the answer is, is the finding of each rule not run, so the
manifest sets `not_run.message` to a text that says this finding concerns the whole document and
is not drawn, and that the check's verdict (PASS, FAIL or UNKNOWN, UNKNOWN meaning incomplete
evidence) is the answer's `verdict` member, shown this way until MetaSpec has an UNKNOWN outcome
(answer 3). A Rust test holds the manifest to setting it (R24 (4)).

## The class `example`

The second class, `example`, reads `fixtures/pack/*.topospec-graph.yaml` as `ecosystem` reads the
b10x projection, with one view, `build` (`build_depends_on`, `test_depends_on`, `contains`; layout
`rows`). Each example `<name>.topospec-graph.yaml` is the projection of its own authored topology
`fixtures/pack/src/<name>.yaml`, written by

```console
topospec graph --spec fixtures/pack/src/<name>.yaml --format parts-links
```

| example | ecosystem | what it shows | check without observations |
|---|---|---|---|
| `fail-TS003` | `example` | two systems, `example:alpha` and `example:beta`, that build-depend on each other | FAIL: TS003 on `example:alpha->example:beta:build_depends_on`, the smaller of the two cycle links (R23 (6)) |
| `fail-TS004` | `upward` | the primitives system `upward:kernel` builds on the execution system `upward:engine`, under an enforced layer matrix | FAIL: TS004 (rule `upward:layer-matrix`) on `upward:kernel->upward:engine:build_depends_on` |
| `pass-layers` | `layered` | three systems whose build edges go down the same enforced matrix | UNKNOWN (exit 3): no violation, but not PASS for want of observations; no finding drawn, a valid page with TS006 and TS017 not run. The name says it has no violation, not that its verdict is PASS (R26 (3)) |

`topospec check --projection` finds each example's own source by the projection's path: for
`<dir>/<name>.topospec-graph.yaml` the first that exists of `<dir>/src/<name>.yaml`,
`<dir>/ecosystem.yaml` and `<dir>/../ecosystem.yaml` ([`conformance.md`](conformance.md), R26). So
the class runs the adapter's `args` like `ecosystem`, the manifest has no `classes` entry, and the
class holds any number of examples. A new example is a source under `fixtures/pack/src/` and its
projection beside it, in an ecosystem of its own: a projection checked against a source of another
ecosystem is refused as the wrong source, and one checked against a changed source of its own
ecosystem as stale; both name the file, relative to the working directory, and say that the
lookup found it. The lookup takes `src/<name>.yaml` whenever it exists, so one that does not load
is refused with a line naming it before its diagnostics, even with a valid `ecosystem.yaml` beside
it ([`conformance.md`](conformance.md) has the texts). Rust tests check each example against its own source,
through the library and through the command as MetaSpec runs it, and hold that no two examples
share a source or an ecosystem.
