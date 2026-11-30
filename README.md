# TopoSpec

TopoSpec describes the architecture of a software ecosystem as a typed graph: logical systems,
their purpose and boundaries, the contracts and capabilities they offer, typed relationships
between them (a build dependency, a contract in use, a specification realized, a runtime call),
ownership and lifecycle. It checks that graph against policies such as "no build cycles" or
"foundations do not depend on their consumers", compares it with what repositories and package
manifests show, and reports a verdict with the evidence and the coverage behind it.

A system's identity does not depend on where its code lives. A repository can move to another
organization, or a system can graduate under a new brand, without the system becoming a different
node in the graph.

The first ecosystem described with it is beyond10x itself, starting with its public repositories.

**Status:** under construction. The Rust workspace and its checks exist; `topospec validate` checks one declaration file
([`docs/format.md`](docs/format.md)); the other subcommands do nothing yet. Read
[`docs/design/topospec-v0.1.md`](docs/design/topospec-v0.1.md).

[MetaSpec](https://github.com/beyond10x/metaspec) reads topospec as a specification pack; how to
build it and render topospec's docs site is in [`docs/metaspec-pack.md`](docs/metaspec-pack.md).

## Checks

```console
task check
```

Requires [Task](https://taskfile.dev).

## License

Apache License 2.0, see [`LICENSE`](LICENSE).
