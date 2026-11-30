---
format: aep.planning-md/3
id: story:github-inventory
kind: story
status: implemented
title: 'M3: GitHub adapter writes pinned repository observations for the slice systems'
relations:
- decomposes: epic:m3-observed-topology
- serves: vision:topospec
- depends_on: story:slice-fixture
scope:
- confidence: cited
  path: Cargo.toml
- confidence: cited
  path: crates/topospec-adapters
- confidence: cited
  path: crates/topospec-cli/src/cmd/discover.rs
- confidence: cited
  path: crates/topospec-core/src/observe.rs
- confidence: cited
  path: fixtures/adapters/github
- confidence: cited
  path: fixtures/b10x/observations/github.json
revision: 6
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:00:48Z", actor: "human:operator", revision: 4}
- {from: "proposed", to: "active", at: "2026-11-30T03:42:47Z", actor: "human:operator", revision: 5}
- {from: "active", to: "implemented", at: "2026-11-30T06:32:48Z", actor: "human:operator", revision: 6, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
## Epic

Decomposes `epic:m3-observed-topology`.

## Context

Design § 10.2: start with GitHub and Cargo discovery; use immutable commit references, collector
versions and scope; keep credentials out of evidence. § 10.3: the observation record. The test
step makes no network request.

## Scope

- Files: `crates/topospec-core/src/observe.rs` (the observation record and its JSON form, pure;
  this story owns it), `crates/topospec-adapters/` (new crate; network IO lives here, never in
  `topospec-core`), `crates/topospec-cli/src/cmd/discover.rs`,
  `fixtures/b10x/observations/github.json`, `fixtures/adapters/github/`.
- `topospec discover --adapter github --spec <file> --output <file>`: for each repository binding,
  an observation of visibility, archive state, default branch and its head commit, with
  collector name and version. Pagination and a rate-limit response are handled.
- Tests replay recorded API responses: two pages, a rate-limit response (exit 4 naming the
  adapter), a renamed repository.

## Acceptance

The committed `fixtures/b10x/observations/github.json` holds one observation per repository
binding of `fixtures/b10x/`, each naming a 40-hex commit that exists in that public repository.
