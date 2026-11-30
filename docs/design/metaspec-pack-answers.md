# Answers of the MetaSpec owner to the pack questions

Received 2026-11-30 through the owner of this project, for the seven questions TopoSpec put to
MetaSpec before it becomes a MetaSpec pack. Story names are MetaSpec's planning items; paths are in
the `metaspec` repository unless they start with `spec/` or `ci/`. What TopoSpec takes from them
is in [`topospec-v0.1.md`](topospec-v0.1.md) § 22 R13.

## 1. A projection as the document

**Question.** May the document MetaSpec draws be a projection of the authored declarations, in the
parts/links shape and under TopoSpec's own format name, or must the authored file be the document?

**Answer.** A projection is fine. A document class reads any committed file of the pack through
the manifest, and findings point at the lines of the projection.

## 2. Rows by a part field

**Question.** The layers of the systems (semantics to experience) are a part field, and a `rows`
view keys only on the layer or family of a part's block. Is a row key by part field planned?

**Answer.** It was not planned. It is filed as the draft `story:rows-by-field`. Until it lands, a
view groups by the field with `collapse.groups`, one box per layer.

## 3. A three-valued outcome

**Question.** TopoSpec's verdict UNKNOWN (exit 3) and its excepted findings have no field in
`metaspec-findings/1`. Will a new version or an optional key come?

**Answer.** No version is planned. The draft `story:finding-outcome` adds an optional key, so
`metaspec-findings/1` documents keep their meaning. Until then, rules that could not run go in
`not_run` and excepted findings are reported with `gate: false`.

## 4. Ends outside the document

**Question.** Endpoints that belong to other specifications (authority, infrastructure, artifact)
and capability or contract ends that are no part are drawn as ghost ends. Is a reference across
documents or packs planned?

**Answer.** Inside one pack, a part may nest a document (`story:graph-nested-expand`). Across
packs, `story:placement-overlay` stays a draft. Ends outside the document stay ghost ends
meanwhile.

## 5. Link ids

**Question.** A link has no id of its own, only `<from>-><to>:<carries>` with `#n` by document
order, so a relationship's own ID is a field no finding can address. Are stable link ids planned?

**Answer.** Filed as the draft `story:link-id-field`: a document class names the field a link
takes its id from. Until then link ids are derived, and they move only when the order of the
document moves.

## 6. Size

**Question.** TopoSpec targets 1,000 systems and 20,000 edges (design § 16). Is a drawn document
expected to scale to that, or is a collapsed view the default for a large one?

**Answer.** Drawing 1,000 parts and 20,000 links has not been measured. A large document uses
`collapse`. `story:graph-viewport` is in progress, and `story:graph-predicates` targets 1,000
nodes and 20,000 edges under 5 s.

## 7. The binary and the manifest

**Question.** How is `metaspec` obtained for an acceptance run of TopoSpec, and may TopoSpec carry
a draft manifest meanwhile?

**Answer.** Tag 0.2.0 has no released binaries; build it from source:
`cargo install --locked --git https://github.com/beyond10x/metaspec --tag 0.2.0 metaspec` (or
`--rev 33af574` for the main branch). TopoSpec keeps its draft manifest at `ci/pack-manifest.yaml`
and passes it with `--manifest`. When the draft exists, MetaSpec is told, and it adds
`packs/topospec.yaml` on its side.
