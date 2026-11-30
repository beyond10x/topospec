---
format: aep.planning-md/3
id: review-result:scope-round-2
kind: review-result
status: active
title: Scope critic, round 2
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
needs-revision

- story:cargo-evidence — epic M3 promises "registry and feature conditions reported as unexamined where not resolved", but the story records only feature or target conditions as unexamined and observes only git or path dependencies, so registry dependencies are dropped with no record; add registry dependencies to the unexamined count and the coverage section — .engineering/planning/epic/m3-observed-topology.md:25
- story:invalid-edge-in-ci — epic M4 acceptance is "A fixture with a deliberate invalid build edge makes `topospec check --strict` exit 1, and the CI job fails on it", but the story's Rust test and CI step assert only `topospec validate --strict`, so the `check --strict` half is claimed by nothing; add a `check --strict` exit-1 assertion on the negative fixture, or record the substitution against the epic — .engineering/planning/epic/m4-boundary-governance.md:41
- story:load-and-resolve — the `TS-INPUT-SIZE` rejection (§ 16 input bound) is in neither epic M2's list of rejections nor the § 18.1 slice, so it has no parent sentence to trace to; drop it, or add the input-size bound to the epic's Scope — .engineering/planning/story/load-and-resolve.md:56
- story:foundation-review — epic M0 promises "Design § 22 holds the vocabulary decision: one row, or a link to the section of the review that lists the mapping", but the story claims the vocabulary mapping and records only the option-2 answer in § 22, so the "agreed" half is unclaimed; add the § 22 vocabulary row to Scope — .engineering/planning/epic/m0-foundation-review.md:40

Round-1 check: all five findings landed.
- cargo-evidence now lists unresolved and ambiguous dependencies in its Scope and acceptance.
- build-graph's acceptance names the six systems and the story depends on slice-fixture.
- model-spec says 14 edge types and lists them.
- workspace-and-gate has the dependency-tree test.
- The CI skip is its own story, `story:ci-path-skip`, and epic M2's Scope now names it.

What I read: 19 artifacts. I ran `aep plan artifact graph`, `show` for the five epics, the 13 stories and `review-result:scope-round-1`, and read design §§ 7, 16, 17, 18, 18.1, 20 and 22. I extracted 8 promises from § 18.1 and traced all 8 to a story. I extracted 5 epics' Scope and Acceptance bullets (about 28 promises); the 4 findings above are the ones I could not trace. The rest trace to a story or are named by the epic as filed later. That covers M1's pinned `inventory.json` and coverage report, M4's contract-access predicate and exceptions, and M0's catalog manifests.

What I could not establish:
- `story:workspace-and-gate` Context says "Epic M2: the core does no network IO, held by a test", but epic M2 now says only "pure core (no network IO)" (`.engineering/planning/epic/m2-semantic-mvp.md:22`). The test stays traceable to that line, so it sets no verdict, but the sentence misquotes the parent.
- Epic M0's § 22 row for "items 1 and 2" is recorded in the story only for item 2. Item 1 is the coverage list in the review document. I did not call this a gap.
- Epic M3's coverage "which adapters observed it", per system across both adapters, is carried only by the Cargo coverage section. I took it as part of the later-filed remainder.
- Out of lane: the 256-case property test in 60 s and the `plan` step's behaviour in the gate (acceptance). Several stories edit `validate.rs` and `check.yml` in sequence (parallel-safety).

```findings
- file: .engineering/planning/epic/m3-observed-topology.md
  line: 25
  category: scope
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "epic M3 promises registry and feature conditions reported as unexamined, but story:cargo-evidence observes only git or path dependencies and records only feature or target conditions as unexamined, so registry dependencies are dropped with no record; add them to the unexamined count and the coverage section"
- file: .engineering/planning/epic/m4-boundary-governance.md
  line: 41
  category: scope
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "epic M4 acceptance requires topospec check --strict to exit 1 on a deliberate invalid build edge and the CI job to fail, but story:invalid-edge-in-ci asserts and runs only topospec validate --strict, so the check --strict half is claimed by no story; add that assertion or record the substitution"
- file: .engineering/planning/story/load-and-resolve.md
  line: 56
  category: scope
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "story:load-and-resolve adds a TS-INPUT-SIZE rejection that is not in epic M2's list of rejections or in design § 18.1, so it reaches beyond the parent; drop it or add the input-size bound to epic M2's Scope"
- file: .engineering/planning/epic/m0-foundation-review.md
  line: 40
  category: scope
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "epic M0 promises a design § 22 row holding the vocabulary decision, but story:foundation-review claims the vocabulary mapping and records only the option-2 owner answer in § 22, so the agreed-vocabulary row is claimed by nothing; add it to the story's Scope"
```
