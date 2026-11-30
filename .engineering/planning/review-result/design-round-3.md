---
format: aep.planning-md/3
id: review-result:design-round-3
kind: review-result
status: active
title: Design critic, round 3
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

What I read: 20 artifacts (5 epics, 13 stories, `vision:topospec`, `review-result:design-round-2`) and the 56 non-review edges of `aep plan artifact graph`. I ran `relations`, `graph`, `validate` (valid) and `waves`, and read every body with line numbers.

Round-2 finding, fixed: `epic:m1-inventory` now carries `depends_on: story:load-and-resolve` and no longer `depends_on: epic:m2-semantic-mvp` (`.engineering/planning/epic/m1-inventory.md:9-10`). I walked the old cycle: M1 to `story:load-and-resolve` to `story:model-spec` or `story:workspace-and-gate`, and it never returns to M1. `story:build-graph` (M2) still needs `story:slice-fixture` (M1), but M2 no longer needs M1 as a whole. Nothing in the graph reaches back to M1 or M2 from `story:load-and-resolve`, so the loop is gone.

Walk of the whole set:
- No needs-first cycle at story level or epic level.
- The longest chain is 8 waves, and it branches: `story:build-graph`, `story:github-inventory` and `story:relocation-change` share wave 5, and `story:boundary-policies` and `story:cargo-evidence` share wave 6. Each chain edge has a stated reason: the acceptance reads the producer's fixture or validator, or a shared file.
- Of the 10 waves-reported collisions, 9 sit on edges that order the pair directly or transitively. The tenth is `story:cargo-evidence` and `story:github-inventory` on `crates/topospec-adapters`, which a direct edge orders.
- I traced about 22 acceptance reads (`task check`, `fixtures/b10x/ecosystem.yaml`, `topospec validate`, `github.json`, `cargo.json`, `policies/`, `check.yml`, `spec/`) to a producer in the set. All 22 have a `depends_on` edge, direct or transitive.
- The round-2 fixes broke nothing I could find. The sibling-epic edges that M3 and M4 declare are consistent with their children's edges.

What I could not establish:
- Out of my lane (scope): `epic:m1-inventory`'s acceptance reads `fixtures/b10x/inventory.json` and an `--inventory` flag on `topospec validate`, and no story produces either (`.engineering/planning/epic/m1-inventory.md:45-47`). This is unchanged since round 2.
- Out of my lane (scope): `epic:m4-boundary-governance` lists contract access, exceptions and TS015 and the PASS_WITH_EXCEPTIONS verdict (`.engineering/planning/epic/m4-boundary-governance.md:24-27`), and no story covers them. This is unchanged since round 2.
- Out of my lane (parallel-safety or scope): `story:boundary-policies` does not say how `fixtures/b10x/ecosystem.yaml`, which `story:slice-fixture` owns, reaches `fixtures/b10x/policies/`. `story:invalid-edge-in-ci` (`story:invalid-edge-in-ci:50`) depends on that link. This is unchanged since round 2.
- Out of my lane (parallel-safety): `story:cargo-evidence` needs a `--adapter cargo` dispatch in `crates/topospec-cli/src/cmd/discover.rs`, which `story:github-inventory` owns. `story:cargo-evidence` does not list that file in its scope.
- Out of my lane (acceptance): `story:ci-path-skip` (`tests/prose_paths.rs`) and `story:invalid-edge-in-ci` (`tests/negative.rs`) add separate test files. The one-binary-per-crate rule of `story:workspace-and-gate` says `tests/main.rs` declares the modules, and neither story lists `main.rs`. This is unchanged since round 2.
- Out of my lane (acceptance): `story:invalid-edge-in-ci` expects `topospec check --strict` to exit 1 with TS004 on a fixture. `story:conformance-report` says a missing observation gives UNKNOWN with exit 3. Neither body says FAIL outranks UNKNOWN.
- Out of my lane (acceptance): the acceptance of `story:foundation-review` does not read the owner's answer recorded in design § 22, which its scope promises and `story:model-spec` assumes.

```findings
[]
```
