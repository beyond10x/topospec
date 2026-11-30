---
format: aep.planning-md/3
id: review-result:adversary-kpi-catalogue
kind: review-result
status: active
title: 'Adversary, story kpi-catalogue: needs change'
relations:
- reviews: story:kpi-catalogue
revision: 1
---
# Adversary, story kpi-catalogue: needs change

```findings
[
{"file":"kpis/catalogue.yaml","line":11,"category":"contract-drift","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"gated rows write gate true, which MetaSpec 0.2.0 reads as a gate without threshold (completeness.fields 0.578, the 8 gated rows incomplete); the 0 lives only in prose (red kpis_adversary.rs:49)"},
{"file":"ci/pack-manifest.yaml","line":10,"category":"contract-drift","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"without kpis.directions MetaSpec reads only higher_is_better/lower_is_better, so all 19 rows' lower/higher are direction none, contrary to R17 (3) (red kpis_adversary.rs:89)"},
{"file":"kpis/catalogue.yaml","line":168,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"four rows count findings of a 9.2 code their reads omit (TS006, TS015, TS010, TS014); contract_compatibility_share's reads hold no compatibility check result at all (red kpis_adversary.rs:120)"},
{"file":"kpis/catalogue.yaml","line":207,"category":"judgement","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"placeholder_value_share reads System.owner and System.State, neither of which marks a placeholder; the marks exist only in fixtures/b10x/README.md and comments, so the KPI cannot be computed from its reads"},
{"file":"crates/topospec-core/tests/kpis.rs","line":372,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the story test accepts any non-empty unit on a non-gated row and pins no direction per row, so unit percent or a flipped direction stays green"},
{"file":"docs/kpis.md","line":41,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the 18.2 rule that a zero under incomplete coverage is no pass is prose only; no catalogue field ties a gated KPI to the coverage it was computed under"}
]
```
