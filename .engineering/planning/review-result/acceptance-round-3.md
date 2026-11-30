---
format: aep.planning-md/3
id: review-result:acceptance-round-3
kind: review-result
status: active
title: Acceptance critic, round 3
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

- story:slice-fixture — the acceptance joins two independent outcomes with a semicolon (a `topospec validate` exit 0, and bindings that name real public repositories and real `Cargo.toml` files at the pinned commits). `validate` makes no network call, so it can exit 0 while a binding names a commit that does not exist. State one outcome, or move the binding-existence check to its own line or story — `.engineering/planning/story/slice-fixture.md:45-47` ("`topospec validate --spec fixtures/b10x/ecosystem.yaml` exits 0; each repository binding names a public repository of the organization at a 40-hex commit, and each Cargo package binding names a package whose `Cargo.toml` exists at that commit."). Round 2 left this unflagged; the same reasoning now applies as for `story:load-and-resolve`.
- story:conformance-report — the acceptance command cannot be run as written: it omits the required `--spec` and `--observations` arguments of the signature in Scope, and it gives no exit code for the `--strict` run. How a single `fail-<type>.yaml` supplies both the spec and the observations is therefore undefined. Name the full invocation and the exit code — `.engineering/planning/story/conformance-report.md:51` ("`topospec check --strict --format json` prints, for each `fixtures/conform/fail-<type>.yaml`, one finding of that `<type>` …"), signature at `.engineering/planning/story/conformance-report.md:39`.

**What I read:** 18 ids, whole bodies: 5 epics and 13 stories, plus `review-result:acceptance-round-1` and `-round-2`. I ran `aep plan artifact kinds`, `list`, `show` on each id, `history story:load-and-resolve` and `findings review-result:acceptance-round-2`. I also read `docs/design/m0-foundation-review.md` and design § 22.

Round-2 fixes, each checked:
- `story:load-and-resolve` is fixed. The acceptance at lines 62-64 is now one statement. The digest check moved to Scope as the test `reordered_input_same_digest`, and each `fail-<code>.yaml` carries its code in its name.
- `epic:m1-inventory` is fixed. The Scope says archived is a flag counted inside mapped and unclassified, not a third category, so the sum check is decidable.
- I found nothing else the fixes broke.

**What I could not establish:**
- No `fixtures/`, `spec/`, `crates/` or CLI exist in the tree, so no acceptance command could be run.
- Unease, not findings:
  - The titles of `story:workspace-and-gate` (60 s kill, 120 s step failure), `story:boundary-policies` (three b10x policies) and `story:invalid-edge-in-ci` (report-only `topospec check` step) promise more than their acceptances observe. Each story could close without that part, as in round 2.
  - The `epic:m4-boundary-governance` bullet "`topospec check` on the b10x fixture … exits 0 in report-only mode" is the acceptance of no story.
  - `epic:m1-inventory`: "unclassified" has no stated source, so the sum could hold by construction if the tool computes it as the remainder.
  - The `fail-<code>[-<name>].yaml` convention of `epic:m2-semantic-mvp` is ambiguous for hyphenated codes such as `TS-ALIAS-CYCLE`.
  - `story:github-inventory`: "one observation per repository binding" may conflict with several assertions per binding in Scope.
  - `story:foundation-review`: `docs/design/m0-foundation-review.md` already exists, but its observations and conformance rows carry no citation and no `gap`. The acceptance therefore still fails today and does distinguish before from after. It is fragile if those rows are edited.
- Out of my lane, not counted in the verdict:
  - Scope: the `--inventory` flag and coverage line of `epic:m1-inventory` are delivered by no story, and neither is the `inventory.json` listing.
  - Scope: the `epic:m4-boundary-governance` bullet above has no story behind it.
  - Design: whether the b10x `ecosystem.yaml` pulls in `fixtures/b10x/policies/` for the `validate --strict` step is unstated.

```findings
- file: .engineering/planning/story/slice-fixture.md
  line: 45
  category: acceptance
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "the acceptance joins two independent outcomes with a semicolon (validate exits 0, and each repository and Cargo package binding names a real public repository, commit and Cargo.toml), so validate can exit 0 while a binding names a commit that does not exist"
- file: .engineering/planning/story/conformance-report.md
  line: 51
  category: acceptance
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "the acceptance command omits the required --spec and --observations arguments of the signature in Scope (line 39) and names no exit code for the --strict run, so how a single fail-<type>.yaml fixture is passed in, and what the run must exit with, is undefined"
```
