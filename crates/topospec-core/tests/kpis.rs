//! The KPI catalogue of the pack (`kpis/catalogue.yaml`, format `topospec-kpis/1`) against the
//! KPIs of design § 18.2, § 9.2 and § 16 (docs/design/topospec-v0.1.md) and against `spec/`.
//! Each expected row is a literal taken from the story `kpi-catalogue`, not from the catalogue;
//! each qualified name a row reads is resolved by the pinned `ess` release (`ess specify
//! inspect`), not by reading `spec/` as text.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;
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

/// One expected row: id, block, kind, gate, reads, source.
type Row = (
    &'static str,
    &'static str,
    &'static str,
    bool,
    &'static [&'static str],
    &'static str,
);

/// The 19 KPIs of the story, in its order. `placeholder_value_share` reads the System's lifecycle
/// state as ESS names it, `topospec.system.System.State`: the lifecycle is no field of the ESS
/// System (docs/kpis.md, design § 22 R17).
const ROWS: [Row; 19] = [
    (
        "duplicate_identity_count",
        "system",
        "correctness",
        true,
        &["TS001"],
        "§ 9.2",
    ),
    (
        "unresolved_reference_count",
        "relationship",
        "correctness",
        true,
        &["TS002"],
        "§ 9.2",
    ),
    (
        "build_cycle_count",
        "relationship",
        "correctness",
        true,
        &["TS003"],
        "§ 9.2",
    ),
    (
        "layer_violation_count",
        "relationship",
        "correctness",
        true,
        &["TS004"],
        "§ 9.2",
    ),
    (
        "undeclared_internal_dependency_count",
        "observation",
        "correctness",
        true,
        &[
            "topospec.observation.Observation",
            "topospec.relationship.Relationship",
        ],
        "§ 18.2",
    ),
    (
        "new_violation_count",
        "policy",
        "correctness",
        true,
        &["topospec.policy.Policy", "source baseline"],
        "§ 9.4, § 18.2",
    ),
    (
        "expired_exception_count",
        "policy",
        "correctness",
        true,
        &["topospec.policy.Exception.expiry"],
        "§ 9.4, § 18.2",
    ),
    (
        "retired_dependency_count",
        "system",
        "correctness",
        true,
        &["TS016"],
        "§ 9.2",
    ),
    (
        "inventory_coverage_share",
        "system",
        "coverage",
        false,
        &[
            "topospec.system.Binding",
            "topospec.observation.Observation",
        ],
        "§ 18.2",
    ),
    (
        "dependency_attribution_share",
        "observation",
        "coverage",
        false,
        &[
            "topospec.observation.Observation",
            "topospec.relationship.Relationship",
        ],
        "§ 18.2",
    ),
    (
        "unresolved_responsibility_count",
        "capability",
        "quality",
        false,
        &[
            "topospec.capability.Capability.provider",
            "topospec.system.System.owns",
        ],
        "§ 6.4, § 18.2",
    ),
    (
        "baseline_violation_count",
        "policy",
        "quality",
        false,
        &["topospec.policy.Policy", "source baseline"],
        "§ 9.4, § 18.2",
    ),
    (
        "contract_compatibility_share",
        "contract",
        "coverage",
        false,
        &[
            "topospec.contract.Contract",
            "topospec.relationship.Relationship",
        ],
        "§ 18.2",
    ),
    (
        "projection_drift_count",
        "ecosystem",
        "quality",
        false,
        &["source projections"],
        "§ 13, § 18.2",
    ),
    (
        "proposed_relationship_share",
        "relationship",
        "quality",
        false,
        &["topospec.relationship.Relationship.status"],
        "§ 8",
    ),
    (
        "placeholder_value_share",
        "system",
        "quality",
        false,
        &[
            "topospec.system.System.owner",
            "topospec.system.System.State",
        ],
        "§ 8",
    ),
    (
        "stale_observation_share",
        "observation",
        "coverage",
        false,
        &["TS017"],
        "§ 9.2",
    ),
    (
        "unknown_verdict_share",
        "ecosystem",
        "coverage",
        false,
        &["source verdicts"],
        "§ 10.5",
    ),
    (
        "validate_seconds_1k",
        "ecosystem",
        "performance",
        false,
        &["source benchmark"],
        "§ 16",
    ),
];

/// The codes of the baseline invariant catalog, design § 9.2.
const POLICY_CODES: [&str; 17] = [
    "TS001", "TS002", "TS003", "TS004", "TS005", "TS006", "TS007", "TS008", "TS009", "TS010",
    "TS011", "TS012", "TS013", "TS014", "TS015", "TS016", "TS017",
];

/// The sources a KPI reads that are no part of `spec/`.
const SOURCES: [&str; 4] = ["baseline", "projections", "verdicts", "benchmark"];

const KINDS: [&str; 4] = ["correctness", "coverage", "quality", "performance"];

/// The keys of a row, in the order the catalogue writes them.
const KEYS: [&str; 12] = [
    "id",
    "block",
    "kind",
    "unit",
    "summary",
    "how",
    "direction",
    "modes",
    "gate",
    "reads",
    "status",
    "source",
];

/// The blocks of `spec/`: the file stem of each `<n>-<layer>/<block>.yaml` of the specification
/// list of `spec/ess-inputs.yaml`, as MetaSpec reads them.
fn blocks() -> BTreeSet<String> {
    let inputs = yaml(&repo().join("spec/ess-inputs.yaml"));
    inputs["specification"]
        .as_sequence()
        .expect("spec/ess-inputs.yaml lists its specification")
        .iter()
        .filter_map(|item| {
            let path = item.as_str().expect("a specification path");
            let (dir, file) = path.split_once('/')?;
            let (number, _) = dir.split_once('-')?;
            number.parse::<u32>().ok()?;
            Some(
                file.strip_suffix(".yaml")
                    .expect("a .yaml file")
                    .to_string(),
            )
        })
        .collect()
}

/// The resolved IR of one declaration of `spec/`, or `None` when the pinned `ess` release does
/// not resolve the name.
fn inspect(name: &str) -> Option<Value> {
    let output = Command::new("ess")
        .current_dir(repo().join("spec"))
        .args([
            "specify",
            "inspect",
            "--path",
            ".",
            "--format",
            "json",
            "--strict-requires",
            name,
        ])
        .output()
        .expect("the `ess` CLI runs (install the release spec/ess-inputs.yaml requires)");
    if !output.status.success() {
        return None;
    }
    Some(serde_json::from_slice(&output.stdout).expect("ess specify inspect prints JSON"))
}

/// Why one `reads` entry names nothing that exists, or `None` when it does: a § 9.2 policy code,
/// `source <name>` with a known source, an entity of `spec/` (`topospec.<block>.<Entity>`), or one
/// of its fields or its lifecycle state type (`topospec.<block>.<Entity>.<field>`).
fn unresolved(
    entry: &str,
    blocks: &BTreeSet<String>,
    entities: &mut BTreeMap<String, Option<Value>>,
) -> Option<String> {
    if POLICY_CODES.contains(&entry) {
        return None;
    }
    if let Some(source) = entry.strip_prefix("source ") {
        return (!SOURCES.contains(&source)).then(|| format!("unknown source `{source}`"));
    }
    let parts: Vec<&str> = entry.split('.').collect();
    if parts.len() < 3 || parts.len() > 4 || parts[0] != "topospec" {
        return Some("neither a § 9.2 code, a source nor a qualified name".to_string());
    }
    if !blocks.contains(parts[1]) {
        return Some(format!("`{}` is no block of spec/", parts[1]));
    }
    let entity_name = parts[..3].join(".");
    let ir = entities
        .entry(entity_name.clone())
        .or_insert_with(|| inspect(&entity_name));
    let Some(entity) = ir.as_ref().and_then(|ir| ir.get("entities")) else {
        return Some(format!("`{entity_name}` is no entity of spec/"));
    };
    // An entity name with no fourth part resolves here.
    let field = parts.get(3)?;
    let fields: Vec<&str> = entity["fields"]
        .as_array()
        .expect("an entity has fields")
        .iter()
        .map(|f| f["name"].as_str().expect("a field name"))
        .collect();
    if fields.contains(field) || entity["state_type"].as_str() == Some(entry) {
        return None;
    }
    Some(format!("`{field}` is no field of `{entity_name}`"))
}

/// The acceptance of story `kpi-catalogue`: the catalogue holds the 19 KPIs of the story, each
/// naming a block of `spec/` and reading only what exists; `docs/kpis.md` has a section per KPI;
/// `ci/pack-manifest.yaml` points MetaSpec at the catalogue.
#[test]
fn every_kpi_names_a_block_and_reads_what_exists() {
    let catalogue = yaml(&repo().join("kpis/catalogue.yaml"));
    assert_eq!(catalogue["format"].as_str(), Some("topospec-kpis/1"));
    let rows = catalogue["kpis"]
        .as_sequence()
        .expect("kpis/catalogue.yaml holds a list `kpis`");
    let ids: Vec<&str> = rows.iter().filter_map(|row| row["id"].as_str()).collect();
    let expected_ids: Vec<&str> = ROWS.iter().map(|row| row.0).collect();
    assert_eq!(
        ids, expected_ids,
        "the catalogue's KPIs are not the story's 19"
    );

    let blocks = blocks();
    let mut entities = BTreeMap::new();
    let mut problems = Vec::new();
    for (row, (id, block, kind, gate, reads, source)) in rows.iter().zip(ROWS) {
        let keys: Vec<&str> = row
            .as_mapping()
            .expect("a row is a mapping")
            .keys()
            .map(|key| key.as_str().expect("a text key"))
            .collect();
        if keys != KEYS {
            problems.push(format!("{id}: keys {keys:?}, expected {KEYS:?}"));
        }
        for (key, want) in [("block", block), ("kind", kind), ("source", source)] {
            if row[key].as_str() != Some(want) {
                problems.push(format!("{id}: `{key}` is {:?}, expected {want}", row[key]));
            }
        }
        if row["gate"].as_bool() != Some(gate) {
            problems.push(format!(
                "{id}: `gate` is {:?}, expected {gate}",
                row["gate"]
            ));
        }
        if !blocks.contains(block) {
            problems.push(format!("{id}: block `{block}` is no block of spec/"));
        }
        if !KINDS.contains(&kind) {
            problems.push(format!("{id}: kind `{kind}` is none of {KINDS:?}"));
        }
        for key in ["unit", "summary", "how"] {
            if row[key].as_str().is_none_or(str::is_empty) {
                problems.push(format!("{id}: `{key}` is empty"));
            }
        }
        if row["status"].as_str() != Some("planned") {
            problems.push(format!("{id}: `status` is not `planned`"));
        }
        let direction = row["direction"].as_str().unwrap_or_default();
        if !["lower", "higher"].contains(&direction) {
            problems.push(format!(
                "{id}: `direction` `{direction}` is not lower or higher"
            ));
        }
        // A gated KPI must be 0: a count that only falls.
        if gate && (direction != "lower" || row["unit"].as_str() != Some("count")) {
            problems.push(format!("{id}: a gated KPI is a count, direction lower"));
        }
        let modes: Vec<(&str, &str)> = row["modes"]
            .as_mapping()
            .map(|modes| {
                modes
                    .iter()
                    .map(|(k, v)| (k.as_str().unwrap_or("?"), v.as_str().unwrap_or("?")))
                    .collect()
            })
            .unwrap_or_default();
        if modes != [("report", direction), ("enforce", direction)] {
            problems.push(format!(
                "{id}: `modes` {modes:?}, expected report and enforce (§ 9.1) with the direction"
            ));
        }
        let got: Vec<&str> = row["reads"]
            .as_sequence()
            .map(|reads| reads.iter().filter_map(Yaml::as_str).collect())
            .unwrap_or_default();
        if got != reads {
            problems.push(format!("{id}: `reads` {got:?}, expected {reads:?}"));
        }
        for entry in got {
            if let Some(why) = unresolved(entry, &blocks, &mut entities) {
                problems.push(format!("{id}: reads `{entry}`: {why}"));
            }
        }
    }

    let doc = std::fs::read_to_string(repo().join("docs/kpis.md")).expect("docs/kpis.md reads");
    let headings: BTreeSet<&str> = doc
        .lines()
        .filter_map(|line| line.strip_prefix("## "))
        .map(|heading| heading.trim().trim_matches('`'))
        .collect();
    for (id, ..) in ROWS {
        if !headings.contains(id) {
            problems.push(format!("docs/kpis.md has no section `## {id}`"));
        }
    }

    let manifest = yaml(&repo().join("ci/pack-manifest.yaml"));
    if manifest["kpis"]["path"].as_str() != Some("kpis/catalogue.yaml") {
        problems.push("ci/pack-manifest.yaml: `kpis.path` is not kpis/catalogue.yaml".to_string());
    }
    for (field, value) in [("measure", "kind"), ("modes", "modes")] {
        if manifest["kpis"]["fields"][field].as_str() != Some(value) {
            problems.push(format!(
                "ci/pack-manifest.yaml: `kpis.fields.{field}` is not `{value}`"
            ));
        }
    }

    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The resolver of `reads` refuses what does not exist, so the acceptance test above cannot pass
/// on a name that only looks qualified.
#[test]
fn a_reads_entry_that_names_nothing_is_refused() {
    let blocks = blocks();
    let mut entities = BTreeMap::new();
    for entry in [
        "TS018",
        "source graph",
        "topospec.nowhere.System",
        "topospec.system.Nothing",
        "topospec.system.System.lifecycle",
        "topospec.system.System.provider",
        "topospec.system.System.Status",
        "topospec.shared.SystemId",
        "System",
    ] {
        assert!(
            unresolved(entry, &blocks, &mut entities).is_some(),
            "`{entry}` resolves"
        );
    }
    for entry in [
        "TS001",
        "source benchmark",
        "topospec.system.System",
        "topospec.system.System.owner",
        "topospec.system.System.State",
        "topospec.system.Binding.locator",
    ] {
        assert_eq!(
            unresolved(entry, &blocks, &mut entities),
            None,
            "`{entry}` does not resolve"
        );
    }
}
