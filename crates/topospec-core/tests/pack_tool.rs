//! The `tool` section of the draft MetaSpec manifest `ci/pack-manifest.yaml` and its second
//! document class `example` (story `pack-tool`, design § 22 R24; story `example-sources`, R26), the
//! recorded `metaspec render` (`docs/metaspec-pack-render.txt`) and the recorded `metaspec pack
//! check` with the tool (`docs/pack-check.json`). The gate does not run MetaSpec: each case states
//! the rule of MetaSpec 0.2.0 it holds the manifest to (`crates/metaspec-core/src/manifest.rs`
//! and `adapter.rs`, tag 0.2.0), and the answers it maps are made here through the library, as
//! `topospec check` makes them.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::Value as Json;
use serde_yaml_ng::Value as Yaml;
use topospec_core::conform::{Report, check};
use topospec_core::graph::LocalPredicates;
use topospec_core::load::load_and_resolve_file;
use topospec_core::project::GraphDocument;

/// The time of a run, 2026-11-30T12:00:00Z; it matters only under `--strict` with exceptions.
const NOW: i64 = 1_796_040_000;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(relative: &str) -> String {
    let path = repo().join(relative);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{} reads: {error}", path.display()))
}

fn yaml(relative: &str) -> Yaml {
    serde_yaml_ng::from_str(&read(relative))
        .unwrap_or_else(|error| panic!("{relative} parses: {error}"))
}

fn texts(value: &Yaml) -> Vec<String> {
    value
        .as_sequence()
        .map(|items| {
            items
                .iter()
                .map(|item| item.as_str().unwrap_or("?").to_string())
                .collect()
        })
        .unwrap_or_default()
}

fn keys(value: &Yaml) -> BTreeSet<String> {
    value
        .as_mapping()
        .map(|m| {
            m.keys()
                .map(|k| k.as_str().unwrap_or("?").to_string())
                .collect()
        })
        .unwrap_or_default()
}

/// The manifest's check adapter, `tool.verbs.check`.
fn adapter() -> Yaml {
    let manifest = yaml("ci/pack-manifest.yaml");
    manifest["tool"]["verbs"]["check"].clone()
}

/// The document class `class` of the manifest.
fn class(name: &str) -> Yaml {
    let manifest = yaml("ci/pack-manifest.yaml");
    manifest["documents"]
        .as_sequence()
        .expect("ci/pack-manifest.yaml holds a list `documents`")
        .iter()
        .find(|c| c["class"].as_str() == Some(name))
        .unwrap_or_else(|| panic!("ci/pack-manifest.yaml has no class {name}"))
        .clone()
}

/// The files a class path `<dir>/*<suffix>` matches: MetaSpec's `*` does not cross a slash.
fn matched(glob: &str) -> Vec<String> {
    let (dir, pattern) = glob.rsplit_once('/').expect("a path with a directory");
    let suffix = pattern
        .strip_prefix('*')
        .expect("a pattern `*<suffix>`, the one form this manifest writes");
    let mut found: Vec<String> = std::fs::read_dir(repo().join(dir))
        .unwrap_or_else(|error| panic!("{dir} reads: {error}"))
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| path.is_file())
        .filter_map(|path| path.file_name().map(|n| n.to_string_lossy().into_owned()))
        .filter(|name| name.ends_with(suffix))
        .map(|name| format!("{dir}/{name}"))
        .collect();
    found.sort();
    found
}

/// The documents of a class, in byte order.
fn documents(class: &Yaml) -> Vec<String> {
    let mut found: Vec<String> = texts(&class["paths"])
        .iter()
        .flat_map(|glob| matched(glob))
        .collect();
    found.sort();
    found.dedup();
    found
}

/// The answer `topospec-check/1` of `topospec check` over the source `spec`, without
/// observations, as MetaSpec runs it.
fn answer(spec: &str) -> (Report, Json) {
    let resolved = load_and_resolve_file(&repo().join(spec))
        .unwrap_or_else(|d| panic!("{spec} loads and resolves: {d:?}"));
    let report = check(&resolved, None, false, &LocalPredicates, NOW);
    let json = serde_json::from_str(&report.to_json()).expect("the answer is JSON");
    (report, json)
}

/// The source of the example `fixtures/pack/<name>.topospec-graph.yaml`:
/// `fixtures/pack/src/<name>.yaml`.
fn example_source(document: &str) -> String {
    let name = document
        .strip_prefix("fixtures/pack/")
        .and_then(|n| n.strip_suffix(".topospec-graph.yaml"))
        .unwrap_or_else(|| panic!("{document} is no example projection"));
    format!("fixtures/pack/src/{name}.yaml")
}

const EXAMPLE: &str = "fixtures/pack/fail-TS003.topospec-graph.yaml";
const EXAMPLE_SOURCE: &str = "fixtures/pack/src/fail-TS003.yaml";
const CYCLE_LINK: &str = "example:alpha->example:beta:build_depends_on";
const UPWARD_LINK: &str = "upward:kernel->upward:engine:build_depends_on";

/// The code and subject of an example's one violation; `None` when it has none.
type Violation = Option<(&'static str, &'static str)>;

/// The examples of the class `example`, in byte order of their paths: the document, the exit of
/// its check without observations, and the code and subject of its one violation, if any.
const EXAMPLES: [(&str, u8, Violation); 3] = [
    (EXAMPLE, 1, Some(("TS003", CYCLE_LINK))),
    (
        "fixtures/pack/fail-TS004.topospec-graph.yaml",
        1,
        Some(("TS004", UPWARD_LINK)),
    ),
    ("fixtures/pack/pass-layers.topospec-graph.yaml", 3, None),
];

/// The tool is the debug build of the CLI, a path inside the pack, and its one verb `check` runs
/// `topospec check --format json --projection <document>`: MetaSpec appends the document's path
/// to `args`. The exit codes of a verdict (0 PASS, 1 FAIL, 3 UNKNOWN) come with an answer; exit 2
/// comes with `{"error": …}`, which `error` reads.
#[test]
fn the_tool_runs_topospec_check_on_the_projection_metaspec_passes_last() {
    let manifest = yaml("ci/pack-manifest.yaml");
    let tool = &manifest["tool"];
    assert_eq!(
        keys(tool),
        BTreeSet::from(["run".to_string(), "verbs".to_string()])
    );
    assert_eq!(texts(&tool["run"]), ["target/debug/topospec"]);
    assert_eq!(
        keys(&tool["verbs"]),
        BTreeSet::from(["check".to_string()]),
        "one verb, check"
    );
    let check = adapter();
    assert_eq!(
        texts(&check["args"]),
        ["check", "--format", "json", "--projection"]
    );
    let exit: Vec<u64> = check["exit"]
        .as_sequence()
        .expect("exit is a list")
        .iter()
        .filter_map(Yaml::as_u64)
        .collect();
    assert_eq!(exit, [0, 1, 3], "the exit codes of PASS, FAIL and UNKNOWN");
    assert_eq!(check["error"].as_str(), Some("/error"));
    assert_eq!(check["valid"]["at"].as_str(), Some("/valid"));
    assert_eq!(check["counts"].as_str(), Some("/counts"));
    assert_eq!(check["kpis"].as_str(), Some("/kpis"));
    assert_eq!(check["not_run"]["at"].as_str(), Some("/not_run"));
}

/// A violation gates as its `gate` says, a warning never (the MetaSpec owner's answer 3: an
/// excepted or unknown outcome is a finding with `gate: false`). A finding's `subject` is a part
/// ID or a derived link ID (R16 (4), R23 (6)); MetaSpec makes an ID that holds `->` a link and
/// any other a part.
#[test]
fn violations_gate_by_their_entry_and_warnings_never_and_a_subject_with_an_arrow_is_a_link() {
    let check = adapter();
    let lists = check["findings"].as_sequence().expect("findings is a list");
    let at: Vec<&str> = lists.iter().filter_map(|l| l["at"].as_str()).collect();
    assert_eq!(at, ["/violations", "/warnings"]);
    for list in lists {
        let at = list["at"].as_str().unwrap_or("?");
        assert_eq!(list["rule"].as_str(), Some("{/rule}"), "{at}");
        assert_eq!(list["message"].as_str(), Some("{/message}"), "{at}");
        assert_eq!(list["subject"]["id"].as_str(), Some("{/subject}"), "{at}");
        assert_eq!(
            list["subject"]["link_when_contains"].as_str(),
            Some("->"),
            "{at}"
        );
        assert_eq!(
            keys(&list["subject"]),
            BTreeSet::from(["id".to_string(), "link_when_contains".to_string()]),
            "{at}: no `kind`, which MetaSpec refuses beside `link_when_contains`"
        );
    }
    assert_eq!(lists[0]["gate"]["at"].as_str(), Some("/gate"));
    assert_eq!(lists[1]["gate"].as_bool(), Some(false));
}

/// MetaSpec reports every top-level member of an answer that no pointer of the adapter reads and
/// `ignore` does not list as an `unread_member` finding. Every member of `topospec-check/1` is read
/// or ignored, and `ignore` lists no member the answer does not have, over the answers of both
/// classes and of every committed `fixtures/conform/*/expected.json` answer.
#[test]
fn every_member_of_the_answer_is_read_or_ignored() {
    let check = adapter();
    let mut read: BTreeSet<String> = BTreeSet::new();
    let mut pointers = vec![
        check["valid"]["at"].as_str().unwrap_or("").to_string(),
        check["error"].as_str().unwrap_or("").to_string(),
        check["counts"].as_str().unwrap_or("").to_string(),
        check["kpis"].as_str().unwrap_or("").to_string(),
        check["not_run"]["at"].as_str().unwrap_or("").to_string(),
    ];
    for list in check["findings"].as_sequence().into_iter().flatten() {
        pointers.push(list["at"].as_str().unwrap_or("").to_string());
    }
    for pointer in pointers {
        let segment = pointer
            .strip_prefix('/')
            .unwrap_or_else(|| panic!("{pointer:?} reads a member, not the whole answer"));
        read.insert(segment.split('/').next().unwrap_or_default().to_string());
    }
    let ignored: BTreeSet<String> = texts(&check["ignore"]).into_iter().collect();

    let mut answers = vec![(
        "the b10x projection".to_string(),
        answer("fixtures/b10x/ecosystem.yaml").1,
    )];
    for document in documents(&class("example")) {
        let json = answer(&example_source(&document)).1;
        answers.push((document, json));
    }
    for entry in std::fs::read_dir(repo().join("fixtures/conform")).expect("fixtures/conform") {
        let dir = entry.expect("an entry").path();
        let expected = dir.join("expected.json");
        let name = dir.file_name().unwrap_or_default().to_string_lossy();
        if name.starts_with("error-") || !expected.is_file() {
            continue;
        }
        let text = std::fs::read_to_string(&expected).expect("expected.json reads");
        answers.push((
            format!("fixtures/conform/{name}"),
            serde_json::from_str(&text).expect("expected.json parses"),
        ));
    }
    let mut members = BTreeSet::new();
    for (what, answer) in &answers {
        for key in answer.as_object().expect("an answer is a mapping").keys() {
            assert!(
                read.contains(key) || ignored.contains(key),
                "{what}: the member {key} is neither read nor ignored"
            );
            members.insert(key.clone());
        }
    }
    for key in &ignored {
        assert!(
            members.contains(key),
            "`ignore` lists {key}, which no answer has"
        );
        assert!(!read.contains(key), "`ignore` lists {key}, which is read");
    }
}

/// The second class, `example`, reads the example projections `fixtures/pack/*.topospec-graph.yaml`
/// as the class `ecosystem` reads the b10x projection, with one view that carries the build
/// family. The examples are `fail-TS003`, `fail-TS004` and `pass-layers`, each the projection of
/// `fixtures/pack/src/<name>.yaml`, byte for byte.
#[test]
fn the_example_class_reads_the_projections_of_their_sources_under_fixtures_pack_src() {
    let manifest = yaml("ci/pack-manifest.yaml");
    let classes: Vec<&str> = manifest["documents"]
        .as_sequence()
        .expect("documents")
        .iter()
        .filter_map(|c| c["class"].as_str())
        .collect();
    assert_eq!(classes, ["ecosystem", "example"]);
    let example = class("example");
    assert_eq!(
        texts(&example["paths"]),
        ["fixtures/pack/*.topospec-graph.yaml"]
    );
    assert_eq!(example["shape"].as_str(), Some("parts-links/1"));
    assert_eq!(example["name"].as_str(), Some("ecosystem"));
    assert_eq!(example["contain"]["in"].as_str(), Some("in"));
    assert_eq!(texts(&example["ignore"]), ["source"]);
    let views = example["views"].as_sequence().expect("views");
    assert_eq!(views.len(), 1, "one view");
    assert_eq!(views[0]["id"].as_str(), Some("build"));
    assert_eq!(
        texts(&views[0]["carries"]),
        ["build_depends_on", "test_depends_on", "contains"]
    );

    let found = documents(&example);
    let expected: Vec<&str> = EXAMPLES.iter().map(|(document, _, _)| *document).collect();
    assert_eq!(found, expected, "the example documents");
    for document in found {
        let source = example_source(&document);
        let resolved = load_and_resolve_file(&repo().join(&source))
            .unwrap_or_else(|d| panic!("{source} loads and resolves: {d:?}"));
        assert_eq!(
            read(&document),
            GraphDocument::project(&resolved).to_yaml(),
            "{document} is the projection of {source}; write it again with \
             `topospec graph --spec {source} --format parts-links`"
        );
        let doc = yaml(&document);
        for link in doc["links"].as_sequence().expect("links") {
            let carries = link["carries"].as_str().unwrap_or("?");
            assert!(
                texts(&views[0]["carries"]).iter().any(|t| t == carries),
                "{document}: a link carries {carries}, in no view"
            );
        }
    }
}

/// `topospec check --projection` finds the source of `<dir>/<name>.topospec-graph.yaml` at
/// `<dir>/src/<name>.yaml` before the `ecosystem.yaml` beside it or above it (R26, which
/// supersedes R24 (2)'s `--spec` entry and its one example). So every class runs the adapter's
/// `args` and the manifest has no `classes` entry, and the class holds several examples, each
/// checked against its own source: its `source.digest` is the digest of
/// `fixtures/pack/src/<name>.yaml` and of no other example's source, and no two examples name one
/// ecosystem, so an example checked against another one's source is refused as the wrong source,
/// not as stale.
#[test]
fn the_example_class_checks_each_document_against_its_own_source() {
    let check = adapter();
    assert!(
        check.get("classes").is_none(),
        "every class runs `args`; `check --projection` finds each example's source, so no class \
         names one with `--spec`: {:?}",
        check["classes"]
    );
    let found = documents(&class("example"));
    assert!(
        found.len() >= 3,
        "the class `example` holds several examples: {found:?}"
    );
    let mut digests = std::collections::BTreeMap::new();
    let mut ecosystems = std::collections::BTreeMap::new();
    for document in &found {
        let source = example_source(document);
        let resolved = load_and_resolve_file(&repo().join(&source))
            .unwrap_or_else(|d| panic!("{document} has its own source {source}: {d:?}"));
        let digest = resolved.topology.digest();
        let doc = yaml(document);
        assert_eq!(
            doc["source"]["digest"].as_str(),
            Some(digest.as_str()),
            "{document} is a projection of its own source {source}"
        );
        if let Some(other) = digests.insert(digest, document.clone()) {
            panic!("{document} and {other} have one source");
        }
        let ecosystem = doc["ecosystem"].as_str().unwrap_or("?").to_string();
        if let Some(other) = ecosystems.insert(ecosystem.clone(), document.clone()) {
            panic!(
                "{document} and {other} both project the ecosystem {ecosystem}, so checking one \
                 against the other's source reads as stale, not as the wrong source"
            );
        }
    }
}

/// Each example's page shows only findings of its own source: the check of
/// `fixtures/pack/src/<name>.yaml` exits as the example expects, its one violation (if any) has the
/// expected code and subject, and every finding's subject is a part or a derived link ID of that
/// example's projection and of no other example's.
#[test]
fn each_example_page_shows_only_the_findings_of_its_own_source() {
    let found = documents(&class("example"));
    let ids = |document: &str| -> BTreeSet<String> {
        let source = example_source(document);
        let resolved = load_and_resolve_file(&repo().join(&source)).expect("the source loads");
        let projection = GraphDocument::project(&resolved);
        let mut ids: BTreeSet<String> = projection.parts.keys().cloned().collect();
        ids.extend(projection.link_ids().into_values());
        ids
    };
    for (document, exit, violation) in EXAMPLES {
        let (report, json) = answer(&example_source(document));
        assert_eq!(report.exit_code(), exit, "{document}: {json:#}");
        let violations = json["violations"].as_array().expect("violations");
        match violation {
            Some((code, subject)) => {
                assert_eq!(violations.len(), 1, "{document}: {violations:#?}");
                assert_eq!(violations[0]["code"], code, "{document}");
                assert_eq!(violations[0]["gate"], true, "{document}");
                assert_eq!(violations[0]["subject"], subject, "{document}");
            }
            None => assert!(violations.is_empty(), "{document}: {violations:#?}"),
        }
        let own = ids(document);
        let others: BTreeSet<String> = found
            .iter()
            .filter(|other| other.as_str() != document)
            .flat_map(|other| ids(other))
            .collect();
        for finding in violations
            .iter()
            .chain(json["warnings"].as_array().expect("warnings"))
        {
            let subject = finding["subject"].as_str().unwrap_or("?");
            assert!(
                own.contains(subject) && !others.contains(subject),
                "{document}: the subject {subject} is not a part or link of its own projection only"
            );
        }
    }
}

/// The check of `fail-TS003` fails with one TS003 finding, gated, whose subject is the smallest
/// derived link ID of the cycle `example:alpha` ⇄ `example:beta`, a link of the drawn projection,
/// so MetaSpec marks it on that link. Without observations TS006 and TS017 are not run.
#[test]
fn the_ts003_example_fails_with_one_cycle_on_the_alpha_to_beta_link() {
    let (report, json) = answer(EXAMPLE_SOURCE);
    assert_eq!(report.exit_code(), 1, "FAIL");
    assert_eq!(json["verdict"], "FAIL");
    assert_eq!(json["valid"], false);
    let violations = json["violations"].as_array().expect("violations");
    assert_eq!(violations.len(), 1, "{violations:#?}");
    let finding = &violations[0];
    assert_eq!(finding["rule"], "TS003");
    assert_eq!(finding["gate"], true);
    assert_eq!(finding["subject"], CYCLE_LINK);
    assert_eq!(json["warnings"], Json::Array(Vec::new()));
    assert_eq!(json["not_run"], serde_json::json!(["TS006", "TS017"]));

    let resolved = load_and_resolve_file(&repo().join(EXAMPLE_SOURCE)).expect("the source loads");
    let links: Vec<String> = GraphDocument::project(&resolved)
        .link_ids()
        .into_values()
        .collect();
    assert_eq!(
        links,
        [
            CYCLE_LINK.to_string(),
            "example:beta->example:alpha:build_depends_on".to_string()
        ],
        "the two links of the cycle"
    );
}

/// The b10x projection checks UNKNOWN (exit 3) without observations: no violation, no warning,
/// TS006 and TS017 not run. Both exits are in the adapter's `exit`, so MetaSpec reads both
/// answers.
#[test]
fn the_b10x_projection_checks_unknown_with_both_comparisons_not_run() {
    let (report, json) = answer("fixtures/b10x/ecosystem.yaml");
    assert_eq!(report.exit_code(), 3, "UNKNOWN");
    assert_eq!(json["valid"], true);
    assert_eq!(json["violations"], Json::Array(Vec::new()));
    assert_eq!(json["not_run"], serde_json::json!(["TS006", "TS017"]));
    let exit: Vec<u64> = adapter()["exit"]
        .as_sequence()
        .expect("exit")
        .iter()
        .filter_map(Yaml::as_u64)
        .collect();
    let mut codes = vec![report.exit_code()];
    for document in documents(&class("example")) {
        codes.push(answer(&example_source(&document)).0.exit_code());
    }
    for code in codes {
        assert!(exit.contains(&u64::from(code)), "exit {code} is in `exit`");
    }
}

/// MetaSpec 0.2.0 has no UNKNOWN outcome, so an UNKNOWN answer renders as a valid page. The
/// finding of each rule not run is the only text of the page that can say what the answer is, so
/// the manifest sets `not_run.message` (the default, `NOT_RUN_MESSAGE`, names no verdict): the
/// text says the finding concerns the whole document and is not drawn, and that the check's
/// verdict, PASS, FAIL or UNKNOWN (incomplete evidence), is the answer's `verdict` member
/// (R24 (4), answer 3).
#[test]
fn the_manifest_sets_a_not_run_message_that_names_the_verdict_and_unknown() {
    let not_run = &adapter()["not_run"];
    assert_eq!(not_run["at"].as_str(), Some("/not_run"));
    let message = not_run["message"]
        .as_str()
        .expect("`tool.verbs.check.not_run` sets `message`");
    for part in [
        "whole document",
        "not drawn",
        "PASS",
        "FAIL",
        "UNKNOWN",
        "incomplete evidence",
        "verdict",
    ] {
        assert!(
            message.contains(part),
            "the not_run message `{message}` lacks `{part}`"
        );
    }
}

/// Every text of a JSON value.
fn json_strings<'a>(value: &'a Json, found: &mut Vec<&'a str>) {
    match value {
        Json::String(text) => found.push(text),
        Json::Array(items) => items.iter().for_each(|item| json_strings(item, found)),
        Json::Object(members) => members.iter().for_each(|(key, item)| {
            found.push(key);
            json_strings(item, found);
        }),
        _ => {}
    }
}

fn no_local_path(what: &str, text: &str) {
    let root = repo()
        .canonicalize()
        .expect("the repository root resolves")
        .display()
        .to_string();
    assert!(
        !text.contains(&root) && !text.contains("/home/") && !text.contains("/tmp/"),
        "{what} holds a local path: {text}"
    );
}

/// `docs/pack-check.json`, recorded with the `tool` section: the pack is valid with no warning,
/// and the tool, a path inside the pack, was found with its one verb.
#[test]
fn the_recorded_pack_check_found_the_tool_and_has_no_warning() {
    let check: Json =
        serde_json::from_str(&read("docs/pack-check.json")).expect("docs/pack-check.json parses");
    assert_eq!(check["valid"], true);
    assert_eq!(check["warnings"], Json::Array(Vec::new()));
    assert_eq!(
        check["tool"],
        serde_json::json!({"run": ["target/debug/topospec"], "verbs": ["check"], "state": "found"})
    );
    let mut strings = Vec::new();
    json_strings(&check, &mut strings);
    for string in strings {
        assert!(
            !string.starts_with('/'),
            "docs/pack-check.json holds a path: {string}"
        );
        no_local_path("docs/pack-check.json", string);
    }
}

/// `docs/metaspec-pack-render.txt` is what `metaspec render` printed: one line per drawn
/// document, `<class> <document>: <n> view(s), check <state>, <n> finding(s), <n> drawn`, in the
/// order of the classes, and its summary line. The check ran on every document, each against its
/// own source: a page's findings are its answer's violations, warnings and rules not run, and it
/// draws its violations and warnings. The b10x page lists the two rules not run and draws nothing,
/// the TS003 and TS004 examples each draw their one violation, and `pass-layers` draws nothing.
#[test]
fn the_recorded_render_ran_the_check_on_every_document() {
    let text = read("docs/metaspec-pack-render.txt");
    no_local_path("docs/metaspec-pack-render.txt", &text);
    let lines: Vec<&str> = text.lines().collect();
    let mut expected = Vec::new();
    for name in ["ecosystem", "example"] {
        for document in documents(&class(name)) {
            let source = if name == "example" {
                example_source(&document)
            } else {
                "fixtures/b10x/ecosystem.yaml".to_string()
            };
            let json = answer(&source).1;
            let count = |key: &str| json[key].as_array().map_or(0, Vec::len);
            let drawn = count("violations") + count("warnings");
            let findings = drawn + count("not_run");
            expected.push((
                format!("{name} {document}: "),
                format!(" view(s), check ran, {findings} finding(s), {drawn} drawn"),
            ));
        }
    }
    let n = expected.len();
    assert!(
        lines.len() > n,
        "a line per page and the summary: {lines:?}"
    );
    for ((head, tail), line) in expected.iter().zip(&lines) {
        let views = line
            .strip_prefix(head.as_str())
            .and_then(|rest| rest.strip_suffix(tail.as_str()));
        assert!(
            views.is_some_and(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit())),
            "the line `{line}` is `{head}<n>{tail}`"
        );
    }
    assert!(
        lines.get(n).is_some_and(
            |l| l.starts_with(&format!("render: {n} page(s) for {n} drawn document(s), "))
        ),
        "the summary line: {:?}",
        lines.get(n)
    );
    assert_eq!(lines.len(), n + 1, "nothing after the summary line");
}
