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
  `--spec`, or else the first that exists of: `<dir>/src/<name>.yaml` for a projection
  `<dir>/<name>.topospec-graph.yaml`, the `ecosystem.yaml` in the projection's directory, the one in
  the directory above it (design § 22 R26). The first that exists is taken even when it does not
  load. With none of them the run is refused naming all of them (exit 2). A projection whose
  `source.digest` is not the digest of its source is refused (exit 2): as the wrong source when the
  source is of another ecosystem than the projection's `ecosystem` member, and else as stale. A
  current one is checked as its source is.

  Every refusal about the source names the file: relative to the working directory (`..` for each
  directory above it; a `..` in the path stays as written), followed by `found by the lookup` or
  `given by --spec`. The texts, with `<file>` that path and `<taken>` one of the two phrases:

  | case | text |
  |---|---|
  | no candidate exists | `the projection has no source: none of <candidates> exists, and no --spec` |
  | another ecosystem | `the wrong source: the projection is of the ecosystem "<projection's>", and <file>, <taken>, is of the ecosystem "<source's>"` |
  | stale | `the projection is stale: its source.digest <digest> is not the digest of its source, <digest>; its source is <file>, <taken>` |
  | the source the lookup took does not load or resolve | the line `the lookup took <file> as the projection's source, and it does not load or resolve:`, then the diagnostics, as `--spec` gives them for that file |
  | the source the lookup took has a system outside its lifecycle | the line `the lookup took <file> as the projection's source, and its systems are not in its lifecycle:`, then the findings, as `--spec` gives them for that file |
  This is the form a MetaSpec pack's `tool` section runs, which passes the document's path last.
- `--observations`: one or more files, each `topospec-observations/0.1`
  ([`observations.md`](observations.md)) or `topospec-cargo-evidence/0.1`
  ([`cargo-evidence.md`](cargo-evidence.md)), whose coverage section is read too. Two files that
  hold one observation ID are refused.
- `--strict`: every `error` finding of a policy is a violation, as in `topospec validate --strict`,
  a `proposed` relationship authorizes no dependency (design § 8), and the exceptions are checked
  as `topospec validate --strict` checks them (TS015, below). Without `--strict` no exception is
  checked.
- `--format`: `text` (the default) or `json`.

Exit codes: 0 PASS, 1 FAIL, 3 UNKNOWN; 2 bad arguments, a file that does not load or resolve,
a file with a system in a state its lifecycle does not hold or with an assessment its ecosystem
does not declare, an observation file a reader refuses, or a projection without a source, of the
wrong source or stale; 4 the output cannot be written. A FAIL outranks UNKNOWN: a run with a
violation exits 1 whatever its coverage.

A system's state and assessments are checked as `topospec validate` checks them
([`format.md`](format.md) "Declared lifecycle"), after the file loads and resolves and before
anything else. Each `TS-LIFECYCLE-STATE`, `TS-ASSESSMENT-NAME` or `TS-ASSESSMENT-READING` finding
refuses the run with exit 2, and the refusal is the lines `topospec validate` prints, each naming
the file and the field (design § 22 R30 (4)): before the declared lifecycle such a state was a
loader finding, and a verdict over a topology `validate` refuses would pass the `check` step. A
change's transitions are not read here: `TS-LIFECYCLE-TRANSITION` is `topospec change
validate`'s.

## What a run checks

1. What `topospec validate` checks, through the same function (`policy::check`): the built-in
   TS003 of the build projection ([`graph.md`](graph.md)) and the policies of the topology
   ([`policy.md`](policy.md)).
2. With `--strict`, the exceptions, through the same function as `topospec validate --strict`
   (`approval::exceptions`, [`policy.md`](policy.md) "TS015"), at the time of the run: an
   exception that has expired (`expired-exception`) and each approval its rule requires that it
   lacks (`unapproved-exception`), each a violation of the rule `TS015` (design § 9.4: "Expired
   exceptions fail strict validation"; § 22 R31 (11)). The rule runs when the topology declares an
   exception, and only then has a count.
3. With observations, the comparison (TS006) and the evidence (TS017) below. Without observations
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
Evidence of a repository that no `repository` observation names (a dependency observation, or a
coverage entry, of a repository without one, or a coverage entry without a repository) has no
head to be judged against: its freshness is unknown. Stale evidence and evidence of unknown
freshness prove nothing: they are not compared, and neither can fail a run (R23 (12)).

A system is observed when the run holds evidence of its dependencies at its head: a coverage
entry of the system at its head, or a dependency observation of the system (exact, not stale, of
known freshness). A `repository` observation says nothing of a system's dependencies: it fixes
the head of its repository and makes no system observed, so a run over GitHub observations alone
is UNKNOWN (R23 (9)). The evidence of an observed system is whole when it has a coverage entry
and every coverage entry of the system is `observed`, at the head, with no manifest `unread` and
no dependency `unresolved`, `ambiguous` or `unexamined`.

| type | code | kind | when |
|---|---|---|---|
| `unexpected-edge` | TS006 | violation | an observed dependency that no relationship declares; with `--strict`, also one that only `proposed` relationships declare |
| `missing-required-edge` | TS006 | violation | a declared dependency, not `proposed`, that no observation shows, of an observed system whose evidence is whole |
| `unresolved-target` | TS017 | warning | an observation whose subject or target is no declared system; one finding per subject and unresolved ID |
| `stale-evidence` | TS017 | warning | evidence at a revision other than its repository's head; one finding per subject, repository and revision |
| `freshness-unknown` | TS017 | warning | evidence of a repository that no `repository` observation names; one finding per subject, repository (`no repository` for a coverage entry without one) and revision |
| `missing-observation` | TS017 | warning | a declared system that is not observed; or a declared dependency, not `proposed`, of an observed system, that no observation shows while the system's evidence is not whole, so its absence is not known |
| `incomplete-coverage` | TS017 | warning | an observed system whose evidence is not whole; one finding per system, whose `observed` names what makes it so: the counts above 0, summed over its coverage entries at the head, as `ambiguous <n>, unexamined <n>, unread <n>, unresolved <n>` (`unread` counts manifests), or `no coverage entry`, `no coverage entry at its head`, or `a coverage entry not read whole at its head` |

Missing observations never prove a relationship absent: only evidence that is whole does
(`missing-required-edge`). An observation attributed `ambiguous` counts for nothing.

## Verdict

- FAIL: a violation. Violations are the built-in TS003 cycles, the `error` findings of `mode:
  enforce` policies (of every policy with `--strict`), the TS015 findings with `--strict`,
  `unexpected-edge` and `missing-required-edge`.
- UNKNOWN: no violation, and a TS017 finding or a rule in `not_run`. Every declared system has
  to be observed with whole evidence for a run to pass: zero violations under incomplete coverage
  is no success (§ 10.5, § 18.2).
- PASS: neither. A `mode: report` finding without `--strict` is a warning and does not change the
  verdict.
- PASS_WITH_EXCEPTIONS is not given: exceptions are read, and with `--strict` checked (TS015), but
  no exception is applied to a finding yet (§ 9.4, § 10.4 step 6), so none turns a violation into
  a pass.

An undeclared dependency behind an `unexamined`, `unresolved` or `ambiguous` entry is not seen;
`incomplete-coverage` keeps such a run UNKNOWN (R23 (10)). The KPIs that would count those
dependencies (`undeclared_internal_dependency_count` and the coverage KPIs of its `under`) stay
`planned`.

Over the b10x fixture, `fixtures/b10x/observations/github.json` alone gives UNKNOWN (exit 3), one
`missing-observation` per system; `cargo.json` alone gives UNKNOWN, one `freshness-unknown` per
system; both give UNKNOWN, one `incomplete-coverage` per system, since every system's manifests
left registry or conditional dependencies `unexamined`.

## The answer `topospec-check/1`

The JSON form, two-space indented, keys in this order, a final newline:

| key | value |
|---|---|
| `format` | `topospec-check/1` |
| `ecosystem` | the ecosystem's `name`, or its ID |
| `verdict` | `PASS`, `FAIL`, `UNKNOWN` (`PASS_WITH_EXCEPTIONS` is reserved) |
| `valid` | false only when there is a violation |
| `revision` | the digest of the topology, as `topospec validate --digest` prints it |
| `counts` | per rule that ran, its number of findings: `TS003` (built-in), each policy ID, `TS015` with `--strict` over a topology that declares an exception, and `TS006` and `TS017` with observations |
| `violations` | the findings that fail the run, `gate: true` |
| `warnings` | every other finding, `gate: false` |
| `not_run` | the rules that did not run: `TS006` and `TS017` without observations |
| `kpis` | the KPIs of [`../kpis/catalogue.yaml`](../kpis/catalogue.yaml) with `status: computed`: `build_cycle_count` (every TS003 finding of the answer, the built-in check's and each `graph: acyclic` policy's, R23 (11)), `duplicate_identity_count` and `unresolved_reference_count` (0: a topology with a TS001 or TS002 finding exits 2), `layer_violation_count` (every TS004 finding of the answer) |

A finding has, in this order:

| key | value |
|---|---|
| `rule` | the policy ID, or the code of a built-in check (`TS003`, `TS015`, `TS006`, `TS017`) |
| `code` | the § 9.2 code |
| `type` | `build-cycle` (TS003), `layer-violation` (TS004), `reach-violation` (TS005), `expired-exception` or `unapproved-exception` (TS015), or one of the comparison's types above |
| `gate` | true for a violation |
| `subject` | a part ID or a derived link ID of the projection `topospec-graph/1` (R16 (4)): a cycle's smallest link ID in byte order among the links within it; a refused edge's smallest link ID; a TS005 finding's nearest selected system, where its witness path starts; `unexpected-edge`, `incomplete-coverage` and `missing-observation` of a system, that system; `missing-required-edge` and `missing-observation` of a dependency, the smallest link ID of its relationships; `stale-evidence`, `freshness-unknown` and `unresolved-target`, the subject of the evidence (`<kind> <id>` when it is no declared system); a TS015 finding, the system of the exception's scope, or the link ID of the relationship of its scope |
| `message` | one line of explanation |
| `entities` | the systems or nodes the finding names; for TS015 the systems the exception affects |
| `expected` | what the topology says; for TS015 `an expiry after the time of the run`, or `an approval by <owner> at the exception's digest <digest>` |
| `observed` | what was found; for TS015 `expired at <expiry>` or `no such approval` |
| `evidence` | the relationship or observation IDs it rests on, in byte order; for TS015 the exception's ID |
| `fingerprint` | `sha256:` and the hex digest of the JSON array `[rule, type, subject, entities, expected, observed]` |

The fingerprint holds no time, no evidence ID and no message, so it is the same for a run over the
same facts in another order or observed at another time. Findings come in this order: the built-in
TS003 cycles and the policy findings in the order `topospec validate` prints them, then with
`--strict` the TS015 findings in the order `topospec validate` prints them, then the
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
purpose changed, `expected.json`, the error of `topospec check --format json --projection
projection.yaml` run in that directory, and `expected-spec.json`, the error when `--spec
ecosystem.yaml` names the source.
The tests are `crates/topospec-cli/tests/conform.rs` and `crates/topospec-core/tests/conform.rs`;
where `--projection` finds a source, and the wrong-source refusal, are tested in
`crates/topospec-cli/tests/projection_source.rs` over the examples of `fixtures/pack/`.

## In CI

The `check` job of `.github/workflows/check.yml` runs `task topology:check`, report-only (design
§ 22 R25): `topospec check --spec fixtures/b10x/ecosystem.yaml --observations
fixtures/b10x/observations/*.json --format json`, without `--strict`, its answer written to
`target/topology/check.json` and uploaded as the artifact `topospec-check`. PASS, FAIL and UNKNOWN
(exit 0, 1, 3) pass the step; exit 2 or 4, or a failed build, fail it. Today the answer is
UNKNOWN. The upload runs when the check step ran, passed or failed, and not when it was skipped
or the run was cancelled; a missing answer fails it. `task check` runs the same task, right after
`task topology:validate` and before any of its tasks builds, as the forge does.
