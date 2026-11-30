---
format: aep.planning-md/3
id: epic:m0-foundation-review
kind: epic
status: implemented
title: 'M0: foundation review and reuse decision for ESS and MetaSpec'
relations:
- serves: vision:topospec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:00:47Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T01:30:02Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T01:36:04Z", actor: "human:operator", revision: 4}
---
## Outcome

Milestone M0 of design § 18: a written reuse/extension decision for ESS and MetaSpec and an agreed
vocabulary, so the serialization and execution strategy of TopoSpec are chosen before code.
Serves objective 4 of `vision:topospec`.

## Scope

- Inspect ESS, MetaSpec, CloudSpec, AgenticSpec and OrgSpec: which primitives express TopoSpec's
  entities (§ 6.1), relationship algebra (§ 7), policies (§ 9), lifecycle and change operations
  (§ 11) without extension, and which are gaps (§ 20 item 1).
- Choose the representation: MetaSpec pack, ESS system, both, or an adjacent schema with adapters
  (§ 20 item 2). This choice is the owner's; the epic delivers it as lettered options with a
  recommendation and records the answer.
- Existing catalog manifests in the ecosystem that should be reused or referenced (§ 20 item 9).
- The vocabulary: the entity, relationship and verdict names TopoSpec uses, mapped to the names
  of the specification it builds on.

## Out of Scope

- Code, schemas and fixtures (M1, M2).
- Edits in ESS, MetaSpec or any other repository. A gap found there is filed as a question to
  that repository's owner, not fixed here.

## Acceptance

- `docs/design/m0-foundation-review.md` exists and names, for each need of the coverage list,
  the covering primitive with a `repository:path:line` citation or the word `gap`.
- Design § 22 holds a row naming the owner's choice for § 20 items 1 and 2, with its date.
- Design § 22 holds the vocabulary decision: one row, or a link to the section of the review that
  lists the mapping.
