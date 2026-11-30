//! Tests of `topospec_core::load`: the authored form (`docs/format.md`) is read into the model
//! in canonical order, refused with sorted diagnostics, and hashed to one digest whatever the
//! order of its lists and keys.

use std::path::{Path, PathBuf};

use proptest::prelude::*;
use topospec_core::load::{
    MAX_INPUT_BYTES, MAX_SYSTEM_FILES, MAX_TOTAL_BYTES, load_and_resolve_file, load_bytes,
    load_file, load_str,
};
use topospec_core::model::{Code, Diagnostic, RelationshipStatus, Topology};
use topospec_core::resolve::resolve;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/validate")
}

fn fixture(name: &str) -> String {
    let path = fixtures().join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{} reads: {e}", path.display()))
}

/// The rendered diagnostics of `text`, which must be refused.
fn refused(text: &str) -> Vec<String> {
    match load_str(text) {
        Ok(topology) => panic!("accepted: {topology:?}\n{text}"),
        Err(diagnostics) => diagnostics.iter().map(Diagnostic::to_string).collect(),
    }
}

const HEAD: &str = "schema: topospec/0.1\necosystem:\n  id: demo\n";

const SYSTEM: &str = "  - id: demo:alpha
    kind: library
    domain: systems
    lifecycle: experimental
    owner: demo:maintainers
    purpose: Read the nouns
";

/// A document of `HEAD`, one system `demo:alpha` with `extra` lines appended to it, and `tail`.
fn document(extra: &str, tail: &str) -> String {
    format!("{HEAD}systems:\n{SYSTEM}{extra}{tail}")
}

#[test]
fn reordered_input_same_digest() {
    let minimal = load_str(&fixture("pass-minimal.yaml")).expect("pass-minimal.yaml loads");
    let reordered = load_str(&fixture("pass-reordered.yaml")).expect("pass-reordered.yaml loads");
    assert_eq!(minimal, reordered, "one topology, two orders, two models");
    assert_eq!(minimal.digest(), reordered.digest());
}

#[test]
fn the_digest_is_sha256_of_the_canonical_form() {
    let topology = load_str(&fixture("pass-minimal.yaml")).expect("loads");
    let digest = topology.digest();
    let hex = digest.strip_prefix("sha256:").expect("sha256: prefix");
    assert_eq!(hex.len(), 64, "{digest}");
    assert!(
        hex.chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)),
        "{digest}"
    );
    let json = topology.canonical_json();
    assert!(!json.contains('\n'), "{json}");
    assert!(json.starts_with(r#"{"aliases":[],"ecosystem":{"id":"demo","name":"Demo"},"#));
}

#[test]
fn a_changed_value_changes_the_digest() {
    let base = load_str(&document("", "")).expect("loads");
    let changed = load_str(&document("", "").replace("Read the nouns", "Read nouns")).unwrap();
    assert_ne!(base.digest(), changed.digest());
}

#[test]
fn an_absent_list_and_an_empty_list_are_one_topology() {
    let absent = load_str(&document("", "")).expect("loads");
    let empty = load_str(&document(
        "    bindings: []\n",
        "aliases: []\nrelationships: []\n",
    ))
    .expect("loads");
    assert_eq!(absent.digest(), empty.digest());
}

#[test]
fn a_duplicate_key_is_named_with_its_path() {
    let text = document("    owner: demo:other\n", "");
    assert_eq!(
        refused(&text),
        ["TS-DUPLICATE-KEY $.systems[demo:alpha]: key `owner` is given 2 times"]
    );
    let top = format!("{HEAD}ecosystem:\n  id: other\nsystems: []\n");
    assert_eq!(
        refused(&top),
        ["TS-DUPLICATE-KEY $: key `ecosystem` is given 2 times"]
    );
}

#[test]
fn a_duplicate_key_in_a_flow_mapping_is_found() {
    let text = document(
        "",
        "relationships:\n  - id: demo:r\n    type: realizes\n    source: {kind: system, kind: system, id: demo:alpha}\n    target: {kind: system, id: demo:alpha}\n",
    );
    assert_eq!(
        refused(&text),
        ["TS-DUPLICATE-KEY $.relationships[demo:r].source: key `kind` is given 2 times"]
    );
}

#[test]
fn text_that_is_not_yaml_is_ts_yaml() {
    let lines = refused(&fixture("fail-TS-YAML.yaml"));
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("TS-YAML $: "), "{lines:?}");
}

#[test]
fn the_schema_version_is_required_and_must_be_known() {
    assert_eq!(
        refused(&fixture("fail-TS-SCHEMA.yaml")),
        [
            "TS-SCHEMA $.schema: unsupported schema `topospec/9.9`; this release reads `topospec/0.1`"
        ]
    );
    let missing = document("", "").replace("schema: topospec/0.1\n", "");
    assert_eq!(
        refused(&missing),
        ["TS-SCHEMA $.schema: required field is missing"]
    );
    assert_eq!(refused("- a\n- b\n"), ["TS-SCHEMA $: expected a mapping"]);
}

/// Without the known schema the format is unknown, so the schema finding is the only one.
#[test]
fn a_missing_or_unknown_schema_is_the_only_finding() {
    let text = document("    colour: blue\n", "extra: 1\n");
    assert_eq!(
        refused(&text.replace("schema: topospec/0.1\n", "")),
        ["TS-SCHEMA $.schema: required field is missing"]
    );
    assert_eq!(
        refused(&text.replace("topospec/0.1", "topospec/0.2")),
        [
            "TS-SCHEMA $.schema: unsupported schema `topospec/0.2`; this release reads `topospec/0.1`"
        ]
    );
    assert_eq!(
        refused(&text.replace("schema: topospec/0.1", "schema: 1")),
        ["TS-SCHEMA $.schema: expected a string"]
    );
}

/// A number key and a string key with the same digits are two keys, not a duplicate.
#[test]
fn keys_are_compared_as_yaml_values() {
    let text = document("", "1: a\n'1': b\n");
    assert_eq!(
        refused(&text),
        [
            "TS-SCHEMA $: key `1` is not a string",
            "TS-SCHEMA $.1: unknown field"
        ]
    );
}

#[test]
fn an_unknown_field_is_ts_schema() {
    let text = document("    colour: blue\n", "extra: 1\n");
    assert_eq!(
        refused(&text),
        [
            "TS-SCHEMA $.extra: unknown field",
            "TS-SCHEMA $.systems[demo:alpha].colour: unknown field",
        ]
    );
}

#[test]
fn a_value_outside_a_closed_set_is_ts_schema() {
    let text = document("", "").replace("kind: library", "kind: framework");
    let lines = refused(&text);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].starts_with(
            "TS-SCHEMA $.systems[demo:alpha].kind: `framework` is not one of: specification, library,"
        ),
        "{lines:?}"
    );
    let edge = document(
        "",
        "relationships:\n  - id: demo:r\n    type: depends_on\n    source: {kind: module, id: demo:alpha}\n    target: {kind: system, id: demo:alpha}\n",
    );
    let lines = refused(&edge);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(
        lines[0].starts_with(
            "TS-SCHEMA $.relationships[demo:r].source.kind: `module` is not one of: system,"
        ),
        "{lines:?}"
    );
    assert!(
        lines[1].starts_with(
            "TS-SCHEMA $.relationships[demo:r].type: `depends_on` is not one of: build_depends_on,"
        ),
        "{lines:?}"
    );
}

#[test]
fn a_missing_field_a_wrong_type_and_an_empty_string_are_ts_schema() {
    let text = document("", "")
        .replace("    owner: demo:maintainers\n", "")
        .replace("domain: systems", "domain: 7")
        .replace("purpose: Read the nouns", "purpose: ''");
    assert_eq!(
        refused(&text),
        [
            "TS-SCHEMA $.systems[demo:alpha].domain: expected a string",
            "TS-SCHEMA $.systems[demo:alpha].owner: required field is missing",
            "TS-SCHEMA $.systems[demo:alpha].purpose: must not be empty",
        ]
    );
}

#[test]
fn a_list_item_without_an_id_is_named_by_its_index() {
    let text = format!("{HEAD}systems:\n{SYSTEM}  - kind: tool\n");
    let lines = refused(&text);
    assert!(
        lines.contains(&"TS-SCHEMA $.systems[1].id: required field is missing".to_string()),
        "{lines:?}"
    );
}

#[test]
fn diagnostics_come_out_sorted() {
    let text = document("    zeta: 1\n    alpha: 1\n", "omega: 1\n");
    let lines = refused(&text);
    let mut sorted = lines.clone();
    sorted.sort();
    assert_eq!(lines, sorted);
    assert_eq!(lines.len(), 3, "{lines:?}");
}

/// Every code the crate can emit has its `fail-<code>.yaml`, and every `fail-*.yaml` names a code.
/// A code in `GENERATED` has no committed file: its input is too large to commit, and the test
/// named beside it builds that input instead.
#[test]
fn every_code_has_a_fail_fixture_and_every_fail_fixture_a_code() {
    let mut names: Vec<String> = std::fs::read_dir(fixtures())
        .expect("fixtures/validate/ exists")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    for code in Code::ALL
        .iter()
        .filter(|c| !GENERATED.iter().any(|(g, _)| g == *c))
    {
        let name = format!("fail-{code}.yaml");
        assert!(names.contains(&name), "no fixture {name}");
    }
    for name in &names {
        if let Some(code) = name
            .strip_prefix("fail-")
            .and_then(|n| n.strip_suffix(".yaml"))
        {
            assert!(
                Code::from_wire(code).is_some(),
                "{name} names no code the crate emits"
            );
        } else {
            assert!(
                name.starts_with("pass-") && name.ends_with(".yaml"),
                "{name} is neither pass-<name>.yaml nor fail-<code>.yaml"
            );
        }
    }
}

/// The codes whose failing input is built by a test rather than committed, each with that test
/// (in this file, or in the CLI's `tests/load.rs` for the command-line half).
const GENERATED: &[(Code, &str)] = &[(Code::InputSize, "an_input_over_16_mib_is_ts_input_size")];

#[test]
fn each_generated_code_names_a_test_that_exists() {
    let source = include_str!("load.rs");
    for (code, test) in GENERATED {
        assert!(
            source.contains(&format!("fn {test}()")),
            "{code}: no test {test} builds its input"
        );
        assert!(
            !fixtures().join(format!("fail-{code}.yaml")).exists(),
            "{code} is both generated and committed"
        );
    }
}

/// Design § 22 R11: an input over 16 MiB is refused before it is parsed.
#[test]
fn an_input_over_16_mib_is_ts_input_size() {
    assert_eq!(MAX_INPUT_BYTES, 16 * 1024 * 1024);
    let base = document("", "");
    let mut at_limit = base.clone();
    at_limit.push('#');
    at_limit.push_str(&"x".repeat(MAX_INPUT_BYTES - at_limit.len()));
    assert_eq!(at_limit.len(), MAX_INPUT_BYTES);
    assert_eq!(
        load_str(&at_limit).expect("16 MiB loads").digest(),
        load_str(&base).expect("loads").digest()
    );
    let over = format!("{at_limit}x");
    let expected = [format!(
        "TS-INPUT-SIZE $: the input is over {MAX_INPUT_BYTES} bytes (16 MiB)"
    )];
    assert_eq!(refused(&over), expected);
    let lines: Vec<String> = load_bytes(over.as_bytes())
        .expect_err("refused")
        .iter()
        .map(Diagnostic::to_string)
        .collect();
    assert_eq!(lines, expected);
}

/// docs/format.md: "Each finding is one line". Control characters in a path or a message are
/// escaped when a finding is rendered.
#[test]
fn a_rendered_finding_is_always_one_line() {
    let finding = Diagnostic::new(Code::Schema, "$.a\nb", "x\r\u{2028}y\t\u{0}z\u{85}");
    assert_eq!(
        finding.to_string(),
        "TS-SCHEMA $.a\\nb: x\\r\\u{2028}y\\t\\u{0}z\\u{85}"
    );
}

#[test]
fn bytes_that_are_not_utf_8_are_ts_yaml() {
    let mut bytes = document("", "").into_bytes();
    bytes.extend_from_slice(b"# \xff\n");
    let lines: Vec<String> = load_bytes(&bytes)
        .expect_err("refused")
        .iter()
        .map(Diagnostic::to_string)
        .collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].starts_with("TS-YAML $: the input is not UTF-8"),
        "{lines:?}"
    );
}

#[test]
fn a_byte_order_mark_is_stripped_from_bytes_too() {
    let plain = load_str(&document("", "")).expect("loads");
    let marked = load_bytes(format!("\u{feff}{}", document("", "")).as_bytes()).expect("loads");
    assert_eq!(plain.digest(), marked.digest());
}

/// Any explicit tag is TS-YAML, a core `!!` tag as much as a local `!` one.
#[test]
fn every_tag_is_ts_yaml() {
    for tagged in [
        "!!str demo:alpha",
        "!!binary ZGVtbw==",
        "!local demo:alpha",
        "! demo:alpha",
    ] {
        let text = document("", "").replace("id: demo:alpha", &format!("id: {tagged}"));
        let lines = refused(&text);
        assert!(
            lines.len() == 1 && lines[0].starts_with("TS-YAML $: "),
            "{tagged}: {lines:?}"
        );
    }
    let text = document("    bindings: !!seq []\n", "");
    assert!(refused(&text)[0].starts_with("TS-YAML $: "));
}

/// The core holds no `unsafe` code: its crate root forbids it, and its manifest names no crate
/// that exists to wrap a C library (the tag pass reads a safe-Rust parser).
#[test]
fn the_core_forbids_unsafe_code() {
    let lib = include_str!("../src/lib.rs");
    assert!(
        lib.lines().any(|l| l.trim() == "#![forbid(unsafe_code)]"),
        "src/lib.rs does not forbid unsafe code"
    );
    let manifest = include_str!("../Cargo.toml");
    assert!(
        !manifest.contains("unsafe-libyaml"),
        "topospec-core depends on unsafe-libyaml"
    );
}

/// The systems of a three-system topology, each with its mapping keys in the order given by
/// `order` (a permutation of 0..6) and its bindings in authored order or reversed.
fn shuffled(systems: &[usize], keys: &[usize], reverse_bindings: bool) -> String {
    let mut text = String::from("systems:\n");
    for &n in systems {
        let mut bindings = [
            format!(
                "{{id: demo:s{n}/repository, kind: repository, locator: https://example.org/s{n}}}"
            ),
            format!("{{id: demo:s{n}/package, kind: package, locator: s{n}-core}}"),
        ];
        if reverse_bindings {
            bindings.reverse();
        }
        let fields = [
            format!("id: demo:s{n}"),
            "kind: library".to_string(),
            "domain: systems".to_string(),
            "lifecycle: experimental".to_string(),
            format!("purpose: System {n}"),
            format!("bindings: [{}]", bindings.join(", ")),
        ];
        for (i, &k) in keys.iter().enumerate() {
            text.push_str(if i == 0 { "  - " } else { "    " });
            text.push_str(&fields[k]);
            text.push('\n');
        }
        text.push_str("    owner: demo:maintainers\n");
    }
    text
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 48, ..ProptestConfig::default() })]

    #[test]
    fn reorder_never_changes_the_digest(
        systems in Just(vec![0usize, 1, 2]).prop_shuffle(),
        keys in Just(vec![0usize, 1, 2, 3, 4, 5]).prop_shuffle(),
        reverse in any::<bool>(),
        head_last in any::<bool>(),
    ) {
        let base = format!("{HEAD}{}", shuffled(&[0, 1, 2], &[0, 1, 2, 3, 4, 5], false));
        let body = shuffled(&systems, &keys, reverse);
        let text = if head_last { format!("{body}{HEAD}") } else { format!("{HEAD}{body}") };
        let expected = load_str(&base).expect("base loads").digest();
        let got = load_str(&text).map_err(|d| format!("{d:?}\n{text}")).unwrap().digest();
        prop_assert_eq!(expected, got);
    }
}

const RELATIONSHIP: &str = "relationships:
  - id: demo:r
    type: build_depends_on
    source: {kind: system, id: demo:alpha}
    target: {kind: system, id: demo:alpha}
";

#[test]
fn a_relationship_carries_its_status_and_justification() {
    let text = document(
        "",
        &format!(
            "{RELATIONSHIP}    status: proposed\n    justification: alpha/Cargo.toml line 3 names alpha\n"
        ),
    );
    let topology = load_str(&text).expect("loads");
    let r = &topology.relationships[0];
    assert_eq!(r.status, Some(RelationshipStatus::Proposed));
    assert_eq!(
        r.justification.as_deref(),
        Some("alpha/Cargo.toml line 3 names alpha")
    );
    let json = topology.canonical_json();
    assert!(
        json.contains(r#""justification":"alpha/Cargo.toml line 3 names alpha","source":"#)
            && json.contains(r#""status":"proposed","target":"#),
        "{json}"
    );
    let accepted = load_str(&text.replace("status: proposed", "status: accepted")).unwrap();
    assert_eq!(
        accepted.relationships[0].status,
        Some(RelationshipStatus::Accepted)
    );
    assert_ne!(accepted.digest(), topology.digest());

    // Absent, they stay absent: the canonical form of an edge without them is unchanged.
    let bare = load_str(&document("", RELATIONSHIP)).expect("loads");
    assert_eq!(bare.relationships[0].status, None);
    assert_eq!(bare.relationships[0].justification, None);
    let json = bare.canonical_json();
    assert!(
        !json.contains("status") && !json.contains("justification"),
        "{json}"
    );
}

#[test]
fn a_status_outside_its_set_and_an_empty_justification_are_ts_schema() {
    let text = document(
        "",
        &format!("{RELATIONSHIP}    status: approved\n    justification: ''\n"),
    );
    assert_eq!(
        refused(&text),
        [
            "TS-SCHEMA $.relationships[demo:r].justification: must not be empty",
            "TS-SCHEMA $.relationships[demo:r].status: `approved` is not one of: proposed, accepted",
        ]
    );
    let text = document("", &format!("{RELATIONSHIP}    justification: 7\n"));
    assert_eq!(
        refused(&text),
        ["TS-SCHEMA $.relationships[demo:r].justification: expected a string"]
    );
}

/// A fresh directory under the target's scratch directory holding `files` (path, text).
fn tree(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("system-files")
        .join(name);
    if root.exists() {
        std::fs::remove_dir_all(&root).expect("removes the old tree");
    }
    for (path, text) in files {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).expect("creates the directory");
        std::fs::write(&path, text).expect("writes");
    }
    std::fs::create_dir_all(&root).expect("creates the root");
    root
}

/// The rendered diagnostics of loading `path`, which must be refused.
fn refused_file(path: &Path) -> Vec<String> {
    match load_file(path) {
        Ok(topology) => panic!("accepted: {topology:?}"),
        Err(diagnostics) => diagnostics.iter().map(Diagnostic::to_string).collect(),
    }
}

fn loaded(path: &Path) -> Topology {
    load_file(path).unwrap_or_else(|d| panic!("{} is refused: {d:?}", path.display()))
}

/// An ecosystem file that names `files` and declares `rest` after them.
fn ecosystem(files: &[&str], rest: &str) -> String {
    let mut text = format!("{HEAD}system_files:\n");
    for file in files {
        text.push_str(&format!("  - {file}\n"));
    }
    text.push_str(rest);
    text
}

const ALPHA: &str = "schema: topospec/0.1
systems:
  - id: demo:alpha
    kind: library
    domain: systems
    lifecycle: experimental
    owner: demo:maintainers
    purpose: Read the nouns
";

const BETA: &str = "schema: topospec/0.1
systems:
  - id: demo:beta
    kind: tool
    domain: engineering
    lifecycle: incubating
    owner: demo:maintainers
    purpose: Check the nouns
";

const BETA_USES_ALPHA: &str = "relationships:
  - id: demo:beta-uses-alpha
    type: build_depends_on
    source: {kind: system, id: demo:beta}
    target: {kind: system, id: demo:alpha}
    status: proposed
    justification: beta/Cargo.toml line 9 names alpha
";

/// The two systems and the edge as one file.
fn one_file() -> String {
    let beta = BETA
        .strip_prefix("schema: topospec/0.1\nsystems:\n")
        .unwrap();
    format!("{}{beta}{BETA_USES_ALPHA}", document("", ""))
}

#[test]
fn an_ecosystem_file_reads_the_system_files_it_names() {
    let root = tree(
        "reads",
        &[
            (
                "ecosystem.yaml",
                &ecosystem(
                    &["systems/alpha.yaml", "systems/beta.yaml"],
                    BETA_USES_ALPHA,
                ),
            ),
            ("systems/alpha.yaml", ALPHA),
            ("systems/beta.yaml", BETA),
        ],
    );
    let topology = loaded(&root.join("ecosystem.yaml"));
    let ids: Vec<&str> = topology.systems.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["demo:alpha", "demo:beta"]);
    resolve(&topology).expect("resolves");
    assert_eq!(
        topology,
        load_str(&one_file()).expect("one file loads"),
        "split over files or in one file, one topology"
    );
}

#[test]
fn the_digest_covers_every_file_and_not_their_order() {
    let files = [
        (
            "ecosystem.yaml",
            ecosystem(
                &["systems/alpha.yaml", "systems/beta.yaml"],
                BETA_USES_ALPHA,
            ),
        ),
        ("systems/alpha.yaml", ALPHA.to_string()),
        ("systems/beta.yaml", BETA.to_string()),
    ];
    let make = |name: &str, files: &[(&str, String)]| {
        let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
        loaded(&tree(name, &files).join("ecosystem.yaml")).digest()
    };
    let base = make("digest-base", &files);

    let mut reordered = files.clone();
    reordered[0].1 = ecosystem(
        &["systems/beta.yaml", "systems/alpha.yaml"],
        BETA_USES_ALPHA,
    );
    assert_eq!(make("digest-reordered", &reordered), base);

    let mut changed = files.clone();
    changed[2].1 = BETA.replace("Check the nouns", "Check nouns");
    assert_ne!(make("digest-changed", &changed), base);
}

#[test]
fn a_path_that_leaves_the_directory_is_ts_file() {
    let root = tree(
        "leaves",
        &[
            (
                "eco/ecosystem.yaml",
                &ecosystem(
                    &[
                        "../outside.yaml",
                        "systems/../alpha.yaml",
                        "./alpha.yaml",
                        "/etc/hostname",
                        "alpha.yaml",
                    ],
                    "",
                ),
            ),
            ("eco/alpha.yaml", ALPHA),
            ("outside.yaml", BETA),
        ],
    );
    assert_eq!(
        refused_file(&root.join("eco/ecosystem.yaml")),
        [
            "TS-FILE $.system_files[../outside.yaml]: a system file is a relative path of plain names under the ecosystem file's directory; `..` and `.` are refused",
            "TS-FILE $.system_files[./alpha.yaml]: a system file is a relative path of plain names under the ecosystem file's directory; `..` and `.` are refused",
            "TS-FILE $.system_files[/etc/hostname]: a system file is a relative path, not an absolute one",
            "TS-FILE $.system_files[systems/../alpha.yaml]: a system file is a relative path of plain names under the ecosystem file's directory; `..` and `.` are refused",
        ]
    );
}

#[cfg(unix)]
#[test]
fn a_symlink_that_leaves_the_directory_is_ts_file() {
    use std::os::unix::fs::symlink;
    let root = tree(
        "symlink",
        &[
            (
                "eco/ecosystem.yaml",
                &ecosystem(&["inside.yaml", "escape.yaml", "dir/beta.yaml"], ""),
            ),
            ("eco/systems/alpha.yaml", ALPHA),
            ("outside/beta.yaml", BETA),
        ],
    );
    symlink(
        root.join("eco/systems/alpha.yaml"),
        root.join("eco/inside.yaml"),
    )
    .unwrap();
    symlink(root.join("outside/beta.yaml"), root.join("eco/escape.yaml")).unwrap();
    symlink(root.join("outside"), root.join("eco/dir")).unwrap();
    assert_eq!(
        refused_file(&root.join("eco/ecosystem.yaml")),
        [
            "TS-FILE $.system_files[dir/beta.yaml]: the file leaves the ecosystem file's directory through a symbolic link",
            "TS-FILE $.system_files[escape.yaml]: the file leaves the ecosystem file's directory through a symbolic link",
        ]
    );
    // A link that stays inside the directory is read.
    let root = tree(
        "symlink-inside",
        &[
            ("eco/ecosystem.yaml", &ecosystem(&["inside.yaml"], "")),
            ("eco/systems/alpha.yaml", ALPHA),
        ],
    );
    symlink(
        root.join("eco/systems/alpha.yaml"),
        root.join("eco/inside.yaml"),
    )
    .unwrap();
    assert_eq!(loaded(&root.join("eco/ecosystem.yaml")).systems.len(), 1);
}

#[test]
fn a_system_file_that_cannot_be_read_or_is_named_twice_is_ts_file() {
    let root = tree(
        "unreadable",
        &[
            (
                "ecosystem.yaml",
                &ecosystem(&["missing.yaml", "alpha.yaml", "alpha.yaml"], ""),
            ),
            ("alpha.yaml", ALPHA),
        ],
    );
    let lines = refused_file(&root.join("ecosystem.yaml"));
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert_eq!(
        lines[0],
        "TS-FILE $.system_files[alpha.yaml]: the file is named 2 times"
    );
    assert!(
        lines[1].starts_with("TS-FILE $.system_files[missing.yaml]: cannot read the file: "),
        "{lines:?}"
    );
}

/// A directory, a pipe or a device is not read: a pipe would wait for a writer forever.
#[test]
fn a_system_file_that_is_not_a_regular_file_is_ts_file() {
    let root = tree(
        "not-regular",
        &[
            ("ecosystem.yaml", &ecosystem(&["systems"], "")),
            ("systems/alpha.yaml", ALPHA),
        ],
    );
    assert_eq!(
        refused_file(&root.join("ecosystem.yaml")),
        ["TS-FILE $.system_files[systems]: the file is not a regular file"]
    );
}

#[test]
fn an_unreadable_ecosystem_file_is_ts_file() {
    let root = tree("no-ecosystem", &[]);
    let lines = refused_file(&root.join("ecosystem.yaml"));
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].starts_with("TS-FILE $: cannot read the file: "),
        "{lines:?}"
    );
}

#[test]
fn a_finding_in_a_system_file_names_the_file() {
    let root = tree(
        "findings",
        &[
            (
                "ecosystem.yaml",
                &ecosystem(
                    &[
                        "alpha.yaml",
                        "nested.yaml",
                        "broken.yaml",
                        "twice.yaml",
                        "old.yaml",
                    ],
                    "",
                ),
            ),
            ("alpha.yaml", &format!("{ALPHA}    colour: blue\n")),
            (
                "nested.yaml",
                "schema: topospec/0.1\necosystem: {id: other}\nsystem_files: [alpha.yaml]\nsystems: []\n",
            ),
            ("broken.yaml", "schema: topospec/0.1\nsystems: [\n"),
            (
                "twice.yaml",
                "schema: topospec/0.1\nsystems: []\nsystems: []\n",
            ),
            (
                "old.yaml",
                "schema: topospec/0.0\nsystems: []\ncolour: blue\n",
            ),
        ],
    );
    let lines = refused_file(&root.join("ecosystem.yaml"));
    assert_eq!(lines.len(), 6, "{lines:?}");
    assert_eq!(
        lines[0],
        "TS-DUPLICATE-KEY $.system_files[twice.yaml]: key `systems` is given 2 times"
    );
    assert_eq!(
        lines[1..5],
        [
            "TS-SCHEMA $.system_files[alpha.yaml].systems[demo:alpha].colour: unknown field",
            "TS-SCHEMA $.system_files[nested.yaml].ecosystem: unknown field",
            "TS-SCHEMA $.system_files[nested.yaml].system_files: unknown field",
            "TS-SCHEMA $.system_files[old.yaml].schema: unsupported schema `topospec/0.0`; this release reads `topospec/0.1`",
        ]
    );
    assert!(
        lines[5].starts_with("TS-YAML $.system_files[broken.yaml]: "),
        "{lines:?}"
    );
}

/// Design § 22 R11 per file: each file read is bounded on its own, so two files that are each
/// under the bound load even where together they are over it.
#[test]
fn the_size_bound_applies_to_each_file() {
    let padded = |text: &str, size: usize| {
        let mut text = format!("{text}#");
        text.push_str(&"x".repeat(size - text.len()));
        text
    };
    let half = MAX_INPUT_BYTES / 2 + 1024;
    let alpha = padded(ALPHA, half);
    let beta = padded(BETA, half);
    let root = tree(
        "size-each",
        &[
            (
                "ecosystem.yaml",
                &ecosystem(&["alpha.yaml", "beta.yaml"], ""),
            ),
            ("alpha.yaml", &alpha),
            ("beta.yaml", &beta),
        ],
    );
    assert_eq!(loaded(&root.join("ecosystem.yaml")).systems.len(), 2);

    let over = padded(ALPHA, MAX_INPUT_BYTES + 1);
    let root = tree(
        "size-over",
        &[
            ("ecosystem.yaml", &ecosystem(&["alpha.yaml"], "")),
            ("alpha.yaml", &over),
        ],
    );
    assert_eq!(
        refused_file(&root.join("ecosystem.yaml")),
        [format!(
            "TS-INPUT-SIZE $.system_files[alpha.yaml]: the input is over {MAX_INPUT_BYTES} bytes (16 MiB)"
        )]
    );
}

#[test]
fn an_id_declared_in_two_files_is_ts001() {
    let root = tree(
        "duplicate",
        &[
            ("ecosystem.yaml", &ecosystem(&["one.yaml", "two.yaml"], "")),
            ("one.yaml", ALPHA),
            ("two.yaml", &ALPHA.replace("kind: library", "kind: tool")),
        ],
    );
    assert_eq!(
        resolve_refused(&root.join("ecosystem.yaml")),
        ["TS001 $.system_files[one.yaml].systems[demo:alpha]: ID `demo:alpha` is declared 2 times"]
    );
}

/// The rendered findings of loading and resolving `path`, which must be refused.
fn resolve_refused(path: &Path) -> Vec<String> {
    match load_and_resolve_file(path) {
        Ok(resolved) => panic!("accepted: {:?}", resolved.topology),
        Err(diagnostics) => diagnostics.iter().map(Diagnostic::to_string).collect(),
    }
}

/// A resolver finding about anything a system file declares (the system, its bindings,
/// capabilities and contracts) names that file; a finding about the ecosystem file's own
/// declarations keeps `$`.
#[test]
fn a_resolver_finding_in_a_system_file_names_the_file() {
    let bad = ALPHA.replace(
        "    purpose: Read the nouns\n",
        "    purpose: Read the nouns\n    bindings:\n      - {id: demo:alpha/x#1, kind: package, locator: x}\n      - {id: demo:beta, kind: package, locator: y}\n",
    );
    let root = tree(
        "resolver-origin",
        &[
            (
                "ecosystem.yaml",
                &format!(
                    "{}  - id: demo:gamma\n    kind: tool\n    domain: bad domain\n    lifecycle: experimental\n    owner: demo:maintainers\n    purpose: Own\n",
                    ecosystem(&["systems/alpha.yaml", "systems/beta.yaml"], "systems:\n")
                ),
            ),
            ("systems/alpha.yaml", &bad),
            ("systems/beta.yaml", BETA),
        ],
    );
    let lines = resolve_refused(&root.join("ecosystem.yaml"));
    assert_eq!(
        lines,
        [
            "TS-ID-CHARS $.system_files[systems/alpha.yaml].systems[demo:alpha].bindings[demo:alpha/x#1].id: ID `demo:alpha/x#1` is not an ID: an ASCII letter or digit, then ASCII letters, digits, `.`, `_`, `:`, `/` or `-`",
            "TS-ID-CHARS $.systems[demo:gamma].domain: ID `bad domain` is not an ID: an ASCII letter or digit, then ASCII letters, digits, `.`, `_`, `:`, `/` or `-`",
            "TS001 $.system_files[systems/alpha.yaml].systems[demo:alpha].bindings[demo:beta]: ID `demo:beta` is declared 2 times",
        ]
    );
}

/// Design § 22 R12 (6): at most 1,024 system files. Over that none is read.
#[test]
fn more_than_1024_system_files_is_ts_input_size() {
    assert_eq!(MAX_SYSTEM_FILES, 1024);
    let names: Vec<String> = (0..=MAX_SYSTEM_FILES)
        .map(|n| format!("s{n}.yaml"))
        .collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let root = tree("too-many", &[("ecosystem.yaml", &ecosystem(&names, ""))]);
    assert_eq!(
        refused_file(&root.join("ecosystem.yaml")),
        ["TS-INPUT-SIZE $.system_files: 1025 system files are named; at most 1024 are read"]
    );
}

/// Design § 22 R12 (6): the files read are at most 64 MiB together, the ecosystem file included.
/// The file that crosses the bound is named, it is read at most one byte past the bound, and no
/// file is parsed.
#[test]
fn more_than_64_mib_summed_is_ts_input_size() {
    assert_eq!(MAX_TOTAL_BYTES, 64 * 1024 * 1024);
    let fifteen = format!("{ALPHA}#{}", "x".repeat(15 * 1024 * 1024));
    let names = ["a.yaml", "b.yaml", "c.yaml", "d.yaml", "e.yaml"];
    let eco = ecosystem(&names, "");
    let mut files = vec![("ecosystem.yaml", eco.as_str())];
    files.extend(names.iter().map(|n| (*n, fifteen.as_str())));
    let root = tree("too-large-summed", &files);
    assert_eq!(
        refused_file(&root.join("ecosystem.yaml")),
        [format!(
            "TS-INPUT-SIZE $.system_files[e.yaml]: the files read are over {MAX_TOTAL_BYTES} bytes (64 MiB) together"
        )]
    );
}

/// Text has no directory to read files from: naming them is refused, and so is a file that names
/// neither its systems nor its system files.
#[test]
fn text_that_names_system_files_is_ts_file() {
    assert_eq!(
        refused(&ecosystem(&["alpha.yaml"], "")),
        ["TS-FILE $.system_files: system files are read only from a file on disk"]
    );
    assert_eq!(
        refused(HEAD),
        ["TS-SCHEMA $.systems: required field is missing"]
    );
}

/// The b10x fixture (`fixtures/b10x/`): the six systems of design § 18.1, each with one
/// repository binding, and every declared relationship proposed with a justification.
#[test]
fn the_b10x_fixture_loads_and_resolves() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/b10x/ecosystem.yaml");
    let topology = loaded(&path);
    resolve(&topology).expect("resolves");
    let ids: Vec<&str> = topology.systems.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "b10x:cloudspec",
            "b10x:cortex",
            "b10x:ess",
            "b10x:slot",
            "b10x:substrate",
            "b10x:weft"
        ]
    );
    for system in &topology.systems {
        let name = system.id.strip_prefix("b10x:").unwrap();
        let repositories: Vec<&str> = system
            .bindings
            .iter()
            .filter(|b| b.kind.as_str() == "repository")
            .map(|b| b.locator.as_str())
            .collect();
        assert_eq!(
            repositories,
            [format!("https://github.com/beyond10x/{name}")],
            "{}",
            system.id
        );
    }
    let edges: Vec<(&str, &str, &str)> = topology
        .relationships
        .iter()
        .map(|r| {
            (
                r.source.id.as_str(),
                r.edge_type.as_str(),
                r.target.id.as_str(),
            )
        })
        .collect();
    assert_eq!(
        edges,
        [
            ("b10x:cloudspec", "build_depends_on", "b10x:ess"),
            ("b10x:cortex", "generated_from", "b10x:ess"),
            ("b10x:substrate", "generated_from", "b10x:ess"),
            ("b10x:weft", "build_depends_on", "b10x:substrate"),
            ("b10x:weft", "generated_from", "b10x:ess"),
        ]
    );
    for r in &topology.relationships {
        assert_eq!(r.status, Some(RelationshipStatus::Proposed), "{}", r.id);
        assert!(r.justification.is_some(), "{}", r.id);
    }
}
