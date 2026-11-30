# TopoSpec

TopoSpec is a specification of system compositions in general, built on ESS (Executable System
Specifications). It describes systems and their parts, typed relationships between them, layers,
lifecycle, policies, evidence and conformance. It checks a composition against policies, compares
it with what can be observed, and reports a verdict with the evidence and the coverage behind it.
Software architecture is one domain pack. Others are planned, for example organizations, read from
orgspec documents.

The current format, `topospec/0.1`, and the checker cover the software-architecture domain:
repositories, packages, contracts, and build and test edges, with a GitHub reader and a Cargo
reader. A system there has a purpose and boundaries, offers contracts and capabilities, and is tied
to others by typed relationships (a build dependency, a contract in use, a specification realized, a
runtime call). Policies such as "no build cycles" or "foundations do not depend on their consumers"
run over that graph. The general core and the boundary between the core and a domain pack are
planned (design v0.2, not written yet).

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
