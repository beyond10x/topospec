# AGENTS.md: topospec

TopoSpec specifies system compositions in general, on ESS (Executable System Specifications):
systems and their parts, typed relationships, layers, lifecycle, policies, evidence and
conformance. Software architecture is one domain pack; others are planned, for example
organizations, read from orgspec documents. What exists is `topospec/0.1` and the checker for the
software-architecture domain: repositories, packages, contracts, build and test edges, and the
GitHub and Cargo readers. The general core and the domain-pack boundary are planned (design v0.2,
not written yet): do not describe or build a pack mechanism or an orgspec reader as existing.
Humans start at [`README.md`](README.md); the design is
[`docs/design/topospec-v0.1.md`](docs/design/topospec-v0.1.md), and its § 22 is the decision
record.

## State

Slice 1 in progress (2026-11-30): the Rust workspace and gate exist; `topospec validate` loads, normalizes and resolves an ecosystem file and the system files it names (`docs/format.md`), and accepts the b10x fixture (`fixtures/b10x/`, six systems) and reports build cycles (TS003, `docs/graph.md`); it evaluates the policies of the topology (TS003 to TS005, `docs/policy.md`), printing a `mode: report` finding and exiting 1 on an enforced one, and `topospec validate --strict` fails on any `error` finding; `topospec graph --view build --format mermaid` renders the build projection (`fixtures/b10x/generated/build.mmd`); `topospec change validate` applies a relocation-only change in memory at its base revision and prints the post-state digest and the diff (`docs/change.md`); `topospec discover --adapter github` observes each repository binding on GitHub, unauthenticated, and writes `fixtures/b10x/observations/github.json` (`docs/observations.md`); `topospec discover --adapter cargo` reads the Cargo manifests at the commits those observations pinned, without running anything, and writes the dependencies and their coverage to `fixtures/b10x/observations/cargo.json` (`docs/cargo-evidence.md`); `topospec check` runs what `validate` runs, compares the topology with those observations and answers `topospec-check/1` with a verdict (PASS, FAIL exit 1, UNKNOWN exit 3) and fingerprinted findings (`docs/conformance.md`); the draft MetaSpec manifest names `topospec check` as the pack's tool, and `metaspec render` draws its findings on the parts and links they name (`docs/metaspec-pack.md`); the `check` workflow runs `topospec validate --strict` over the b10x fixture as a blocking step and `topospec check` report-only, uploading its answer (design § 22 R25). Public repository.

## Map

| path | what |
|---|---|
| `docs/design/topospec-v0.1.md` | the design; § 18 milestones, § 20 open decisions, § 22 decision record |
| `docs/format.md` | the declaration format `topospec/0.1` that `topospec validate` reads, its canonical form and its diagnostic codes |
| `docs/projection.md` | the parts/links projection `topospec-graph/1` that `topospec graph --format parts-links` writes for MetaSpec, and the derived link IDs |
| `docs/policy.md` | policy documents, the predicates TS003 to TS005 and `topospec validate --strict`; exceptions, approvals, the approval rules of an ecosystem and TS015 (design § 22 R31) |
| `docs/change.md` | change files, the operation `relocate`, TS-STALE-BASE, TS-CONSUMER-REFERENCE and `topospec change validate`; the approvals of a change and TS013 (design § 22 R31) |
| `docs/observations.md`, `docs/cargo-evidence.md` | what `topospec discover` writes: observations (GitHub) and Cargo evidence with its coverage section |
| `docs/conformance.md` | `topospec check`: the comparison with observations, the verdicts, the findings and their fingerprints, and the answer `topospec-check/1` (design § 22 R23) |
| `docs/kpis.md` | the KPI catalogue of the pack: one section per KPI, the `reads` forms and the gate rule (design § 22 R17) |
| `docs/metaspec-pack.md` | topospec as a MetaSpec pack: how to build `metaspec` (tag 0.2.0) and run `pack check` and `docs build` over this repository, the document class and its views, `trust` and `render` with the tool (design § 22 R19, R24); the gate does not run MetaSpec |
| `docs/pack-check.json` | the recorded `metaspec pack check --json` over `ci/pack-manifest.yaml` (`metaspec-pack-check/1`), refreshed by hand when the manifest or the pack changes; no file of the repository is named `metaspec*.json` (R13 (4)) |
| `docs/metaspec-pack-render.txt` | the recorded output of `metaspec render` over `ci/pack-manifest.yaml` after `metaspec trust`, one line per drawn document and the summary, refreshed by hand with `pack-check.json` (R24 (3)); held by `crates/topospec-core/tests/pack_tool.rs` |
| `ci/pack-manifest.yaml` | the draft MetaSpec pack manifest, read with `--manifest`: `blocks` (the blocks of `spec/`, R13), `kpis` (`kpis/catalogue.yaml`, R17), `documents` (the class `ecosystem` over `fixtures/b10x/generated/*.yaml`, one view per edge family, R19; the class `example` over `fixtures/pack/*.topospec-graph.yaml`, R24) and `tool` (`topospec check`, R24); held by `crates/topospec-core/tests/spec_design.rs`, `kpis.rs`, `pack_manifest.rs` and `pack_tool.rs` |
| `kpis/catalogue.yaml` | the KPI catalogue `topospec-kpis/1` that MetaSpec reads through the `kpis` section of `ci/pack-manifest.yaml` |
| `spec/` | the ESS system of the nouns (§ 6, § 7, § 11.1), a MetaSpec pack: one block per domain in a numbered layer directory, `<n>-<layer>/<block>.yaml`, a block referencing only its own or lower layers (design § 22 R13); `ess-inputs.yaml` pins the `ess` release; `negative/` holds refused examples |
| `fixtures/validate/` | `pass-<name>.yaml` and one `fail-<code>.yaml` per diagnostic code, the cases of `topospec validate` |
| `fixtures/graph/` | `pass-<name>.yaml` and `fail-<code>-<case>.yaml`, the cases of the graph checks of `topospec validate` (`docs/graph.md`) |
| `fixtures/policy/` | `pass-<name>.yaml` and `fail-<code>-<case>.yaml`, the cases of the policies of `topospec validate --strict` (`docs/policy.md`) |
| `fixtures/change/` | `pass-<name>` and `fail-<code>[-<case>]`: a `.yaml` change file that `topospec change validate` reads against `fixtures/b10x/ecosystem.yaml`, or a directory holding its own `ecosystem.yaml` and `change.yaml` (`docs/change.md`) |
| `fixtures/conform/` | `<verdict>-<type>/`: `ecosystem.yaml`, `observations.json`, `expected.json` (the answer of `topospec check --strict --format json`) and `reordered/`; `error-stale-projection/`, a stale projection `topospec check --projection` refuses |
| `fixtures/pack/` | the documents of the pack's class `example`: `<case>.topospec-graph.yaml`, the projection of `src/<case>.yaml`, where `topospec check --projection` finds it (R26); `fail-TS003`, a build cycle, and `fail-TS004`, an upward build edge, each marked by the tool on a link, and `pass-layers`, which has no violation and answers UNKNOWN without observations; each in an ecosystem of its own (`docs/metaspec-pack.md`, R24, R26) |
| `fixtures/b10x/` | the b10x instance (§ 22 R1, R2): `ecosystem.yaml`, one file per system under `systems/`, its three reviewed policies under `policies/`, and the pinned commits and placeholders in its `README.md` |
| `fixtures/negative/` | `upward-build-edge/`: the b10x fixture with one appended `build_depends_on` from a semantics system to an execution system, which `topospec validate --strict` and `topospec check --strict` refuse with TS004 (`crates/topospec-cli/tests/negative.rs`, design § 22 R25) |
| `fixtures/declared-lifecycle/` | an ecosystem that declares its own system lifecycle (eight states, eleven transitions, the organization per state) and the assessment `graduation`, its systems in three system files, and `changes/graduate-delta.yaml`, a declared transition; `crates/topospec-cli/tests/lifecycle.rs` runs it and one copy per rule (`docs/format.md` "Declared lifecycle", design § 22 R30) |
| `fixtures/approval/` | `ecosystem.yaml`, the topology its change cases are written against; `fail-TS015-<case>.yaml` and `fail-TS013-<case>.yaml`, an exception or a change without the approval its rule requires or an expired exception, each with its `pass-` twin that differs in one value; every approval names its subject's digest (`topospec approval digest`); `crates/topospec-cli/tests/approval.rs` runs them (`docs/policy.md` "Exceptions and approvals", design § 22 R31) |
| `.engineering/planning/` | AEP store: epics M0–M4, stories of the § 18.1 vertical slice, critic reviews |
| `crates/topospec-core/` | the pure core: model, load, resolve, graph, policy, change, observe, conform; no network IO |
| `crates/topospec-cli/` | the `topospec` CLI, one file per subcommand under `src/cmd/` |
| `crates/topospec-adapters/` | the discovery adapters and their network IO (GitHub, Cargo), with a replay of recorded responses for the tests |
| `ci/` | `prose-paths.txt`, the one list of planning and prose paths, whose lines `!<path>` name the files a test reads and `!<pattern>` the trees the tests read (`crates/`, `fixtures/`, `spec/`), never prose (design § 22 R27; a test derives the files from the Rust sources and fails on one missing, and each pattern must match a file); `prose-only.sh` decides from it whether the `check` job of a pull request skips the build and the tests (tested in `crates/topospec-cli/tests/prose_paths.rs`); `spec-diff-baseline.sh` chooses the baseline of `task spec-diff` and `spec-diff.sh` compares `spec/` with it and reads `spec/acknowledgements.yaml` in its one layout (design § 22 R20, both tested in `crates/topospec-core/tests/spec_diff.rs`); `pack-manifest.yaml`, the draft MetaSpec pack manifest (its own row) |
| `Taskfile.yml` | `task check`: files, no Python, the plan, the boundary checks of the b10x fixture the `check` job also runs as its own steps, in the same order before anything builds: `topology:validate` (`validate --strict`) and `topology:check` (`check`, report-only), design § 22 R25; then the ESS specification (`spec`), its diff against the baseline (`spec-diff`, R20), fmt, clippy and the tests (120 s step, 60 s per test); `task slow`: the slow lane, never run by `task check`, first the § 16 benchmark (`crates/topospec-core/tests/load_speed.rs`, design § 22 R5, R28), then `task slow:audit`, the ESS mutation audit of `spec/`, compared with the committed result the test step reads (`crates/topospec-core/tests/mutation_audit.rs`, R29) |
| `.github/workflows/` | `check.yml`, the `check` job: the gate of every pull request and push to `main`; `slow.yml`, the CI lane `slow`: `task slow:audit` on a change of `spec/`, the committed audit result or its test, not a required check (design § 22 R29 (5), tested in `crates/topospec-core/tests/audit_lane.rs`) |
| `.github/workflows/pages.yml` | workflow `Documentation validation`. Job `Build documentation` builds and checks the site on every pull request and push to `main`, with no planning-only skip: `npm ci`, type check, build, then three steps bounded at 2 min each (the 120 s step budget): the unit tests of the check (`npm test`), `website/scripts/site-check.mts` on the build, and its planted fixtures (`npm run check:fixtures`); 15 min job bound. A fixture step over 2 min is split into steps, never given a longer bound. Its last step uploads `website/build` with `actions/upload-pages-artifact`, only on a push to `main` or a manual run on `main`. Job `Deploy documentation` (`deploy`) runs on that same condition, needs the build job, alone holds `pages: write` and `id-token: write` (the workflow default is `contents: read`) and publishes the upload to GitHub Pages with `actions/deploy-pages`, in the `github-pages` environment, which allows only `main`; the site is https://beyond10x.github.io/topospec/. A pull request never deploys. Tested in `crates/topospec-core/tests/docs_publish.rs` |
| `website/` | the documentation site: Docusaurus on `@beyond10x/docs-system` (pinned by commit in `package.json` and `package-lock.json`). The pages are `docs/*.md`, `docs/design/topospec-v0.1.md` and `getting-started.md`, read in place (`docusaurus.config.ts`, `sidebars.ts`); never copy their text. `product.json` is the landing page, whose lede is the first paragraph of `README.md`: change both together. A file exists for the site when git tracks it (`src/tracked.ts`, `git ls-files` once per build): the pages of `docs/`, link targets and included transcripts; an ignored or untracked file is none of them. `src/remark-repository-links.ts` rewrites a link to a repository file that is not a page to GitHub on `main`, and fails the build on a target outside the repository or not tracked, and on an anchor the target lacks on GitHub (a heading by GitHub's slug rule or an HTML `id` for Markdown, `src/github-anchors.mts`; `#L<n>` or `#L<n>-L<m>` within the lines of another file; none on a directory); `src/remark-include-file.ts` fills a code block marked `file=<path>` with a transcript, and refuses any other file. `getting-started/*.txt` are the transcripts the getting-started page shows, held by `crates/topospec-cli/tests/getting_started.rs`, which runs each command line (`$ topospec` and words of `[A-Za-z0-9-_./=:,+]` separated by single spaces, nothing else) and asserts that the `file=` blocks of `getting-started.md` are the transcripts, each once: after a change of the b10x fixture or of the output of `validate`, `graph` or `check`, write what the test prints into them. `scripts/site-check.mts`: `npm run check` after `npm run build`, `npm run check:fixtures` for the planted fixtures (under `.site-check/`, each a copy of the tracked files with one defect: a broken link of each form, a machine path in the output, a landing page that does not open with README.md's first paragraph; the list is `FIXTURES` in the script); `npm test` for its unit tests (`scripts/site-check.test.mts`: the machine-path needles in each escaped form, the GitHub anchors). `node_modules/`, `build/`, `.docusaurus/` and `.site-check/` are not committed; locally, build through `slot` |

## Owns

- The TopoSpec model: entities, identities, the relationship algebra (design § 6, § 7).
- Policy evaluation, exceptions and verdicts (§ 9, § 10.4, § 10.5).
- Discovery and projection adapters and their evidence records (§ 10.2, § 13).
- The b10x instance, as a fixture in `fixtures/b10x/` until a separate instance repository is
  decided (§ 22 R1).

## Does not own

- General system semantics: ESS. Specification packs: MetaSpec. Actors and authority: OrgSpec.
  Infrastructure: CloudSpec. Agent architectures: AgenticSpec. TopoSpec references their
  identities; it does not redefine them (§ 4).
- Any hosting change: a repository transfer, rename, ruleset or metadata write. Projections plan
  such changes; applying one is a separate authorized operation (§ 12.2).

## Rules

- **Specs first.** A noun gets its typed home (per the M0 decision, § 22) before code.
- **Tests** are Rust tests and ESS scenarios. No shell, AWK or jq tests. **No Python** in anything
  committed.
- Builds and tests go through [`slot`](https://github.com/beyond10x/slot). The test step ends
  within 2 minutes and no test runs over 60 s. The § 16 performance benchmark runs in a `slow`
  lane, never in the test step; so does the ESS mutation audit, whose committed result the test
  step holds to `spec/` (§ 22 R29): after a change of `spec/`, run `task slow:audit` and commit the
  result. The CI lane `slow` reruns it and fails when the committed file is not its result.
- **Pure core.** Model, resolver, graph and policy do no network IO (§ 12.1). Adapters do.
- **Fixtures** describe public repositories only. Anything about non-public repositories waits
  for the owner's decision (§ 22 R2).
- **Public repository.** No person name, no company or customer name, no non-public repository or
  service name, no local path and no reference to private instruction files in any file, commit
  message or pull request text.
- **Planning** changes go through the `aep` CLI only; never edit a file under
  `.engineering/planning/` by hand.
