---
format: aep.planning-md/3
id: story:lifecycle-guards-in-the-model
kind: story
status: proposed
title: The ESS model refuses what the CLI refuses about the declared lifecycle
relations:
- serves: vision:topospec
- depends_on: story:declared-lifecycle
- depends_on: story:audit-in-parts
- depends_on: story:approval-records
- decomposes: epic:format-gaps
scope:
- confidence: cited
  path: .github/workflows
- confidence: cited
  path: crates/topospec-core/tests/fixtures
- confidence: cited
  path: crates/topospec-core/tests/mutation_audit.rs
- confidence: cited
  path: docs/design/topospec-v0.1.md
- confidence: cited
  path: spec/4-composition/ecosystem.yaml
- confidence: cited
  path: spec/acknowledgements.yaml
- confidence: cited
  path: spec/ess-inputs.yaml
- confidence: cited
  path: spec/scenarios
revision: 8
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T13:26:43Z", actor: "human:operator", revision: 8}
---
## Outcome

The ESS model of the declared lifecycle refuses what today only the CLI refuses: leaving a terminal
declared state, a transition whose `from` is not the system's state, and a lifecycle of another
ecosystem than the system's (design § 22 R30 (6) (b), (d), (f)), with synthesized examples for every outcome of the commands
that hold them and of `AssessSystem` (R30 (6) (e)).

## Context

Serves `epic:format-gaps` items 5 and 25 (the declared lifecycle), after `story:declared-lifecycle`.
R30 (6) records what ESS 0.99.22 could not express or synthesize. The ESS maintainers took the four
limits on 2026-11-30: synthesis beside a row-set guard (their draft story
`every-branch-of-a-command-with-a-row-set-guard-beside-an-identity-read-of-the-input-is-witnessed`,
which also covers the `defined(subject.field)` cost: on a 0.99.25 build the audit went 59.8 s to
65.2 s with the terminal guard); reading an ID's qualifier (their active story
`a-text-is-split-at-a-separator-and-its-parts-are-read`); a lifecycle declared as data stays checked
by guards over its declaration, by their design. On 2026-11-30 the ESS maintainers ordered both first,
targeting ESS 0.99.26; the second was filed that day. Since `story:audit-in-parts` the audit runs in
groups of at most 30 mutants (guards group 18 mutants, 8.4 s), so the audit time of R30 (6) (f) no
longer blocks the terminal guard; synthesis does. From ESS 0.99.24 `ess verify diff` reports narrowed
ID types as breaking (exit 4), so the spec-diff acknowledgements change with the upgrade. This story
waits for the ESS release that ships the first two.

## Scope

- `spec/4-composition/ecosystem.yaml`: the three guards and their scenarios; `spec/ess-inputs.yaml`
  and the pinned ESS of CI raised to the ESS release that ships them (0.99.26 targeted);
  `spec/acknowledgements.yaml` for what `ess verify diff` of that release reports.
- The regenerated mutation audit, in the per-group form of `story:audit-in-parts`, which holds each
  group within the 60 s bound; this story runs after it and after `story:approval-records`, which
  also edits `spec/4-composition/ecosystem.yaml` and `spec/ess-inputs.yaml`.
- `docs/design/topospec-v0.1.md`: R30 (6) (b), (d), (e), (f) closed where the release lets the model
  hold them, with the two `Id` invariants of `AssessmentById` synthesized where it can or kept covered
  by the authored scenario; (a) and (c) kept, a lifecycle declared as data by ESS design.

## Acceptance

With `spec/ess-inputs.yaml` requiring the ESS release that ships the two ESS stories named in Context, the scenarios of the three refusals pass with a synthesized example for every outcome of `EnterDeclaredState`, `TakeDeclaredTransition` and `AssessSystem`, where at b49093e the three refusals are held by the CLI only.
