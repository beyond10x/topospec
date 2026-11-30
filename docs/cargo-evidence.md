# Cargo evidence `topospec-cargo-evidence/0.1`

What `topospec discover --adapter cargo` writes: the dependencies the Cargo manifests of each
observed repository declare, as observations, and a coverage section that says what they cover
and what they leave out (design § 10.2, § 10.3, § 10.4 step 4, § 6.6). `topospec_adapters::cargo`
reads and writes it.

## Shape

```json
{
  "schema": "topospec-cargo-evidence/0.1",
  "observations": [
    {
      "id": "cargo:b10x:weft/product/cloud/crates/weft-platform/Cargo.toml/dependencies.b10x-substrate-sdk",
      "subject": {"kind": "system", "id": "b10x:weft"},
      "assertion": {
        "type": "build_depends_on",
        "target": "b10x:substrate",
        "path": "product/cloud/crates/weft-platform/Cargo.toml",
        "locator": "dependencies.b10x-substrate-sdk",
        "package": "weft-platform",
        "dependency": "b10x-substrate-sdk",
        "source": {"git": "https://github.com/beyond10x/substrate", "rev": "<40-hex commit>"},
        "conditions": []
      },
      "source": "https://github.com/beyond10x/weft",
      "revision": "<40-hex commit>",
      "collector": "topospec-cargo@0.1.0",
      "observed_at": "2026-11-30T12:00:00Z",
      "confidence": "exact-manifest",
      "attribution": "exact"
    }
  ],
  "coverage": {
    "systems": [],
    "bindings": [],
    "relationships": [],
    "unresolved": [],
    "ambiguous": [],
    "unexamined": []
  }
}
```

`observations` holds records of `topospec-observations/0.1` ([`observations.md`](observations.md)),
every field the ESS `Observation` requires included, and a reader checks them as it does there.
The document has its own schema because of `coverage`, which an observation set does not have.

### Observations

One per git or path dependency that maps to exactly one system other than the one whose manifest
declares it.

- `id`: `cargo:<subject>/<manifest path>/<locator>`, each run of characters outside the ID
  alphabet in the path and the locator replaced by one `-`; `-2`, `-3`, … appended when two
  would be equal.
- `assertion.type`: `build_depends_on` for `[dependencies]` and `[build-dependencies]`,
  `test_depends_on` for `[dev-dependencies]` (also spelled with `_`), in a manifest or in one of
  its `[target.<cfg>]` tables.
- `assertion.target`: the system the dependency maps to. `path`: the manifest, relative to the
  repository root. `locator`: the key path of the entry in the manifest, keys quoted as TOML
  quotes them (`target.'cfg(unix)'.dependencies.libc`). `package`: the package whose manifest it
  is. `dependency`: the name of the package depended on, its `package` key where it renames it.
- `assertion.source`: `git` with `rev`, `tag` or `branch` as written, or `path` as written; an
  entry with `workspace = true` gives the workspace's entry. `registry` names a registry other
  than the default one.
- `assertion.conditions`: `target <cfg>` for an entry of a `[target.<cfg>]` table, and
  `feature <name>` for each feature that enables an optional dependency (`dep:<key>`, `<key>`
  or `<key>/<feature>` in its list), or the implicit feature `<key>` when none names it. Empty
  when the dependency always applies.
- `source` and `revision`: the repository's URL and the commit its GitHub observation pinned.
- `confidence`: `exact-manifest`, one entry of one manifest read as text (§ 10.3).
  `attribution`: `exact`; a dependency whose system is not one alone is listed `ambiguous`
  instead of observed.

### Mapping a dependency to a system

- A git dependency names a repository. A package binding of that repository whose package is
  the dependency's maps it to the binding's system; else every system with a repository binding
  to that repository. `https://`, `http://`, `ssh://git@`, `git://` and `git@github.com:` URLs
  on `github.com` are compared by lowercase `<owner>/<name>`, without a `.git` or `/` at the end.
- A path dependency is resolved from its manifest's directory (from the root for a workspace
  entry). A path that leaves the repository, or names a directory with no `Cargo.toml` at the
  commit (generated at build time, say), maps to nothing. Otherwise a package binding of that
  manifest maps it to the binding's system; else every system bound to the repository.
- The manifest's own system is the one a package binding of the manifest names; else every
  system bound to the repository.
- One system on each side, and not the same one: an observation. The same one: a dependency
  within the system, counted as `internal` and not observed, since no relationship joins a
  system to itself. No system: `unresolved`. Several on either side: `ambiguous` (§ 6.6).

### Coverage

- `systems`: one entry per repository binding of each system (and one without `binding` for a
  system with none), sorted by system and binding. `status` is `observed` or `not-observed`;
  `reason` says why not: no GitHub observation of the binding, no repository binding, or no
  `Cargo.toml` at the repository root. An observed entry gives `repository`, `revision`, the
  `manifests` read (the root's and every workspace member's), the manifests of the tree left
  `unread` with the reason (`excluded from the workspace`, `not a workspace member`, `a
  workspace member with no Cargo.toml at the commit`), and how many observations, internal,
  unresolved, ambiguous and unexamined dependencies its manifests gave the system.
- `bindings`: each Cargo package binding (`kind: package`), sorted by ID, read at the commit its
  locator pins, `https://github.com/<owner>/<name>/blob/<commit>/<path>/Cargo.toml` (§ 22 R12
  (5)). `found` when the manifest there names the package of the binding ID
  (`<system>/package/<name>`); `binding-not-found` with the `reason` otherwise: no file at the
  commit, another package name, a locator of another form.
- `relationships`: each declared `build_depends_on` or `test_depends_on` relationship between two
  systems, sorted by ID, `observed` with the IDs of the observations of the same type from its
  source to its target, or `not-observed`. Not observed does not mean absent (§ 10.5).
- `unresolved`, `ambiguous`, `unexamined`: one entry per dependency, with the manifest's
  `systems`, `repository`, `path`, `locator`, `type`, `dependency`, `source`, `conditions`, the
  `targets` of an ambiguous entry and a `reason`. `unexamined` holds every registry dependency
  (`registry`: a registry name is not mapped to a system) and every dependency behind a feature
  or target condition (`condition`, with the `observation` that records it, if one does): the
  adapter does not evaluate features or targets, so each such configuration is not examined.

The file is written two-space indented with keys in the order above and a final newline. A
reader refuses an unknown or a missing key, another schema, an observation
`topospec-observations/0.1` refuses, and a file over 16 MiB.

## `topospec discover --adapter cargo`

```console
topospec discover --adapter cargo --spec <file> --observations <file> --output <file>
                  [--replay <dir> | --record <dir>] [--timeout <seconds>]
```

`--observations` is the GitHub adapter's output for the same spec: each repository binding is
read at the commit its observation names, under the name the API gave it. Requests are GETs sent
without a credential:

1. Per repository, its tree at the commit, `https://api.github.com/repos/<owner>/<name>/git/trees/<commit>?recursive=1`:
   the paths of its manifests. A tree the API cuts short fails the run.
2. Per manifest read, `https://raw.githubusercontent.com/<owner>/<name>/<commit>/<path>`: the root
   `Cargo.toml`, then each workspace member's. A member pattern matches a directory part by part,
   `*` any run of characters and `?` one; a directory under an `exclude` entry is not a member.
3. Per package binding, the manifest its locator names at the commit it names.

A URL is requested once in a run. The adapter parses manifests as TOML; it never runs `cargo`,
a build script or any other file of a repository (§ 16): the test
`cargo::discovery_never_runs_a_build_script` reads `fixtures/adapters/cargo/build-script/`,
whose `build.rs` writes a marker beside itself if it runs, and fails if the marker exists.

Live requests are bounded as the GitHub adapter's are ([`observations.md`](observations.md)).
Exit codes: 0 the output is written; 2 invalid arguments, spec, observations or recording; 4 a
rate limit, an unexpected status or body, a truncated tree, a request over its timeout, or an
output that cannot be written. A failed run writes no output.

A recording keeps, of a tree, its manifests' paths, and of a manifest, after a comment line
saying so, the keys the adapter reads: `package.name`; `workspace.members`, `exclude` and
`dependencies`; `features`; the dependency tables; and in each `[target.<cfg>]` table its
dependency tables. A body is named `.json` or `.txt` by what the recording keeps of it.

## Fixtures

- `fixtures/b10x/observations/cargo.json`: the Cargo evidence of `fixtures/b10x/`, written by one
  live run, unauthenticated, outside the tests:

  ```console
  topospec discover --adapter cargo --spec fixtures/b10x/ecosystem.yaml \
    --observations fixtures/b10x/observations/github.json \
    --record fixtures/adapters/cargo/b10x --output fixtures/b10x/observations/cargo.json
  ```

  The test step replays that recording and compares the result with the committed file byte for
  byte.
- `fixtures/adapters/cargo/demo/`: a hand-written recording with invented names
  (`example-org`) that holds each case above. `build-script/`: the marker test.
