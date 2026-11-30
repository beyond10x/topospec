# Answers of the MetaSpec owner to the M0 questions

Received 2026-11-30 through the owner of this project, for the questions in [`m0-foundation-review.md`](m0-foundation-review.md) § 4. Paths are in the `metaspec` repository. What TopoSpec takes from them is in [`topospec-v0.1.md`](topospec-v0.1.md) § 22 R9.

Paths are relative to the repository root. The merge is staged, and the conflict markers are only in `web/ui/src/GraphView.tsx` and `web/ui/src/styles.css`. I cite the merged working tree for the Rust, schema and design files. The `nests` lines in `graph.rs`, the graph schema and design D460–D469 exist only in that merged tree, not in HEAD, so HEAD's `graph.rs` line numbers sit 5 lower after the first change. The planning store reads the working-tree story files, and several of them are stale (see Q6 and Q7).

## 1. `:` in ids, link id parsing, id grammar

**Answer.** A part id may contain `:`, because nothing parses a part id and no id grammar exists. A link id is built by string formatting and is never parsed back as a whole. The only text parse is the journey-step fallback `step_ends`, and a `:` in the `to` end or a `->` in the `from` end breaks it.

- **Part ids.** The part id is the YAML key under `parts` (`crates/metaspec-core/src/graph.rs:818`). The schema says only `string, minLength 1` (`schema/metaspec-graph-1.schema.json:21`).
- **Link ids.** The id is `format!("{from}->{to}:{carries}")`, with `?` for a missing end or name. The n-th repeat gets `#n` appended (`graph.rs:881-884`). Links added through `refs` share the same repeat counter (`graph.rs:915-925`). The documented form is at `schema/metaspec-graph-1.schema.json:40` and `design/metaspec.md:1132-1136`.
- **Finding subjects.** `Finding::subject()` strips `part:` first, then `link:`, and takes the remainder whole (`crates/metaspec-core/src/tool.rs:261-269`). `part:b10x:weft` therefore reads back as part `b10x:weft`. The schema pattern is `^(part:.+|link:.+|document)$` (`schema/metaspec-findings-1.schema.json:21`).
- **Matching.** A link finding matches the graph by exact string equality (`crates/metaspec-core/src/adapter.rs:836-841`). The adapter first rewrites a trailing `:` to `:?` (`adapter.rs:819-829`).
- **`step_ends`.** It splits at the first `->`, then at the first `:` after it (`graph.rs:65-69`, `graph.rs:159`). With `to` = `b10x:rest`, the parsed end is `b10x`. This only matters for a step that is not an exact link id. An exact id match is tried first (`graph.rs:151-157`, D217 at `design/metaspec.md:2973-2977`).
- **`->` breaks the classifier.** A pack's `subject: { link_when_contains: "->" }` (`packs/cloudspec.yaml:146,151`, `packs/orgspec.yaml:66`, `packs/agenticspec.yaml:60`; code at `adapter.rs:807-813`) classifies any id containing `->` as a link. A part named with `->` would get a `link:` subject, miss the lookup, and `unknown: document` would demote it to a document finding (`adapter.rs:841-848`).
- **`#`.** `#` has meaning only as the repeat suffix. Link ids are not injective: a link whose `carries` is `x#2` collides with the second repeat of `x`. A part named `?` collides with the missing-end placeholder. Part ids containing `->` or `:` make `<from>-><to>:<carries>` ambiguous. No code detects these collisions.
- **Other uses of `#`.** `#` becomes `~23` in view keys (`design/metaspec.md:2088-2094`). Tunability rows are written `<document>#<subject>:<path>` (`design/metaspec.md:2717`).

**Not decided:** an id grammar, a reserved-character list, or a collision check.

## 2. Stable link id and attributes

**Answer.** No. A link has no id of its own, only the derived one. A link's other keys go into `fields` and are kept, but findings address a link only through its derived id.

- **Link fields.** `from`, `to`, `carries`, `fields` (every other key, so `status`, `scope` and `optional` would land there), `added_by` and `markers` (`graph.rs:97-115`, schema `schema/metaspec-graph-1.schema.json:36-50`).
- **A written `id` key.** It would end up in `fields.id` (`graph.rs:888-900`) and not affect the id.
- **`added_by`.** It is the `refs` entry's `field`, absent for links written in `links` (`graph.rs:109-112`, `graph.rs:924`).
- **`#n` numbering.** It follows document order, so inserting an earlier repeat renumbers the later ones.
- **Patches.** `remove_link` names the link by this derived id (`schema/metaspec-patch-1.schema.json:89-97`; D7 at `design/metaspec.md:1393-1394`).
- **Selection.** Views select links only by `carries` name or prefix. A link field cannot select links (`design/metaspec.md:2217-2235`; the `where` doc at `crates/metaspec-core/src/manifest.rs:501-520` says "parts").

**Not decided:** a link `id` key, a link status, or an optional or scope attribute that findings address. No open story mentions one.

## 3. References into another document or pack

**Answer.** Not planned as a part-level reference. Today `extends` names a pack, `refs` names parts of the same document, and `nests` names another document of the same pack by digest.

- **`extends`.** It names a public pack. The blocks, kpis and tool are inherited, and `documents` are not (`schema/metaspec-pack-1.schema.json:26-29`).
- **`refs`.** A part field whose values name parts, each text making a link from the holder (`crates/metaspec-core/src/manifest.rs:364-387`; reader at `graph.rs:704-746`).
- **`nests`.** It is merging now. The class names a part field holding `sha256:<digest of the document's bytes>`, the graph part carries `nests`, and the scene box carries `nested` (D460-D469, `design/metaspec.md:3535-3600`; `manifest.rs:389-396`; graph schema line 29). The digest is looked up in the pack's own documents. An unknown digest draws a plain box with the non-gating finding `nest_unknown` (D464). The depth cap is 3 and cycles are cut (D465).
- **`story:placement-overlay` (draft, "to be refined").** The manifest would map a placement file of one pack's document to another's parts. The same-id rule is stated there and the cross-unit link roll-up is open. It has no acceptance criteria yet.
- **`story:graph-paired-layers` (active).** A host-supplied pair map in the UI, with no format change (P2, P5: a link pairs by identical link id only).
- **`story:graph-variant-diff`.** It compares by `Link.id` as is (decision H).
- **`story:document-links`.** `links: [{title, href}]` are page URLs, not part references (D327-D329).

**Not decided:** any part-level `doc#part` or pack-qualified reference syntax.

## 4. UNKNOWN and "excepted" in findings

**Answer.** Neither exists. There is an undecided gap between a per-finding "rule not run" and a tri-state `valid`. `valid` and `gate` are booleans, and a new optional key would keep version 1 by the repository's practice.

- **Schema.** `valid` is a boolean and required (`schema/metaspec-findings-1.schema.json:8,11`). `gate` is a boolean and required (line 20). `additionalProperties:false` applies at the top level and per finding (lines 7, 16).
- **Nearest existing "unknown".** An optional per-finding `not_run: true` (schema lines 23-27; adapter `not_run_findings` at `adapter.rs:728-760`).
  - It is non-gating and about the document, and it never makes a document invalid.
  - The page and rules page list it separately (`design/metaspec.md:482-495`, D at `2773-2792`).
  - It was added with "the version unchanged".
  - `valid` stays two-valued. When the adapter declares no `valid` test, it is `!any(gate)` (`adapter.rs:583-586`).
- **Check-level states.** `CheckState` (ran, no_tool, no_check, not_trusted, timed_out, refused, failed; `tool.rs:313-330`) and `metaspec-score/1` `state` are separate non-boolean outcomes outside the findings format.
- **Version practice.** Additive optional keys keep version 1:
  - the pack manifest (`design/metaspec.md:348-349`),
  - graph `unread` (376-377),
  - scene `weight` and `bend` (D365 at 3490-3491, 3520),
  - `hub`, `focus` and `nested` (389, D466 at 3571-3575),
  - an enum value (2722).
  - D365 notes that the alternative, `metaspec-scene/2`, "is flagged to the owner".
- **Version refusals.** A findings answer in another format string is refused with both versions named (`tool.rs:286-292`; `design/metaspec.md:1195-1196`, 443-446). Changing the type of `valid` or `gate` would break the strict schema, so by this practice it would need `metaspec-findings/2`. A new optional sibling key would not.
- **Unread keys.** A pack tool's answer members that metaspec does not read become `unread_member` findings (`design/metaspec.md:497-503`).

**Not decided:** an UNKNOWN value or an "excepted" status. Nothing in `design/metaspec.md`, `CHANGELOG.md`, `schema/` or the planning store mentions waivers or exceptions.

## 5. Size bounds (target: 1,000 parts and 20,000 links)

**Answer.** No bound on parts, links or scene size exists in the reader, layout or schemas. The "budget" tests bound test time, not document size, and no measurement near the target exists. The largest measured documents are about 100 parts and 200 links.

- **No size caps in code or schema.**
  - The only `maxItems` is the 2-point edge path (`schema/metaspec-scene-1.schema.json:108`).
  - The caps that exist are unrelated: search range `MAX_RANGE` 100,000 (`graph.rs:183`), batch limit 1,000 (`manifest.rs:848`), nesting depth 3 (`crates/metaspec-layout/src/nests.rs:23`), search `BUDGET` 50 and `TIME_LIMIT_SECONDS` 300 (`crates/metaspec-core/src/search/run.rs:29,32`).
- **Time limits.** A pack tool run is killed at `--deadline`, default 30 s (`design/metaspec.md:1195`). The layout has no deadline.
- **Test budget.** A test is killed at 60 s and the test step must end within 120 s (`Taskfile.yml:86`, `AGENTS.md:50-51`, `design/metaspec.md:853-854`).
- **The 1,000 / 20,000 target.**
  - It appears only in `story:graph-predicates` (active): predicates must answer in under 5 s on a generated graph of that size, each test under 60 s.
  - That covers the predicates crate, not the reader, layout or docs build.
- **Measured sizes.**
  - "An architecture of about 100 parts and 200 links" (`design/metaspec.md:2217`; `epic:cloudspec-pack`).
  - 46 parts and 101 links in `nested` drew badly (`story:nested-readable`, draft).
  - 117 cloudspec architecture pages (3476).
  - 545 and 580 focus drawings (3266-3268).
  - 120 regions holding 231 parts across 114 architectures (2882).
- **Complexity, from reading code and not measured.**
  - The default layered `rows` route runs 8 sweep rounds (`crates/metaspec-layout/src/rows.rs:139,535`).
  - The `route: direct` ordering scores every candidate order by testing all pairs of edge curves (`rows.rs:1258-1305`), then tries up to 8 rounds of single-box moves per row (`rows.rs:684-700`).
  - That is quadratic in edges per scoring, repeated for each candidate move.
  - Reader group-building (`graph.rs`, groups loop) and adapter id lookups (`adapter.rs:836-840`, `iter().any` per finding) are linear scans.
  - Readability aids exist (collapsed regions and groups, cards view, a warning when one region holds over 90% of the parts at `crates/metaspec-core/src/pack.rs:1440`) but are not limits.

**Not decided:** a maximum document size, a layout complexity budget, or a performance test at 1,000 / 20,000.

## 6. Grouping by a part field instead of the block's layer

**Answer.** Not in a `rows` view. A row is the layer of the part's block, or the row of its block's family, nothing else. A part field can group parts into collapsed boxes inside one block, or become the block word.

- **`rows`.** `RowsBy` is `layer | family` (`manifest.rs:743-749`; `design/metaspec.md:1144-1147`). `row_key` reads only the block's style (`rows.rs:236-247`).
- **`order`.** It orders bands by their words (layer or family names, or the fixed `BAND_WORDS`) and creates none (`manifest.rs:539-564`; `design/metaspec.md:3221-3262`; `CHANGELOG.md:175-188`).
- **`collapse.groups: [{block, by}]`.**
  - It makes one collapsed box per value of a part field, for parts of that named block outside regions (`manifest.rs:643-660`; `design/metaspec.md:2060-2122`).
  - `by` is a path with `.` joins and list positions, and a list of scalars is a deduplicated set (D350-D359a, `design/metaspec.md:2124-2182`). It was merged, in `CHANGELOG.md:206-222`.
  - It is not a band, and it needs a `block`.
- **`blocks.field`.** It names the part field or fields that carry the block word, with `aliases` (`design/metaspec.md:1885-1935`). A part field such as `layer` could be made the block word. The block must still be a block of the pack, with its layer coming from the numbered `blocks/` directories (`manifest.rs:75`). Otherwise the part lands in "block the pack does not have".
- **Other mechanisms.** `where` selects parts by a field and is scalar-only (`design/metaspec.md:2223-2231`; D355). `contain: { in: <field> }` draws containment regions, where the part named by the field becomes the container in layout `nested`.
- **Store status.** The planning store still lists `story:group-by-path` and `story:rows-band-order` as `active`, though both are in `CHANGELOG.md`.

**Not decided:** bands or rows keyed by an arbitrary part field.

## 7. Open stories that alter `metaspec-graph/1`

**Answer.** Only `story:graph-nested-expand`. The planning store lists it as `active` because the merge is not committed. It adds an optional `nests` on a part, in `schema/metaspec-graph-1.schema.json:29` and `crates/metaspec-core/src/graph.rs`. It keeps version 1 (D466, `design/metaspec.md:3571-3575`).

- **Read-only on the graph.**
  - `story:graph-variant-diff`: it compares `Part`/`Link`, adds scene `change` and a new `metaspec-diff/1`, and depends on nested-expand.
  - `story:graph-predicates` and `epic:graph-library`: consumers only.
  - `story:spec-quality-tunability` and `story:spec-quality-metadata`: they read `graph.rs`.
  - `story:graph-renderer-embed`: it turns graph into scene, as it does today.
- **Draft, not touching the graph schema.** `story:placement-overlay` (pack manifest; `schema/metaspec-pack-1.schema.json`) and `story:nested-readable` (layout only).
- **UI or scene only.** `graph-live-state`, `graph-inactive-parts`, `graph-select-out`, `graph-paired-layers`, `graph-theme-tokens`, `graph-viewport`, `container-member-links`, `focus-wrap-width` and `rows-route-direct`.
- **Pack manifest only.** `document-links`.
- **Merge note.** `nests` also adds `nests` to the pack schema and `nested` to the scene schema (D466).

## 8. Qualifying "pack" and naming today

**Answer.** Partly qualified already, but a collision with agenticspec is not addressed anywhere in the repository. A pack is a repository metaspec loads. metaspec's manifest format is `metaspec-pack/1`, the schema is `schema/metaspec-pack-1.schema.json`, and the files live outside the pack in metaspec's own `packs/<name>.yaml`.

- **Definition.** "A repository that metaspec can load is a pack" (`design/metaspec.md:30-33`; `AGENTS.md:6-11`).
- **Manifest format.** `format: metaspec-pack/1` in `packs/agenticspec.yaml:1`, `packs/cloudspec.yaml:1` and `packs/orgspec.yaml:1`. The schema `$id` and title are `metaspec-pack/1` (`schema/metaspec-pack-1.schema.json:2-4`; `design/metaspec.md:345-351`).
- **Related format names.** `metaspec-pack-check/1` is the output of `metaspec pack check --json`. The CLI verbs are `pack check` and `pack words`.
- **Where the manifest lives.** A manifest is metaspec's (`packs/<name>.yaml`, `fixtures/manifests/`, or a file given at run time) and never a file inside a pack (`scripts/check-pack-dirs.sh:1-12`).
- **Collision.** `packs/` here holds metaspec manifests of agenticspec, cloudspec and orgspec. Nothing in the repository mentions agenticspec's own `packs/` directory or `agenticspec-pack/1`. A search for `agenticspec-pack` returned nothing.

**Not decided:** any rename or qualified spelling of "pack" in prose, CLI verbs or directory names.
