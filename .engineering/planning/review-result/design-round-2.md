---
format: aep.planning-md/3
id: review-result:design-round-2
kind: review-result
status: active
title: Design critic, round 2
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

epic:m1-inventory — the epic-level `depends_on` added in round 1 closes a cycle: M1 needs epic:m2-semantic-mvp first, but story:build-graph, a child of M2, needs M1's story:slice-fixture first, so neither epic can finish before the other. Replace `depends_on: epic:m2-semantic-mvp` with `depends_on: story:load-and-resolve`, which is the validator the M1 acceptance reads. The epic-to-epic edge is then dropped. The walked cycle is epic:m1-inventory, epic:m2-semantic-mvp, story:build-graph, story:slice-fixture, epic:m1-inventory. — .engineering/planning/epic/m1-inventory.md:10, .engineering/planning/story/build-graph.md:11, aep plan artifact graph

Round-1 check: all four findings are fixed in the artifacts.
- **story:model-spec:** it now has `depends_on: story:workspace-and-gate` (model-spec.md:11). The `spec` step in `Taskfile.yml` sits in model-spec (model-spec.md:44). workspace-and-gate has no spec-validation step.
- **story:boundary-policies:** its acceptance names `topospec validate --strict` and the policy code (boundary-policies.md:43-44, 53-54). conformance-report reuses it through `policy.rs` (conformance-report.md:37-38).
- **epic:m1-inventory and epic:m3-observed-topology:** the edges to epic:m2-semantic-mvp and epic:m1-inventory are in the graph. The M1 edge to M2 is what causes the cycle above.

What I read: 18 artifacts (5 epics, 13 stories, plus vision:topospec and review-result:design-round-1). Commands: `aep plan artifact list`, `relations`, `show` on `review-result:design-round-1`, `graph`, `validate` (valid) and `waves` (8 waves, the 10 collisions are all ordered by edges). I read every story and epic body with `cat -n`.

What I could not establish:
- I walked all declared edges, including epic-level and `decomposes` edges. The only needs-first cycle is the epic-level one above. The story graph is acyclic and not a single chain.
- I traced about 20 acceptance reads to a producer in the set. All have an edge, direct or transitive, except the epic-level M1 to M2 read, which is recorded but creates the cycle.
- Out of my lane (scope): epic:m1-inventory's acceptance reads `fixtures/b10x/inventory.json` and an `--inventory` flag on `topospec validate`, and no story produces either. This was raised in round 1 and still holds.
- Out of my lane (scope): epic:m4-boundary-governance lists contract access and exceptions (TS015), and no story covers them.
- Out of my lane (parallel-safety or scope): story:boundary-policies puts policies in `fixtures/b10x/policies/` but does not say how `fixtures/b10x/ecosystem.yaml` (owned by story:slice-fixture) references them. story:invalid-edge-in-ci's `topospec validate --strict --spec fixtures/b10x/ecosystem.yaml` needs that link.
- Out of my lane (acceptance): story:ci-path-skip (`tests/prose_paths.rs`) and story:invalid-edge-in-ci (`tests/negative.rs`) add separate test files. This conflicts with the one-binary-per-crate `tests/main.rs` rule that story:workspace-and-gate states.

```findings
- file: .engineering/planning/epic/m1-inventory.md
  line: 10
  category: design
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "the epic-level depends_on epic:m2-semantic-mvp closes a cycle (epic:m1-inventory, epic:m2-semantic-mvp, story:build-graph, story:slice-fixture, epic:m1-inventory) because story:build-graph, a child of M2, depends_on story:slice-fixture of M1; replace it with depends_on story:load-and-resolve, the validator the M1 acceptance reads"
```
