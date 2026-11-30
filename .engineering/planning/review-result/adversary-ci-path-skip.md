---
format: aep.planning-md/3
id: review-result:adversary-ci-path-skip
kind: review-result
status: active
title: Adversary review of story:ci-path-skip
relations:
- reviews: story:ci-path-skip
revision: 1
---
# Adversary review of story:ci-path-skip

```findings
[
{"file":"Taskfile.yml","line":42,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"a prose-only pull request that breaks the files check (CLAUDE.md pointer, required .md files) skips it and merges green"},
{"file":"crates/topospec-cli/tests/prose_paths.rs","line":118,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the skip-condition check accepts a condition that ORs the skip away, so a step that runs cargo on prose-only pull requests passes"},
{"file":".github/workflows/check.yml","line":54,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"no test ran the path check step, so mapping exit 1 to prose_only=true stayed green; the added case catches it"},
{"file":"Taskfile.yml","line":53,"category":"judgement","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"a planning-only pull request skips aep plan artifact validate, the only check covering what it changes"}
]
```
