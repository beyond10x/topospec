---
format: aep.planning-md/3
id: review-result:adversary-approval-records
kind: review-result
status: archived
title: 'Adversary, story approval-records: needs change'
relations:
- reviews: story:approval-records
revision: 2
transitions:
- {from: "active", to: "archived", at: "2026-11-30T12:18:02Z", actor: "human:operator", revision: 2}
---
# Adversary, story approval-records: needs change

```findings
[
{"file":"crates/topospec-cli/src/cmd/check.rs","line":356,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"topospec check --strict now loads exceptions but never runs approval::exceptions, so an expired or unapproved exception gets valid true and exit 3, the same answer as its passing twin (failing case approval_adversary::check_strict_refuses_what_validate_strict_refuses_for_exceptions)"},
{"file":"docs/conformance.md","line":112,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"The page still says check reads no exceptions, though the loader reads them since R31 and check accepts them"},
{"file":"crates/topospec-core/src/approval.rs","line":225,"category":"judgement","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"An approval binds only to the author-written created_revision, which nothing ties to a real digest, and approved_at is never read (line 194), so an approval survives an extended expiry and an approval dated after the expiry or in the future counts"}
]
```
