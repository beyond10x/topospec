---
format: aep.planning-md/3
id: story:docs-publish
kind: story
status: implemented
title: The docs site is published from main
relations:
- decomposes: epic:public-docs-and-release
- serves: vision:topospec
scope:
- confidence: cited
  path: .github/workflows/pages.yml
- confidence: cited
  path: README.md
- confidence: cited
  path: crates/topospec-core/tests
revision: 6
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T12:52:42Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-30T12:53:57Z", actor: "human:operator", revision: 5}
- {from: "active", to: "implemented", at: "2026-11-30T13:09:57Z", actor: "human:operator", revision: 6, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
## Outcome

The documentation site is published at https://beyond10x.github.io/topospec/ from every push to
`main`, and the README's status line says what the release does, so the first release tag points at
a tree whose front page and published docs agree with the code.

## Context

On 2026-11-30 the owner chose to publish the site through GitHub Pages with GitHub Actions as its
source, and to tag v0.1.0 on `main` with a GitHub release (no crates.io publish). Pages is enabled
with build type `workflow`; `.github/workflows/pages.yml` builds and checks the site on pull requests
and pushes to `main` but deploys nothing. The README's status line on `main` (12466c4) still says the
subcommands other than `validate` do nothing, while `check`, `graph`, `change validate`, `discover`,
`approval digest` and `validate` exist and are tested.

## Scope

- `.github/workflows/pages.yml`: a deploy job that runs only when the ref is `refs/heads/main`, on a
  push or by hand (a manual run from another branch does not deploy), needs
  the build job, uploads the built `website/build` with `actions/upload-pages-artifact` and deploys it
  with `actions/deploy-pages`, both pinned by commit SHA like the other actions; `pages: write` and
  `id-token: write` only on that job, the workflow default stays `contents: read`; the `github-pages`
  environment; a pull request still builds and checks and never deploys.
- `README.md`: the status line lists what the subcommands do today and links the published site.
- Rust tests in `crates/topospec-core/tests/`, in the shape of `audit_lane`: of the workflow file,
  the deploy job's ref condition, its `needs`, its permissions and the pinned actions; of `README.md`,
  the status line without the sentence that the other subcommands do nothing and with a link to the
  published site.
- After the merge, the evidence of the story: the deploy job's run on the push to `main` succeeded and
  the site's URL answers 200 with the landing page.

## Out of Scope

The site's content; the shared `beyond10x/website` and `docs-system` repositories; the release tag
itself, which follows the merge.

## Acceptance

The tests of the workflow file and of the README pass when the deploy job runs only with the ref `refs/heads/main` (on a push or by hand), needs the build job, holds `pages: write` and `id-token: write` while the workflow default stays `contents: read`, and uses pinned `upload-pages-artifact` and `deploy-pages`, and the README status line no longer says the other subcommands do nothing and links https://beyond10x.github.io/topospec/; after the merge the deploy run on `main` succeeds and that URL answers 200 with the landing page; where at 12466c4 `pages.yml` has no deploy job, the README says the other subcommands do nothing, and the URL answers 404.
