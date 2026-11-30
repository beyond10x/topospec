---
format: aep.planning-md/3
id: story:cargo-evidence
kind: story
status: implemented
title: 'M3: Cargo adapter writes pinned build-dependency observations for the slice systems'
relations:
- decomposes: epic:m3-observed-topology
- serves: vision:topospec
- depends_on: story:slice-fixture
- depends_on: story:github-inventory
scope:
- confidence: cited
  path: crates/topospec-adapters/src/cargo.rs
- confidence: cited
  path: crates/topospec-adapters/tests/cargo.rs
- confidence: cited
  path: fixtures/adapters/cargo
- confidence: cited
  path: fixtures/b10x/observations/cargo.json
revision: 9
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:00:48Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"review_outcome":2}}}
- {from: "proposed", to: "active", at: "2026-11-30T06:10:35Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"review_outcome":3}}}
- {from: "active", to: "implemented", at: "2026-11-30T07:13:27Z", actor: "human:operator", revision: 9, decided_on: {"recorded":{"test_result":1,"review_outcome":4}}}
---
## Epic

Decomposes `epic:m3-observed-topology`.

## Context

Design § 10.2 Cargo adapter: workspace manifests, dependency kinds, feature and target conditions.
§ 10.3: the observation record. § 6.6: a repository-wide dependency does not imply one for every
system in it; unattributable artifacts are reported ambiguous. § 16: never execute repository
scripts during discovery.

## Scope

- Files: `crates/topospec-adapters/src/cargo.rs`, `crates/topospec-adapters/tests/cargo.rs`,
  `fixtures/adapters/cargo/`, `fixtures/b10x/observations/cargo.json`.
- `topospec discover --adapter cargo`: reads `Cargo.toml` files (no `cargo` invocation, no build
  scripts) at the commit the GitHub observation pinned; one `build_depends_on` or
  `test_depends_on` observation per git or path dependency, with path and locator.
- Attribution: a dependency that maps to one system is observed for it; one that maps to none is
  listed `unresolved`; one that maps to more than one is listed `ambiguous`.
- Dependencies behind a feature or target condition are recorded with the condition and counted
  as unexamined configurations. Registry dependencies (no git or path source) are recorded as
  unexamined too: a registry name is not mapped to a system in the slice.
- A coverage section in `cargo.json`: per slice system, observed or not-observed and why (for
  example no `Cargo.toml` at the root), and the `unresolved` and `ambiguous` lists. Each Cargo
  package binding of `fixtures/b10x/` is listed `found` or `binding-not-found` at its commit.
- A manifest fixture with a `build.rs` that would write a marker file; the test fails if the
  marker exists.

## Acceptance

The coverage section of the committed `fixtures/b10x/observations/cargo.json` lists every Cargo
package binding of `fixtures/b10x/` as `found` at its pinned commit.
