# M0: foundation review of ESS and MetaSpec for TopoSpec

**Status:** decided 2026-11-30: option A, recorded in
[`topospec-v0.1.md`](topospec-v0.1.md) § 22 R6–R8. Story `story:foundation-review`, epic
`epic:m0-foundation-review`.

Answers design § 20 items 1 and 2: which existing ESS and MetaSpec primitives express the TopoSpec
model, and whether TopoSpec is a MetaSpec pack, an ESS system, both, or an adjacent schema.
Citations are `repository:path:line` in the public beyond10x repositories as read on 2026-11-30.
Repository states read: ess at release 0.97.1 plus 9 commits (installed CLI 0.99.14); metaspec at
release 0.1.0; cloudspec, agenticspec and orgspec at their `main` of 2026-11-29 and 2026-11-30.

## 1. Coverage

| need | ESS | MetaSpec | verdict |
|---|---|---|---|
| stable typed IDs | typed identity and newtype IDs, relations by qualified name inside one system (`ess:docs/design/ess-entity-relations-design-v0.1.md:37-54`) | part ids are document-local (`metaspec:design/metaspec.md:209`) | partial: `b10x:weft` is a string ID |
| cross-specification references | gap: no import between specifications; a consumer copies types and proves the copy by digest (`orgspec:design/building-blocks.md:258-262`) | gap: `extends` names a pack, not a part (`metaspec:design/metaspec.md:209`) | gap |
| typed entities with required fields | entities with required and `Optional<>` fields, struct and newtype invariants (`ess:website/docs/reference/predicates.md:29-31`) | parts carry `block` and free-form `fields` (`metaspec:crates/metaspec-core/src/graph.rs:39-57`) | ESS covers the vocabulary; checking an instance file is the checker's job |
| typed directed edges with attributes | relations are `owns` or `references` over one carrier field (`ess:docs/design/ess-entity-relations-design-v0.1.md:37-54`); an edge with attributes is an entity of its own | `links[{id,from,to,carries,fields}]` (`metaspec:crates/metaspec-core/src/graph.rs:59-75`), link id derived as `<from>-><to>:<carries>` (`metaspec:schema/metaspec-graph-1.schema.json`) | MetaSpec covers it; questions Q1, Q2 below |
| graph predicates: cycles, reachability, layer matrix | gap: no guard over a chain of rows (`orgspec:design/building-blocks.md:558-561`) | gap by rule: "metaspec implements no rule of a pack" (`metaspec:AGENTS.md:31`) | gap; three repositories each hold their own copy (`orgspec:crates/orgspec/src/graph.rs:21,34,56`; `agenticspec:crates/agenticspec-records/src/sq/eval.rs:661`; `cloudspec:docs/layers/composition.md:31`) |
| invariants | entity invariants with `forall` and `exists` over list fields (`ess:website/docs/reference/predicates.md:29`) | none | per entity: ESS; over the whole graph (TS003-TS005, TS009, TS016): gap |
| lifecycle state machine with guarded transitions | `lifecycle: {initial, states, terminal, transitions}` (`metaspec:spec/domains/drafts.yaml:161-170`, an ESS document) | none | ESS covers § 11.1 |
| change operations against a base revision | one command is one outcome; a base per row is expressible; a digest of a whole topology is a gap (`ess:website/docs/reference/predicates.md:421-446`) | `Edit` and `Patch` specified, not built (`metaspec:spec/domains/drafts.yaml:93-118`) | gap; precedents: an atomic patch with a structural check after it (`agenticspec:crates/agenticspec-patch/src/lib.rs:5-9`), `orgspec change` (`orgspec:design/building-blocks.md:438-446`) |
| canonical serialization and digest | digest of the compiled specification only | digest of file bytes (`metaspec:design/metaspec.md:968`) | gap; precedent: SHA-256 of canonical JSON (`agenticspec:crates/agenticspec-patch/src/lib.rs:259-275`) |
| observations with provenance | an observation model of a scanned cluster (`ess:README.md:201-203`) | none | gap for repositories and manifests: an Observation entity is expressible in ESS; collectors and coverage are tool work |
| conformance scenarios and negative cases | `ess verify conform` (synthesize, run, mutate), statuses passed, failed, error, unsupported (`ess:crates/verify/ess-conformance/src/report.rs:47-59`) | none | ESS covers scenarios; no PASS_WITH_EXCEPTIONS or UNKNOWN verdict |
| projections | `ess generate --kind` (docs, site, schema, openapi, asyncapi) and `ess specify graph` (`ess generate --help`, `ess specify graph --help`, CLI 0.99.14) draw the specification, not instance data | a scene and a docs site per pack (`metaspec:design/metaspec.md:236-267`) | a mermaid graph of instance data is a gap |
| a Rust API a validator can call | workspace crates are `publish = false` (`ess:Cargo.toml:61`); reuse through a git dependency or the CLI's JSON | `metaspec-core` is `publish = false` | no shared graph or check crate exists |

## 2. Precedent: how the domain specifications are built

All three are an ESS system and a checker of their own, and metaspec renders their documents:

- orgspec: ESS system `org` in `blocks/`, one domain per block in numbered layers; documents in a
  parts/links YAML checked by `orgspec check --json`.
- cloudspec: ESS system `cloud` in `blocks/`; architecture documents with parts, links and a
  border; `cloudspec check --json`.
- agenticspec: two ESS systems (`spec/`, `blocks/`); architectures as parts/links documents checked
  by `agenticspec sim check --json`. Its own `packs/` directory is not a MetaSpec pack: the word
  "pack" means two things in the ecosystem.

A MetaSpec pack is ESS blocks in numbered layers, a KPI catalogue, parts/links documents and a
checking tool; the manifest lives in metaspec, and metaspec runs the pack's tool through an
adapter (`metaspec:design/metaspec.md:273-325`). Where ESS cannot state a rule, the repository
keeps the rule in its checker and lists what ESS lacks (`orgspec:design/building-blocks.md:550-588`).

## 3. Options for § 20 item 2

| option | gives | costs |
|---|---|---|
| A: ESS system for the nouns, lifecycle and change operations, plus a Rust library and CLI for graph checks, digest and verdicts; documents in the parts/links shape | typed vocabulary, lifecycle, conformance scenarios, the checker where both foundations have a gap, rendering through metaspec | lifecycle and exception rules exist in ESS and in Rust, so they need a test that holds them equal |
| B: MetaSpec pack only | docs, site and studio | a pack is a repository shape, not a rule engine; graph checks have no home |
| C: ESS system only | vocabulary, lifecycle, scenarios | no graph predicates and no checker of an instance file |
| D: adjacent schema with adapters, no ESS | full control of the schema | loses ESS conformance and the precedent; § 19 "entirely new DSL" argues against it |

Recommendation: A. Three sibling specifications already use this shape, and the part neither
foundation provides, graph predicates, is the part the Rust checker holds.

## 4. Questions for the MetaSpec owner

1. Link ids are `<from>-><to>:<carries>`. May a part id contain `:` (as in `b10x:weft`), and how is
   a link id parsed back, including in finding subjects `part:<id>` and `link:<id>`?
2. May a link carry its own stable id and attributes (status, scope, optional) that findings
   address?
3. Is a reference that resolves in another document or pack planned?
4. `metaspec-findings/1` has `valid` and findings with a boolean `gate`. Is there room for a third
   outcome (UNKNOWN: evidence missing) and an "excepted" finding status, and would it be a new
   format version?
5. Is there a size bound for one document and its layout scene? The design targets 1,000 systems
   and 20,000 edges.
6. May a view group parts by a part field (for example `layer`) instead of the block's layer?
7. Which open changes alter `metaspec-graph/1`?
8. Will "pack" be qualified, given the second meaning in agenticspec?

## 5. Catalog manifests in public repositories (§ 20 item 9)

No `ecosystem.yaml` or portfolio manifest was found in a public repository at directory depth 3.
The metaspec pack manifests (`metaspec:packs/*.yaml`) describe packs, not an ecosystem. Per-repository
documentation routing files exist and carry no topology.

## 6. Vocabulary

| TopoSpec | ESS | MetaSpec |
|---|---|---|
| System, Binding, Capability, Contract, Policy, Exception, Observation, Change | entity | part `block` |
| Relationship | entity (it carries attributes) | link |
| lifecycle (§ 11.1) | `lifecycle` | none |
| verdict PASS / FAIL / UNKNOWN / PASS_WITH_EXCEPTIONS | scenario status | `metaspec-findings/1` `valid` and `gate` |
| fixture `fail-<code>` | negative scenario | broken input file |
