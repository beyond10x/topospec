---
format: aep.planning-md/3
id: review-result:acceptance-round-2
kind: review-result
status: active
title: Acceptance critic, round 2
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

- story:load-and-resolve — the acceptance joins two independent outcomes with a semicolon (validate exit codes per fixture; `--digest` equality for `pass-reordered.yaml` and `pass-minimal.yaml`), so the digest can fail while every exit code passes and the story is neither done nor not done; state one of them, or move the digest check to its own story or epic line — `.engineering/planning/story/load-and-resolve.md:62-66` ("`topospec validate` exits 0 on every `pass-*.yaml` and exits 2 on every `fail-<code>.yaml` printing that `<code>`; `topospec validate --digest` prints the same digest for …"). Round 1 did not flag this, so it is new to round 2.
- epic:m1-inventory — Scope counts three categories ("mapped, explicitly unclassified and archived repositories"), but the acceptance sums only `mapped` and `unclassified` to the listing's total, so a listing with an archived repository either fails or passes depending on whether archived is a subset of the other two, which no body says; the acceptance or Scope must state which — `.engineering/planning/epic/m1-inventory.md:27` and `:43`.

Round-1 findings, each checked against the current text. All eight are fixed.
- `story:foundation-review` is fixed. The acceptance at line 37 is one statement, and the § 22 row moved to the epic.
- `story:workspace-and-gate` is fixed. The acceptance is one statement: `task check` exits 0 locally and the `check` CI job is green. The planning-only path moved to `story:ci-path-skip`.
- `story:boundary-policies` is fixed. The acceptance names exit 0 on `pass-*` and exit 1 on `fail-<code>-*` under `--strict`. All four fixtures carry their outcome in the filename. The review-record PR clause is gone from the acceptance.
- `story:invalid-edge-in-ci` is fixed. A named CI step, `topospec validate --strict` on `fixtures/b10x/`, now exists and can fail on TS004.
- `story:model-spec` is fixed. The acceptance is `ess specify validate --path spec`, and `ess specify validate --path` exists (checked with `--help`).
- `story:load-and-resolve` is fixed for the circularity. The code table is in Scope and each `fail-<code>.yaml` carries its code in its name, so the expectation is external to the run.
- `epic:m1-inventory` is fixed for the missing listing. The pinned `fixtures/b10x/inventory.json` and the command are now named. The archived-category ambiguity above is what remains.
- `epic:m2-semantic-mvp` is fixed. The naming convention is stated in Scope and the acceptance cites the globs.

**What I read:** 18 ids: 5 epics, 13 stories (whole bodies), plus `review-result:acceptance-round-1`. I ran `aep plan artifact list`, `kinds`, `lifecycle story` and `lifecycle epic`, and `show` on each of the 19 ids. I also ran `ess specify validate --help`, checked design § 12.2, and ran `aep plan artifact history story:load-and-resolve`, which shows only the review outcome and no earlier body.

**What I could not establish:**
- Whether `fixtures/`, `spec/` or the CLI exist. They do not yet, so no acceptance command could be run.
- I treated content facets of one committed artifact as one statement, as in round 1. These are `story:cargo-evidence` (evidence resolves, and coverage section) and `story:slice-fixture` (exit 0, and binding checks). I did not flag them.
- Unease, not a finding: `story:workspace-and-gate`'s title promises the 60 s kill and the 120 s step failure, and `story:invalid-edge-in-ci`'s title promises the report-only `topospec check` step. Neither acceptance observes those, so a story could close without them. The epic M4 acceptance's first bullet (`topospec check` on the b10x fixture exits 0 with committed observations) is also not the acceptance of any story.
- Out of my lane (not counted in the verdict):
  - Scope: the `--inventory` flag and the coverage line of `epic:m1-inventory`'s acceptance are delivered by no story.
  - Scope: the `inventory.json` listing is written by no story.
  - Scope: the epic M4 acceptance bullet above has no story behind it.

```findings
- file: .engineering/planning/story/load-and-resolve.md
  line: 62
  category: acceptance
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "the acceptance joins two independent outcomes with a semicolon (exit codes per validate fixture, and --digest equality for pass-reordered.yaml and pass-minimal.yaml), so the digest can fail while every exit code passes"
- file: .engineering/planning/epic/m1-inventory.md
  line: 43
  category: acceptance
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "Scope line 27 counts mapped, unclassified and archived repositories but the acceptance sums only mapped and unclassified to the listing's total, so whether an archived repository is inside that sum is undecided and the check can pass or fail on the same listing"
```
