---
format: aep.planning-md/3
id: review-result:scope-round-1
kind: review-result
status: active
title: Scope critic, round 1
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

- story:cargo-evidence — its Context cites § 6.6 "unattributable artifacts are reported ambiguous", but Scope records only dependencies "that map to another system", so an unmapped or ambiguous dependency is dropped without a record and epic M3's "report ambiguous and unresolved mappings" is narrowed silently; add an ambiguous/unresolved list to the coverage section and the acceptance — .engineering/planning/epic/m3-observed-topology.md:15
- story:build-graph — design § 18.1 "render a graph and conformance report" is claimed only for the synthetic `fixtures/graph/` file (acceptance renders "the valid fixture"), and the story does not depend on `story:slice-fixture`, so no item renders a graph of the six modelled b10x systems; add that rendering to the acceptance and the dependency — docs/design/topospec-v0.1.md:630
- story:model-spec — it counts "13 edge types of § 7 as a closed enumeration", but the § 7 table has 13 rows holding 14 types (`publishes_event` / `subscribes_event` share a row), so the enumeration as written can silently drop `subscribes_event`; say 14 or list the types — docs/design/topospec-v0.1.md:182
- story:workspace-and-gate — the "no IO" `topospec-core` is claimed in Scope, but epic M2's checked promise "a test lists the dependency tree and fails on [a network-IO dependency]" has no home in this story or any other, and `story:github-inventory` relies on that boundary; add the dependency-tree test to this story — .engineering/planning/epic/m2-semantic-mvp.md:41
- story:workspace-and-gate — the CI path-list skip for planning/prose-only pull requests and the `plan validation` step are in neither epic:m2-semantic-mvp's Scope nor design § 18, so they have no parent sentence to trace to; add them to the epic's Scope or trace them to the organization rule the story cites — .engineering/planning/story/workspace-and-gate.md:31

What I read: 18 artifacts. I ran `aep plan artifact list`, `graph` and `show` for the five epics, the 12 stories and `vision:topospec`, then read design §§ 7, 10.2, 12.2, 18, 18.1, 20 and 22. From § 18.1 I extracted 8 promises: six systems, real repositories and Cargo packages, reviewed policies, pinned evidence, graph and conformance report, invalid edge rejected in CI, relocation. I traced all 8 to a story. The graph render is traced only in part (second finding).

What I could not establish:
- M0's vocabulary decision (epic acceptance bullet 3, design § 18 M0 exit "agreed vocabulary") and its § 20 item 9 catalog manifests are not in `story:foundation-review`. I took them as deliberately filed later per your note, so they set no verdict. A line in that story saying so would make the omission a recorded decision.
- The second workspace-and-gate finding is a judgement call: the path-list skip comes from the organization's AGENTS.md rules, not from the epic.
- Out of my lane: whether `task check` can fail the step over 120 s, and whether the 256-case property test fits in 60 s (acceptance critic). The depends_on chain `slice-fixture` → `load-and-resolve` and the M1 → M0 dependency (design critic).

```findings
- file: .engineering/planning/epic/m3-observed-topology.md
  line: 15
  category: scope
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "story:cargo-evidence cites § 6.6 ambiguous reporting in its Context but its Scope observes only dependencies that map to another system, so unmapped or ambiguous dependencies are dropped and the M3 promise to report ambiguous and unresolved mappings is silently narrowed; add the list to its coverage section and acceptance"
- file: docs/design/topospec-v0.1.md
  line: 630
  category: scope
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "story:build-graph renders a graph only of the synthetic fixtures/graph file and does not depend on story:slice-fixture, so the § 18.1 promise to render a graph of the six modelled systems has no item that claims it"
- file: docs/design/topospec-v0.1.md
  line: 182
  category: scope
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "story:model-spec says 13 edge types of § 7 but the table has 13 rows holding 14 types (publishes_event and subscribes_event share a row), so the closed enumeration can silently drop one"
- file: .engineering/planning/epic/m2-semantic-mvp.md
  line: 41
  category: scope
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "the M2 acceptance that a test lists the core crates' dependency tree and fails on network IO is claimed by no story; story:workspace-and-gate states topospec-core has no IO without the test, and story:github-inventory relies on the boundary"
- file: .engineering/planning/story/workspace-and-gate.md
  line: 31
  category: scope
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "the CI path-list skip for planning and prose-only pull requests and the plan validation step trace to no sentence of epic:m2-semantic-mvp or design § 18, so they are reach beyond the parent unless the epic Scope or the cited organization rule is named as their source"
```
