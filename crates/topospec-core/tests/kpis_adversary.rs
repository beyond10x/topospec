//! Adversary cases of story `kpi-catalogue`: the catalogue as MetaSpec 0.2.0 reads it, and the
//! `reads` of a KPI against the § 9.2 codes its own `how` counts. MetaSpec is not run: each case
//! states the rule of MetaSpec 0.2.0 it holds the catalogue to (crate `metaspec-core`,
//! `quality/kpis/catalogue_measures.rs` and `manifest.rs`, tag 0.2.0).

use std::path::{Path, PathBuf};

use serde_yaml_ng::Value as Yaml;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn yaml(path: &Path) -> Yaml {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("{} reads: {error}", path.display()));
    serde_yaml_ng::from_str(&text)
        .unwrap_or_else(|error| panic!("{} parses: {error}", path.display()))
}

fn rows() -> Vec<Yaml> {
    yaml(&repo().join("kpis/catalogue.yaml"))["kpis"]
        .as_sequence()
        .expect("kpis/catalogue.yaml holds a list `kpis`")
        .clone()
}

fn id(row: &Yaml) -> &str {
    row["id"].as_str().unwrap_or("?")
}

/// R17 (4): a gated KPI's only passing value is 0. MetaSpec reads a threshold from the `gate`
/// column only as a number; `true` is "a gate without a threshold" and makes the row incomplete
/// (`metaspec quality kpis`, measure `completeness.fields`: 0.578 on this catalogue, the 8 gated
/// rows behind it; 1.0 with `gate: 0`). So the 0 must be the value of `gate`, not prose in `how`.
#[test]
fn a_gated_kpi_states_its_threshold_zero_where_metaspec_reads_it() {
    let mut problems = Vec::new();
    for row in rows() {
        let gate = &row["gate"];
        let gated = !matches!(gate, Yaml::Null | Yaml::Bool(false));
        if gated && gate.as_u64() != Some(0) {
            problems.push(format!(
                "{}: `gate` is {gate:?}; MetaSpec reads no threshold from it, expected 0",
                id(&row)
            ));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// R17 (3) says `modes` and `direction` are the shape MetaSpec reads. MetaSpec 0.2.0 reads a
/// row's `direction` word through the manifest's `kpis.directions` (`{higher: [..], lower:
/// [..]}`); without it the words are `higher_is_better` and `lower_is_better`, and any other word
/// is direction `none`, which no score orders (`metaspec score`, `metaspec search`).
#[test]
fn metaspec_reads_a_direction_from_every_kpi() {
    let manifest = yaml(&repo().join("ci/pack-manifest.yaml"));
    let words = |side: &str, default: &str| -> Vec<String> {
        match manifest["kpis"]["directions"][side].as_sequence() {
            Some(list) => list
                .iter()
                .filter_map(Yaml::as_str)
                .map(str::to_string)
                .collect(),
            None if manifest["kpis"]["directions"].is_null() => vec![default.to_string()],
            None => Vec::new(),
        }
    };
    let higher = words("higher", "higher_is_better");
    let lower = words("lower", "lower_is_better");
    let mut problems = Vec::new();
    for row in rows() {
        let direction = row["direction"].as_str().unwrap_or_default();
        let read = if higher.iter().any(|w| w == direction) {
            "higher"
        } else if lower.iter().any(|w| w == direction) {
            "lower"
        } else {
            "none"
        };
        if read == "none" || read != direction.trim_end_matches("_is_better") {
            problems.push(format!(
                "{}: direction `{direction}` reads as `{read}` (higher words {higher:?}, lower words {lower:?})",
                id(&row)
            ));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// A KPI whose `how` counts the findings of a § 9.2 code reads that code (R17 (5): `reads` is
/// what the KPI reads). Without it, `contract_compatibility_share` reads `Contract` and
/// `Relationship`, neither of which holds the compatibility check result TS010 produces.
#[test]
fn every_policy_code_a_kpi_counts_is_in_its_reads() {
    let mut problems = Vec::new();
    for row in rows() {
        let how = row["how"].as_str().unwrap_or_default();
        let reads: Vec<&str> = row["reads"]
            .as_sequence()
            .map(|reads| reads.iter().filter_map(Yaml::as_str).collect())
            .unwrap_or_default();
        let codes = how.match_indices("TS0").filter_map(|(at, _)| {
            let code = how.get(at..at + 5)?;
            code[2..]
                .bytes()
                .all(|b| b.is_ascii_digit())
                .then_some(code)
        });
        for code in codes {
            if !reads.contains(&code) {
                problems.push(format!(
                    "{}: `how` counts {code}, `reads` {reads:?} does not name it",
                    id(&row)
                ));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// R17 (2): `unit` is `count`, `share` or `seconds`. The story's test checks only that `unit` is
/// not empty (and `count` for a gated row), so `unit: percent`, or `count` on a `_share` KPI,
/// passes it. The KPI id names its unit by its suffix.
#[test]
fn every_kpi_unit_is_one_of_r17_and_matches_its_id() {
    let mut problems = Vec::new();
    for row in rows() {
        let unit = row["unit"].as_str().unwrap_or_default();
        if !["count", "share", "seconds"].contains(&unit) {
            problems.push(format!("{}: unit `{unit}` is none of R17 (2)", id(&row)));
        }
        let id = id(&row);
        let named = if id.ends_with("_count") {
            "count"
        } else if id.ends_with("_share") {
            "share"
        } else if id.contains("_seconds") {
            "seconds"
        } else {
            "?"
        };
        if named != unit {
            problems.push(format!("{id}: unit `{unit}`, the id names `{named}`"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
