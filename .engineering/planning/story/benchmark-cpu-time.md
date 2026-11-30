---
format: aep.planning-md/3
id: story:benchmark-cpu-time
kind: story
status: implemented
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
revision: 15
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T09:28:41Z", actor: "human:operator", revision: 8}
- {from: "proposed", to: "active", at: "2026-11-30T12:08:11Z", actor: "human:operator", revision: 11}
- {from: "active", to: "implemented", at: "2026-11-30T12:42:36Z", actor: "human:operator", revision: 15, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
## Outcome

The § 16 benchmark of `task slow` bounds the work the validate run does, counted as the number of
heap allocations and the bytes allocated by the process during the measured run, against a committed
baseline with a fixed margin, so load from other processes on the host does not fail it and a
regression of the code that allocates more still does. Wall time and CPU time are still measured and
printed per phase.

## Context

On 2026-11-30, at host load 47 on 20 cores, the benchmark of 1,000 systems and 20,000 relationships
measured 5.59 s wall time over the clean topology (load and resolve 4.68 s) and failed its 5 s
bound; the same run eleven seconds later measured 3.34 s (load and resolve 2.15 s) and passed, on
the same commit (f1d6f82). Wall time on a shared host measures the host. CPU time grows under load
too (shared caches and cores), and the tag pass runs on a second thread, so the process's CPU time
exceeds its wall time.

Revision 4 bounded user-space instructions retired. On 2026-11-30 a probe found that both build nodes
the shared build pool runs `task slow` on (32-vCPU cloud instances) expose no hardware event source
(`/sys/bus/event_source/devices` lists breakpoint, kprobe, msr, software, tracepoint and uprobe), so
no instruction count can be opened there. Allocations and allocated bytes are counted by a counting
global allocator in the test crate, work on every host, and do not depend on load; AGENTS.md of the
organization bounds a browser step by bytes and requests where no instruction counter exists. An
instruction count is out of scope until a node that runs the lane has a counter.

## Scope

- `crates/topospec-core/tests/load_speed.rs` (or a module of the test crate beside it): the work-bound
  test runs both topologies of R28 (5), the clean one and the upward chain, as the wall-time test does
  today, and keeps that test's assertions on each (the findings, the exit status, the TS005 line); it
  replaces `validate_of_1000_systems_and_20000_relationships_ends_within_5_s`, which is removed; a counting
  global allocator in the test crate only (the core crate stays free of unsafe code and process
  calls); count allocations and allocated bytes over the measured run, across every thread of the
  process; fail when either exceeds the committed baseline by more than the margin; the same test also
  runs the measured validate with
  a fixed amount of added allocation and expects the bound to fail on it; print wall time, CPU
  time, allocations and bytes per phase.
- The committed baseline (a file beside the test) with both counts per topology, the margin, the commit it was
  measured at and the wall time of that run; the margin chosen from the spread of at least 5 runs,
  recorded with min and max.
- `docs/design/topospec-v0.1.md`: R28 (1), (2) and (5) amended to name the new test and to say that the
  5 s of each topology is printed against the target, not asserted; a new item of R28 saying what is
  bounded, the margin and why, and that
  an instruction count waits for a node with a counter; § 16's five seconds stays the target, and the
  KPI `validate_seconds_1k` (kpis/catalogue.yaml, docs/kpis.md) stays a reported wall time, not a gate;
  the item says so.
- `Taskfile.yml`: the `slow` step selects the new test in place of the wall-time benchmark (and its
  description says so); the test that pins the name of the selected test follows it.
  `crates/topospec-core/Cargo.toml` and `Cargo.lock` if a dev-dependency is added.
- Ordering: after `story:audit-once`, `story:declared-lifecycle`, `story:approval-records` and
  `story:audit-in-parts` (all merged on the integration branch at d1d9337).

## Out of Scope

The 5 s figure of § 16 and the wall-time KPI, which stay; the test step's 120 s budget, which stays
wall time; CI, where the benchmark does not run; an instruction count, until a node that runs the
lane exposes a hardware counter.

## Acceptance

The ignored test `load_speed::the_work_bound_holds_and_fails_on_added_work`, run by `task slow`, passes when, for each of the clean and the upward-chain topology, the measured validate keeps the assertions of the removed wall-time test and its allocations and allocated bytes stay within that topology's committed baseline margin, and the same run with a fixed amount of added allocation above the margin exceeds it, where at d1d9337 no test bounds the work of the run and the benchmark bounds only wall time.
