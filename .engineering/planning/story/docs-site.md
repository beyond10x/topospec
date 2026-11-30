---
format: aep.planning-md/3
id: story:docs-site
kind: story
status: implemented
title: 'Docs: a public documentation site built and checked on every pull request'
relations:
- serves: vision:topospec
- decomposes: epic:public-docs-and-release
scope:
- confidence: cited
  path: .github/workflows/pages.yml
- confidence: cited
  path: AGENTS.md
- confidence: cited
  path: crates/topospec-cli/tests
- confidence: cited
  path: website
revision: 17
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T09:28:41Z", actor: "human:operator", revision: 15}
- {from: "proposed", to: "active", at: "2026-11-30T09:28:42Z", actor: "human:operator", revision: 16}
- {from: "active", to: "implemented", at: "2026-11-30T10:26:14Z", actor: "human:operator", revision: 17, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
## Outcome

TopoSpec has a public documentation site in the shape the other beyond10x specification projects use:
a Docusaurus site under `website/` built on `beyond10x/docs-system`, a product landing page, and the
reference pages a new user needs, built and checked on every pull request. Publishing it is a
separate step on the owner's word.

## Context

The owner asked for public-facing documentation like the recent sibling projects (2026-11-30).
The orgspec repository is the model: `website/` with `docusaurus.config.ts`, `sidebars.ts`,
`product.json` in `b10x-product-landing/1`, the `@beyond10x/docs-system` dependency pinned by commit,
a `Documentation validation` workflow (`pages.yml`, job `Build documentation`: build, link check, a
check that the build holds no machine path) and a separate `Documentation site` workflow that
publishes through the shared `project-site` workflow of the `beyond10x/website` repository.
TopoSpec's prose lives in `docs/`: format, change, graph, conformance, policy, projection,
observations, cargo-evidence, kpis, metaspec-pack, and `docs/design/topospec-v0.1.md`; the records
`docs/pack-check.json` and `docs/metaspec-pack-render.txt` are not pages. Those pages link to files
outside `docs/` (`../spec/`, `../fixtures/`, `../ci/`, `../kpis/catalogue.yaml`).

## Scope

- `website/`: Docusaurus site on `@beyond10x/docs-system` (pinned by commit, as orgspec pins it),
  `product.json` landing page that opens with the first paragraph of README.md (system compositions
  in general; software architecture is the first domain pack), sidebars over the existing `docs/`
  pages read in place (no second copy of their text, no edit to `docs/*.md`), and a getting-started
  page under `website/` that says how to get the CLI (built from source with `cargo install --git`
  and `--locked` until a release exists; the release is a later story of this epic) and walks the
  b10x fixture through `validate`, `graph` and `check`.
- The outputs the getting-started page shows are committed files under `website/` that the page
  includes; a Rust test of `crates/topospec-cli/tests/` runs the same commands on the b10x fixture
  and compares their output with those files, so the page cannot drift from the CLI. It adds one
  module line to `crates/topospec-cli/tests/main.rs`, which `story:declared-lifecycle` (active, beside
  it) also adds to; the later merge keeps both lines, and no other file of that story is touched.
- A link-rewrite plugin in `website/`: a link from a page to a repository file or directory outside
  `docs/` becomes a link to it on the default branch of github.com/beyond10x/topospec; the records
  and the design document are linked the same way where they are not pages.
- `.github/workflows/pages.yml`, workflow `Documentation validation`, job `Build documentation`: runs
  on every pull request and push to main, with no planning-only skip, so `ci/prose-paths.txt` stays
  the one list the `check` job reads and no second list exists. The build fails on a broken link
  (`onBrokenLinks` and `onBrokenMarkdownLinks: throw`) and on a machine path in the output. A
  committed check in `website/`, run by the job after the build, asserts that the landing page opens
  with README.md's first paragraph, and builds three fixture copies of the site, one with a planted
  broken link, one with a planted machine path and one whose landing page does not open with that
  paragraph, and expects the check to fail on each. The getting-started output test runs in `task
  check`.
- `AGENTS.md`: rows for `website/` and `pages.yml`.
- Not in scope: the publishing workflow (`docs-publish.yml`) and any deployment; that waits for the
  owner's word.

## Acceptance

On the pull request that adds `website/`, the job `Documentation validation / Build documentation`
passes, and its committed site check fails on each of three planted fixtures (a broken link, a
machine path in the output, a landing page that does not open with README.md's first paragraph),
where today the repository has no site and no such job.
