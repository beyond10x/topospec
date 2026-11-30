# The declaration format `topospec/0.1`

`topospec validate --spec <file>` reads one YAML file in this format, the ecosystem file, and the
system files it names. The design is [`design/topospec-v0.1.md`](design/topospec-v0.1.md) § 6 to
§ 8; the typed model is the ESS system in [`../spec/`](../spec/), one domain per block in
numbered layer directories (design § 22 R13). Fixtures:
[`../fixtures/validate/`](../fixtures/validate/) and the b10x instance
[`../fixtures/b10x/`](../fixtures/b10x/).

## Shape

```yaml
schema: topospec/0.1                 # required, exactly this value
ecosystem:                           # required
  id: demo                           # required
  name: Demo                         # optional
  purpose: An example                # optional
  system_lifecycle:                  # optional; see "Declared lifecycle"
    states: [{name: experimental}, {name: retired, terminal: true}]
    transitions: [{from: experimental, to: retired, note: abandonment}]
  assessments:                       # optional; see "Declared lifecycle"
    - {name: graduation, readings: [true, false, later]}
  approval_rules:                    # optional; see policy.md "Exceptions and approvals"
    - {subject: exception, approvers: [{role: owner_of_each_affected_system}]}
system_files:                        # optional, a list; see "System files"
  - systems/gamma.yaml
policy_files:                        # optional, a list; see policy.md
  - policies/layers.yaml
systems:                             # a list (may be empty); required without system_files
  - id: demo:alpha                   # required
    name: Alpha                      # optional
    kind: library                    # required, closed set (§ 6.3)
    domain: systems                  # required
    layer: primitives                # optional, closed set (§ 6.3)
    lifecycle: experimental          # required, a declared state (§ 6.3 without a declaration)
    owner: demo:maintainers          # required
    purpose: Read the nouns          # required
    assessments:                     # optional; see "Declared lifecycle"
      - {name: graduation, reading: later, reason: No second consumer yet}
    bindings:                        # optional
      - {id: demo:alpha/repository, kind: repository, locator: https://example.org/alpha}
    capabilities:                    # optional; the system is the provider
      - {id: demo:alpha/parse, context: parsing}
    contracts:                       # optional; the system is the provider
      - {id: demo:alpha/api, kind: package_api, stability: stable, reference: alpha@1}
aliases:                             # optional
  - {name: alpha, target: demo:alpha}
relationships:                       # optional
  - id: demo:beta-uses-alpha
    type: build_depends_on           # closed set, the 14 edge types of § 7
    source: {kind: system, id: demo:beta}
    target: {kind: system, id: demo:alpha}
    status: proposed                 # optional, closed set: proposed, accepted (§ 8)
    justification: beta/Cargo.toml line 9 names alpha   # optional
policies:                            # optional; see policy.md
  - id: demo:layers
    select: {edge_types: [build_depends_on]}
    assert: {target_layers: [semantics, primitives]}
    severity: error
    mode: report
    explanation: Build down or across
exceptions:                          # optional; see policy.md "Exceptions and approvals"
  - id: demo:alpha-may-build-up
    policy_id: demo:layers
    scope: {kind: system, id: demo:alpha}
    rationale: Alpha builds up until its interface moves down
    approval: [demo:alpha-may-build-up/approval]
    created_revision: sha256:<hex>
    expiry: 2027-06-30T00:00:00Z
approvals:                           # optional; the approvals of the exceptions
  - id: demo:alpha-may-build-up/approval
    approver: demo:maintainers
    subject: {kind: exception, id: demo:alpha-may-build-up}
    revision: sha256:<hex>          # the exception's digest, `topospec approval digest --spec`
    approved_at: 2026-11-30T12:00:00Z
```

- The file is UTF-8, at most 16 MiB (16,777,216 bytes); a byte order mark at its start is
  dropped. It holds no YAML tag (`!name`, `!!binary`, `!!str`, `!`). Tags are found by a second
  pass with the safe-Rust parser `saphyr-parser`; text it cannot read is `TS-YAML` even where the
  first parser (libyaml, through `serde_yaml_ng`) accepted it.
- Every field not listed is refused. Every string is non-empty. A `null` value counts as absent.
  A number is never a string: `1`, `1.0` and an integer of any size are a wrong type, and the keys
  `1`, `1.0` and `'1'` are three different keys.
- Every ID (each `id`, `owner`, `domain`, alias `name` and `target`, endpoint `id`, an
  exception's `policy_id`, scope `id` and `approval` entries, an approval's `approver` and
  subject `id`, an approval rule's `owner`) matches
  `^[A-Za-z0-9][A-Za-z0-9._:/-]*$`: ASCII only, no space, no line break, no `->`, `#` or `?`,
  and no `/` at the start (design § 22 R9, R11). A scoped ID uses `/`, as in `demo:alpha/parse`.
- Closed sets: system `kind`, `layer`, binding `kind`, contract `kind` and `stability`, endpoint
  `kind` and relationship `type` take exactly the values of `spec/0-foundation/shared.yaml`. A
  system's `lifecycle` is a state of the lifecycle its ecosystem declares, or, where it declares
  none, one of the wire values of the `System` lifecycle in `spec/2-model/system.yaml`, the six
  states of § 6.3; the loader reads any non-empty string, and a state outside the lifecycle is
  `TS-LIFECYCLE-STATE` (see "Declared lifecycle", design § 22 R30).
- An alias's `target` is a system ID or another alias.
- Endpoint kinds `system`, `capability` and `contract` must name a declared entity of that kind
  (a `system` endpoint may name an alias). `component` names nothing yet: the model declares
  `Component` (`spec/2-model/system.yaml`), but this version reads no components. `authority`,
  `infrastructure` and `artifact` belong to other specifications and are not resolved.
- A declared system's ID carries the qualifier of the ecosystem that declares it: `<ecosystem
  id>:` followed by at least one character, such as `demo:alpha` in the ecosystem `demo`
  (`TS-QUALIFIER`, design § 22 R14). The ESS `SystemId` cannot state the qualifier of one
  ecosystem, so the resolver checks it. A reference to a system of another ecosystem, such as an
  endpoint `other:gamma`, is a reference, not a declaration: it is not checked for the qualifier
  (and is `TS002` while nothing declares it).
- `owner` and `domain` are references to things this version does not declare; they are not
  resolved.
- A relationship's `status` says whether the edge is intended yet: a `proposed` edge does not
  authorize a dependency in strict mode until it is `accepted` (design § 8). Its `justification`
  is text, such as the manifest line that motivates the edge. Both are optional and stay absent
  when absent (design § 22 R12; `Relationship` and `RelationshipStatus` in `spec/`).
- A Cargo package binding has the ID `<system>/package/<package name>` and, as its locator, the
  URL of its `Cargo.toml` at a pinned commit:
  `https://github.com/<owner>/<repository>/blob/<commit>/<path>/Cargo.toml` (design § 22 R12).
  `topospec validate` does not check that the locator exists.
- A repository subpath binding (`kind: repository_subpath`) has, as its locator, the URL of a
  directory of a repository: `https://github.com/<owner>/<repository>/tree/<ref>/<path>`, `<ref>`
  one path part such as `HEAD`. The Cargo adapter attributes the manifests under `<path>` to the
  binding's system (design § 22 R21, [`cargo-evidence.md`](cargo-evidence.md)); `topospec
  validate` does not check the locator.

## Model fields this version does not read

The ESS model in `spec/` holds more than `topospec/0.1` reads (design § 22 R14). The loader
refuses each of these as an unknown field until a story makes it read them:

| model | fields not read |
|---|---|
| `System` | `owns`, `excludes`, `roles`, `domains`, `criticality`, `brand`, `placeholders` (`name` is read) |
| `Component` | the entity (`component_id`, `system_id`) |
| `Relationship` | `optional`, `scope`, `conditions`, `environment`, `version_constraint` |
| `Contract` | `visibility`, `version_scheme`, `compatibility_policy` |
| `Ecosystem` | `policy_refs` (`schema_version` is the file's `schema`, and `aliases` are read at the top of the file) |
| `Assessment`, `SystemLifecycle` | none: each is a field of the authored form (below) |
| `Policy` | none: every field is read ([`policy.md`](policy.md)) |
| `Exception`, `Approval` | none: every field is read ([`policy.md`](policy.md) "Exceptions and approvals") |
| `Observation`, `Change` | the entities: a topology declares none of them; a change is a change file ([`change.md`](change.md)) |

The reverse holds too: every field the loader reads is a field or a relation of its ESS entity
(design § 22 R14, R15), under the same name except where the model holds it another way:

| read | held in the model as |
|---|---|
| a system's `lifecycle` | the state of the `System` lifecycle; under a declared lifecycle, the `System` field `declared_lifecycle` (design § 22 R30) |
| a system's `capabilities` and `contracts` | the `Capability` and `Contract` entities that name the system as their `provider` |
| a system's `assessments` | the `Assessment` entities that name the system (`spec/4-composition/ecosystem.yaml`) |
| an ecosystem's `system_lifecycle` | the `SystemLifecycle` entity that names the ecosystem, absent where it declares none |
| a policy's `select` and `assert` (§ 9.1) | the fields `scope` and `predicate` (§ 6.1) |
| an exception's `scope`, `{kind, id}` | the union `ExceptionScope`, tagged by `kind`, its ID the content |
| an approval's `subject`, `{kind, id}` | the union `ApprovalSubject`, tagged by `kind`, its ID the content |
| an approver, `{role: owner_of_each_affected_system}` or `{owner: <owner>}` | the union `Approver`, tagged by `role`: the unit variant `owner_of_each_affected_system`, or `owner` with the owner as its content |
| a change file's `approvals`, records ([`change.md`](change.md)) | `Approval` entities that the `Change` field `approvals` references by ID |
| each `id` | the entity's identity, such as `system_id` |

The ID character set of the model (the newtype `Id`, its alphabet and invariants) is the one
`TS-ID-CHARS` checks.

## Declared lifecycle

Design § 22 R30. An ecosystem may declare the lifecycle of its systems and the assessments they
record, in its `ecosystem` mapping. Without `system_lifecycle` the six states of § 6.3 and the
transitions of § 11.1 apply (`experimental` to `incubating`, `incubating` to `validated`,
`validated` to `graduated` and back to `incubating`, `experimental` to `retired`, `incubating`,
`validated` and `graduated` to `deprecated`, `deprecated` to `retired`). The fixture
[`../fixtures/declared-lifecycle/`](../fixtures/declared-lifecycle/) declares eight states.

```yaml
ecosystem:
  id: demo
  system_lifecycle:
    states:                          # required, at least one, each name once
      - name: graduation-candidate   # required: the value of a system's `lifecycle`
        organization: incubator      # optional: the organization a system in it belongs to
        requirements: [approved graduation proposal under review]   # optional, text
      - {name: retired, terminal: true}   # optional `terminal`, true or false (false)
    transitions:                     # optional, each from-to pair once
      - from: graduation-candidate   # required, a declared state, not a terminal one
        to: retired                  # required, a declared state
        requirements: [no consumer still requires it]   # optional, text
        note: abandonment            # optional, text
  assessments:                       # optional, each name once
    - name: graduation               # required
      readings: [true, false, later] # required, at least one, each once
systems:
  - id: demo:delta
    lifecycle: graduation-candidate
    assessments:                     # optional, each name once
      - {name: graduation, reading: true, reason: The graduation criteria are met}
```

- A state without `organization` keeps the system's organization. An `organization` is a
  reference to an organization (OrgSpec's), checked against `TS-ID-CHARS` and not resolved.
- A reading is text; a YAML boolean is read as `true` or `false`, so `[true, false, later]` needs
  no quotes. Every other value is text as elsewhere in the format.
- Each defect of the declaration itself is `TS-SCHEMA`, at the field that holds it: no state, a
  state, transition, assessment or reading declared twice, a transition from or to a state not
  declared, a transition from a terminal state, a `terminal` that is not a boolean, an assessment
  without readings, and a system that records two assessments of one name.
- In the canonical form the states are sorted by name, the transitions by `from` and `to`, the
  assessments by name, and requirements and readings by their text; `terminal` is always
  written. An ecosystem without these declarations, and a system without assessments, have no such
  keys in the canonical form, so their digest is the one they had before (`fixtures/b10x/`
  declares none).

A topology that loads and resolves is then checked against the declaration. Each finding is an
enforced violation (§ 12.2): `topospec validate` and `topospec change validate` print it after the
policy findings, sorted by code, then path, then message, and exit 1, with or without `--strict`.
A system declared in a system file is named by that file, as every finding there is
(`$.system_files[<name>].systems[<id>]`).

| code | finding |
|---|---|
| `TS-ASSESSMENT-NAME` | a system records an assessment the ecosystem does not declare (`...assessments[<name>].name`) |
| `TS-ASSESSMENT-READING` | a system's assessment gives a reading the ecosystem does not declare for its name (`...assessments[<name>].reading`) |
| `TS-LIFECYCLE-STATE` | a system's `lifecycle` is not a state of the declared lifecycle, or, without one, not one of the six states of § 6.3 (`...lifecycle`) |
| `TS-LIFECYCLE-TRANSITION` | a change's `transition` moves a system along a transition the lifecycle does not list ([`change.md`](change.md)) |

```text
TS-LIFECYCLE-STATE $.system_files[systems/steward.yaml].systems[demo:zeta].lifecycle: system `demo:zeta` is in the state `archived`, which is not a state of the ecosystem's system_lifecycle: deprecated, experimental, graduated, graduation-candidate, incubating, maintained, retired, validated
```

`topospec check`, `topospec graph` and `topospec discover` read such a topology as invalid input,
as they read a state outside the six of § 6.3 before an ecosystem could declare its lifecycle: a
`TS-LIFECYCLE-STATE`, `TS-ASSESSMENT-NAME` or `TS-ASSESSMENT-READING` finding exits 2 with the
lines `topospec validate` prints ([`conformance.md`](conformance.md), [`graph.md`](graph.md),
[`observations.md`](observations.md), [`cargo-evidence.md`](cargo-evidence.md); design § 22 R30
(4)). None of them reads a change, so `TS-LIFECYCLE-TRANSITION` is `topospec change validate`'s alone, and none of
the four is a finding of `topospec check`'s answer.

## System files

Design § 22 R12. `system_files` belongs to the authored document, not to the ESS model in
`spec/`. An ecosystem file may name system files in `system_files`. A system file holds `schema` (the same
value) and `systems`, nothing else:

```yaml
schema: topospec/0.1
systems:
  - id: demo:gamma
    kind: tool
    domain: engineering
    lifecycle: experimental
    owner: demo:maintainers
    purpose: Check the nouns
```

- A name is a relative path of plain names, separated by `/`, under the ecosystem file's
  directory. An absolute path, a `..` or `.` part and an empty part are refused (`TS-FILE`), and so
  is a name that reaches a file outside that directory through a symbolic link, a name that is not
  a regular file (a directory, a pipe, a device), a file that cannot be read, and a name given
  twice. Text that is not read from a file (no directory) names no system
  files.
- Each file is bounded on its own: at most 16 MiB, flow collections (`[...]`, `{...}`) nested at
  most 32 deep, UTF-8, no tag, no key given twice. A file over either bound is not parsed
  (`TS-INPUT-SIZE`; the nesting below).
- All files are bounded together: at most 1,024 system files, and at most 64 MiB (67,108,864
  bytes) read from all files, the ecosystem file included (`TS-INPUT-SIZE`, at `$.system_files`
  for the count and at the file that passes the sum). Every file is read before any is parsed;
  past either bound no system file is parsed.
- The systems of every file join the systems of the ecosystem file. IDs are unique across all of
  them (`TS001`).
- A finding in a system file has the path `$.system_files[<name>]` in place of `$`, for example
  `TS-SCHEMA $.system_files[systems/gamma.yaml].systems[demo:gamma].colour: unknown field`.

## Canonical form and digest

The file is read into the typed model, then every list is sorted by its ID (aliases by name, then
target), absent lists become empty lists and absent optional fields stay absent. The canonical form
is that model as JSON with object keys in byte order and no whitespace. `--digest` prints
`sha256:<hex>` of it on stdout; two files that differ only in the order of their lists and keys
have one digest. With system files the canonical form is that of the merged topology: it covers
the content of every file read, and neither the order of `system_files` nor which file declares a
system changes it. A topology split over files and the same topology in one file have one digest.
Policies and policy files follow the same rules; a topology without policies has no `policies` key
in its canonical form ([`policy.md`](policy.md)); so do exceptions, approvals and approval rules,
sorted by ID (the rules by subject kind, an exception's approvals and a rule's approvers sorted,
each once), and a topology without them has no such keys. The digest identifies the input, not its
verdict: `--digest` prints it whenever the file loads and resolves (no exit-2 finding), also when
a TS003 cycle or an enforced policy finding makes the run exit 1, so a change to such a topology
can name it as its base revision ([`change.md`](change.md); design § 22 R18 (10)).

## Diagnostics

Each finding is one line on stderr, `<code> <path>: <message>`, sorted by code, then path, then
message. `<path>` is a location in the document: `$` is its root, `.key` a field, `[label]` a
list item named by its `id` (an alias by its `name`), or by its index when it has none. Control
characters and Unicode line and paragraph separators in a path or a message are written escaped
(`\n`, `\r`, `\t`, else `\u{hex}`), so a finding is always one line. Any finding exits 2. Output
that cannot be written (a full disk, a closed pipe) exits 4 (design § 12.2).

| code | finding |
|---|---|
| `TS-INPUT-SIZE` | a file is over 16 MiB or nests flow collections deeper than 32 (`flow collections nest deeper than 32 at line <n>`), an ecosystem file names over 1,024 system files or over 1,024 policy files, or the files read, policy files included, are over 64 MiB together; such input is not parsed (design § 22 R11, R12, R28 (6)) |
| `TS-FILE` | a file cannot be read, or a system or policy file is named by an absolute path, a path with a `..`, `.` or empty part, a path that leaves the ecosystem file's directory through a symbolic link, a path that is not a regular file, or twice across `system_files` and `policy_files`; or text that is not a file names system or policy files |
| `TS-YAML` | the text is not UTF-8, not one YAML document, holds a YAML tag, or the tag pass cannot read it |
| `TS-DUPLICATE-KEY` | a key given twice in one mapping |
| `TS-SCHEMA` | a missing or unknown `schema`, an unknown field, a missing field, a wrong type, an empty string or a value outside a closed set |
| `TS001` | an ID declared twice; ecosystem, system, binding, capability, contract, relationship, policy, exception and approval IDs share one namespace |
| `TS002` | a reference that does not resolve: an endpoint, an alias target that is neither a system nor an alias, or an exception's policy, scope or approval, or the exception an approval approves ([`policy.md`](policy.md)) |
| `TS-ALIAS-AMBIGUOUS` | an alias declared twice, or an alias that is also a declared ID |
| `TS-ALIAS-CYCLE` | an alias chain that returns to its start |
| `TS-ID-CHARS` | an ID outside `^[A-Za-z0-9][A-Za-z0-9._:/-]*$` (design § 22 R9, R11) |
| `TS-QUALIFIER` | a declared system whose ID does not start with `<ecosystem id>:` and one more character (design § 22 R14) |

Each code has its `fixtures/validate/fail-<code>.yaml`, except `TS-INPUT-SIZE`: a 16 MiB file is
not committed, and its tests build the input. A file with `TS-INPUT-SIZE`, `TS-YAML` or
`TS-DUPLICATE-KEY` findings is read no further. An unknown `schema` is the
only finding reported for its file. `TS-SCHEMA` findings stop the run before the resolver. The
findings of every file read come out together, sorted.

The nesting of flow collections is bounded because both YAML parsers take time that grows with
the square of it (a 128 KB file of nested `[` took 20 s). Before either parser reads a file, one
pass over its text, linear in its length, counts the nesting: each `[` and `{` opens a collection
and each `]` and `}` closes one, except in a comment and in the lines of a block scalar (`|`,
`>`), which are skipped, and in a quoted scalar, where a closing bracket closes only what the same
scalar opened. A bracket in a plain scalar counts too, so the count is never shallower than the
parsers nest, at worst deeper. Over 32 the file is refused with `TS-INPUT-SIZE $: flow
collections nest deeper than 32 at line <n>`, the line where the count first passes 32. The
deepest YAML file of this repository nests 3 (design § 22 R28 (6)). Block nesting is parsed in
linear time and bounded by the parser's recursion limit (`TS-YAML`).

A file without these findings is then checked against the graph checks of
[`graph.md`](graph.md): `TS003`, a cycle in the build projection, exits 1. Then its policies are
evaluated ([`policy.md`](policy.md)): `TS003`, `TS004` and `TS005` findings of a `mode: report`
policy are printed and exit 0; with `--strict`, or of a `mode: enforce` policy, an `error` finding
exits 1. Then the systems are checked against the ecosystem's lifecycle and assessments (see
"Declared lifecycle"); each such finding exits 1. Then the exceptions are checked against their
expiry and the ecosystem's approval rules ([`policy.md`](policy.md) "Exceptions and approvals"):
with `--strict` a `TS015` finding exits 1.
