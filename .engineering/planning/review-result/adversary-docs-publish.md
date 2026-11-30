---
format: aep.planning-md/3
id: review-result:adversary-docs-publish
kind: review-result
status: active
title: 'Adversary, story docs-publish: one drift, one note'
relations:
- reviews: story:docs-publish
revision: 1
---
# Adversary, story docs-publish: one document drift, one note

No failing case. A pull request, a fork, a tag push and a manual run from another branch reach neither
the upload nor the deploy; the pins match their tags; every subcommand the README names exists.

```findings
[
{"file":"AGENTS.md","line":53,"category":"contract-drift","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the pages.yml row says publishing is a separate workflow that waits for the owner, while pages.yml now deploys from main"},
{"file":".github/workflows/pages.yml","line":52,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"expression strings compare without case, so the ref check alone passes a branch named Main; the github-pages environment's main-only branch policy is the gate"}
]
```
