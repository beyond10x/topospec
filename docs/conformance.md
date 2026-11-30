# Conformance: `topospec check` and `topospec-check/1`

`topospec check` compares the declared topology with what was observed of it and gives a verdict
with fingerprinted findings (design [`design/topospec-v0.1.md`](design/topospec-v0.1.md) § 10.4,
§ 10.5, § 12.2). Code: `crates/topospec-core/src/conform.rs` and
`crates/topospec-cli/src/cmd/check.rs`. Decisions: design § 22 R23.

```console
topospec check --spec <file> [--projection <file>] [--observations <file>...] [--strict] [--format json|text]
topospec check --projection <file> [--observations <file>...] [--strict] [--format json|text]
```

- `--spec`: the declaration file, read as `topospec validate` reads it ([`format.md`](format.md)).
- `--projection`: a `topospec-graph/1` projection ([`projection.md`](projection.md)). Its source is
  `--spec`, or else the `ecosystem.yaml` in the projection's directory, or else the one in the
  directory above it. A projection whose `source.digest` is not the digest of its source is stale
  and refused (exit 2). A current one is checked as its source is. This is the form a MetaSpec
  pack's `tool` section runs, which passes the document's path last.
- `--observations`: one or more files, each `topospec-observations/0.1`
  ([`observations.md`](observations.md)) or `topospec-cargo-evidence/0.1`
  ([`cargo-evidence.md`](cargo-evidence.md)), whose coverage section is read too. Two files that
  hold one observation ID are refused.
- `--strict`: every `error` finding of a policy is a violation, as in `topospec validate --strict`,
  and a `proposed` relationship authorizes no dependency (design § 8).
- `--format`: `text` (the default) or `json`.

Exit codes: 0 PASS, 1 FAIL, 3 UNKNOWN; 2 bad arguments, a file that does not load or resolve,
an observation file a reader refuses, or a stale projection; 4 the output cannot be written. A
FAIL outranks UNKNOWN: a run with a violation exits 1 whatever its coverage.

## What a run checks

1. What `topospec validate` checks, through the same function (`policy::check`): the built-in
   TS003 of the build projection ([`graph.md`](graph.md)) and the policies of the topology
   ([`policy.md`](policy.md)).
2. With observations, the comparison (TS006) and the evidence (TS017) below. Without observations
   neither runs: both are listed in `not_run`, and the verdict is UNKNOWN unless there is a
   violation.

A dependency is a `build_depends_on` or `test_depends_on` between two systems. A declared one is a
relationship of that type whose ends, a capability or contract standing for its provider as in
the build view, are two different declared systems. An observed one is an observation of that type
whose subject and target are declared systems (an alias stands for its system), whose attribution
is `exact` and which is not stale; a dependency of a system on itself is not compared.

The head of a repository is the revision of its newest `repository` observation (by
`observed_at`, then revision) with that `source`. Evidence of a repository at another revision is
stale: an observation with that `source`, or a coverage entry of that repository.

| type | code | kind | when |
|---|---|---|---|
| `unexpected-edge` | TS006 | violation | an observed dependency that no relationship declares; with `--strict`, also one that only `proposed` relationships declare |
| `missing-required-edge` | TS006 | violation | a declared dependency, not `proposed`, that no observation shows, of a system whose Cargo evidence was read whole at its head: every coverage entry of the system is `observed`, at the head, with no manifest `unread` and no dependency `unresolved`, `ambiguous` or `unexamined` |
| `unresolved-target` | TS017 | warning | an observation whose subject or target is no declared system; one finding per subject and unresolved ID |
| `stale-evidence` | TS017 | warning | evidence at a revision other than its repository's head; one finding per subject, repository and revision. A stale observation proves nothing: it is not compared |
| `missing-observation` | TS017 | warning | a declared system with no observation that is exact and not stale, and no coverage entry at its head; or a declared dependency, not `proposed`, of an observed system, that no observation shows while the system's evidence is not whole, so its absence is not known |

Missing observations never prove a relationship absent: only evidence that is whole does
(`missing-required-edge`). An observation attributed `ambiguous` counts for nothing.

## Verdict

- FAIL: a violation. Violations are the built-in TS003 cycles, the `error` findings of `mode:
  enforce` policies (of every policy with `--strict`), `unexpected-edge` and
  `missing-required-edge`.
- UNKNOWN: no violation, and a TS017 finding or a rule in `not_run`.
- PASS: neither. A `mode: report` finding without `--strict` is a warning and does not change the
  verdict.
- PASS_WITH_EXCEPTIONS is not given: this version reads no exceptions (§ 9.4).

The verdict does not yet weigh the `unexamined`, `unresolved` and `ambiguous` dependencies of a
coverage section beyond `missing-required-edge`: an undeclared dependency behind one of them is
not seen. The KPIs that would count it (`undeclared_internal_dependency_count` and the coverage
KPIs of its `under`) stay `planned`.

## The answer `topospec-check/1`

The JSON form, two-space indented, keys in this order, a final newline:

| key | value |
|---|---|
| `format` | `topospec-check/1` |
| `ecosystem` | the ecosystem's `name`, or its ID |
| `verdict` | `PASS`, `FAIL`, `UNKNOWN` (`PASS_WITH_EXCEPTIONS` is reserved) |
| `valid` | false only when there is a violation |
| `revision` | the digest of the topology, as `topospec validate --digest` prints it |
| `counts` | per rule that ran, its number of findings: `TS003` (built-in), each policy ID, and `TS006` and `TS017` with observations |
| `violations` | the findings that fail the run, `gate: true` |
| `warnings` | every other finding, `gate: false` |
| `not_run` | the rules that did not run: `TS006` and `TS017` without observations |
| `kpis` | the KPIs of [`../kpis/catalogue.yaml`](../kpis/catalogue.yaml) with `status: computed`: `build_cycle_count` (built-in TS003 cycles), `duplicate_identity_count` and `unresolved_reference_count` (0: a topology with a TS001 or TS002 finding exits 2), `layer_violation_count` (TS004 findings) |

A finding has, in this order:

| key | value |
|---|---|
| `rule` | the policy ID, or the code of a built-in check (`TS003`, `TS006`, `TS017`) |
| `code` | the § 9.2 code |
| `type` | `build-cycle` (TS003), `layer-violation` (TS004), `reach-violation` (TS005), or one of the comparison's types above |
| `gate` | true for a violation |
| `subject` | a part ID or a derived link ID of the projection `topospec-graph/1` (R16 (4)): a cycle's smallest link ID in byte order among the links within it; a refused edge's smallest link ID; a TS005 finding's selected system; `unexpected-edge` and `missing-observation` of a system, that system; `missing-required-edge` and `missing-observation` of a dependency, the smallest link ID of its relationships; `stale-evidence` and `unresolved-target`, the subject of the observation (`<kind> <id>` when it is no declared system) |
| `message` | one line of explanation |
| `entities` | the systems or nodes the finding names |
| `expected` | what the topology says |
| `observed` | what was found |
| `evidence` | the relationship or observation IDs it rests on, in byte order |
| `fingerprint` | `sha256:` and the hex digest of the JSON array `[rule, type, subject, entities, expected, observed]` |

The fingerprint holds no time, no evidence ID and no message, so it is the same for a run over the
same facts in another order or observed at another time. Findings come in this order: the built-in
TS003 cycles and the policy findings in the order `topospec validate` prints them, then the
comparison's, by code, rule and message; none is sorted as text.

An exit 2 prints `{"error": "<text>"}` on stdout in the JSON form, and `topospec check: <text>`
on stderr in the text form. The text form of an answer is `verdict <verdict>`, `revision
<digest>`, one line `violation|warning <rule> <type> <subject>: <message>` per finding, and `not
run <rule>` per rule that did not run.

## Fixtures

`fixtures/conform/<verdict>-<type>/` holds `ecosystem.yaml`, `observations.json` and
`expected.json`, the answer of `topospec check --strict --format json` over them, and `reordered/`,
the same two inputs with lists and keys in another order, which give the same bytes.
`error-stale-projection/` holds `ecosystem.yaml`, a `projection.yaml` made before the system's
purpose changed, and `expected.json`, the error of `topospec check --format json --projection`.
The tests are `crates/topospec-cli/tests/conform.rs` and `crates/topospec-core/tests/conform.rs`.
