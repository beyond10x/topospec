---
format: aep.planning-md/3
id: story:workspace-and-gate
kind: story
status: implemented
title: 'M2: Rust workspace, pinned toolchain and a gate with the 60 s test and 120 s step bounds, equal in CI'
relations:
- decomposes: epic:m2-semantic-mvp
- serves: vision:topospec
scope:
- confidence: cited
  path: .config/nextest.toml
- confidence: cited
  path: .github/workflows/check.yml
- confidence: cited
  path: Cargo.toml
- confidence: cited
  path: Taskfile.yml
- confidence: cited
  path: crates/topospec-cli/Cargo.toml
- confidence: cited
  path: crates/topospec-cli/src/main.rs
- confidence: cited
  path: crates/topospec-cli/tests/main.rs
- confidence: cited
  path: crates/topospec-core/Cargo.toml
- confidence: cited
  path: crates/topospec-core/src/lib.rs
- confidence: cited
  path: crates/topospec-core/tests/main.rs
- confidence: cited
  path: rust-toolchain.toml
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:00:47Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"review_outcome":3}}}
- {from: "proposed", to: "active", at: "2026-11-30T01:30:48Z", actor: "human:operator", revision: 6, decided_on: {"recorded":{"review_outcome":3}}}
- {from: "active", to: "implemented", at: "2026-11-30T01:59:38Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1,"review_outcome":3}}}
---
## Epic

Decomposes `epic:m2-semantic-mvp`.

## Context

The organization's rules for every repository (its § "Tests stay fast" and § "The local gate equals
the forge"): one pinned rustc for the local gate and CI; the test step ends within 120 s, no test
runs over 60 s, the runner kills a test at 60 s and prints the ten slowest; one integration-test
binary per crate. Epic M2: the core does no network IO, held by a test.

## Scope

- `Cargo.toml` workspace with `crates/topospec-core` (no IO) and `crates/topospec-cli`.
  The dependencies the later stories of `crates/topospec-core` need are declared here once
  (`serde`, `serde_json`, `serde_yaml`, `sha2`, and `proptest` as a dev-dependency), so no later
  story edits `crates/topospec-core/Cargo.toml`.
- The module skeleton every later story fills, so no two stories edit one file:
  - `crates/topospec-core/src/lib.rs` declaring `model`, `load`, `resolve`, `graph`, `policy`,
    `change`, `observe`, `conform`, each an empty file;
  - `crates/topospec-cli/src/main.rs` registering subcommands `validate`, `graph`, `change`,
    `discover`, `check`, each in `crates/topospec-cli/src/cmd/<name>.rs` and exiting 2 with
    "not implemented";
  - `tests/main.rs` per crate declaring one module per core module, each an empty file.
- `rust-toolchain.toml` pinning the rustc the other beyond10x Rust repositories use.
- `.config/nextest.toml`: `slow-timeout` with `terminate-after` at 60 s.
- A test in `crates/topospec-core/tests/` that reads `cargo metadata` output and fails when
  `topospec-core` reaches a crate on a deny list of network crates (`reqwest`, `hyper`, `ureq`,
  `tokio`, `std::net` users named in the list).
- `Taskfile.yml`: `task check` runs fmt, clippy with `-D warnings` and the tests; the test step
  fails over 120 s and prints its ten slowest tests. The `plan` step already there stays.
- `.github/workflows/check.yml` running `task check` with the pinned toolchain.

## Acceptance

On one commit, `task check` exits 0 locally and the `check` CI job is green.
