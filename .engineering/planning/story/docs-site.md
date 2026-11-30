---
format: aep.planning-md/3
id: story:docs-site
kind: story
status: draft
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
  path: website
revision: 8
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
  `product.json` landing page, sidebars over the existing `docs/` pages read in place (no second
  copy of their text, no edit to `docs/*.md`), a getting-started page under `website/` that walks
  the b10x fixture through `validate`, `graph` and `check`.
- A link-rewrite plugin in `website/`: a link from a page to a repository file outside `docs/`
  becomes a link to that file on the default branch of github.com/beyond10x/topospec; the records
  and the design document are linked the same way where they are not pages.
- `.github/workflows/pages.yml`, workflow `Documentation validation`, job `Build documentation`: runs
  on every pull request and push to main, with no planning-only skip, so `ci/prose-paths.txt` stays
  the one list the `check` job reads and no second list exists. The build fails on a broken link
  (`onBrokenLinks` and `onBrokenMarkdownLinks: throw`) and on a machine path in the output; a planted
  broken link and a planted machine path each fail it once, shown in the story's report.
- `AGENTS.md`: rows for `website/` and `pages.yml`.
- Not in scope: the publishing workflow (`docs-publish.yml`) and any deployment; that waits for the
  owner's word.

## Acceptance

The check `Documentation validation / Build documentation` of the pull request builds a site whose
output holds the landing page and the getting-started page and fails on a planted broken link and on
a planted machine path, where today the repository has no site and no such check.
