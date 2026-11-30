---
format: aep.planning-md/3
id: review-result:parallel-round-2
kind: review-result
status: active
title: Parallel-safety critic, round 2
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

I read 18 artifacts and found nothing that would change the plan. Every round-1 finding is fixed, and the set now computes into waves.

- **model-spec and workspace-and-gate:** `story:model-spec` now has `depends_on story:workspace-and-gate`. `story:workspace-and-gate` no longer runs spec validation in `task check`; its scope is fmt, clippy and the tests, and `model-spec` owns the `spec` step in `Taskfile.yml`. The pair is ordered and the cycle is gone.
- **relocation-change and build-graph:** both now cite their own files. `story:workspace-and-gate` creates the empty module skeleton (`model`, `load`, `resolve`, `graph`, `policy`, `change`, `observe`, `conform`, and `cmd/<name>.rs`). Each later story therefore owns separate files, and `relocation-change`, `build-graph` and `github-inventory` share no path in wave 5.
- **Epic edges:** `epic:m1-inventory` has `depends_on epic:m2-semantic-mvp` and `epic:m3-observed-topology` has `depends_on epic:m1-inventory`, both visible in `aep plan artifact graph`.
- **Waves:** `aep plan artifact waves` gives 8 waves and 0 unassessed. It prints 10 collisions, and each pair is ordered by a `depends_on` edge, direct or transitive. That includes `github-inventory` against `workspace-and-gate` on `Cargo.toml`, ordered through `slice-fixture` then `load-and-resolve`.
- **Validation:** `aep plan artifact validate` reports valid.

**What you read:** 18 artifacts, namely the 5 epics, the 13 stories and the vision. I used `aep plan artifact list`, `show` on every story, `graph`, `relations`, `waves` and `validate`, and read `review-result:parallel-round-1`.

**Surfaces:** 13 stories placed from recorded scope, all marked cited. None are inferred and none are unplaceable. I traced 20 acceptance reads to a producer in the set, and `depends_on` records all 20 (direct or transitive).

**What I could not establish:**
- **Files that do not exist yet:** no code exists, so every code path is a proposed one.
- **Unscoped files:** `cargo-evidence` will edit `crates/topospec-cli/src/cmd/discover.rs`, because it adds `--adapter cargo`. It will also edit the adapters crate's `lib.rs` and `tests/main.rs`, which `github-inventory` creates. None of these are in its scope or body. The `depends_on story:github-inventory` edge orders the two, so this is not a parallel collision, but the scope under-reports the files it edits.
- **Same shape elsewhere:** `github-inventory` and root `Cargo.toml`, and the CLI `tests/main.rs` module lines for `prose_paths` and `negative`. All are ordered by edges.
- **Out of my lane, design:** `story:build-graph` (M2) depends on `story:slice-fixture` (M1), while `epic:m1-inventory` depends on `epic:m2-semantic-mvp`. Story waves are fine, but epic-level scheduling cannot finish either epic first. The epic edge I asked for in round 1 exposed this. Moving `build-graph` into M1, or splitting M2, is the design critic's call.
- **Out of my lane, scope or design:** `workspace-and-gate` scopes a new `.github/workflows/check.yml`, while `.github/workflows/shared-gates.yml` already exists in the tree (raised in round 1).

```findings
[]
```
