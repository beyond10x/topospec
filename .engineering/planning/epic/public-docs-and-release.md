---
format: aep.planning-md/3
id: epic:public-docs-and-release
kind: epic
status: draft
title: Public documentation site and first release
relations:
- serves: vision:topospec
revision: 2
---
## Outcome

TopoSpec can be found, read and installed by someone outside the project: a public documentation
site in the shape of the sibling specification projects, and a first release. Serves the adoption of
`vision:topospec`.

## Context

The owner asked on 2026-11-30 for public-facing documentation like the recent sibling projects
(orgspec and others) and for a release. § 20 item 10 is decided: the name stays and the first release
is tagged without a trademark search.

## Scope

- `story:docs-site`: the site under `website/`, built and checked on every pull request.
- Follow-ups on the owner's word, each its own story when given: publishing the site, tagging the first release.

## Out of Scope

Any change in the shared `beyond10x/website` or `docs-system` repositories; those are requests to their
owners.

## Acceptance

The check `Documentation validation / Build documentation` passes on the pull requests of the default
branch, where today the repository has no documentation check.
