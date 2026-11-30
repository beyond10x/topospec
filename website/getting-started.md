---
title: Getting started
---

# Getting started

Install the `topospec` command, then walk the b10x example ecosystem through `validate`, `graph`
and `check`. The outputs below are files of the repository that a test compares with what the
command prints, so they are the outputs of the current source.

## Install the command

There is no release yet. Build the command from the source with Cargo; the crate is
`topospec-cli` and the command it installs is `topospec`:

```console
cargo install --git https://github.com/beyond10x/topospec --locked topospec-cli
```

This needs a Rust toolchain at the version the repository pins in `rust-toolchain.toml`, or a
newer one. The example ecosystem lives in the repository, so clone it and run the commands below
from its root:

```console
git clone https://github.com/beyond10x/topospec
cd topospec
```

## Validate the example

`fixtures/b10x/ecosystem.yaml` is the ecosystem file of the example: six systems, each in its own
file under `fixtures/b10x/systems/`, and three policies under `fixtures/b10x/policies/`.
`topospec validate` loads, normalizes and resolves them, checks the build graph for cycles and
evaluates the policies. `--strict` fails on any policy finding of severity `error`; `--digest`
prints the digest of the canonical form, which identifies this input
([the declaration format](../docs/format.md), [policies](../docs/policy.md)).

```console file=getting-started/1-validate.txt
```

Exit 0 and no finding: the declared topology is valid and keeps its policies.

## Draw the build graph

`topospec graph` renders a projection of the topology. The build view holds the systems and the
build dependencies between them; `--format mermaid` writes it as a Mermaid flowchart
([graph projections](../docs/graph.md)):

```console file=getting-started/2-graph.txt
```

## Check it against observations

`topospec check` runs what `validate` runs and then compares the declared topology with what was
observed: here the recorded GitHub observations and the Cargo evidence of the example under
`fixtures/b10x/observations/` ([observations](../docs/observations.md),
[Cargo evidence](../docs/cargo-evidence.md)). The answer is a verdict with fingerprinted findings
([conformance](../docs/conformance.md)):

```console file=getting-started/3-check.txt
```

The verdict is `UNKNOWN`, exit 3: there is no violation, but the evidence of each system is not
whole (finding `TS017 incomplete-coverage`), and zero violations under incomplete coverage prove
nothing. `PASS` (exit 0) needs every declared system observed with whole evidence; `FAIL` (exit 1)
names a violation, such as a build cycle, an enforced policy finding, an observed edge the
declaration lacks or a required one the evidence does not show. `--format json` prints the same
answer as `topospec-check/1`.

## Next

- [The declaration format](../docs/format.md) to describe an ecosystem of your own.
- [Policies](../docs/policy.md) to state the rules its graph must keep.
- [The design](../docs/design/topospec-v0.1.md) for the model behind the format.
