---
format: aep.planning-md/3
id: review-result:adversary-docs-site
kind: review-result
status: active
title: 'Adversary, story docs-site: needs change'
relations:
- reviews: story:docs-site
revision: 1
---
# Adversary, story docs-site: needs change

```findings
[
{"file":"crates/topospec-cli/tests/getting_started.rs","line":67,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"arguments accepts a '#' comment, a doubled or trailing space, a tab and a '(' and runs other arguments than a shell would, though no transcript of the page has such a line today"},
{"file":"website/src/remark-repository-links.ts","line":63,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"an anchor on a link to a repository Markdown file that is not a page is rewritten to GitHub without checking the target's headings, so the planted fixture builds and passes the check, though no page links such an anchor today"},
{"file":"AGENTS.md","line":51,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the pages.yml row says the check runs three planted fixtures while site-check.mts runs five"},
{"file":".github/workflows/pages.yml","line":39,"category":"judgement","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the fixtures step is bounded at 8 minutes against the 120 s step budget; it took 21 s on the build node and was not measured on CI"},
{"file":"website/src/remark-repository-links.ts","line":58,"category":"judgement","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"existence is judged on the working tree, so a link to an ignored file present at build time becomes a GitHub link that leads nowhere, green locally and, for node_modules or .docusaurus, on CI too"},
{"file":"website/scripts/site-check.mts","line":75,"category":"mutant","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"no fixture pins the root needle because the fixture copies lie under /home/, and a JS-escaped Windows path is not matched"}
]
```
