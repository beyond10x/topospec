# The declaration format `topospec/0.1`

`topospec validate --spec <file>` reads one YAML file in this format. The design is
[`design/topospec-v0.1.md`](design/topospec-v0.1.md) § 6 to § 8; the typed model is the ESS system
in [`../spec/`](../spec/). Fixtures: [`../fixtures/validate/`](../fixtures/validate/).

## Shape

```yaml
schema: topospec/0.1                 # required, exactly this value
ecosystem:                           # required
  id: demo                           # required
  name: Demo                         # optional
  purpose: An example                # optional
systems:                             # required, a list (may be empty)
  - id: demo:alpha                   # required
    name: Alpha                      # optional
    kind: library                    # required, closed set (§ 6.3)
    domain: systems                  # required
    layer: primitives                # optional, closed set (§ 6.3)
    lifecycle: experimental          # required, closed set (§ 6.3)
    owner: demo:maintainers          # required
    purpose: Read the nouns          # required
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
```

- The file is UTF-8, at most 16 MiB (16,777,216 bytes); a byte order mark at its start is
  dropped. It holds no YAML tag (`!name`, `!!binary`, `!!str`, `!`). Tags are found by a second
  pass with the safe-Rust parser `saphyr-parser`; text it cannot read is `TS-YAML` even where the
  first parser (libyaml, through `serde_yaml_ng`) accepted it.
- Every field not listed is refused. Every string is non-empty. A `null` value counts as absent.
  A number is never a string: `1`, `1.0` and an integer of any size are a wrong type, and the keys
  `1`, `1.0` and `'1'` are three different keys.
- Every ID (each `id`, `owner`, `domain`, alias `name` and `target`, endpoint `id`) matches
  `^[A-Za-z0-9][A-Za-z0-9._:/-]*$`: ASCII only, no space, no line break, no `->`, `#` or `?`,
  and no `/` at the start (design § 22 R9, R11). A scoped ID uses `/`, as in `demo:alpha/parse`.
- Closed sets: system `kind`, `layer`, `lifecycle`, binding `kind`, contract `kind` and
  `stability`, endpoint `kind` and relationship `type` take exactly the values of
  `spec/domains/topology.yaml`.
- An alias's `target` is a system ID or another alias.
- Endpoint kinds `system`, `capability` and `contract` must name a declared entity of that kind
  (a `system` endpoint may name an alias). `component` names nothing yet: this version declares no
  components. `authority`, `infrastructure` and `artifact` belong to other specifications and are
  not resolved.
- `owner` and `domain` are references to things this version does not declare; they are not
  resolved.

## Canonical form and digest

The file is read into the typed model, then every list is sorted by its ID (aliases by name, then
target), absent lists become empty lists and absent optional fields stay absent. The canonical form
is that model as JSON with object keys in byte order and no whitespace. `--digest` prints
`sha256:<hex>` of it on stdout; two files that differ only in the order of their lists and keys
have one digest.

## Diagnostics

Each finding is one line on stderr, `<code> <path>: <message>`, sorted by code, then path, then
message. `<path>` is a location in the document: `$` is its root, `.key` a field, `[label]` a
list item named by its `id` (an alias by its `name`), or by its index when it has none. Control
characters and Unicode line and paragraph separators in a path or a message are written escaped
(`\n`, `\r`, `\t`, else `\u{hex}`), so a finding is always one line. Any finding exits 2. Output
that cannot be written (a full disk, a closed pipe) exits 4 (design § 12.2).

| code | finding |
|---|---|
| `TS-INPUT-SIZE` | the file is over 16 MiB; it is not parsed (design § 22 R11) |
| `TS-YAML` | the text is not UTF-8, not one YAML document, holds a YAML tag, or the tag pass cannot read it |
| `TS-DUPLICATE-KEY` | a key given twice in one mapping |
| `TS-SCHEMA` | a missing or unknown `schema`, an unknown field, a missing field, a wrong type, an empty string or a value outside a closed set |
| `TS001` | an ID declared twice; ecosystem, system, binding, capability, contract and relationship IDs share one namespace |
| `TS002` | a reference that does not resolve: an endpoint, or an alias target that is neither a system nor an alias |
| `TS-ALIAS-AMBIGUOUS` | an alias declared twice, or an alias that is also a declared ID |
| `TS-ALIAS-CYCLE` | an alias chain that returns to its start |
| `TS-ID-CHARS` | an ID outside `^[A-Za-z0-9][A-Za-z0-9._:/-]*$` (design § 22 R9, R11) |

Each code has its `fixtures/validate/fail-<code>.yaml`, except `TS-INPUT-SIZE`: a 16 MiB file is
not committed, and its tests build the input. A file with `TS-INPUT-SIZE`, `TS-YAML` or
`TS-DUPLICATE-KEY` findings is read no further. An unknown `schema` is the
only finding reported for its file. `TS-SCHEMA` findings stop the run before the resolver.
