---
format: aep.planning-md/3
id: review-result:scope-round-3
kind: review-result
status: active
title: Scope critic, round 3
relations:
- reviews: epic:m0-foundation-review
- reviews: epic:m1-inventory
- reviews: epic:m2-semantic-mvp
- reviews: epic:m3-observed-topology
- reviews: epic:m4-boundary-governance
- reviews: story:foundation-review
- reviews: story:model-spec
- reviews: story:workspace-and-gate
- reviews: story:load-and-resolve
- reviews: story:build-graph
- reviews: story:slice-fixture
- reviews: story:relocation-change
- reviews: story:github-inventory
- reviews: story:cargo-evidence
- reviews: story:boundary-policies
- reviews: story:conformance-report
- reviews: story:invalid-edge-in-ci
revision: 1
---
approve

What I read: 27 artifacts (`aep plan artifact validate` prints "valid"). I ran `aep plan artifact graph`, `kinds` and `relations`, and `show` for the five epics, the 13 stories, `vision:topospec`, `review-result:scope-round-1` and `review-result:scope-round-2`. I also read design §§ 6.2, 8, 16, 18.1 and 22, and checked `docs/design/m0-foundation-review.md` for its § 6 heading.

I extracted 8 promises from § 18.1 and traced all 8 to a story. From the five epics' Scope and Acceptance bullets I extracted about 30 promises. I traced all of them to a story or to a part the epics file later. The epic bodies and the project owner's brief say the stories cover the § 18.1 slice only.

Round-2 fixes, each checked against the current bodies:
- **`story:cargo-evidence`:** registry dependencies are now recorded as unexamined (Scope bullet 3, "Registry dependencies (no git or path source) are recorded as unexamined too"). This lands the M3 line "registry and feature conditions reported as unexamined" (`.engineering/planning/epic/m3-observed-topology.md:26-28`).
- **`story:invalid-edge-in-ci`:** the Rust test now asserts that `topospec validate --strict` and `topospec check --strict` each exit 1 with TS004. This claims the `check --strict` half of the M4 acceptance, and the test runs in CI under `task check`.
- **`story:load-and-resolve`:** `TS-INPUT-SIZE` is gone from the rejection table. The six remaining codes trace to epic M2's list of rejections and to §§ 6.2 and 8 (`TS-ALIAS-AMBIGUOUS` comes from § 6.2, "Alias resolution must reject ambiguity and cycles").
- **`story:foundation-review`:** Scope bullet 6 now says "Design § 22: a row recording the agreed vocabulary, pointing at § 6 of the review". This claims the M0 vocabulary-row acceptance, and the review document has a "## 6. Vocabulary" section.

I found nothing the fixes broke:
- **Overlaps:** no two stories claim one outcome.
- **Reach beyond the parent:** no story reaches beyond its parent.
- **Round-1 fixes:** all of them still hold.

What I could not establish:
- **Misquote of the parent:** `story:workspace-and-gate` Context says "Epic M2: the core does no network IO, held by a test", but epic M2 says only "pure core (no network IO)" (`.engineering/planning/epic/m2-semantic-mvp.md:24`). The test still traces to that line, so it sets no verdict. It is the same note I made in round 2.
- **Per-adapter coverage:** epic M3's "which adapters observed it" is carried only by the Cargo coverage section. For GitHub it follows from "one observation per repository binding". I took the rest as filed later.
- **Out of lane, design:** `story:model-spec` defers Layer to "the story that first needs it", and `story:boundary-policies` uses the § 9.3 layer matrix without listing a `spec/` file.
- **Out of lane, acceptance:** whether `check --strict` on the negative fixture exits 1 and not 3 when observations are absent. `story:conformance-report` makes a system with no observation UNKNOWN (exit 3). The 256-case property test in 60 s is also theirs.

```findings
[]
```
