---
format: aep.planning-md/3
id: dependency-blocker:ess-row-set-synthesis-and-text-split
kind: dependency-blocker
status: open
title: Waits for the ESS release with text split and row-set synthesis
relations:
- blocks: story:lifecycle-guards-in-the-model
revision: 1
---
## Outcome

Cleared when an ESS release ships both: reading the parts of a text split at a separator (the
qualifier of an ID), and synthesis that witnesses every outcome of a command holding a row-set guard
beside an identity-addressed guard that reads the input.

## Context

The ESS maintainers took both on 2026-11-30 and ordered them first, targeting ESS 0.99.26: their
stories `a-text-is-split-at-a-separator-and-its-parts-are-read` (active) and
`every-branch-of-a-command-with-a-row-set-guard-beside-an-identity-read-of-the-input-is-witnessed`
(draft, filed that day). They send the release to this repository when it is out.
