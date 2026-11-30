---
format: aep.planning-md/3
id: review-result:parallel-round-3
kind: review-result
status: active
title: Parallel-safety critic, round 3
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

story:relocation-change — it and story:github-inventory (and possibly story:build-graph) share wave 5 and each most likely adds a dependency to `crates/topospec-core/Cargo.toml` (inferred, not cited): a property-test crate for the 256 generated cases, and a JSON crate for the observation record's JSON form. That file is scoped only to story:workspace-and-gate, whose skeleton claims "so no two stories edit one file". Neither body names the manifest and no edge orders the three, so the fix is either an ordering edge that records the manifest as its reason, or workspace-and-gate declaring the shared dependencies so the manifest is split off — .engineering/planning/story/relocation-change.md:43, .engineering/planning/story/github-inventory.md:40, .engineering/planning/story/workspace-and-gate.md:51

**What I read:** 18 artifacts: the 5 epics and 13 stories (plus the vision and my round-2 verdict). I ran `aep plan artifact list`, `show` on every story and on `epic:m1-inventory` and `epic:m2-semantic-mvp`, `graph`, `waves`, `validate` and `history`, and read `review-result:parallel-round-2`.

**Round-2 changes:** both hold.
- `epic:m1-inventory depends_on story:load-and-resolve` is in the graph, and `validate` reports valid.
- No epic-level cycle exists. `epic:m3-observed-topology` depends on `epic:m2-semantic-mvp` and `epic:m1-inventory`, and `epic:m4-boundary-governance` on `epic:m2-semantic-mvp` and `epic:m3-observed-topology`.
- `epic:m2-semantic-mvp` has no edge to M1 although `story:build-graph` depends on `story:slice-fixture`. Both M1 and M2 can still be ordered at story level, so this is not a collision.
- `aep plan artifact waves` gives 8 waves, 0 unassessed, and 10 collisions. Each collision pair is ordered by a `depends_on` edge, direct or through `story:load-and-resolve` or `story:slice-fixture`.
- None of the 4 changed bodies introduced a new unnamed collision between scoped surfaces.

**Counts:**
- **Surfaces:** 13 stories placed from recorded scope, all cited; 0 inferred and 0 unplaceable. The one inferred claim above concerns a file outside every scope except workspace-and-gate's.
- **Acceptance reads:** 20 traced to a producer in the set, and `depends_on` records all 20 (direct or transitive).

**What I could not establish:**
- **Files that do not exist yet:** no code exists, so every code path is a proposed one.
- **Unscoped files `story:cargo-evidence` edits:** `crates/topospec-cli/src/cmd/discover.rs`, and the adapters crate's `lib.rs` and `tests/main.rs`. They are ordered by `depends_on story:github-inventory`, so this is not a parallel collision. It is the same state as round 2.
- **Test modules of `story:ci-path-skip` and `story:invalid-edge-in-ci`:** both add modules to `crates/topospec-cli/tests/main.rs`, which only workspace-and-gate scopes. They are ordered by edges.
- **Ecosystem file edits by `story:boundary-policies`:** it probably edits `fixtures/b10x/ecosystem.yaml` to load `fixtures/b10x/policies/`, which only slice-fixture scopes. This is ordered by `depends_on story:slice-fixture`.
- **Out of my lane, scope:** `epic:m1-inventory` acceptance reads `fixtures/b10x/inventory.json` and an `--inventory` flag, and no story in the set creates either.
- **Out of my lane, design:** `story:model-spec` adds a `spec` step that `task check` runs, which makes CI need `ess`.
- **Out of my lane, scope or design:** `.github/workflows/shared-gates.yml` already exists beside the proposed `check.yml` (raised in round 1 and round 2).

```findings
- file: .engineering/planning/story/relocation-change.md
  line: 43
  category: parallel-safety
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "inferred, not cited: story:relocation-change (property-test crate), story:github-inventory (JSON crate for observe.rs) and possibly story:build-graph share wave 5 and each most likely adds a dependency to crates/topospec-core/Cargo.toml, which only story:workspace-and-gate scopes and whose skeleton claims no two stories edit one file; no body names the manifest and no depends_on edge orders the three; remedies: an ordering edge that records the manifest as its reason, or workspace-and-gate declaring the shared dependencies so the manifest no longer collides"
```
