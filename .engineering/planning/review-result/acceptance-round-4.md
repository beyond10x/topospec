---
format: aep.planning-md/3
id: review-result:acceptance-round-4
kind: review-result
status: active
title: Acceptance critic, round 4 (narrow)
relations:
- reviews: story:slice-fixture
- reviews: story:cargo-evidence
- reviews: story:workspace-and-gate
- reviews: story:conformance-report
revision: 1
---
needs-revision

- story:cargo-evidence — the acceptance requires no outcome for the `found` or `binding-not-found` listing of each Cargo package binding. `story:slice-fixture` now delegates its `Cargo.toml`-exists-at-commit check to this story, and an all-`binding-not-found` listing would still satisfy "every observation … exist[s] … and its coverage section names all six slice systems and lists each `unresolved` and `ambiguous` dependency by name". — `.engineering/planning/story/cargo-evidence.md:56-58` (Scope bullet at `:49-50`; delegation at `.engineering/planning/story/slice-fixture.md:42-44`)

**What I read:** 5 artifacts, whole bodies, via `aep plan artifact show` for the four changed stories and `review-result:acceptance-round-3`. I also read the siblings `story:github-inventory`, `story:boundary-policies`, `story:load-and-resolve`, `epic:m3-observed-topology` and `epic:m4-boundary-governance` (9 in total). I ran `aep plan artifact history` on the four stories, and `git diff HEAD` on the story files to isolate what changed since round 3. I read design § 10.4, § 10.5 and § 12.2 and checked the tree for `fixtures/`, `crates/` and `.github/`.

Round-3 findings:
- `story:slice-fixture` is fixed. The acceptance at `slice-fixture.md:48` is now a single `validate` exit 0, and the existence check moved to Scope (`:42-44`). The move is only half carried. `story:github-inventory` covers the repository and commit with its acceptance, but `story:cargo-evidence` does not cover the Cargo part, hence the finding above.
- `story:conformance-report` is fixed. The acceptance now gives the full invocation with `--spec` and `--observations`, and the exit code 1.

**What I could not establish:**
- No `fixtures/`, `crates/` or `.github/` exist in the tree, so no acceptance command could be run.
- Unease, not findings:
  - `story:cargo-evidence` still joins two independent outcomes with "and" (observation validity, coverage completeness). Round 3 let it pass and it is unchanged since then, so it is not new.
  - `story:workspace-and-gate`: `task check` already exits 0 today (the Taskfile has `files`, `no-python` and `plan`), so only the CI half of its acceptance is a transition. Its title promises the 60 s kill and the 120 s step failure, which the acceptance does not observe. Its new dependency-declaration bullet has no check either, as before.
  - `story:slice-fixture`: `validate` exit 0 does not require six systems, so a one-system file would pass.
  - `story:conformance-report`: the `unknown-missing-observation/` fixture, exit 3 and "FAIL outranks UNKNOWN" have no acceptance line. "A reordered copy of the input" is not a committed fixture or a named test.
- Out of my lane, not counted in the verdict:
  - Design: which comparison finding types are enforced violations (exit 1) and which are UNKNOWN (exit 3) is unstated. Design § 10.5 reads `unresolved-target` and `stale-evidence` as missing evidence, which is UNKNOWN, while the acceptance expects exit 1 for all four types. The same gap shows in `story:conformance-report`.

```findings
- file: .engineering/planning/story/cargo-evidence.md
  line: 56
  category: acceptance
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "the acceptance requires no outcome for the found or binding-not-found listing of each Cargo package binding, which story:slice-fixture now delegates to this story, so it can close with every binding listed binding-not-found"
```
