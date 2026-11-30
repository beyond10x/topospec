---
format: aep.planning-md/3
id: story:benchmark-cpu-time
kind: story
status: proposed
title: The § 16 benchmark bounds a work count, not wall time
relations:
- decomposes: epic:m2-semantic-mvp
- serves: vision:topospec
- depends_on: story:load-speed
- depends_on: story:audit-once
- depends_on: story:declared-lifecycle
- depends_on: story:approval-records
- depends_on: story:audit-in-parts
scope:
- confidence: cited
  path: Cargo.lock
- confidence: cited
  path: Taskfile.yml
- confidence: cited
  path: crates/topospec-core/Cargo.toml
- confidence: cited
  path: crates/topospec-core/tests/load_speed.rs
- confidence: cited
  path: docs/design/topospec-v0.1.md
revision: 10
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T09:28:41Z", actor: "human:operator", revision: 8}
---
## Outcome

The § 16 benchmark of `task slow` bounds the work the validate run does, counted as user-space
instructions retired by the process, against a committed baseline with a fixed margin, so load from
other processes on the host does not fail it and a regression of the code still does. Wall time and
CPU time are still measured and printed per phase.

## Context

On 2026-11-30, at host load 47 on 20 cores, the benchmark of 1,000 systems and 20,000 relationships
measured 5.59 s wall time over the clean topology (load and resolve 4.68 s) and failed its 5 s
bound; the same run eleven seconds later measured 3.34 s (load and resolve 2.15 s) and passed, on
the same commit (f1d6f82). Wall time on a shared host measures the host. CPU time grows under load
too (shared caches and cores), and the tag pass runs on a second thread, so the process's CPU time
exceeds its wall time. A count of instructions does not depend on load; AGENTS.md of the
organization already bounds a browser step by a work count against a baseline. This host allows a
process to count its own user-space instructions (`perf_event_paranoid` 2).

## Scope

- `crates/topospec-core/tests/load_speed.rs`: count user-space instructions retired around the
  measured run (a dev-dependency or the platform call in the test crate only; the core crate stays
  free of unsafe code and process calls); fail when the count exceeds the committed baseline by more
  than the margin; refuse with a message, not pass, where the host gives no counter; a test that
  adds a fixed amount of work to the measured run and expects the bound to fail; print wall time,
  CPU time and the count per phase.
- The committed baseline (a file beside the test) and how it is set: on a run whose wall time is
  within the 5 s of § 16 on an idle host, recorded with the commit it was measured at.
- `docs/design/topospec-v0.1.md`: an item of R28 saying what is bounded, the margin and why; § 16's
  five seconds stays the target, and the KPI `validate_seconds_1k` (kpis/catalogue.yaml,
  docs/kpis.md) stays a reported wall time, not a gate; the item says so.
- `Taskfile.yml`: the `slow` step selects the new test in place of the wall-time benchmark (and its
  description says so); the test that pins the name of the selected test follows it.
  `crates/topospec-core/Cargo.toml` and `Cargo.lock` if a
  dev-dependency is added.
- Ordering: after `story:audit-once` (the `slow` task it changed) and after
  `story:declared-lifecycle`, which also edits the design document's § 22, and after
  `story:approval-records`, which changes the loader whose work the baseline counts, and after
  `story:audit-in-parts`, which edits the `slow:audit` task beside the `slow` task in `Taskfile.yml`.

## Out of Scope

The 5 s figure of § 16 and the wall-time KPI, which stay; the test step's 120 s budget, which stays
wall time; CI, where the benchmark does not run.

## Acceptance

The ignored test `load_speed::the_work_bound_holds_and_fails_on_added_work`, run by `task slow`, passes when the measured validate stays within the committed baseline's margin and the same run with a fixed amount of added work above the margin exceeds it, where at f1d6f82 no test bounds the work of the run and the benchmark bounds only wall time.
