# The b10x fixture

The b10x instance of TopoSpec (design § 18.1, § 22 R1): the six systems of the first vertical
slice, each with its repository binding and a Cargo package binding for every workspace member its
repository publishes. Only public repositories of the beyond10x organization appear (§ 22 R2).

```console
topospec validate --spec fixtures/b10x/ecosystem.yaml
```

[`ecosystem.yaml`](ecosystem.yaml) names one file per system under [`systems/`](systems/) and
declares the relationships between them. `topospec validate` reads these files only; it makes no
network request.

## Pinned commits

Every binding and relationship was read from these commits, the default-branch heads on
2026-11-30. A package binding's locator is its `Cargo.toml` at the commit.

| system | repository | commit | package bindings |
|---|---|---|---|
| `b10x:ess` | [beyond10x/ess](https://github.com/beyond10x/ess/tree/b2953be3f4dd136f4fe58719fe505867a4712a2c) | `b2953be3f4dd136f4fe58719fe505867a4712a2c` | 31 |
| `b10x:cloudspec` | [beyond10x/cloudspec](https://github.com/beyond10x/cloudspec/tree/20b542bb48f0663dac769fb016b6976b4aa0bd6f) | `20b542bb48f0663dac769fb016b6976b4aa0bd6f` | 0 |
| `b10x:weft` | [beyond10x/weft](https://github.com/beyond10x/weft/tree/dc774309d2f3d801c3f8e8d59e968734238ffe3c) | `dc774309d2f3d801c3f8e8d59e968734238ffe3c` | 0 |
| `b10x:substrate` | [beyond10x/substrate](https://github.com/beyond10x/substrate/tree/8f4c90417f513520c29b3680fe65ee7d54a6cf5c) | `8f4c90417f513520c29b3680fe65ee7d54a6cf5c` | 0 |
| `b10x:cortex` | [beyond10x/cortex](https://github.com/beyond10x/cortex/tree/f01fd550bc8d19bfefe323d37cef2a940b52b87f) | `f01fd550bc8d19bfefe323d37cef2a940b52b87f` | 0 |
| `b10x:slot` | [beyond10x/slot](https://github.com/beyond10x/slot/tree/f039ee478d33dc2dfa9c5b9ad9ee8d9746d0c3d2) | `f039ee478d33dc2dfa9c5b9ad9ee8d9746d0c3d2` | 0 |

A workspace member is published when its `publish` setting is not false: absent, or a registry
list. A member with `publish = false`, or with `publish.workspace = true` in a workspace that sets
`publish = false`, gets no package binding. Each system file says which lines decide that.

That each binding exists at its commit is checked against the repositories by the stories
`github-inventory` and `cargo-evidence`, not by `topospec validate`.

## Relationships

Each relationship is `status: proposed`, and its `justification` cites the manifest line that
motivates it: repository, commit, path and line. A pair of systems with no such line has no
relationship.

| relationship | evidence |
|---|---|
| `b10x:cloudspec` `build_depends_on` `b10x:ess` | `crates/cloudspec-sim/Cargo.toml` lines 22 to 26: five ESS crates from git |
| `b10x:weft` `build_depends_on` `b10x:substrate` | `product/cloud/crates/weft-platform/Cargo.toml` line 24: `b10x-substrate-sdk` from git |

## Placeholders

These values are not established; they wait for maintainer review (design § 8, § 15).

| value | systems | why |
|---|---|---|
| `owner: b10x:maintainers` | all six | § 8 names it as a proposed group; ownership is unassigned |
| `lifecycle: incubating` | all six | § 8 says its lifecycle values are placeholders; § 15 does not give one |
| `kind: runtime` | `b10x:cortex` | the design gives no kind for Cortex |
| `layer: composition` | `b10x:cortex` | the design gives no layer for Cortex |
| `layer: execution` | `b10x:slot` | the design gives no layer for Slot |
| `purpose` | `b10x:cortex`, `b10x:slot` | the architectural concern of the system's family in § 15 ("Knowledge", "Engineering tools"), not a statement about the system |

From the design: `kind`, `domain`, `layer` and `purpose` of ESS, CloudSpec, Substrate and Weft
(§ 8); `domain: knowledge` of Cortex and `domain: engineering` of Slot (their § 15 families and the
§ 6.3 domains); `kind: tool` of Slot (§ 15: "Standalone tools such as Slot").
