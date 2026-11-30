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

/// One expected row of the catalogue.
struct Row {
    id: &'static str,
    block: &'static str,
    kind: &'static str,
    unit: &'static str,
    /// `lower_is_better` or `higher_is_better`, the words MetaSpec 0.2.0 reads without a
    /// manifest mapping (design § 22 R17 (3)).
    direction: &'static str,
    /// A gated KPI writes `gate: 0`, its threshold, as MetaSpec reads it; every other `gate:
    /// false` (R17 (4)).
    gate: bool,
    /// The coverage KPIs a gated KPI over observations is computed under (R17 (7)); empty, and
    /// the key absent, on every other row.
    under: &'static [&'static str],
    reads: &'static [&'static str],
    source: &'static str,
}

const LOWER: &str = "lower_is_better";
const HIGHER: &str = "higher_is_better";

/// The coverage of the observations of a run (design § 18.2).
const OBSERVATION_COVERAGE: &[&str] = &[
    "inventory_coverage_share",
    "dependency_attribution_share",
    "stale_observation_share",
];

/// The 19 KPIs of the story, in its order. `placeholder_value_share` reads the System's
/// `placeholders` and the two values it counts, the owner and the lifecycle state as ESS names it,
/// `topospec.system.System.State`: the lifecycle is no field of the ESS System (docs/kpis.md,
/// design § 22 R17).
const ROWS: [Row; 19] = [
    Row {
        id: "duplicate_identity_count",
        block: "system",
        kind: "correctness",
        unit: "count",
        direction: LOWER,
        gate: true,
        under: &[],
        reads: &["TS001"],
        source: "§ 9.2",
    },
    Row {
        id: "unresolved_reference_count",
        block: "relationship",
        kind: "correctness",
        unit: "count",
        direction: LOWER,
        gate: true,
        under: &[],
        reads: &["TS002"],
        source: "§ 9.2",
    },
    Row {
        id: "build_cycle_count",
        block: "relationship",
        kind: "correctness",
        unit: "count",
        direction: LOWER,
        gate: true,
        under: &[],
        reads: &["TS003"],
        source: "§ 9.2",
    },
    Row {
        id: "layer_violation_count",
        block: "relationship",
        kind: "correctness",
        unit: "count",
        direction: LOWER,
        gate: true,
        under: &[],
        reads: &["TS004"],
        source: "§ 9.2",
    },
    Row {
        id: "undeclared_internal_dependency_count",
        block: "observation",
        kind: "correctness",
        unit: "count",
        direction: LOWER,
        gate: true,
        under: OBSERVATION_COVERAGE,
        reads: &[
            "TS006",
            "topospec.observation.Observation",
            "topospec.relationship.Relationship",
        ],
        source: "§ 18.2",
    },
    Row {
        id: "new_violation_count",
        block: "policy",
        kind: "correctness",
        unit: "count",
        direction: LOWER,
        gate: true,
        under: &[],
        reads: &["topospec.policy.Policy", "source baseline"],
        source: "§ 9.4, § 18.2",
    },
    Row {
        id: "expired_exception_count",
        block: "policy",
        kind: "correctness",
        unit: "count",
        direction: LOWER,
        gate: true,
        under: &[],
        reads: &["TS015", "topospec.policy.Exception.expiry"],
        source: "§ 9.4, § 18.2",
    },
    Row {
        id: "retired_dependency_count",
        block: "system",
        kind: "correctness",
        unit: "count",
        direction: LOWER,
        gate: true,
        under: &[],
        reads: &["TS016"],
        source: "§ 9.2",
    },
    Row {
        id: "inventory_coverage_share",
        block: "system",
        kind: "coverage",
        unit: "share",
        direction: HIGHER,
        gate: false,
        under: &[],
        reads: &[
            "topospec.system.Binding",
            "topospec.observation.Observation",
        ],
        source: "§ 18.2",
    },
    Row {
        id: "dependency_attribution_share",
        block: "observation",
        kind: "coverage",
        unit: "share",
        direction: HIGHER,
        gate: false,
        under: &[],
        reads: &[
            "topospec.observation.Observation",
            "topospec.relationship.Relationship",
        ],
        source: "§ 18.2",
    },
    Row {
        id: "unresolved_responsibility_count",
        block: "capability",
        kind: "quality",
        unit: "count",
        direction: LOWER,
        gate: false,
        under: &[],
        reads: &[
            "topospec.capability.Capability.provider",
            "topospec.system.System.owns",
        ],
        source: "§ 6.4, § 18.2",
    },
    Row {
        id: "baseline_violation_count",
        block: "policy",
        kind: "quality",
        unit: "count",
        direction: LOWER,
        gate: false,
        under: &[],
        reads: &["topospec.policy.Policy", "source baseline"],
        source: "§ 9.4, § 18.2",
    },
    Row {
        id: "contract_compatibility_share",
        block: "contract",
        kind: "coverage",
        unit: "share",
        direction: HIGHER,
        gate: false,
        under: &[],
        reads: &[
            "TS010",
            "topospec.contract.Contract",
            "topospec.relationship.Relationship",
            "source verdicts",
        ],
        source: "§ 18.2",
    },
    Row {
        id: "projection_drift_count",
        block: "ecosystem",
        kind: "quality",
        unit: "count",
        direction: LOWER,
        gate: false,
        under: &[],
        reads: &["TS014", "source projections"],
        source: "§ 13, § 18.2",
    },
    Row {
        id: "proposed_relationship_share",
        block: "relationship",
        kind: "quality",
        unit: "share",
        direction: LOWER,
        gate: false,
        under: &[],
        reads: &["topospec.relationship.Relationship.status"],
        source: "§ 8",
    },
    Row {
        id: "placeholder_value_share",
        block: "system",
        kind: "quality",
        unit: "share",
        direction: LOWER,
        gate: false,
        under: &[],
        reads: &[
            "topospec.system.System.placeholders",
            "topospec.system.System.owner",
            "topospec.system.System.State",
        ],
        source: "§ 8",
    },
    Row {
        id: "stale_observation_share",
        block: "observation",
        kind: "coverage",
        unit: "share",
        direction: LOWER,
        gate: false,
        under: &[],
        reads: &["TS017"],
        source: "§ 9.2",
    },
    Row {
        id: "unknown_verdict_share",
        block: "ecosystem",
        kind: "coverage",
        unit: "share",
        direction: LOWER,
        gate: false,
        under: &[],
        reads: &["source verdicts"],
        source: "§ 10.5",
    },
    Row {
        id: "validate_seconds_1k",
        block: "ecosystem",
        kind: "performance",
        unit: "seconds",
        direction: LOWER,
        gate: false,
        under: &[],
        reads: &["source benchmark"],
        source: "§ 16",
    },
];

/// The codes of the baseline invariant catalog, design § 9.2.
const POLICY_CODES: [&str; 17] = [
    "TS001", "TS002", "TS003", "TS004", "TS005", "TS006", "TS007", "TS008", "TS009", "TS010",
    "TS011", "TS012", "TS013", "TS014", "TS015", "TS016", "TS017",
];

/// The sources a KPI reads that are no part of `spec/`.
const SOURCES: [&str; 4] = ["baseline", "projections", "verdicts", "benchmark"];

const KINDS: [&str; 4] = ["correctness", "coverage", "quality", "performance"];

const UNITS: [&str; 3] = ["count", "share", "seconds"];

/// The keys of a row, in the order the catalogue writes them; `under` follows `gate` on a row
/// that has it.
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

fn keys_of(with_under: bool) -> Vec<&'static str> {
    let mut keys = KEYS.to_vec();
    if with_under {
        let at = keys.iter().position(|k| *k == "gate").expect("a gate key") + 1;
        keys.insert(at, "under");
    }
    keys
}

/// The § 9.2 codes a text names, such as `TS006`.
fn codes(text: &str) -> BTreeSet<&str> {
    text.match_indices("TS0")
        .filter_map(|(at, _)| text.get(at..at + 5))
        .filter(|code| code[2..].bytes().all(|b| b.is_ascii_digit()))
        .collect()
}

/// The body of the section `## <id>` of docs/kpis.md, up to the next `## ` heading.
fn section<'a>(doc: &'a str, id: &str) -> &'a str {
    let heading = format!("\n## {id}\n");
    let Some(start) = doc.find(&heading) else {
        return "";
    };
    let body = &doc[start + heading.len()..];
    &body[..body.find("\n## ").unwrap_or(body.len())]
}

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
    let expected_ids: Vec<&str> = ROWS.iter().map(|row| row.id).collect();
    assert_eq!(
        ids, expected_ids,
        "the catalogue's KPIs are not the story's 19"
    );

    let blocks = blocks();
    let mut entities = BTreeMap::new();
    let mut problems = Vec::new();
    for (row, want) in rows.iter().zip(ROWS) {
        let Row {
            id,
            block,
            kind,
            unit,
            direction: want_direction,
            gate,
            under,
            reads,
            source,
        } = want;
        let keys: Vec<&str> = row
            .as_mapping()
            .expect("a row is a mapping")
            .keys()
            .map(|key| key.as_str().expect("a text key"))
            .collect();
        let want_keys = keys_of(!under.is_empty());
        if keys != want_keys {
            problems.push(format!("{id}: keys {keys:?}, expected {want_keys:?}"));
        }
        for (key, want) in [
            ("block", block),
            ("kind", kind),
            ("unit", unit),
            ("direction", want_direction),
            ("source", source),
        ] {
            if row[key].as_str() != Some(want) {
                problems.push(format!("{id}: `{key}` is {:?}, expected {want}", row[key]));
            }
        }
        // MetaSpec reads a threshold from a numeric `gate` only (R17 (4)).
        let gate_ok = if gate {
            matches!(&row["gate"], Yaml::Number(n) if n.as_u64() == Some(0))
        } else {
            row["gate"] == Yaml::Bool(false)
        };
        if !gate_ok {
            let want = if gate { "0" } else { "false" };
            problems.push(format!(
                "{id}: `gate` is {:?}, expected {want}",
                row["gate"]
            ));
        }
        let got_under: Vec<&str> = row["under"]
            .as_sequence()
            .map(|under| under.iter().filter_map(Yaml::as_str).collect())
            .unwrap_or_default();
        if got_under != under {
            problems.push(format!("{id}: `under` {got_under:?}, expected {under:?}"));
        }
        if !blocks.contains(block) {
            problems.push(format!("{id}: block `{block}` is no block of spec/"));
        }
        if !KINDS.contains(&kind) {
            problems.push(format!("{id}: kind `{kind}` is none of {KINDS:?}"));
        }
        if !UNITS.contains(&unit) {
            problems.push(format!("{id}: unit `{unit}` is none of {UNITS:?}"));
        }
        for key in ["summary", "how"] {
            if row[key].as_str().is_none_or(str::is_empty) {
                problems.push(format!("{id}: `{key}` is empty"));
            }
        }
        // `computed` on each KPI `topospec check` computes (story `conformance-report`),
        // `planned` on every other.
        let status = if topospec_core::conform::COMPUTED_KPIS.contains(&id) {
            "computed"
        } else {
            "planned"
        };
        if row["status"].as_str() != Some(status) {
            problems.push(format!("{id}: `status` is not `{status}`"));
        }
        let direction = row["direction"].as_str().unwrap_or_default();
        if ![LOWER, HIGHER].contains(&direction) {
            problems.push(format!(
                "{id}: `direction` `{direction}` is not {LOWER} or {HIGHER}"
            ));
        }
        // A gated KPI must be 0: a count that only falls.
        if gate && (direction != LOWER || row["unit"].as_str() != Some("count")) {
            problems.push(format!("{id}: a gated KPI is a count, direction {LOWER}"));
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
    for Row { id, .. } in ROWS {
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
        "topospec.system.System.placeholders",
        "topospec.system.Binding.locator",
    ] {
        assert_eq!(
            unresolved(entry, &blocks, &mut entities),
            None,
            "`{entry}` does not resolve"
        );
    }
}

/// The § 9.2 codes whose evidence is an observation: TS006 (manifest, lockfile and import
/// evidence), TS014 (hosting API observations) and TS017 (the coverage matrix).
const OBSERVED_CODES: [&str; 3] = ["TS006", "TS014", "TS017"];

/// Design § 18.2 and R17 (7): a zero under incomplete coverage is no success, so every gated KPI
/// that reads observations names, in `under`, the coverage KPIs it is computed under; each is a
/// coverage KPI of the catalogue, and no ungated row carries `under`. Read from the catalogue,
/// so a gated row added later is held to it too.
#[test]
fn a_gated_kpi_over_observations_names_the_coverage_it_is_computed_under() {
    let catalogue = yaml(&repo().join("kpis/catalogue.yaml"));
    let rows = catalogue["kpis"].as_sequence().expect("a list `kpis`");
    let coverage: BTreeSet<&str> = rows
        .iter()
        .filter(|row| row["kind"].as_str() == Some("coverage"))
        .filter_map(|row| row["id"].as_str())
        .collect();
    let mut problems = Vec::new();
    for row in rows {
        let id = row["id"].as_str().unwrap_or("?");
        let gated = matches!(row["gate"], Yaml::Number(_));
        let reads: Vec<&str> = row["reads"]
            .as_sequence()
            .map(|reads| reads.iter().filter_map(Yaml::as_str).collect())
            .unwrap_or_default();
        let observed = reads
            .iter()
            .any(|r| r.starts_with("topospec.observation.") || OBSERVED_CODES.contains(r));
        let under: Vec<&str> = row["under"]
            .as_sequence()
            .map(|under| under.iter().filter_map(Yaml::as_str).collect())
            .unwrap_or_default();
        if gated && observed && under.is_empty() {
            problems.push(format!("{id}: gated over observations, names no coverage"));
        }
        if !gated && !row["under"].is_null() {
            problems.push(format!("{id}: not gated, carries `under`"));
        }
        for name in under {
            if !coverage.contains(name) {
                problems.push(format!("{id}: `under` names `{name}`, no coverage KPI"));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// R17 (5): `reads` is what a KPI reads, so every § 9.2 code its row (`summary`, `how`) or its
/// section of docs/kpis.md names is in its `reads`. The adversary's case reads `how` only; this
/// holds the summary and the documentation to the same rule.
#[test]
fn every_policy_code_a_kpi_names_is_in_its_reads() {
    let catalogue = yaml(&repo().join("kpis/catalogue.yaml"));
    let doc = std::fs::read_to_string(repo().join("docs/kpis.md")).expect("docs/kpis.md reads");
    let mut problems = Vec::new();
    for row in catalogue["kpis"].as_sequence().expect("a list `kpis`") {
        let id = row["id"].as_str().unwrap_or("?");
        let reads: Vec<&str> = row["reads"]
            .as_sequence()
            .map(|reads| reads.iter().filter_map(Yaml::as_str).collect())
            .unwrap_or_default();
        for (place, text) in [
            ("summary", row["summary"].as_str().unwrap_or_default()),
            ("how", row["how"].as_str().unwrap_or_default()),
            ("docs/kpis.md", section(&doc, id)),
        ] {
            for code in codes(text) {
                if !reads.contains(&code) {
                    problems.push(format!("{id}: {place} names {code}, `reads` {reads:?} not"));
                }
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
