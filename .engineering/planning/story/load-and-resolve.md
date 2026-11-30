---
format: aep.planning-md/3
id: story:load-and-resolve
kind: story
status: implemented
title: 'M2: topospec validate loads, normalizes and resolves a topology with deterministic diagnostics'
relations:
- decomposes: epic:m2-semantic-mvp
- serves: vision:topospec
- depends_on: story:model-spec
- depends_on: story:workspace-and-gate
scope:
- confidence: cited
  path: crates/topospec-cli/src/cmd/validate.rs
- confidence: cited
  path: crates/topospec-core/src/load.rs
- confidence: cited
  path: crates/topospec-core/src/model.rs
- confidence: cited
  path: crates/topospec-core/src/resolve.rs
- confidence: cited
  path: crates/topospec-core/tests/load.rs
- confidence: cited
  path: crates/topospec-core/tests/resolve.rs
- confidence: cited
  path: fixtures/validate
revision: 9
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:00:48Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"review_outcome":3}}}
- {from: "proposed", to: "active", at: "2026-11-30T02:12:14Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"review_outcome":3}}}
- {from: "active", to: "implemented", at: "2026-11-30T03:13:59Z", actor: "human:operator", revision: 9, decided_on: {"recorded":{"test_result":1,"review_outcome":4}}}
---
## Epic

Decomposes `epic:m2-semantic-mvp`.

## Context

Design § 8: YAML is the authored form; normalize into a canonical typed representation before
validation and hashing; reject duplicate keys, ambiguous IDs and unsupported schema versions.
§ 6.2: unresolved required internal references block strict validation; alias resolution rejects
ambiguity and cycles. § 12.2 exit codes: 0 pass, 1 enforced violation, 2 invalid input.

## Scope

- Files: `crates/topospec-core/src/{model,load,resolve}.rs`,
  `crates/topospec-cli/src/cmd/validate.rs`, `crates/topospec-core/tests/{load,resolve}.rs`,
  `fixtures/validate/`.
- `topospec validate --spec <file>` over the model of `story:model-spec`.
- Rejections and their stable codes:

  | code | rejection |
  |---|---|
  | `TS-DUPLICATE-KEY` | duplicate YAML key |
  | `TS001` | duplicate system ID |
  | `TS-SCHEMA` | unknown `schema` value |
  | `TS002` | unresolved required reference |
  | `TS-ALIAS-AMBIGUOUS` | an alias naming two systems |
  | `TS-ALIAS-CYCLE` | an alias chain that returns to its start |
  | `TS-ID-CHARS` | an ID holding `->`, `#` or `?`, which MetaSpec link ids cannot carry (design § 22 R9) |

- Duplicate keys: parse through `serde_yaml_ng::Value` or a derived struct, never straight into a
  `HashMap` or `BTreeMap`, which keep the last duplicate without an error
  (`crates/topospec-core/tests/model.rs`, story:workspace-and-gate).
- Canonical form and its SHA-256 digest (`--digest` prints it); diagnostics sorted canonically.
  The test `reordered_input_same_digest` in `crates/topospec-core/tests/load.rs` holds that
  `pass-reordered.yaml` and `pass-minimal.yaml` (one topology, two orders) give one digest.
- Fixture names state the outcome: `fixtures/validate/pass-<name>.yaml`, and
  `fixtures/validate/fail-<code>.yaml` for each code in the table.

## Acceptance

`topospec validate` exits 0 on every `pass-*.yaml` and exits 2 on every `fail-<code>.yaml`
printing that `<code>`.
