//! The ESS mutation audit of `spec/`, made once per change of its sources (story `audit-once`,
//! design § 22 R29) and run in groups of mutant classes (story `audit-in-parts`, R29 (7)).
//! `ess verify conform mutate` runs in the `slow` lane alone: one ignored test per group of
//! [`GROUPS`] runs it with `--class` for the group's classes and compares its result, byte for
//! byte, with the committed file of the group under [`RESULT_DIR`], which holds the report, the
//! classes `mutate` offers and the digest of its sources (every file of `spec/` and the `ess`
//! release `spec/ess-inputs.yaml` requires). The test step reads those files: it fails when a
//! digest is not the digest of `spec/` now (a stale result), when the groups do not cover the
//! offered classes once each or a group holds more than [`MAX_MUTANTS`] mutants, and the audit's
//! own assertions read each committed report and the exit status `ess` gave it.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::load_speed::{expanded, task_parts, taskfile};

/// The directory of the committed results, one file per group, relative to this crate.
pub(crate) const RESULT_DIR: &str = "tests/fixtures/mutation-audit";
/// The format of a committed result.
const FORMAT: &str = "topospec-mutation-audit/2";
/// The most mutants a group may hold: about a third of the 60 s a test may run, on an idle host.
pub(crate) const MAX_MUTANTS: usize = 30;
/// The task that runs the regeneration test of every group, one at a time: `task slow` calls
/// it, and the CI lane `slow` runs it.
pub(crate) const AUDIT_TASK: &str = "slow:audit";
/// The `ess` subcommand of the audit, spelled in two parts so that the source check below finds
/// the word only where the audit runs.
const AUDIT_WORD: &str = concat!("mu", "tate");

/// A group of mutant classes the audit runs together, in one test of the `slow` lane.
pub(crate) struct Group {
    /// The name of the group, of its result file and of its regeneration test.
    pub(crate) name: &'static str,
    /// The classes `mutate --class` runs for the group.
    pub(crate) classes: &'static [&'static str],
}

/// The groups of the audit (R29 (7)). Every class `ess verify conform mutate --help` offers is in
/// exactly one; each group holds at most [`MAX_MUTANTS`] mutants and at least one that is killed.
pub(crate) const GROUPS: [Group; 4] = [
    Group {
        name: "refusals",
        classes: &["error-swap", "grant-drop", "grant-add"],
    },
    Group {
        name: "writes",
        classes: &["sets-retarget", "sets-drop", "order-flip"],
    },
    Group {
        name: "guards",
        classes: &[
            "guard-boundary",
            "guard-negate",
            "guard-connective",
            "precedence-swap",
        ],
    },
    Group {
        name: "outcomes",
        classes: &["emit-drop", "emit-swap", "from-drop", "transition-to"],
    },
];

/// The group named `name`.
pub(crate) fn group(name: &str) -> &'static Group {
    GROUPS
        .iter()
        .find(|g| g.name == name)
        .unwrap_or_else(|| panic!("no group {name}"))
}

/// The regeneration test of the group named `name`.
pub(crate) fn regeneration_test(name: &str) -> String {
    format!("the_{name}_group_is_a_regeneration_of_spec")
}

/// The committed result of the group named `name`, relative to this crate.
pub(crate) fn result_file(name: &str) -> String {
    format!("{RESULT_DIR}/{name}.json")
}

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn spec_dir() -> PathBuf {
    crate_dir().join("../../spec")
}

/// The `ess` release the `requires:` line of `ess-inputs.yaml` in `spec` names.
pub(crate) fn pinned_ess(spec: &Path) -> String {
    let inputs = std::fs::read_to_string(spec.join("ess-inputs.yaml")).expect("ess-inputs.yaml");
    inputs
        .lines()
        .find_map(|line| line.strip_prefix("requires:"))
        .and_then(|rest| rest.trim().strip_prefix("ess "))
        .map(|version| version.trim().to_string())
        .expect("ess-inputs.yaml requires an ess release: `requires: ess <version>`")
}

/// Every regular file under `dir`, as a path relative to `root` with `/` between its parts.
fn files(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) {
    for entry in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{} reads: {e}", dir.display())) {
        let path = entry.expect("a directory entry").path();
        if path.is_dir() {
            files(root, &path, out);
        } else {
            let relative = path
                .strip_prefix(root)
                .expect("under the root")
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            out.push((relative, path));
        }
    }
}

/// The digest of the audit's sources: SHA-256 over `ess <pin>\n`, then over each file of `spec`
/// in byte order of its relative path, `<path>\n<length>\n<bytes>`.
pub(crate) fn sources_digest(spec: &Path) -> String {
    let mut found = Vec::new();
    files(spec, spec, &mut found);
    found.sort();
    let mut hasher = Sha256::new();
    hasher.update(format!("ess {}\n", pinned_ess(spec)));
    for (relative, path) in found {
        let bytes = std::fs::read(&path).expect("a spec file reads");
        hasher.update(format!("{relative}\n{}\n", bytes.len()));
        hasher.update(&bytes);
    }
    let mut hex = String::from("sha256:");
    for byte in hasher.finalize() {
        write!(hex, "{byte:02x}").expect("a string takes the digest");
    }
    hex
}

/// Every file of [`RESULT_DIR`] that is committed, by its name without `.json`, parsed; a file
/// that is not JSON keeps its name with `null`.
pub(crate) fn committed_results() -> Vec<(String, Value)> {
    let dir = crate_dir().join(RESULT_DIR);
    let entries = std::fs::read_dir(&dir).unwrap_or_else(|e| {
        panic!(
            "{} reads ({e}): `task slow:audit` writes the mutation audit, one file per group",
            dir.display()
        )
    });
    let mut results: Vec<(String, Value)> = entries
        .map(|entry| {
            let path = entry.expect("a directory entry").path();
            let name = path
                .file_name()
                .expect("a file name")
                .to_string_lossy()
                .into_owned();
            let value = std::fs::read_to_string(&path)
                .ok()
                .and_then(|text| serde_json::from_str(&text).ok())
                .unwrap_or(Value::Null);
            (
                name.strip_suffix(".json").unwrap_or(&name).to_string(),
                value,
            )
        })
        .collect();
    results.sort_by(|a, b| a.0.cmp(&b.0));
    results
}

/// The committed result of the group named `name`.
pub(crate) fn committed(name: &str) -> Value {
    let path = crate_dir().join(result_file(name));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "{} reads ({e}): `task slow:audit` writes the mutation audit",
            path.display()
        )
    });
    serde_json::from_str(&text).expect("the committed mutation audit is JSON")
}

/// The committed `ess` report of every group, merged into one: the lists of mutants and of
/// unmutated and unavailable sites in the order of [`GROUPS`], the counts summed, the baseline
/// of the group with the fewest scenarios. The assertions of [`findings`] read it as they read
/// the report of one run over every class.
pub(crate) fn committed_report() -> Value {
    let mut merged = json!({
        "mutants": [],
        "unmutated_sites": [],
        "unavailable_sites": [],
        "counts": {},
    });
    let mut baseline: Option<Value> = None;
    for group in &GROUPS {
        let report = committed(group.name)["report"].clone();
        for key in ["mutants", "unmutated_sites", "unavailable_sites"] {
            let items = report[key].as_array().cloned().unwrap_or_default();
            merged[key].as_array_mut().expect("a list").extend(items);
        }
        for (key, count) in report["counts"].as_object().into_iter().flatten() {
            let sum = merged["counts"][key].as_u64().unwrap_or(0) + count.as_u64().unwrap_or(0);
            merged["counts"][key] = json!(sum);
        }
        let scenarios = |b: &Value| b["scenarios"].as_u64().unwrap_or(0);
        if baseline
            .as_ref()
            .is_none_or(|b| scenarios(&report["baseline"]) < scenarios(b))
        {
            baseline = Some(report["baseline"].clone());
        }
    }
    merged["format"] = json!("ess-mutation-report/8");
    merged["baseline"] = baseline.unwrap_or(Value::Null);
    merged
}

/// The verdicts of a mutant the audit accepts; `ess` exits 0 on them (`ess verify conform
/// mutate --help`). Any other verdict, and a nonzero count of any other key than these and
/// `mutants`, fails the audit: `survived` (exit 1), `unwitnessed` and `inconclusive` (exit 3),
/// and a verdict a later `ess` release adds.
const ACCEPTED_VERDICTS: [&str; 3] = ["killed", "equivalent", "stillborn"];

/// The first `ess-mutation-report` format that carries `unmutated_sites` (`--report-out` in
/// `ess verify conform mutate --help`: "`/8` where a site is unmutated"). A report of an earlier
/// format has no unmutated site; one of this format or later lists them.
const UNMUTATED_SITES_FROM: u64 = 8;

/// The version of an `ess-mutation-report/<n>` format, or `None`.
fn report_version(report: &Value) -> Option<u64> {
    report["format"]
        .as_str()?
        .strip_prefix("ess-mutation-report/")?
        .parse()
        .ok()
}

/// What the audit finds wrong with one `ess` mutation report: a mutant whose verdict is not one
/// of [`ACCEPTED_VERDICTS`] (a survivor, an unwitnessed or inconclusive mutant), by its count
/// and by its verdict; no mutant that ran and was not equivalent; a `sets:` entry no view
/// observes (`unobserved_field`); a report of a format that lists unmutated sites without the
/// list, or of no known format; or a report without mutants or scenarios. Empty when the audit
/// passes.
pub(crate) fn findings(report: &Value) -> Vec<String> {
    let mut found = Vec::new();
    let counts = &report["counts"];
    if counts["survived"] != 0 {
        found.push(format!("a mutant survived: {counts}"));
    }
    let survivors: Vec<&str> = report["mutants"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["verdict"] == "survived")
        .map(|m| m["id"].as_str().unwrap_or("?"))
        .collect();
    if !survivors.is_empty() {
        found.push(format!("surviving mutants: {survivors:?}"));
    }
    for (key, count) in counts.as_object().into_iter().flatten() {
        let accepted = key == "mutants" || ACCEPTED_VERDICTS.contains(&key.as_str());
        if !accepted && key != "survived" && count != 0 {
            found.push(format!("{key} mutants counted: {counts}"));
        }
    }
    let mut refused: Vec<(String, &str)> = report["mutants"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| {
            m["verdict"] != "survived"
                && !m["verdict"]
                    .as_str()
                    .is_some_and(|v| ACCEPTED_VERDICTS.contains(&v))
        })
        .map(|m| (m["verdict"].to_string(), m["id"].as_str().unwrap_or("?")))
        .collect();
    refused.sort();
    if !refused.is_empty() {
        found.push(format!(
            "mutants of a verdict the audit refuses: {refused:?}"
        ));
    }
    if counts["killed"].as_u64().unwrap_or(0) == 0 && counts["survived"].as_u64().unwrap_or(0) == 0
    {
        found.push(format!("no mutant ran that was not equivalent: {counts}"));
    }
    if counts["mutants"].as_u64().unwrap_or(0) == 0
        || report["baseline"]["scenarios"].as_u64().unwrap_or(0) == 0
    {
        found.push(format!(
            "the report holds no mutant or no scenario: {counts}, baseline {}",
            report["baseline"]
        ));
    }
    match (report["unmutated_sites"].as_array(), report_version(report)) {
        (Some(sites), _) => {
            let unobserved: Vec<&str> = sites
                .iter()
                .filter(|s| s["reason"] == "unobserved_field")
                .map(|s| s["id"].as_str().unwrap_or("?"))
                .collect();
            if !unobserved.is_empty() {
                found.push(format!(
                    "sets no view observes, so no scenario pins them: {unobserved:?}"
                ));
            }
        }
        (None, Some(version)) if version < UNMUTATED_SITES_FROM => {}
        (None, _) => found.push(format!(
            "the report lists no unmutated sites, and its format {} lists them",
            report["format"]
        )),
    }
    found
}

/// What the audit finds wrong with a whole result: the [`findings`] of its report, and the exit
/// status of `ess` (`ess_exit`) against it. `ess` exits 0 when nothing is wrong and no selected
/// site is unavailable, and 3 on an unavailable site among other causes; [`findings`] refuses
/// every other cause of 3 the report shows (an unwitnessed or inconclusive mutant, no mutant
/// that ran and was not equivalent, no scenario), so 3 passes only beside at least one entry of
/// `unavailable_sites`, each with its reason, and 0 only beside none. Any other status, or none
/// (`ess` killed by a signal, or a result written before the status was recorded), fails.
pub(crate) fn audit_findings(result: &Value) -> Vec<String> {
    let report = &result["report"];
    let mut found = findings(report);
    let unavailable = report["unavailable_sites"].as_array();
    let without_reason: Vec<&str> = unavailable
        .into_iter()
        .flatten()
        .filter(|s| s["reason"].as_str().is_none_or(str::is_empty))
        .map(|s| s["id"].as_str().unwrap_or("?"))
        .collect();
    if !without_reason.is_empty() {
        found.push(format!(
            "unavailable sites without a reason: {without_reason:?}"
        ));
    }
    let unavailable = unavailable.map_or(0, Vec::len);
    match (result["ess_exit"].as_i64(), unavailable) {
        (Some(0), 0) => {}
        (Some(0), n) => found.push(format!(
            "ess exited 0 beside {n} unavailable sites, on which it documents exit 3"
        )),
        (Some(3), 0) => found.push(
            "ess exited 3 and the report lists no unavailable site: a cause of 3 the audit does not read"
                .to_string(),
        ),
        (Some(3), _) => {}
        (other, _) => found.push(format!(
            "ess exited {other:?} ({}): the audit passes on 0, or on 3 for unavailable sites only",
            result["ess_exit"]
        )),
    }
    found
}

/// The strings of the list `value`, or none.
fn strings(value: &Value) -> Vec<&str> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

/// The parts of a group's result that the one run over every class holds once (R29 (7)), as
/// JSON pointers: every group's value is the first group's. The format of a report is not one:
/// `ess` writes `/3` for a run whose classes leave no site unmutated and `/8` for one that does
/// (R29 (10)).
pub(crate) const SHARED: [&str; 7] = [
    "/sources_digest",
    "/ess",
    "/offered_classes",
    "/report/spec_digest",
    "/report/specification",
    "/report/implementation",
    "/report/baseline",
];

/// The `--class` values of `command`, in order, and the command without them.
fn class_options(command: &str) -> (Vec<&str>, String) {
    let mut classes = Vec::new();
    let mut rest = Vec::new();
    let mut words = command.split(' ');
    while let Some(word) = words.next() {
        if word == "--class" {
            classes.push(words.next().unwrap_or(""));
        } else {
            rest.push(word);
        }
    }
    (classes, rest.join(" "))
}

/// What is wrong with the grouping of the committed results `results` (each by the name of its
/// file) against `groups`: a file of no group or a group without its file; a result of another
/// format, of another group, or whose classes are not its group's; results that do not agree on
/// a part of [`SHARED`] (the classes `mutate` offers among them) or on their command without its
/// `--class` options, or that list no offered class; a command whose `--class` options are not
/// its group's classes in order, each once; an offered class in no group or in two, a class of a
/// group that is not offered; a group of more than [`MAX_MUTANTS`] mutants, by its count or by
/// its list; counts that are not the tally of the group's list (its length, each verdict); a
/// mutant, an unmutated or an unavailable site whose ID is listed twice, in one group or in two;
/// a mutant or a site of a class outside its group; and the [`audit_findings`] of each result.
/// Empty when the grouping holds.
pub(crate) fn grouping_findings(results: &[(String, Value)], groups: &[Group]) -> Vec<String> {
    let mut found = Vec::new();
    for (name, _) in results {
        if !groups.iter().any(|g| g.name == name) {
            found.push(format!(
                "{RESULT_DIR}/{name}.json is the result of no group"
            ));
        }
    }
    let mut offered: Option<Vec<&str>> = None;
    let mut first: Option<(&str, String)> = None;
    let mut holders: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut listings: BTreeMap<(&str, &str), Vec<&str>> = BTreeMap::new();
    for group in groups {
        let Some((_, result)) = results.iter().find(|(name, _)| name == group.name) else {
            found.push(format!(
                "group {} has no committed result {}",
                group.name,
                result_file(group.name)
            ));
            continue;
        };
        let name = group.name;
        if result["format"] != FORMAT {
            found.push(format!("{name}: format {}, not {FORMAT}", result["format"]));
        }
        if result["group"] != name {
            found.push(format!("{name}: the result of group {}", result["group"]));
        }
        let classes = strings(&result["classes"]);
        if classes != group.classes {
            found.push(format!(
                "{name}: classes {classes:?}, the group runs {:?}",
                group.classes
            ));
        }
        for class in &classes {
            holders.entry(class).or_default().push(name);
        }
        if offered.is_none() {
            offered = Some(strings(&result["offered_classes"]));
        }
        let (ran, options) = class_options(result["command"].as_str().unwrap_or(""));
        if ran != group.classes {
            found.push(format!(
                "{name}: the command runs the classes {ran:?}, the group runs {:?}",
                group.classes
            ));
        }
        match &first {
            None => first = Some((name, options)),
            Some((other, theirs)) => {
                if *theirs != options {
                    found.push(format!(
                        "{name}: command without its classes {options:?}, another group's ({other}) {theirs:?}"
                    ));
                }
                let (_, theirs) = results
                    .iter()
                    .find(|(n, _)| n == other)
                    .expect("the first group's result");
                for pointer in SHARED {
                    let (mine, theirs) = (result.pointer(pointer), theirs.pointer(pointer));
                    if mine != theirs {
                        found.push(format!(
                            "{name}: {pointer} {}, another group's ({other}) {}",
                            mine.unwrap_or(&Value::Null),
                            theirs.unwrap_or(&Value::Null)
                        ));
                    }
                }
            }
        }
        let report = &result["report"];
        let counted = report["counts"]["mutants"].as_u64().unwrap_or(u64::MAX);
        let list = report["mutants"].as_array().map_or(&[][..], Vec::as_slice);
        let mutants = list.len();
        if counted > MAX_MUTANTS as u64 || mutants > MAX_MUTANTS {
            found.push(format!(
                "{name}: {counted} mutants counted, {mutants} listed, more than {MAX_MUTANTS}"
            ));
        }
        if counted != mutants as u64 {
            found.push(format!(
                "{name}: {counted} mutants counted, {mutants} listed"
            ));
        }
        let mut tally: BTreeMap<&str, u64> = BTreeMap::new();
        for mutant in list {
            *tally
                .entry(mutant["verdict"].as_str().unwrap_or("?"))
                .or_default() += 1;
        }
        let mut verdicts: Vec<&str> = report["counts"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(key, _)| key.as_str())
            .filter(|key| *key != "mutants")
            .chain(tally.keys().copied())
            .collect();
        verdicts.sort_unstable();
        verdicts.dedup();
        for verdict in verdicts {
            let count = &report["counts"][verdict];
            let held = tally.get(verdict).copied().unwrap_or(0);
            if count.as_u64() != Some(held) {
                found.push(format!(
                    "{name}: counts {verdict} {count}, the list holds {held}"
                ));
            }
        }
        for key in ["mutants", "unmutated_sites", "unavailable_sites"] {
            for item in report[key].as_array().into_iter().flatten() {
                listings
                    .entry((key, item["id"].as_str().unwrap_or("?")))
                    .or_default()
                    .push(name);
            }
            let foreign: Vec<&str> = report[key]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|m| !m["class"].as_str().is_some_and(|c| classes.contains(&c)))
                .map(|m| m["id"].as_str().unwrap_or("?"))
                .collect();
            if !foreign.is_empty() {
                found.push(format!("{name}: {key} of a class outside it: {foreign:?}"));
            }
        }
        for finding in audit_findings(result) {
            found.push(format!("{name}: {finding}"));
        }
    }
    for ((key, id), groups) in &listings {
        if groups.len() > 1 {
            found.push(format!(
                "{key} {id} is listed {} times, in the groups {groups:?}",
                groups.len()
            ));
        }
    }
    let offered = offered.unwrap_or_default();
    if offered.is_empty() {
        found.push("the results list no offered class".to_string());
    }
    for class in &offered {
        match holders.get(class).map_or(0, Vec::len) {
            1 => {}
            0 => found.push(format!("offered class {class} is in no group")),
            _ => found.push(format!(
                "offered class {class} is in the groups {:?}",
                holders[class]
            )),
        }
    }
    for class in holders.keys() {
        if !offered.contains(class) {
            found.push(format!("class {class} of a group is not offered"));
        }
    }
    found
}

/// The classes the help text of `mutate` offers for `--class`: the `[possible values: …]` of the
/// option, in the long help (on the lines below it) or the short one (on its own line).
pub(crate) fn offered_classes(help: &str) -> Option<Vec<String>> {
    let mut lines = help.lines();
    let first = lines.find(|line| line.trim_start().starts_with("--class "))?;
    let mut section = first.to_string();
    for line in lines.take_while(|line| !line.trim_start().starts_with('-')) {
        section.push(' ');
        section.push_str(line.trim());
    }
    let (_, rest) = section.split_once("[possible values: ")?;
    let (values, _) = rest.split_once(']')?;
    let classes: Vec<String> = values.split(", ").map(|v| v.trim().to_string()).collect();
    (!classes.iter().any(String::is_empty)).then_some(classes)
}

/// Runs the audit of `group` in `spec/`, so that its `requires:` pin decides the release, and
/// returns the bytes of the result file it makes. It fails first when `mutate` offers a class
/// that no group of [`GROUPS`] holds. Only the ignored tests of the groups call it.
fn regenerate(group: &Group) -> String {
    let spec = spec_dir();
    let pin = pinned_ess(&spec);
    let version = Command::new("ess")
        .current_dir(&spec)
        .arg("--version")
        .output()
        .expect("the `ess` CLI runs (install the release spec/ess-inputs.yaml requires)");
    // A dispatcher that delegates to the pinned release may print its own version first; the
    // last line is the release that runs.
    let version = String::from_utf8_lossy(&version.stdout);
    assert_eq!(
        version.lines().last().map(str::trim),
        Some(format!("ess {pin}").as_str()),
        "the ess run in spec/ is the pinned release: {version}"
    );
    let help = Command::new("ess")
        .current_dir(&spec)
        .args(["verify", "conform", "mutate", "--help"])
        .output()
        .expect("the `ess` CLI runs");
    let help = String::from_utf8_lossy(&help.stdout);
    let offered = offered_classes(&help)
        .unwrap_or_else(|| panic!("the help of ess {pin} lists no --class values:\n{help}"));
    let unheld: Vec<&String> = offered
        .iter()
        .filter(|class| !GROUPS.iter().any(|g| g.classes.contains(&class.as_str())))
        .collect();
    assert!(
        unheld.is_empty(),
        "ess {pin} offers classes no group of GROUPS holds: {unheld:?}; add each to one group"
    );
    let mut args = vec![
        "verify",
        "conform",
        "mutate",
        "--path",
        ".",
        "--target",
        "interpreted",
        "--scenarios",
        "scenarios",
        "--strict-requires",
        "--format",
        "json",
    ];
    for class in group.classes {
        args.extend(["--class", class]);
    }
    let output = Command::new("ess")
        .current_dir(&spec)
        .args(&args)
        .output()
        .expect("the `ess` CLI runs");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|e| {
        panic!(
            "ess {args:?} printed no JSON ({e}), exit {:?}:\n{}",
            output.status.code(),
            String::from_utf8_lossy(&output.stderr)
        )
    });
    let result = json!({
        "format": FORMAT,
        "sources_digest": sources_digest(&spec),
        "ess": pin,
        "offered_classes": offered,
        "group": group.name,
        "classes": group.classes,
        "command": format!("ess {}", args.join(" ")),
        "ess_exit": output.status.code(),
        "report": report,
    });
    let mut text = serde_json::to_string_pretty(&result).expect("the result serializes");
    text.push('\n');
    text
}

/// The load average of the last minute, as `/proc/loadavg` gives it, or `unknown`.
fn load_average() -> String {
    std::fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|text| text.split_whitespace().next().map(str::to_string))
        .unwrap_or_else(|| "unknown".to_string())
}

/// The `slow` lane, for one group: the audit of the group, run now (`fresh`, started at
/// `started` under the load average `load`), makes the committed file byte for byte and passes
/// ([`audit_findings`], with the exit status of `ess`). It prints the group's mutant count, its
/// time and the load. When the bytes differ, the file in the working tree is rewritten with the
/// new result and this test fails: `task slow` fails. The test step reads the working tree, so
/// it reads the new result from then on, committed or not, and fails on it only where its
/// assertions do. What catches a committed result that is not a regeneration (a digest pasted
/// from the stale check's failure) is the CI lane `slow`, which reruns every group on every
/// change of `spec/`, of a result and of this module.
fn holds_the_regeneration(group: &Group, fresh: &str, started: Instant, load: &str) {
    let seconds = started.elapsed().as_secs_f64();
    let result: Value = serde_json::from_str(fresh).expect("the result is JSON");
    eprintln!(
        "mutation audit group {}: {} mutants, {seconds:.1} s, load average {load}",
        group.name, result["report"]["counts"]["mutants"]
    );
    let file = result_file(group.name);
    let path = crate_dir().join(&file);
    let old = std::fs::read_to_string(&path).unwrap_or_default();
    if old != fresh {
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("the directory");
        std::fs::write(&path, fresh).expect("the result is written");
        panic!(
            "crates/topospec-core/{file} was not the result of the mutation audit of spec/ now; it is rewritten: review and commit it"
        );
    }
    let found = audit_findings(&result);
    assert!(found.is_empty(), "the mutation audit fails: {found:?}");
}

#[test]
#[ignore = "the mutation audit runs in `task slow`, not in the test step (design § 22 R29)"]
fn the_refusals_group_is_a_regeneration_of_spec() {
    let (started, load) = (Instant::now(), load_average());
    let group = group("refusals");
    holds_the_regeneration(group, &regenerate(group), started, &load);
}

#[test]
#[ignore = "the mutation audit runs in `task slow`, not in the test step (design § 22 R29)"]
fn the_writes_group_is_a_regeneration_of_spec() {
    let (started, load) = (Instant::now(), load_average());
    let group = group("writes");
    holds_the_regeneration(group, &regenerate(group), started, &load);
}

#[test]
#[ignore = "the mutation audit runs in `task slow`, not in the test step (design § 22 R29)"]
fn the_guards_group_is_a_regeneration_of_spec() {
    let (started, load) = (Instant::now(), load_average());
    let group = group("guards");
    holds_the_regeneration(group, &regenerate(group), started, &load);
}

#[test]
#[ignore = "the mutation audit runs in `task slow`, not in the test step (design § 22 R29)"]
fn the_outcomes_group_is_a_regeneration_of_spec() {
    let (started, load) = (Instant::now(), load_average());
    let group = group("outcomes");
    holds_the_regeneration(group, &regenerate(group), started, &load);
}

/// The acceptance of story `audit-in-parts` (R29 (7)): the committed results cover every class
/// `mutate` offers in exactly one group, no group holds more than [`MAX_MUTANTS`] mutants, and
/// each group's report and exit status pass the audit.
#[test]
fn every_class_is_in_one_group_of_at_most_30_mutants() {
    let found = grouping_findings(&committed_results(), &GROUPS);
    assert!(found.is_empty(), "{found:#?}");
}

/// The committed results with `change` applied to the result of the group named `name`.
fn planted(name: &str, change: impl FnOnce(&mut Value)) -> Vec<(String, Value)> {
    let mut results = committed_results();
    let (_, result) = results
        .iter_mut()
        .find(|(n, _)| n == name)
        .expect("the group's result");
    change(result);
    results
}

/// Whether `found` holds a finding that contains `part`.
fn names(found: &[String], part: &str) -> bool {
    found.iter().any(|f| f.contains(part))
}

/// Each way the grouping can break fails it: a group of 31 mutants (by its count, by its list),
/// an offered class in no group and one in two, a class of a group that is not offered, groups
/// that disagree on the offered classes, a mutant of a class outside its group, a result of
/// another group or format, a group without its result and a result of no group.
#[test]
fn a_broken_grouping_fails_the_acceptance() {
    assert!(grouping_findings(&committed_results(), &GROUPS).is_empty());
    let first = GROUPS[0].name;

    let results = planted(first, |r| {
        let mutants = r["report"]["mutants"].as_array_mut().expect("the mutants");
        let one = mutants[0].clone();
        mutants.resize(MAX_MUTANTS + 1, one);
    });
    assert!(names(&grouping_findings(&results, &GROUPS), "more than 30"));
    let results = planted(first, |r| {
        r["report"]["counts"]["mutants"] = json!(MAX_MUTANTS + 1);
    });
    assert!(names(&grouping_findings(&results, &GROUPS), "more than 30"));

    let mut results = committed_results();
    for (_, result) in &mut results {
        result["offered_classes"]
            .as_array_mut()
            .expect("the offered classes")
            .push(json!("planted-class"));
    }
    assert!(names(
        &grouping_findings(&results, &GROUPS),
        "offered class planted-class is in no group"
    ));

    let moved = GROUPS[1].classes[0];
    let results = planted(first, |r| {
        r["classes"]
            .as_array_mut()
            .expect("classes")
            .push(json!(moved));
    });
    let found = grouping_findings(&results, &GROUPS);
    assert!(names(
        &found,
        &format!("offered class {moved} is in the groups")
    ));
    assert!(names(&found, "the group runs"));

    let mut results = committed_results();
    for (_, result) in &mut results {
        let offered = result["offered_classes"].as_array_mut().expect("offered");
        offered.retain(|c| *c != GROUPS[0].classes[0]);
    }
    assert!(names(
        &grouping_findings(&results, &GROUPS),
        "of a group is not offered"
    ));

    let results = planted(first, |r| {
        r["offered_classes"].as_array_mut().expect("offered").pop();
    });
    assert!(names(
        &grouping_findings(&results, &GROUPS),
        "another group's"
    ));

    let results = planted(first, |r| {
        r["report"]["mutants"][0]["class"] = json!(moved);
    });
    assert!(names(
        &grouping_findings(&results, &GROUPS),
        "mutants of a class outside it"
    ));

    let results = planted(first, |r| r["group"] = json!(GROUPS[1].name));
    assert!(names(
        &grouping_findings(&results, &GROUPS),
        "the result of group"
    ));
    let results = planted(first, |r| r["format"] = json!("topospec-mutation-audit/1"));
    assert!(names(&grouping_findings(&results, &GROUPS), "format"));

    let mut results = committed_results();
    results.retain(|(name, _)| name != first);
    assert!(names(
        &grouping_findings(&results, &GROUPS),
        "has no committed result"
    ));
    let mut results = committed_results();
    results.push(("planted".to_string(), json!({})));
    assert!(names(
        &grouping_findings(&results, &GROUPS),
        "is the result of no group"
    ));

    let results = planted(first, |r| r["ess_exit"] = json!(1));
    assert!(names(&grouping_findings(&results, &GROUPS), "ess exited"));
}

/// The groups are the one run over every class (R29 (7)), so each part of a result that run
/// holds once agrees across the groups ([`SHARED`]), each mutant and site is listed once over
/// all groups, a group's counts are the tally of its list, and its command runs exactly its
/// classes with the other groups' options. Each way of breaking one of them fails the grouping.
#[test]
fn a_group_that_is_not_part_of_the_one_run_fails_the_acceptance() {
    assert!(grouping_findings(&committed_results(), &GROUPS).is_empty());
    let first = GROUPS[0].name;
    let fails_in = |name: &str, change: &dyn Fn(&mut Value), part: &str| {
        let results = planted(name, change);
        let found = grouping_findings(&results, &GROUPS);
        assert!(names(&found, part), "{part}: {found:#?}");
    };
    let fails = |change: &dyn Fn(&mut Value), part: &str| fails_in(first, change, part);

    for pointer in SHARED {
        fails_in(
            GROUPS[1].name,
            &|r| *r.pointer_mut(pointer).expect("a shared part") = json!("planted"),
            &format!("{pointer} \"planted\", another group's"),
        );
    }

    for key in ["mutants", "unmutated_sites", "unavailable_sites"] {
        let (_, holder) = committed_results()
            .into_iter()
            .find(|(_, r)| r["report"][key].as_array().is_some_and(|l| !l.is_empty()))
            .expect("a group lists one");
        let item = holder["report"][key][0].clone();
        let id = item["id"].as_str().expect("an id").to_string();
        let mut results = committed_results();
        for (_, result) in &mut results {
            if result["group"] == holder["group"] {
                let list = result["report"][key].as_array_mut().expect("the list");
                list.push(item.clone());
            }
        }
        let found = grouping_findings(&results, &GROUPS);
        assert!(
            names(&found, &format!("{key} {id} is listed 2 times")),
            "{found:#?}"
        );
    }
    let mut results = committed_results();
    let (_, other) = results
        .iter()
        .find(|(n, _)| n == GROUPS[1].name)
        .expect("a second group")
        .clone();
    let theirs = other["report"]["mutants"][0].clone();
    let (_, result) = results
        .iter_mut()
        .find(|(n, _)| n == first)
        .expect("the first group");
    result["report"]["mutants"][0]["id"] = theirs["id"].clone();
    assert!(names(
        &grouping_findings(&results, &GROUPS),
        "is listed 2 times"
    ));

    fails(
        &|r| r["report"]["counts"]["mutants"] = json!(1),
        "1 mutants counted",
    );
    fails(
        &|r| {
            let killed = r["report"]["counts"]["killed"].as_u64().expect("killed");
            r["report"]["counts"]["killed"] = json!(killed - 1);
            r["report"]["counts"]["equivalent"] = json!(1);
        },
        "counts equivalent 1, the list holds 0",
    );
    fails(
        &|r| r["report"]["mutants"][0]["verdict"] = json!("equivalent"),
        "the list holds 1",
    );

    let group = &GROUPS[0];
    let option = |class: &str| format!(" --class {class}");
    fails(
        &|r| {
            let command = r["command"].as_str().expect("the command");
            r["command"] = json!(format!("{command}{}", option(GROUPS[1].classes[0])));
        },
        "the group runs",
    );
    fails(
        &|r| {
            let command = r["command"].as_str().expect("the command");
            r["command"] = json!(format!("{command}{}", option(group.classes[0])));
        },
        "the group runs",
    );
    fails(
        &|r| {
            let command = r["command"].as_str().expect("the command");
            let swapped = command
                .replace(&option(group.classes[0]), " --class @")
                .replace(&option(group.classes[1]), &option(group.classes[0]))
                .replace(" --class @", &option(group.classes[1]));
            r["command"] = json!(swapped);
        },
        "the group runs",
    );
    fails(
        &|r| {
            let command = r["command"].as_str().expect("the command");
            r["command"] = json!(command.replace(" --strict-requires", ""));
        },
        "another group's",
    );
    fails(&|r| r["command"] = json!(null), "the group runs");
}

/// The groups of [`GROUPS`] hold each class once; the help text's class list is read from the
/// long and the short help, and a help without it reads as none.
#[test]
fn offered_classes_reads_the_help_of_both_lengths() {
    let mut seen = std::collections::BTreeSet::new();
    for class in GROUPS.iter().flat_map(|g| g.classes) {
        assert!(seen.insert(class), "{class} is in two groups");
    }
    let long = "Options:\n      --path <PATH>\n          [default: .]\n\n      --class <CLASS>\n          Only these classes; every class when absent\n          \n          [possible values: from-drop, emit-swap, grant-add]\n\n      --emit <EMIT>\n          [possible values: no]\n";
    let short = "      --class <CLASS>                  Only these; [possible values: from-drop, emit-swap]\n      --emit <EMIT>                    Write [possible values: no]\n";
    let classes = |help| offered_classes(help).expect("the classes");
    assert_eq!(classes(long), ["from-drop", "emit-swap", "grant-add"]);
    assert_eq!(classes(short), ["from-drop", "emit-swap"]);
    assert_eq!(
        offered_classes(
            "      --class <CLASS>\n      --emit <EMIT>\n          [possible values: no]\n"
        ),
        None
    );
    assert_eq!(offered_classes("      --emit <EMIT>\n"), None);
}

/// Every committed result is the audit of `spec/` as it is: its digest is the digest of every
/// file of `spec/` and of the pinned `ess`. A change of `spec/` without `task slow` fails here.
#[test]
fn the_committed_mutation_audit_is_of_spec_as_it_is() {
    let spec = spec_dir();
    for group in &GROUPS {
        let result = committed(group.name);
        assert_eq!(result["format"], FORMAT, "{}", group.name);
        assert_eq!(
            result["ess"],
            pinned_ess(&spec),
            "{}: the audit ran with another ess release than spec/ess-inputs.yaml requires: run `task slow:audit`",
            group.name
        );
        assert_eq!(
            result["sources_digest"],
            sources_digest(&spec),
            "{} is stale: spec/ changed since the mutation audit; run `task slow:audit` and commit the result",
            result_file(group.name)
        );
    }
}

/// A copy of `spec/` under the target directory, named `name`.
fn spec_copy(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let spec = spec_dir();
    let mut found = Vec::new();
    files(&spec, &spec, &mut found);
    for (relative, path) in found {
        let to = dir.join(&relative);
        std::fs::create_dir_all(to.parent().expect("a parent")).expect("a directory");
        std::fs::copy(&path, &to).expect("a copy");
    }
    dir
}

/// The digest changes with the bytes of any file of `spec/`, with a file added, and with the
/// `ess` release it requires; a copy of `spec/` has the digest of `spec/`.
#[test]
fn the_digest_follows_every_file_of_spec_and_the_ess_pin() {
    let dir = spec_copy("mutation-audit-digest");
    let original = sources_digest(&spec_dir());
    assert_eq!(sources_digest(&dir), original);

    let scenario = dir.join("scenarios/a-retired-system-id-is-not-reintroduced.yaml");
    let text = std::fs::read_to_string(&scenario).expect("the scenario reads");
    std::fs::write(&scenario, format!("{text}\n")).expect("the scenario is written");
    let changed = sources_digest(&dir);
    assert_ne!(changed, original, "a changed scenario");
    std::fs::write(&scenario, &text).expect("the scenario is restored");
    assert_eq!(sources_digest(&dir), original);

    std::fs::write(dir.join("negative/extra.yaml"), "x: 1\n").expect("a new file");
    assert_ne!(sources_digest(&dir), original, "an added file");
    std::fs::remove_file(dir.join("negative/extra.yaml")).expect("removed");

    let inputs = dir.join("ess-inputs.yaml");
    let text = std::fs::read_to_string(&inputs).expect("ess-inputs.yaml reads");
    let pin = pinned_ess(&dir);
    std::fs::write(
        &inputs,
        text.replace(&format!("ess {pin}"), &format!("ess {pin}9")),
    )
    .expect("written");
    assert_eq!(pinned_ess(&dir), format!("{pin}9"));
    assert_ne!(sources_digest(&dir), original, "another ess release");
}

/// The committed report of every group, by group name.
pub(crate) fn committed_reports() -> Vec<(&'static str, Value)> {
    GROUPS
        .iter()
        .map(|g| (g.name, committed(g.name)["report"].clone()))
        .collect()
}

/// `report` with one killed mutant turned into a survivor.
fn planted_survivor(mut report: Value) -> Value {
    report["counts"]["survived"] = json!(1);
    let mutants = report["mutants"].as_array_mut().expect("the mutants");
    let killed = mutants
        .iter_mut()
        .find(|m| m["verdict"] == "killed")
        .expect("a killed mutant");
    killed["verdict"] = json!("survived");
    report
}

/// A planted surviving mutant fails the audit: the assertion the test step runs on each
/// committed report refuses a report with one survivor, by its count and by its verdict alone.
#[test]
fn a_report_with_one_surviving_mutant_fails_the_audit() {
    for (name, report) in committed_reports() {
        assert!(
            findings(&report).is_empty(),
            "{name}: {:?}",
            findings(&report)
        );
        let planted = planted_survivor(report);
        let found = findings(&planted);
        assert!(
            found.iter().any(|f| f.starts_with("a mutant survived")),
            "{name}: {found:?}"
        );
        assert!(
            found.iter().any(|f| f.starts_with("surviving mutants")),
            "{name}: {found:?}"
        );
        let mut by_verdict_only = planted;
        by_verdict_only["counts"]["survived"] = json!(0);
        assert!(!findings(&by_verdict_only).is_empty(), "{name}");
    }
}

/// An `unobserved_field` site, a report without mutants, one of a format that lists unmutated
/// sites without the list, and one of no known format without it each fail the audit; a report
/// of an earlier format without the list passes.
#[test]
fn an_unobserved_field_or_an_empty_report_fails_the_audit() {
    for (name, report) in committed_reports() {
        let mut planted = report.clone();
        match planted["unmutated_sites"].as_array_mut() {
            Some(sites) => sites.push(json!({"id": "planted", "reason": "unobserved_field"})),
            None => {
                planted["unmutated_sites"] =
                    json!([{"id": "planted", "reason": "unobserved_field"}]);
            }
        }
        assert!(!findings(&planted).is_empty(), "{name}");

        let mut planted = report.clone();
        planted["counts"]["mutants"] = json!(0);
        assert!(!findings(&planted).is_empty(), "{name}");

        let mut without = report.clone();
        without
            .as_object_mut()
            .expect("an object")
            .remove("unmutated_sites");
        for (format, passes) in [
            ("ess-mutation-report/3", true),
            ("ess-mutation-report/7", true),
            ("ess-mutation-report/8", false),
            ("ess-mutation-report/9", false),
            ("ess-mutation-report/x", false),
            ("other/3", false),
        ] {
            without["format"] = json!(format);
            assert_eq!(findings(&without).is_empty(), passes, "{name}: {format}");
        }
        without.as_object_mut().expect("an object").remove("format");
        assert!(!findings(&without).is_empty(), "{name}: no format");
    }
    assert!(!findings(&json!({})).is_empty());
}

/// Every committed result passes the audit: its report, and the exit status `ess` gave it; so
/// does the merged report of all groups.
#[test]
fn the_committed_mutation_audit_passes() {
    for group in &GROUPS {
        let found = audit_findings(&committed(group.name));
        assert!(found.is_empty(), "{}: {found:?}", group.name);
    }
    let found = findings(&committed_report());
    assert!(found.is_empty(), "{found:?}");
}

/// A verdict or a count the audit does not accept fails it, whatever its name: only `killed`,
/// `equivalent` and `stillborn` mutants pass. A report in which no mutant ran that was not
/// equivalent (nothing killed) fails it too.
#[test]
fn a_verdict_the_audit_does_not_accept_fails_it() {
    for (name, committed) in committed_reports() {
        for verdict in ["unwitnessed", "inconclusive", "out_of_scope", "planted"] {
            let mut report = committed.clone();
            let killed = report["mutants"]
                .as_array_mut()
                .expect("the mutants")
                .iter_mut()
                .find(|m| m["verdict"] == "killed")
                .expect("a killed mutant");
            killed["verdict"] = json!(verdict);
            assert!(!findings(&report).is_empty(), "{name}: a mutant {verdict}");

            let mut report = committed.clone();
            report["counts"][verdict] = json!(1);
            assert!(!findings(&report).is_empty(), "{name}: a count {verdict}");
        }

        let mut report = committed.clone();
        let killed = report["counts"]["killed"].clone();
        report["counts"]["killed"] = json!(0);
        report["counts"]["equivalent"] = killed;
        for mutant in report["mutants"].as_array_mut().expect("the mutants") {
            if mutant["verdict"] == "killed" {
                mutant["verdict"] = json!("equivalent");
            }
        }
        assert!(
            !findings(&report).is_empty(),
            "{name}: no mutant ran that was not equivalent"
        );
    }
}

/// The exit status of `ess` decides with the report: 0 passes on a report with no unavailable
/// site; 3 passes only when the report lists an unavailable site and shows no other cause of 3
/// (`ess verify conform mutate --help`); any other status, a missing one, 0 beside an unavailable
/// site, 3 without one, and an unavailable site without its reason fail.
#[test]
fn the_exit_status_of_ess_passes_only_with_its_cause() {
    for group in &GROUPS {
        let committed = committed(group.name);
        let with = |exit: Value, unavailable: bool| {
            let mut result = committed.clone();
            result["ess_exit"] = exit;
            result["report"]["unavailable_sites"] = if unavailable {
                json!([{"id": "planted", "reason": "no_compatible_event_alternative"}])
            } else {
                json!([])
            };
            result
        };
        assert_eq!(audit_findings(&with(json!(0), false)), Vec::<String>::new());
        assert_eq!(audit_findings(&with(json!(3), true)), Vec::<String>::new());

        assert!(
            !audit_findings(&with(json!(3), false)).is_empty(),
            "3, no cause"
        );
        assert!(
            !audit_findings(&with(json!(0), true)).is_empty(),
            "0 beside an unavailable site"
        );
        for exit in [json!(1), json!(2), json!(4), Value::Null, json!("0")] {
            assert!(
                !audit_findings(&with(exit.clone(), true)).is_empty(),
                "{exit}"
            );
            assert!(
                !audit_findings(&with(exit.clone(), false)).is_empty(),
                "{exit}"
            );
        }
        let mut missing = with(json!(0), false);
        missing
            .as_object_mut()
            .expect("an object")
            .remove("ess_exit");
        assert!(!audit_findings(&missing).is_empty(), "no exit status");

        let mut unwitnessed = with(json!(3), true);
        unwitnessed["report"]["counts"]["unwitnessed"] = json!(1);
        assert!(
            !audit_findings(&unwitnessed).is_empty(),
            "3 with an unavailable site and an unwitnessed mutant"
        );

        let mut no_reason = with(json!(3), false);
        no_reason["report"]["unavailable_sites"] = json!([{"id": "planted"}]);
        assert!(
            !audit_findings(&no_reason).is_empty(),
            "an unavailable site without its reason"
        );
    }
}

/// Each line of `text` that is code, not a comment, with its 0-based offset in `text`.
fn code_lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.split_inclusive('\n')
        .scan(0, |at, line| {
            let start = *at;
            *at += line.len();
            Some((start, line))
        })
        .filter(|(_, line)| !line.trim_start().starts_with("//"))
}

/// Whether `line` holds the word [`AUDIT_WORD`] on its own (not `unmutated`, `mutated`).
fn names_the_audit(line: &str) -> bool {
    line.match_indices(AUDIT_WORD).any(|(at, _)| {
        let before = line[..at].chars().next_back();
        let after = line[at + AUDIT_WORD.len()..].chars().next();
        let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
        !word(before) && !word(after)
    })
}

/// The span of the body of `fn <name>(` in `source`: from its `{` to its matching `}`.
fn fn_body(source: &str, name: &str) -> std::ops::Range<usize> {
    let at = source
        .find(&format!("fn {name}("))
        .unwrap_or_else(|| panic!("fn {name} is in the source"));
    let open = at + source[at..].find('{').expect("a body");
    let mut depth = 0usize;
    for (i, c) in source[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return open..open + i + 1;
                }
            }
            _ => {}
        }
    }
    panic!("fn {name} has no end")
}

/// The name of the `fn` that encloses offset `at` of `source`, and the attribute and doc lines
/// directly above it.
fn enclosing_fn(source: &str, at: usize) -> (&str, Vec<&str>) {
    let start = source[..at]
        .match_indices("\nfn ")
        .chain(source[..at].match_indices("\npub(crate) fn "))
        .map(|(i, _)| i + 1)
        .max()
        .expect("an enclosing fn");
    let signature = &source[start..];
    let name = signature
        .split_once("fn ")
        .and_then(|(_, rest)| rest.split_once('('))
        .map_or("", |(name, _)| name);
    let attributes = source[..start]
        .lines()
        .rev()
        .take_while(|line| line.starts_with("#[") || line.starts_with("///"))
        .collect();
    (name, attributes)
}

/// Every `.rs` file under `crates/*/src` and `crates/*/tests`.
fn rust_sources() -> Vec<(String, String)> {
    let root = crate_dir().join("../..");
    let mut sources = Vec::new();
    for krate in std::fs::read_dir(root.join("crates")).expect("crates/ reads") {
        let krate = krate.expect("an entry").path();
        for part in ["src", "tests"] {
            let dir = krate.join(part);
            if !dir.is_dir() {
                continue;
            }
            let mut found = Vec::new();
            files(&root, &dir, &mut found);
            for (relative, path) in found {
                if relative.ends_with(".rs") {
                    let text = std::fs::read_to_string(&path).expect("a source reads");
                    sources.push((relative, text));
                }
            }
        }
    }
    sources
}

/// The filter of nextest that selects the regeneration test of every group, in the order of
/// [`GROUPS`].
pub(crate) fn audit_filter() -> String {
    GROUPS
        .iter()
        .map(|g| format!("test(=mutation_audit::{})", regeneration_test(g.name)))
        .collect::<Vec<_>>()
        .join(" | ")
}

/// The acceptance of story `audit-once`, for the groups of story `audit-in-parts`: with `spec/`
/// unchanged, `task check` starts no `ess verify conform mutate` process. No command `task
/// check` runs (through every task it calls) names the audit; the only code that names it is
/// the body of `regenerate` in this module, and only the ignored regeneration tests of the
/// groups call `regenerate`, one each, which `task check` never runs (R28 (1),
/// `load_speed::task_slow_runs_the_benchmark_and_task_check_does_not`). The task
/// [`AUDIT_TASK`] runs the regeneration test of every group and nothing else, one test at a
/// time, as its one step (the CI lane `slow` runs it, not the benchmark); `task slow` calls it
/// as a step after the benchmark.
#[test]
fn task_check_starts_no_mutation_audit_and_task_slow_runs_it() {
    let taskfile = taskfile();
    let check = expanded(&taskfile, "check");
    let named: Vec<&String> = check.iter().filter(|l| names_the_audit(l)).collect();
    assert!(named.is_empty(), "task check runs the audit: {named:?}");

    let (audit, called) = task_parts(&taskfile, AUDIT_TASK);
    assert!(called.is_empty(), "task {AUDIT_TASK} calls {called:?}");
    let filter = audit_filter();
    assert!(
        matches!(audit.as_slice(), [line] if line.contains("cargo nextest run")
            && line.contains("--run-ignored only")
            && line.contains("--test-threads 1")
            && line.contains(&format!("-E '{filter}'"))
            && line.matches("-E ").count() == 1),
        "task {AUDIT_TASK} runs the regeneration test of every group, one at a time ({filter}): {audit:?}"
    );

    let slow = taskfile["tasks"]["slow"]["cmds"]
        .as_sequence()
        .expect("the cmds of task slow");
    let step = slow
        .iter()
        .position(|cmd| cmd["task"].as_str() == Some(AUDIT_TASK))
        .unwrap_or_else(|| panic!("task slow calls {AUDIT_TASK}: {slow:?}"));
    assert!(step > 0, "the audit runs after the benchmark: {slow:?}");

    let this = "crates/topospec-core/tests/mutation_audit.rs";
    let mut outside = Vec::new();
    let mut here = Vec::new();
    for (path, text) in rust_sources() {
        for (at, line) in code_lines(&text) {
            if names_the_audit(line) {
                if path == this {
                    here.push(at);
                } else {
                    outside.push(format!("{path}: {}", line.trim()));
                }
            }
        }
    }
    assert!(
        outside.is_empty(),
        "code outside {this} runs the mutation audit: {outside:?}"
    );
    let source = std::fs::read_to_string(crate_dir().join("tests/mutation_audit.rs"))
        .expect("this module reads");
    let source = source.as_str();
    let body = fn_body(source, "regenerate");
    assert!(
        !here.is_empty() && here.iter().all(|at| body.contains(at)),
        "{this} names the audit outside fn regenerate"
    );
    // Spelled in two parts, so that this line is not a call.
    let call = format!("{}(", "regenerate");
    let calls: Vec<usize> = code_lines(source)
        .flat_map(|(start, line)| line.match_indices(&call).map(move |(at, _)| start + at))
        .filter(|at| !source[..*at].ends_with("fn "))
        .collect();
    let mut callers = Vec::new();
    for at in calls {
        let (name, attributes) = enclosing_fn(source, at);
        assert!(
            attributes.iter().any(|a| a.starts_with("#[ignore = "))
                && attributes.contains(&"#[test]"),
            "regenerate is called from {name}, a test that is not ignored: {attributes:?}"
        );
        callers.push(name.to_string());
    }
    let expected: Vec<String> = GROUPS.iter().map(|g| regeneration_test(g.name)).collect();
    assert_eq!(
        callers, expected,
        "each group's regeneration test calls regenerate once, in the order of GROUPS"
    );
    for group in &GROUPS {
        let test = regeneration_test(group.name);
        let body = &source[fn_body(source, &test)];
        assert!(
            body.contains(&format!("group(\"{}\")", group.name)),
            "{test} runs the group {}",
            group.name
        );
    }
}

/// The source check finds the word of the audit in code and nowhere else.
#[test]
fn names_the_audit_reads_the_word_alone() {
    let word = AUDIT_WORD;
    assert!(names_the_audit(&format!("        \"{word}\",")));
    assert!(names_the_audit(&format!(
        "ess verify conform {word} --path ."
    )));
    assert!(!names_the_audit(r#"report["unmutated_sites"]"#));
    assert!(!names_the_audit(&format!("a {word}d field")));
    let text = format!("a\n  // {word}\nb {word}\n");
    let lines: Vec<&str> = code_lines(&text).map(|(_, l)| l).collect();
    assert_eq!(lines, ["a\n".to_string(), format!("b {word}\n")]);
}
