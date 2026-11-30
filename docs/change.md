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

One operation exists in this release, `relocate` (§ 11.2 Relocate: change a binding without
changing logical identity):

| field | meaning |
|---|---|
| `op` | `relocate`; any other operation of § 11.2 is a `TS-SCHEMA` finding until its story lands |
| `system` | the system whose binding moves: its ID, or an alias of it (§ 6.2) |
| `from` | the locator the binding holds now |
| `to` | the locator it moves to; not `from` |

Every binding of the system whose locator is exactly `from` moves to `to`. Its ID, its kind, the
system's ID and every other field, every other binding and every relationship stay as they are.

## Checks

The change file is read under the loader's rules ([`format.md`](format.md)): the 16 MiB bound
(`TS-INPUT-SIZE`), `TS-YAML`, `TS-DUPLICATE-KEY`, `TS-SCHEMA` for a missing, unknown or wrong
field and `TS-ID-CHARS` for an ID outside R11's set. Then, in this order:

| code | finding |
|---|---|
| `TS-STALE-BASE` | `base_revision` is not the digest of the topology of `--spec`; the change was written against another revision and nothing is applied, so no other finding is reported (§ 11.2: a stale base revision is rejected) |
| `TS002` | an operation names a system the topology does not declare (`$.change.operations[<n>].system`), or a locator no binding of that system holds (`$.change.operations[<n>].from`) |

The post-state is then resolved again (its findings as in [`format.md`](format.md)) and checked
as `topospec validate` checks a topology: a build cycle (TS003) or an enforced policy finding
exits 1 and prints its lines ([`graph.md`](graph.md), [`policy.md`](policy.md)); a `mode: report`
finding is printed on stderr and does not fail the run. Every finding of the change exits 2, a
finding line as in [`format.md`](format.md), sorted.

## Output

On success, stdout holds the post-state digest and the diff of the pre-state and the post-state:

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

## The ESS command

`RelocateSystem` in `spec/6-evolution/change.yaml` states the same operation for the ESS model:
it addresses the binding it moves by its ID, refuses a binding of another system
(`BindingOfAnotherSystem`) and a binding that no longer holds `from` (`StaleBase`, the part of the
stale-base rule one binding decides), and otherwise sets the binding's locator and nothing else.
`BindSystem` in `spec/2-model/system.yaml` creates the binding it moves (§ 22 R18).
