---
format: aep.planning-md/3
id: review-result:parallel-round-1
kind: review-result
status: active
title: Parallel-safety critic, round 1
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

story:model-spec — its acceptance has `task check` run the spec validators, and workspace-and-gate also edits `Taskfile.yml`'s `task check` (cited, both bodies, file already in the tree); no `depends_on` runs from model-spec to workspace-and-gate, so one wave holds both, and the missing edge from this reader to its producer needs adding, or the two merged — .engineering/planning/story/model-spec.md:42, .engineering/planning/story/workspace-and-gate.md:28
story:workspace-and-gate — its `task check` scope and acceptance include the spec validation, which reads the `spec/` and validator that story:model-spec creates, and an edge in this direction would close a cycle with model-spec's own acceptance, so the spec-validation step has to move out of this story's scope into model-spec's — .engineering/planning/story/workspace-and-gate.md:28-29, .engineering/planning/story/workspace-and-gate.md:38, .engineering/planning/story/model-spec.md:42
story:relocation-change — its body names no path at all, and it is unordered against story:build-graph, story:github-inventory, story:cargo-evidence, story:boundary-policies and story:conformance-report, which all add subcommands and modules to the same `topospec-cli`/`topospec-core` and the per-crate `tests/main.rs` (inferred; workspace-and-gate names the crates, no story names the files); the body must cite its code and fixture paths, and either order itself against those five by an edge recording the shared files or split the surface so they no longer share it (the files do not exist yet) — .engineering/planning/story/relocation-change.md:23-31, .engineering/planning/story/workspace-and-gate.md:25
story:build-graph — it adds `topospec graph` and TS003 to the CLI and core and is unordered against story:relocation-change, story:github-inventory and story:cargo-evidence, which add `topospec change validate` and `topospec discover` to the same crates, and the body cites no code path (inferred, from the commands named; the files do not exist yet); name the paths, and either order it against them by an edge recording the shared files or split the surface — .engineering/planning/story/build-graph.md:23-29, .engineering/planning/story/github-inventory.md:24-25
epic:m1-inventory — its acceptance reads the M2 validator that story:load-and-resolve (epic:m2-semantic-mvp) creates, and the epic depends only on epic:m0-foundation-review, so epic-level scheduling would put M1 and M2 in one wave while story:slice-fixture waits on M2; add the `depends_on epic:m2-semantic-mvp` edge — .engineering/planning/epic/m1-inventory.md:39, .engineering/planning/epic/m1-inventory.md:9
epic:m3-observed-topology — its stories story:github-inventory and story:cargo-evidence depend on story:slice-fixture (epic:m1-inventory), and the epic lists only epic:m2-semantic-mvp, so epic-level scheduling would run M3 beside M1 with its reader before its producer; add the `depends_on epic:m1-inventory` edge — .engineering/planning/epic/m3-observed-topology.md:9, .engineering/planning/story/github-inventory.md:5

What I read: 18 artifacts (5 epics, 12 stories, the vision) through `aep plan artifact list`, `show` on every epic and story, `graph` and `waves`. I also read the existing `Taskfile.yml` and `.github/workflows/shared-gates.yml` in the tree.

Surfaces established:
- **Placed from the body:** 10 stories cited, by their fixture or doc paths. Code paths are cited only for story:workspace-and-gate and story:github-inventory.
- **Inferred:** 2 stories, story:relocation-change and story:conformance-report. Neither cites a path, so I placed them only through the crates workspace-and-gate names.
- **Unplaced:** 0.

Acceptance reads traced to a producer in the set: 18. A `depends_on` edge records 14 of them. The 4 it does not record are model-spec to workspace-and-gate and the reverse, epic:m1 to epic:m2, and epic:m3 to epic:m1.

What I could not establish:
- **Waves not computed:** `aep plan artifact waves` reports "0 wave(s), 0 collision(s), 12 unassessed", because no story has a scope recorded with `aep artifact scope`. The bodies name paths but the store records none, so the tool cannot check any pair; recording the scopes is the first thing to do after the revision.
- **Unnamed code files:** no story body names a file inside the crates, and there is no code. Every code collision above is inferred from the command names.
- **Cargo-evidence beside boundary-policies:** they are unordered, and I could not tell whether they touch the same modules, so that pair is not a finding.
- **Out of my lane:** workspace-and-gate scopes a new `.github/workflows/check.yml` while `.github/workflows/shared-gates.yml` already exists, which is a scope or design question. It also puts three representation choices (ESS or MetaSpec, per story:model-spec) ahead of the Rust workspace shape without an edge from story:workspace-and-gate to story:foundation-review, which is a design question.

```findings
- file: .engineering/planning/story/model-spec.md
  line: 42
  category: parallel-safety
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "its acceptance has task check run the spec validators and story:workspace-and-gate also edits Taskfile.yml task check (cited, both bodies, file exists); no depends_on from model-spec to workspace-and-gate, so one wave holds both; add the edge from this reader to its producer or merge the two"
- file: .engineering/planning/story/workspace-and-gate.md
  line: 28
  category: parallel-safety
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "its task check scope and acceptance include the spec validation, which reads the spec/ and validator that story:model-spec creates, and an edge in this direction would close a cycle with model-spec's own acceptance, so the spec-validation step has to move into model-spec's scope"
- file: .engineering/planning/story/relocation-change.md
  line: 23
  category: parallel-safety
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "inferred surface: body names no path and is unordered against build-graph, github-inventory, cargo-evidence, boundary-policies and conformance-report, which add subcommands and modules to the same topospec-cli, topospec-core and per-crate tests/main.rs; cite the code and fixture paths, then order against those five by an edge recording the shared files or split the surface (files do not exist yet)"
- file: .engineering/planning/story/build-graph.md
  line: 23
  category: parallel-safety
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "inferred surface: adds topospec graph and TS003 to the CLI and core, unordered against relocation-change, github-inventory and cargo-evidence which add commands to the same crates, and cites no code path; name the paths and either order by an edge recording the shared files or split the surface (files do not exist yet)"
- file: .engineering/planning/epic/m1-inventory.md
  line: 39
  category: parallel-safety
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "its acceptance reads the M2 validator that story:load-and-resolve creates and the epic depends only on epic:m0-foundation-review, so M1 and M2 fall in one epic wave while slice-fixture waits on M2; add depends_on epic:m2-semantic-mvp"
- file: .engineering/planning/epic/m3-observed-topology.md
  line: 9
  category: parallel-safety
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "its stories github-inventory and cargo-evidence depend on story:slice-fixture of epic:m1-inventory and the epic lists only epic:m2-semantic-mvp, so epic-level scheduling runs M3 beside M1; add depends_on epic:m1-inventory"
```
