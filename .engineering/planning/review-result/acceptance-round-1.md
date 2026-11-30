---
format: aep.planning-md/3
id: review-result:acceptance-round-1
kind: review-result
status: active
title: Acceptance critic, round 1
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

- story:foundation-review — the acceptance joins two independent outcomes with "and" (the review document's citations, and the dated § 22 row that depends on the owner's answer), so one can pass while the other fails — `.engineering/planning/story/foundation-review.md:37` ("lists every need above with a `repository:path:line` citation or `gap`, and design § 22 holds a dated row with the owner's choice")
- story:workspace-and-gate — the acceptance joins three independent mechanisms (`task check` green in both places, the 61 s kill, the planning-only CI path) in one sentence, so the story can be half done with no way to say which half — `.engineering/planning/story/workspace-and-gate.md:38`
- story:boundary-policies — the first clause says "gives the expected exit code" but no exit code is named per fixture. The policies are `mode: report`, where § 12.2 allows success while findings remain, so the failing fixture's code is undecided. The third fixture (`realizes` then `runtime_calls` is not a build path) has no stated outcome. The review-record PR clause is a second, separate outcome — `.engineering/planning/story/boundary-policies.md:34`
- story:invalid-edge-in-ci — the acceptance requires the demonstration PR (which adds the edge to `fixtures/b10x/`) to be "red on the TS004 finding", but the only CI step the scope puts on `fixtures/b10x/` is report-only and exits 0. The strict test runs only on `fixtures/negative/`, so no named step can go red on that PR. The acceptance also joins three outcomes — `.engineering/planning/story/invalid-edge-in-ci.md:34`
- story:model-spec — the acceptance names no command for the MetaSpec branch ("its validate command"), and its command is conditional on the M0 choice. Only the ESS command is runnable as written (`ess specify validate` exists), so the check is not fixed until M0 answers. The acceptance also joins the validator outcome and "`task check` runs all three" — `.engineering/planning/story/model-spec.md:40`
- story:load-and-resolve — "printing that fixture's diagnostic code" is circular: no table or expected-output file says which stable code each rejection fixture must print. Only TS001 and TS002 are named anywhere in the set, so a run cannot be compared to an expectation — `.engineering/planning/story/load-and-resolve.md:36`
- epic:m1-inventory — the acceptance names no pinned listing (no file, no command, no date) and no location or command for the coverage report. "Appears in the fixture … sum equals the listing's count" therefore has no object to count against — `.engineering/planning/epic/m1-inventory.md:36`
- epic:m2-semantic-mvp — "pass and fail as their names declare" depends on a fixture naming convention that no body states. The stories' fixture names (`fixtures/validate/`, `fixtures/graph/`, `fixtures/negative/upward-build-edge/`) do not encode pass or fail, so the check cannot be repeated — `.engineering/planning/epic/m2-semantic-mvp.md:38`

**What I read:** 17 artifacts: all 5 epics and 12 stories, whole bodies, and the vision for context. I ran `aep plan artifact list`, `kinds`, `lifecycle story` and `lifecycle epic`, `show` on each of the 17 ids, and `graph`. I also read design §§ 9, 10.4-10.5, 12.2, 18, 18.1, 20 and 22, and ran `ess specify --help` to confirm `validate` exists.

**What I could not establish:**
- Whether `fixtures/`, `spec/` or the CLI exist: the tree has only the design, `Taskfile.yml` and the store, so no command in an acceptance could be run.
- I treated epic bullet lists, and the semicolon lists in the other stories, as checks of one command or fixture set rather than as separate statements. Only the stories above join independent deliverables.
- Out of my lane (not counted in the verdict):
  - Scope: `epic:m1-inventory` requires a full public-repository inventory and coverage report that no story delivers; `epic:m0-foundation-review` requires a vocabulary row that `story:foundation-review` does not cover; `epic:m2-semantic-mvp`'s "no network IO dependency" test is in no story.
  - Design: `story:workspace-and-gate`'s `task check` runs "spec validation" with no dependency on `story:model-spec` or `story:load-and-resolve`.

```findings
- file: .engineering/planning/story/foundation-review.md
  line: 37
  category: acceptance
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "the acceptance joins two independent outcomes with 'and' (the review document's citations, and the dated design § 22 row that depends on the owner's answer), so one can pass while the other fails"
- file: .engineering/planning/story/workspace-and-gate.md
  line: 38
  category: acceptance
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "the acceptance joins three independent mechanisms (task check green locally and in CI, the 61 s test kill, the planning-only CI path) in one sentence, so the story can be half done with no way to say which half"
- file: .engineering/planning/story/boundary-policies.md
  line: 34
  category: acceptance
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "'gives the expected exit code' names no exit code per fixture although the policies are mode: report, where design 12.2 allows success with findings; the realizes-then-runtime_calls fixture has no stated outcome; the review-record PR clause is a second independent outcome"
- file: .engineering/planning/story/invalid-edge-in-ci.md
  line: 34
  category: acceptance
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "the demonstration PR that adds the edge to fixtures/b10x/ must be 'red on the TS004 finding', but the only CI step the scope puts on fixtures/b10x/ is report-only and exits 0, and the strict test runs only on fixtures/negative/, so no named step can go red; the acceptance also joins three outcomes"
- file: .engineering/planning/story/model-spec.md
  line: 40
  category: acceptance
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "the acceptance names no command for the MetaSpec branch ('its validate command') and the command is conditional on the undecided M0 representation, so the check cannot be run as written; it also joins the validator outcome with 'task check runs all three'"
- file: .engineering/planning/story/load-and-resolve.md
  line: 36
  category: acceptance
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "'printing that fixture's diagnostic code' is circular: no table or expected-output file names the stable code each rejection fixture must print, and only TS001 and TS002 are named anywhere in the set"
- file: .engineering/planning/epic/m1-inventory.md
  line: 36
  category: acceptance
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "the acceptance names no pinned listing (file, command or date) and no location or command for the coverage report, so 'appears in the fixture' and 'sum equals the listing's count' have nothing to be checked against"
- file: .engineering/planning/epic/m2-semantic-mvp.md
  line: 38
  category: acceptance
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "'pass and fail as their names declare' relies on a fixture naming convention that no body states, and the stories' fixture names do not encode pass or fail"
```
