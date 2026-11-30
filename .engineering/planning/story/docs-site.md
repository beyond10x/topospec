---
format: aep.planning-md/3
id: story:docs-site
kind: story
status: draft
title: 'Docs: a public documentation site built and checked on every pull request'
relations:
- decomposes: epic:m2-semantic-mvp
- serves: vision:topospec
- depends_on: story:prose-read-by-tests
scope:
- confidence: cited
  path: .github/workflows/pages.yml
- confidence: cited
  path: ci/prose-paths.txt
- confidence: cited
  path: website
revision: 4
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
a `Documentation validation` workflow (`pages.yml`: build, link check, a check that the build holds no
machine path) and a separate `Documentation site` workflow that publishes through the shared
`project-site` workflow of the `beyond10x/website` repository. TopoSpec's prose lives in `docs/`
today (format, cli, conformance, policy, projection, observations, cargo-evidence, kpis,
metaspec-pack) and `docs/design/topospec-v0.1.md`.

## Scope

- `website/`: Docusaurus site on `@beyond10x/docs-system` (pinned by commit, as orgspec pins it),
  `product.json` landing page, sidebars over the existing `docs/` pages (no second copy of their
  text), a getting-started page that walks the b10x fixture through `validate`, `graph` and `check`.
- `.github/workflows/pages.yml`: build on every pull request and push to main; the build fails on a
  broken link and on a machine path in the output; the planning-only skip leaves it running for a
  change under `website/` or `docs/`.
- A Rust test, or the existing prose classifier test, that a change under `website/` alone is not
  prose.
- Not in scope: the publishing workflow (`docs-publish.yml`) and any deployment; that waits for the
  owner's word.

## Acceptance

The `Documentation validation` job of the pull request builds the site from `website/` and passes,
where today the repository has no site and no such job.
