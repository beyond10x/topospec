# Change files and `topospec change validate`

A change is a proposed transition from one topology revision to another (design § 6.1, § 11.2).
`topospec change validate --spec <file> --file <change>` reads the topology of `--spec` as
`topospec validate` does ([`format.md`](format.md)), reads the change file, applies the change in
memory at its base revision, checks the post-state, and prints the post-state digest and the diff.
Nothing is written: a change that validates asserts no external action (§ 11.2, § 12.2). The
decisions behind this page are design § 22 R18.

## Shape

```yaml
schema: topospec/0.1
change:
  id: b10x:relocate-weft-example
  base_revision: sha256:7273e44bbb28b1268d39e45ef0000da09ef5c84353c1cd5067179ffb89c47e22
  actor: b10x:maintainers
  operations:
    - op: relocate
      system: b10x:weft
      from: https://github.com/beyond10x/weft
      to: https://github.com/weft-systems/weft
```

| field | meaning |
|---|---|
| `schema` | `topospec/0.1`, as a declaration file |
| `change.id` | the change's ID (R11's character set, `TS-ID-CHARS`) |
| `change.base_revision` | the digest of the topology the change was written against, as `topospec validate --digest` prints it |
| `change.actor` | who proposes the change (an OrgSpec actor reference, text; the § 6.1 minimum) |
| `change.operations` | the operations, applied in order, each to the result of the one before; at least one |

Two operations exist in this release; any other operation of § 11.2 is a `TS-SCHEMA` finding
until its story lands. `relocate` (§ 11.2 Relocate: change a binding without changing logical
identity):

| field | meaning |
|---|---|
| `op` | `relocate` |
| `system` | the system whose binding moves: its ID, or an alias of it (§ 6.2) |
| `from` | the locator the binding holds now |
| `to` | the locator it moves to; not `from` |

Every binding of the system whose locator is exactly `from` moves to `to`. Its ID, its kind, the
system's ID and every other field, every other binding and every relationship stay as they are.

### Transition

`transition` (§ 11.1, design § 22 R30) moves a system to another lifecycle state:

| field | meaning |
|---|---|
| `op` | `transition` |
| `system` | the system that moves: its ID, or an alias of it (§ 6.2) |
| `to` | the state it moves to; the state it leaves is the one it is in (no `from`: a `from` is an unknown field) |

```yaml
operations:
  - op: transition
    system: demo:delta
    to: graduated
```

The system's `lifecycle` becomes `to`; nothing else changes. When the ecosystem's lifecycle
([`format.md`](format.md) "Declared lifecycle"; without one, the transitions of § 11.1) lists no
transition from the state the system was in to `to`, the move is `TS-LIFECYCLE-TRANSITION` (below).
Operations apply in order, so a second transition of the same system leaves the state the first
one entered.

## Checks

The change file is read under the loader's rules ([`format.md`](format.md)): the 16 MiB bound
(`TS-INPUT-SIZE`), `TS-YAML`, `TS-DUPLICATE-KEY`, `TS-SCHEMA` for a missing, unknown or wrong
field (and for a `to` equal to `from`) and `TS-ID-CHARS` for an ID outside R11's set. Then, in
this order:

| code | finding |
|---|---|
| `TS-STALE-BASE` | `base_revision` is not the digest of the topology of `--spec`; the change was written against another revision and nothing is applied, so no other finding is reported (§ 11.2: a stale base revision is rejected) |
| `TS002` | an operation names a system the topology does not declare (`$.change.operations[<n>].system`), or a locator no binding of that system holds at the current base (`$.change.operations[<n>].from`) |

Every finding of the change, and of a spec that does not load, exits 2, one finding line as in
[`format.md`](format.md) each, in the typed order of the core (code, then path, then message), the
order `topospec validate` prints its loader findings in; not sorted as text.

The post-state is then resolved again (its findings as in [`format.md`](format.md)) and checked
as `topospec validate` checks a topology, by the one function both commands call
(`policy::check`): its lines are printed on stderr in the order `topospec validate` prints them,
the TS003 lines of [`graph.md`](graph.md) first, then the policy findings in the order of
[`policy.md`](policy.md), not sorted again as text, then the lifecycle findings of the post-state
([`format.md`](format.md) "Declared lifecycle": `TS-ASSESSMENT-NAME`, `TS-ASSESSMENT-READING`,
`TS-LIFECYCLE-STATE`). A build cycle (TS003), an enforced policy finding or a lifecycle finding
exits 1; a `mode: report` finding is printed and does not fail the run.

Then each transition the lifecycle does not list, one line in order of operation, exit 1, an
enforced violation (§ 12.2):

```text
TS-LIFECYCLE-TRANSITION $.change.operations[0].to: system `demo:delta` moves from `graduation-candidate` to `maintained`, a transition the ecosystem's system_lifecycle does not list
```

Then the change's consumer references (§ 11.2 Relocate: "verify redirects and consumer
references"): each end of a relationship that names the artifact at a locator the change
relocates still names the old locator. Each is one line after the post-state's lines, in order of
relationship ID, end (`source`, then `target`) and locator, and exits 1, an enforced violation
(§ 12.2):

```text
TS-CONSUMER-REFERENCE $.relationships[demo:docs-link].target: relationship `demo:docs-link` names the artifact `https://example.org/demo/alpha`, which the change relocates to `https://example.org/elsewhere/alpha`
```

| code | finding |
|---|---|
| `TS-LIFECYCLE-TRANSITION` | a `transition` moves a system from its state to `to`, and the ecosystem's lifecycle lists no such transition (§ 11.1 where it declares none); exit 1 |
| `TS-CONSUMER-REFERENCE` | a relationship's `source` or `target` is `{kind: artifact, id: <from>}` for the `from` of a relocation; exit 1 |

## Output

When the change applies and the post-state resolves, stdout holds the post-state digest and the
diff of the pre-state and the post-state, whether the run exits 0 or 1: the digest identifies the
post-state, not its verdict, as `topospec validate --digest` prints the digest of a topology with
a TS003 cycle (design § 22 R18 (10)).

```text
post-state sha256:<hex>
bindings changed: 1
  b10x:weft/repository locator https://github.com/beyond10x/weft -> https://github.com/weft-systems/weft
systems changed: 0
edges changed: 0
```

- A binding is changed when it is added, removed, or its kind or locator differs:
  `<id> added`, `<id> removed`, `<id> kind <a> -> <b>`, `<id> locator <a> -> <b>`.
- A system is changed when it is added, removed, or any of its fields other than its bindings
  differs: `<id> added`, `<id> removed`, `<id> changed`.
- An edge is a `(source, type, target)` of a relationship, the endpoints named as
  [`graph.md`](graph.md) names a node; an edge is changed when one side holds it and the other
  does not: `added <source> <type> <target>`, `removed <source> <type> <target>`. The edge diff
  is the graph diff of `GraphPredicates` (design § 22 R7), per edge type.

Each count is the number of lines under it. Text from the input is escaped as in a finding, so
every entry is one line.

## Fixtures

`fixtures/change/` holds `pass-<name>` and `fail-<code>[-<case>]` cases. A case that is a file is a
change file read against `fixtures/b10x/ecosystem.yaml`; a case that is a directory holds its own
`ecosystem.yaml` and `change.yaml`, for a topology the b10x fixture does not show
(`fail-TS-CONSUMER-REFERENCE/`, an artifact endpoint at a relocated locator).

## The ESS command

`RelocateSystem` in `spec/6-evolution/change.yaml` states the same operation for the ESS model:
it addresses the binding it moves by its ID and refuses what the CLI refuses, in the CLI's order
(§ 22 R18 (8)): a relocation to the locator it moves from (`SameLocator`; `TS-SCHEMA` in the
CLI), a binding of another system (`BindingOfAnotherSystem`) and a binding not at `from`
(`BindingNotAtFrom`; both `TS002` in the CLI at a current base). Otherwise it sets the binding's
locator and nothing else. The ESS model holds no topology digest, so `TS-STALE-BASE` has no ESS
refusal. `BindSystem` in `spec/2-model/system.yaml` creates the binding it moves (§ 22 R18).

`TakeDeclaredTransition` in `spec/4-composition/ecosystem.yaml` states a transition under a
declared lifecycle: it refuses an ecosystem without one (`NoDeclaredLifecycle`) and a transition
the declaration does not list (`UndeclaredTransition`, `TS-LIFECYCLE-TRANSITION` in the CLI). The
state it leaves is input there, not the system's stored state (design § 22 R30). A transition of
the six default states is one of the System lifecycle's own commands (`IncubateSystem` and the
rest, `spec/2-model/system.yaml`).
