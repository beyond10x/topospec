---
format: aep.planning-md/3
id: review-result:critics-docs-publish
kind: review-result
status: active
title: 'Plan critics, docs-publish: rounds 1 and 2'
relations:
- reviews: story:docs-publish
revision: 1
---
# Plan critics, story docs-publish: rounds 1 and 2

Round 1: scope approve (and noted that a manual run from another branch could deploy); acceptance
needs-revision: the README change and the published site had no check. Revision 4 adds a README test,
the ref condition on the deploy job, and the post-merge observation (deploy run on `main` succeeds,
the URL answers 200). Round 2: acceptance approve.

```findings
[
{"file":".engineering/planning/story/docs-publish.md","category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the acceptance checked only the workflow test, so the README status line could stay undone"},
{"file":".engineering/planning/story/docs-publish.md","category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the published-site claim of the Outcome had no observable check"}
]
```
