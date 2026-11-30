---
format: aep.planning-md/3
id: review-result:design-round-1
kind: review-result
status: active
title: Design critic, round 1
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

story:model-spec — its acceptance "`task check` runs all three" reads the `Taskfile.yml` that story:workspace-and-gate creates, and no depends_on edge runs from it to story:workspace-and-gate; the other half sits in the gate story, whose `task check` includes a spec-validation step over a `spec/` that only story:model-spec produces. Add depends_on story:workspace-and-gate to model-spec and drop the spec-validation step from the gate story's scope, so model-spec adds it. Otherwise the gate's own "task check exits 0" acceptance cannot hold when the gate lands alone. — .engineering/planning/story/model-spec.md:42, .engineering/planning/story/workspace-and-gate.md:28

story:boundary-policies — its acceptance reads a policy finding that "names the policy ID" and an exit code, but names no command that prints them. The only command in the set that prints findings with policy ID is `topospec check`, which story:conformance-report creates (line 28) and which depends_on story:boundary-policies, so policy evaluation is half in each. The body must name the command: `topospec validate`, as story:build-graph does for TS003, with `check` reusing it. Or merge the two. — .engineering/planning/story/boundary-policies.md:34, .engineering/planning/story/conformance-report.md:28

epic:m1-inventory — its acceptance "The fixture validates with the M2 validator (exit 0)" reads the validator that epic:m2-semantic-mvp produces, and the epic has depends_on only on epic:m0-foundation-review. Story-level edge story:slice-fixture → story:load-and-resolve records the order, so epic waves would put M1 beside M2. Add depends_on epic:m2-semantic-mvp. — .engineering/planning/epic/m1-inventory.md:39, aep plan artifact graph

epic:m3-observed-topology — its stories story:github-inventory and story:cargo-evidence both depend_on story:slice-fixture, which decomposes epic:m1-inventory, and the epic has no depends_on to epic:m1-inventory. Add depends_on epic:m1-inventory. epic:m4 then reaches it through M3, since story:boundary-policies also needs story:slice-fixture. — aep plan artifact graph

What I read: 17 artifacts (5 epics, 12 stories) plus vision:topospec, with `aep plan artifact list`, `relations`, `graph`, `validate` (valid) and `show` on each artifact.

I walked all 46 declared edges including those to the vision and across epics, and found no cycle. The story chain is deep (foundation-review, model-spec, load-and-resolve, slice-fixture, github-inventory, cargo-evidence, conformance-report, invalid-edge-in-ci). Each link has a reason in a body, so it is not a serialising chain. I traced about 14 acceptance reads to a producer in the set. 11 had an edge, 3 had none (the Taskfile, the policy-evaluating command, and the M2 validator at epic level).

What I could not establish:
- Out of my lane (scope): epic:m1-inventory's acceptance asks for coverage of every public repository with a coverage report. No story produces the unclassified listing or the report, since story:slice-fixture covers only six systems.
- Out of my lane (scope): no story owns the shared observation-record and JSON writer (§ 10.3); story:github-inventory defines it implicitly.
- Out of my lane (scope): which story creates the Rust types for the nouns that story:model-spec specifies is unstated, because story:load-and-resolve says only "over the model of story:model-spec". It depends on what M0 chooses, so I did not call it a finding.

```findings
- file: .engineering/planning/story/model-spec.md
  line: 42
  category: design
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "its acceptance 'task check runs all three' reads the Taskfile.yml that story:workspace-and-gate creates, whose spec-validation step in turn reads the spec/ that model-spec produces, and no depends_on edge records it; add depends_on story:workspace-and-gate to model-spec and move the spec-validation step out of the gate story's scope into model-spec"
- file: .engineering/planning/story/boundary-policies.md
  line: 34
  category: design
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "its acceptance names no command that prints the policy-ID finding and exit code, and the only such command in the set is topospec check, created by story:conformance-report which depends_on it, so policy evaluation is split across the two; name the command (topospec validate, as story:build-graph does) or merge the stories"
- file: .engineering/planning/epic/m1-inventory.md
  line: 39
  category: design
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "its acceptance reads the M2 validator that epic:m2-semantic-mvp produces and the epic has no depends_on edge to epic:m2-semantic-mvp; add it"
- file: aep plan artifact graph
  category: design
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "epic:m3-observed-topology has no depends_on to epic:m1-inventory although its stories story:github-inventory and story:cargo-evidence depend_on story:slice-fixture, which decomposes epic:m1-inventory; add it"
```
