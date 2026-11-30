---
format: aep.planning-md/3
id: review-result:parallel-round-4
kind: review-result
status: active
title: Parallel-safety critic, round 4 (narrow)
relations:
- reviews: story:slice-fixture
- reviews: story:cargo-evidence
- reviews: story:workspace-and-gate
- reviews: story:conformance-report
revision: 1
---
approve

I found no collision or unrecorded reader and producer pair among the four changed stories. The one round-3 finding is fixed.

- **Round-3 finding:** `story:workspace-and-gate` now declares `serde`, `serde_json`, `serde_yaml`, `sha2` and `proptest` (dev) once. It scopes `crates/topospec-core/Cargo.toml` (cited, `.engineering/planning/story/workspace-and-gate.md:51`, scope list). No other story scopes or names that manifest. A grep for `Cargo.toml`, `proptest`, `serde`, `sha2` and `toml` across the stories and epics finds none that edits it. That covers the three wave-5 stories: `story:relocation-change` (`proptest`), `story:github-inventory` (`serde_json`) and `story:build-graph`.
- **`story:slice-fixture`:**
  - **Placement:** it is alone in wave 4. Its three scoped surfaces under `fixtures/b10x/` (`README.md`, `ecosystem.yaml`, `systems`) are scoped by no other story.
  - **Reads:** its acceptance runs `topospec validate`, which `story:load-and-resolve` creates. `depends_on` records it.
- **`story:cargo-evidence`:**
  - **Placement:** it shares wave 6 with `story:boundary-policies`, and their surfaces are disjoint. Its one collision with `story:github-inventory`, on `crates/topospec-adapters/src/cargo.rs` and `crates/topospec-adapters/tests/cargo.rs`, is ordered by `depends_on`.
  - **Reads:** it reads the six slice systems and bindings (`depends_on story:slice-fixture`) and the pinned commits in `github.json` (`depends_on story:github-inventory`).
- **`story:conformance-report`:**
  - **Placement:** it is alone in wave 7, and its surfaces are scoped by no other story.
  - **Reads:** it reads the policy evaluation from `story:boundary-policies` and the observation records `story:github-inventory` owns in `observe.rs`. Both are covered, the second transitively through `story:cargo-evidence`.
- **Store state:** `aep plan artifact validate` reports valid. `aep plan artifact waves` gives 8 waves, 0 unassessed and 10 collisions, each ordered by a `depends_on` edge.

**What I read:** the four changed stories, `review-result:parallel-round-3`, and the nine stories they share waves or edges with. I ran `aep plan artifact list`, `waves`, `graph`, `validate` and `show` on each story, plus one `grep` over `.engineering/planning`.

**Counts:**
- **Surfaces:** 4 of 4 changed stories placed from recorded scope, all cited. 0 inferred, 0 unplaceable.
- **Acceptance reads:** 5 traced to a producer in the set, and `depends_on` records all 5. Four are direct edges and one, the observation type, is transitive.

**What I could not establish:**
- **Files that do not exist yet:** no code exists, so every code path is a proposed one.
- **Unscoped files these stories probably edit, each with one claimant:**
  - `story:github-inventory` probably adds a `topospec-adapters` dependency to `crates/topospec-cli/Cargo.toml`.
  - `story:cargo-evidence` probably edits the adapters crate's `lib.rs` and `tests/main.rs`, and `crates/topospec-cli/src/cmd/discover.rs`.
  - Edges order all of these (cargo-evidence after github-inventory), so they are not parallel collisions.
- **Unscoped edit to `fixtures/b10x/ecosystem.yaml`:** `story:boundary-policies` probably edits it to load `fixtures/b10x/policies/`, and only `story:slice-fixture` scopes it. `depends_on story:slice-fixture` orders them, and this is unchanged from round 3.
- **Out of my lane, scope:** `epic:m1-inventory` acceptance reads `inventory.json`, which no story creates (raised in round 3).
- **Out of my lane, design:** `story:model-spec` adds a `spec` step that `task check` runs, which makes CI need `ess` (raised in round 3).

```findings
[]
```
